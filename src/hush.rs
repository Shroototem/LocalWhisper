//! While you dictate, other apps that listen to the same microphone hear silence.
//!
//! The sound server has no "this microphone for one app only" switch, and muting the microphone
//! itself would silence LocalWhisper too. So this mutes the other apps' recordings of it (what
//! pavucontrol lists under Recording) and afterwards unmutes exactly those again, also if they have
//! ended or changed their recording meanwhile. Sound coming out of apps is never touched. It speaks
//! the PulseAudio protocol, which PipeWire also serves.

use crate::paths;
use anyhow::{Context, Result, bail};
use pulseaudio::protocol::{self, Command, Prop};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::ffi::{CStr, CString};
use std::io::BufReader;
use std::os::unix::net::UnixStream;
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant};

/// Other apps' recordings stay muted while this lives.
pub struct Hush(());

/// The apps that are not certain to be unmuted again. The sound server saves the mute per app, even
/// across a reboot. So an app that ends its recording while it is muted would start its next one
/// muted, and an app stays in here (and in the file) until that can no longer happen.
#[derive(Default, Serialize, Deserialize)]
struct Owed {
    apps: Vec<App>,
    /// Recordings that somebody else had muted. They stay that way.
    left: Vec<u32>,
}

/// An app that records, as the sound server tells them apart: by the first of `NAMES` it has.
#[derive(Serialize, Deserialize, Clone, PartialEq)]
struct App {
    index: u32,
    pid: Option<u32>,
    channels: u8,
    names: Vec<(usize, String)>,
}

const NAMES: [&CStr; 5] = [
    c"media.role",
    c"application.id",
    c"application.name",
    c"media.name",
    c"node.name",
];
/// On recordings that this file opens itself.
const STAND_IN: &CStr = c"localwhisper.stand-in";

struct Recording {
    app: App,
    source: u32,
    muted: bool,
    /// Loopbacks and filters have no client: they are part of the sound server.
    client: bool,
    stand_in: bool,
}

struct State {
    owed: Owed,
    /// Goes up with every dictation, which ends the work of an earlier `settle`.
    turn: u32,
    settling: bool,
}

static STATE: Mutex<State> = Mutex::new(State {
    owed: Owed {
        apps: Vec::new(),
        left: Vec::new(),
    },
    turn: 0,
    settling: false,
});

fn state() -> MutexGuard<'static, State> {
    STATE.lock().unwrap()
}

impl App {
    /// Whether the sound server saves the same mute for both. Without a name it saves none, and
    /// only the very same recording counts.
    fn same(&self, other: &Self) -> bool {
        match (self.name(), other.name()) {
            (Some(a), Some(b)) => a == b,
            _ => self.index == other.index && self.pid == other.pid,
        }
    }

    fn name(&self) -> Option<&(usize, String)> {
        // PipeWire only goes by the role of notifications, which do not record.
        self.names.iter().find(|(kind, _)| *kind > 0)
    }
}

impl Owed {
    fn has(&self, app: &App) -> bool {
        self.apps.iter().any(|a| a.same(app))
    }

    /// Whether this recording is muted because of us.
    fn ours(&self, recording: &Recording) -> bool {
        recording.muted
            && !recording.stand_in
            && self.has(&recording.app)
            && !self.left.contains(&recording.app.index)
    }

    /// Returns whether there was something to unmute.
    fn unmute(&self, server: &mut Server, recordings: &[Recording]) -> Result<bool> {
        let mut result = Ok(false);
        for r in recordings.iter().filter(|r| self.ours(r)) {
            // One that has just ended must not keep the others muted.
            match server.mute(r.app.index, false) {
                Ok(()) => result = result.map(|_| true),
                Err(e) => result = Err(e),
            }
        }
        result
    }
}

impl Hush {
    /// Call once the microphone runs, so LocalWhisper's own recording can be told apart.
    pub fn start() -> Option<Self> {
        Self::try_start()
            .inspect_err(|e| eprintln!("muting other apps' microphone: {e:#}"))
            .ok()
            .flatten()
    }

    fn try_start() -> Result<Option<Self>> {
        let mut state = state();
        let mut server = Server::connect()?;
        let me = Some(std::process::id());
        let recordings = server.recordings()?;
        let mics: Vec<u32> = recordings
            .iter()
            .filter(|r| r.app.pid == me)
            .map(|r| r.source)
            .collect();
        if mics.is_empty() {
            bail!("LocalWhisper's own recording is not listed");
        }
        let left = recordings
            .iter()
            .filter(|r| r.muted && !state.owed.ours(r))
            .map(|r| r.app.index)
            .collect();
        state.owed.left = left;
        let mut loud = Vec::new();
        for r in recordings {
            let other = r.client && !r.stand_in && r.app.pid != me;
            if other && !r.muted && mics.contains(&r.source) {
                loud.push(r.app.index);
                state.owed.apps.retain(|a| !a.same(&r.app));
                state.owed.apps.push(r.app);
            }
        }
        if state.owed.apps.is_empty() {
            return Ok(None);
        }
        // Written first, so a crash in between still leaves a way back.
        std::fs::write(paths::hushed(), serde_json::to_vec(&state.owed)?)?;
        state.turn += 1;
        for index in loud {
            if let Err(e) = server.mute(index, true) {
                eprintln!("muting recording {index}: {e:#}");
            }
        }
        Ok(Some(Self(())))
    }
}

impl Drop for Hush {
    fn drop(&mut self) {
        release(&mut state());
    }
}

/// After a crash: unmute what the crashed app had muted.
pub fn release_stale() {
    let Ok(saved) = std::fs::read(paths::hushed()) else {
        return;
    };
    match serde_json::from_slice(&saved) {
        Ok(owed) => {
            let mut state = state();
            state.owed = owed;
            release(&mut state);
        }
        Err(_) => {
            let _ = std::fs::remove_file(paths::hushed());
        }
    }
}

/// Before the program ends: wait until no app is left muted, but not for long.
pub fn wait() {
    let until = Instant::now() + Duration::from_secs(4);
    while state().settling && Instant::now() < until {
        std::thread::sleep(Duration::from_millis(50));
    }
}

fn release(state: &mut State) {
    let unmuted = Server::connect().and_then(|mut server| {
        let recordings = server.recordings()?;
        state.owed.unmute(&mut server, &recordings)
    });
    if let Err(e) = unmuted {
        eprintln!("unmuting other apps' microphone: {e:#}");
    }
    state.turn += 1;
    state.settling = true;
    let turn = state.turn;
    std::thread::spawn(move || settle(turn));
}

/// Make sure that nothing stays muted: neither a recording that an app has just opened, nor the
/// next one of an app that has none now.
fn settle(turn: u32) {
    // Apps whose saved mute is gone.
    let mut cleared: Vec<App> = Vec::new();
    let mut failed = false;
    // An app that switches to another call opens its new recording a moment later, so look for as
    // long as a second after everything was fine.
    let mut fine = 0;
    let started = Instant::now();
    while started.elapsed() < Duration::from_secs(60) {
        std::thread::sleep(Duration::from_millis(200));
        let mut now = state();
        if now.turn != turn {
            return;
        }
        let looked = Server::connect().and_then(|mut server| {
            let recordings = server.recordings()?;
            let muted = now.owed.unmute(&mut server, &recordings)?;
            Ok((server, recordings, muted))
        });
        let (mut server, recordings, muted) = match looked {
            Ok(found) => found,
            // The sound server may be starting again.
            Err(_) => {
                fine = 0;
                continue;
            }
        };
        // The very recording: another one of the same app says nothing about the saved mute.
        let there = |a: &App| {
            let mut found = recordings.iter().filter(|r| r.app.index == a.index);
            found.any(|r| r.app.same(a))
        };
        let gone: Vec<App> = now
            .owed
            .apps
            .iter()
            .filter(|a| a.name().is_some() && !there(a))
            .filter(|a| !cleared.contains(a))
            .cloned()
            .collect();
        fine = if muted { 0 } else { fine + 1 };
        if fine >= 5 && gone.is_empty() {
            now.owed = Owed::default();
            now.settling = false;
            let _ = std::fs::remove_file(paths::hushed());
            return;
        }
        drop(now);
        for app in gone {
            match server.clear_saved(&app, turn) {
                Ok(()) => cleared.push(app),
                Err(e) if !failed => {
                    failed = true;
                    eprintln!("clearing the saved mute of another app: {e:#}");
                }
                Err(_) => {}
            }
        }
    }
    let mut now = state();
    if now.turn == turn {
        now.settling = false;
    }
}

/// A plain blocking connection: a few questions, then it closes.
struct Server {
    socket: BufReader<UnixStream>,
    version: u16,
    seq: u32,
}

impl Server {
    fn connect() -> Result<Self> {
        let mut props = protocol::Props::new();
        props.set(Prop::ApplicationName, c"LocalWhisper");
        Self::connect_as(props)
    }

    fn connect_as(props: protocol::Props) -> Result<Self> {
        let path = pulseaudio::socket_path_from_env().context("no sound server found")?;
        let socket = UnixStream::connect(&path)
            .with_context(|| format!("connecting to {}", path.display()))?;
        socket.set_read_timeout(Some(Duration::from_secs(1)))?;
        socket.set_write_timeout(Some(Duration::from_secs(1)))?;
        let mut server = Self {
            socket: BufReader::new(socket),
            version: protocol::MAX_VERSION,
            seq: 0,
        };
        let cookie = pulseaudio::cookie_path_from_env()
            .and_then(|p| std::fs::read(p).ok())
            .unwrap_or_default();
        let auth: protocol::AuthReply = server.ask(Command::Auth(protocol::AuthParams {
            version: protocol::MAX_VERSION,
            supports_shm: false,
            supports_memfd: false,
            cookie,
        }))?;
        server.version = auth.version.min(protocol::MAX_VERSION);
        let _: protocol::SetClientNameReply = server.ask(Command::SetClientName(props))?;
        Ok(server)
    }

    fn send(&mut self, command: &Command) -> Result<u32> {
        let seq = self.seq;
        self.seq += 1;
        protocol::write_command_message(self.socket.get_mut(), seq, command, self.version)?;
        Ok(seq)
    }

    fn ask<R: protocol::CommandReply>(&mut self, command: Command) -> Result<R> {
        let seq = self.send(&command)?;
        let (answered, reply) = protocol::read_reply_message(&mut self.socket, self.version)?;
        if answered != seq {
            bail!("the sound server answered out of turn");
        }
        Ok(reply)
    }

    fn mute(&mut self, index: u32, mute: bool) -> Result<()> {
        let params = protocol::SetStreamMuteParams { index, mute };
        let seq = self.send(&Command::SetSourceOutputMute(params))?;
        if protocol::read_ack_message(&mut self.socket)? != seq {
            bail!("the sound server answered out of turn");
        }
        Ok(())
    }

    /// Every recording there is.
    fn recordings(&mut self) -> Result<Vec<Recording>> {
        let clients: protocol::ClientInfoList = self.ask(Command::GetClientInfoList)?;
        let pids: HashMap<u32, u32> = clients
            .iter()
            .filter_map(|c| {
                let pid = text(&c.props, Prop::ApplicationProcessId.to_c_str())?;
                Some((c.index, pid.parse().ok()?))
            })
            .collect();
        let streams: protocol::SourceOutputInfoList = self.ask(Command::GetSourceOutputInfoList)?;
        Ok(streams
            .into_iter()
            .map(|s| Recording {
                app: App {
                    index: s.index,
                    pid: s.client_index.and_then(|c| pids.get(&c).copied()),
                    channels: s.sample_spec.channels,
                    names: (0..NAMES.len())
                        .filter_map(|i| Some((i, text(&s.props, NAMES[i])?)))
                        .collect(),
                },
                source: s.source_index,
                muted: s.muted,
                client: s.client_index.is_some(),
                stand_in: s.props.get_bytes(STAND_IN).is_some(),
            })
            .collect())
    }

    /// The saved mute of an app can only be changed through a recording of that app. So open a
    /// paused one that looks like it, and unmute that. Repeat until such a recording starts unmuted.
    fn clear_saved(&mut self, app: &App, turn: u32) -> Result<()> {
        let mut props = protocol::Props::new();
        for (kind, name) in &app.names {
            if let Some(key) = NAMES.get(*kind) {
                props.set_bytes(key, CString::new(name.as_str())?.as_bytes_with_nul());
            }
        }
        props.set_bytes(STAND_IN, c"1".to_bytes_with_nul());
        for _ in 0..5 {
            // On a connection of its own: closing that ends the recording.
            let mut owner = Self::connect_as(props.clone())?;
            let params = protocol::RecordStreamParams {
                sample_spec: protocol::SampleSpec {
                    format: protocol::SampleFormat::S16Le,
                    channels: app.channels.clamp(1, 2),
                    sample_rate: 48000,
                },
                // The volume is saved together with the mute, so it needs as many channels.
                channel_map: match app.channels {
                    0 | 1 => protocol::ChannelMap::mono(),
                    _ => protocol::ChannelMap::stereo(),
                },
                flags: protocol::stream::StreamFlags {
                    start_corked: true,
                    ..Default::default()
                },
                props: props.clone(),
                ..Default::default()
            };
            let made: protocol::CreateRecordStreamReply =
                owner.ask(Command::CreateRecordStream(params))?;
            // The saved mute arrives a moment after the recording has started.
            let mut until = Instant::now() + Duration::from_secs(1);
            let mut was_muted = false;
            while Instant::now() < until {
                std::thread::sleep(Duration::from_millis(50));
                let recordings = self.recordings()?;
                let now = state();
                if now.turn != turn {
                    return Ok(());
                }
                // The app itself may be back.
                let _ = now.owed.unmute(self, &recordings);
                drop(now);
                let mut found = recordings.iter();
                let Some(stand_in) = found.find(|r| r.app.index == made.stream_index) else {
                    bail!("the sound server ended our recording");
                };
                if stand_in.muted {
                    self.mute(made.stream_index, false)?;
                    was_muted = true;
                    // Time to save it.
                    until = Instant::now() + Duration::from_millis(300);
                }
            }
            if !was_muted {
                return Ok(());
            }
        }
        bail!("it does not go away")
    }
}

fn text(props: &protocol::Props, key: &CStr) -> Option<String> {
    let raw = std::str::from_utf8(props.get_bytes(key)?).ok()?;
    let text = raw.trim_end_matches('\0');
    (!text.is_empty()).then(|| text.to_string())
}
