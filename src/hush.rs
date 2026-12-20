//! While you dictate, other apps that listen to the same microphone hear silence.
//!
//! The sound server has no "this microphone for one app only" switch, and muting the microphone
//! itself would silence LocalWhisper too. So this mutes the other apps' recordings of it (what
//! pavucontrol lists under Recording) and afterwards unmutes exactly those again. Sound coming
//! out of apps is never touched. It speaks the PulseAudio protocol, which PipeWire also serves.

use crate::paths;
use anyhow::{Context, Result, bail};
use pulseaudio::protocol::{self, Command, Prop};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::io::BufReader;
use std::os::unix::net::UnixStream;
use std::time::Duration;

/// Other apps' recordings stay muted while this lives.
#[derive(Serialize, Deserialize)]
pub struct Hush {
    muted: Vec<Stream>,
    /// Every recording there was, to tell the ones opened meanwhile.
    seen: Vec<u32>,
}

/// The app is kept too: after a crash the number may belong to another recording.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq)]
struct Stream {
    index: u32,
    pid: Option<u32>,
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
        let mut server = Server::connect()?;
        let me = Some(std::process::id());
        let streams = server.streams()?;
        let mics: Vec<u32> = streams
            .iter()
            .filter(|(_, pid)| *pid == me)
            .map(|(s, _)| s.source_index)
            .collect();
        if mics.is_empty() {
            bail!("LocalWhisper's own recording is not listed");
        }
        let muted: Vec<Stream> = streams
            .iter()
            // Loopbacks and filters have no client: they are part of the sound server.
            .filter(|(s, pid)| s.client_index.is_some() && *pid != me && !s.muted)
            .filter(|(s, _)| mics.contains(&s.source_index))
            .map(|(s, pid)| Stream {
                index: s.index,
                pid: *pid,
            })
            .collect();
        if muted.is_empty() {
            return Ok(None);
        }
        let hush = Self {
            muted,
            seen: streams.iter().map(|(s, _)| s.index).collect(),
        };
        // Written first, so a crash in between still leaves a way back.
        std::fs::write(paths::hushed(), serde_json::to_vec(&hush)?)?;
        for stream in &hush.muted {
            if let Err(e) = server.mute(stream.index, true) {
                eprintln!("muting recording {}: {e:#}", stream.index);
            }
        }
        Ok(Some(hush))
    }

    fn unmute(&self) -> Result<()> {
        let mut server = Server::connect()?;
        for (s, pid) in server.streams()? {
            let ours = self.muted.contains(&Stream {
                index: s.index,
                pid,
            });
            // The sound server remembers the last mute per app, so one it opened meanwhile
            // starts out muted.
            let new = !self.seen.contains(&s.index)
                && pid.is_some()
                && self.muted.iter().any(|m| m.pid == pid);
            if s.muted
                && (ours || new)
                && let Err(e) = server.mute(s.index, false)
            {
                eprintln!("unmuting recording {}: {e:#}", s.index);
            }
        }
        Ok(())
    }
}

impl Drop for Hush {
    fn drop(&mut self) {
        if let Err(e) = self.unmute() {
            eprintln!("unmuting other apps' microphone: {e:#}");
        }
        let _ = std::fs::remove_file(paths::hushed());
    }
}

/// After a crash: unmute what the crashed app had muted.
pub fn release_stale() {
    let Ok(saved) = std::fs::read(paths::hushed()) else {
        return;
    };
    match serde_json::from_slice::<Hush>(&saved) {
        Ok(hush) => drop(hush),
        Err(_) => {
            let _ = std::fs::remove_file(paths::hushed());
        }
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
        let mut props = protocol::Props::new();
        props.set(Prop::ApplicationName, c"LocalWhisper");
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

    /// Every recording, with the process of the app it belongs to.
    fn streams(&mut self) -> Result<Vec<(protocol::SourceOutputInfo, Option<u32>)>> {
        let clients: protocol::ClientInfoList = self.ask(Command::GetClientInfoList)?;
        let pids: HashMap<u32, u32> = clients
            .iter()
            .filter_map(|c| Some((c.index, pid(&c.props)?)))
            .collect();
        let streams: protocol::SourceOutputInfoList = self.ask(Command::GetSourceOutputInfoList)?;
        Ok(streams
            .into_iter()
            .map(|s| {
                let pid = s.client_index.and_then(|c| pids.get(&c).copied());
                (s, pid)
            })
            .collect())
    }
}

fn pid(props: &protocol::Props) -> Option<u32> {
    let raw = props.get(Prop::ApplicationProcessId)?;
    std::str::from_utf8(raw)
        .ok()?
        .trim_end_matches('\0')
        .parse()
        .ok()
}
