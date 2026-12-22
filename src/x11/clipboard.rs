//! The X11 clipboard. Its content stays with the program that offers it, so a thread hands it out
//! for as long as the app runs.

use anyhow::{Context, Result, bail, ensure};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};
use x11rb::connection::Connection;
use x11rb::protocol::Event;
use x11rb::protocol::xproto::{
    Atom, AtomEnum, ChangeWindowAttributesAux, ConnectionExt as _, CreateWindowAux, EventMask,
    PropMode, Property, SELECTION_NOTIFY_EVENT, SelectionNotifyEvent, SelectionRequestEvent,
    Window, WindowClass,
};
use x11rb::rust_connection::RustConnection;
use x11rb::wrapper::ConnectionExt as _;

/// More than this is handed over in pieces.
const PIECE: usize = 200_000;
/// For programs that do not answer.
const PATIENCE: Duration = Duration::from_secs(1);
/// For all formats together.
const MAX_WAIT: Duration = Duration::from_secs(3);

x11rb::atom_manager! {
    Atoms: AtomsCookie {
        CLIPBOARD,
        INCR,
        TARGETS,
        UTF8_STRING,
        TEXT,
        TEXT_UTF8: b"text/plain;charset=utf-8",
        TEXT_PLAIN: b"text/plain",
        SECRET: b"x-kde-passwordManagerHint",
        LOCALWHISPER,
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Which {
    /// What Ctrl+V pastes.
    Regular,
    /// What the middle mouse button and terminals paste.
    Primary,
}

/// The content in one format.
#[derive(Clone)]
pub struct Data {
    target: Atom,
    kind: Atom,
    /// Bits per item.
    format: u8,
    bytes: Arc<Vec<u8>>,
}

struct Clipboard {
    conn: RustConnection,
    window: Window,
    atoms: Atoms,
    /// What is offered as `Which::Regular` and `Which::Primary`.
    offers: Mutex<[Vec<Data>; 2]>,
}

/// `transient` text is flagged so clipboard managers leave it out of their history.
pub fn set_text(text: &str, which: &[Which], transient: bool) -> Result<()> {
    let clipboard = clipboard()?;
    let atoms = &clipboard.atoms;
    let data = |target, kind, bytes: &[u8]| Data {
        target,
        kind,
        format: 8,
        bytes: Arc::new(bytes.to_vec()),
    };
    let latin: Vec<u8> = text.chars().map(|c| c.try_into().unwrap_or(b'?')).collect();
    let string = AtomEnum::STRING.into();
    let mut offer = vec![
        data(atoms.UTF8_STRING, atoms.UTF8_STRING, text.as_bytes()),
        data(atoms.TEXT_UTF8, atoms.TEXT_UTF8, text.as_bytes()),
        data(atoms.TEXT_PLAIN, atoms.TEXT_PLAIN, text.as_bytes()),
        data(atoms.TEXT, atoms.UTF8_STRING, text.as_bytes()),
        data(string, string, &latin),
    ];
    if transient {
        offer.push(data(atoms.SECRET, atoms.SECRET, b"secret"));
    }
    for &which in which {
        clipboard.offer(which, offer.clone())?;
    }
    Ok(())
}

/// Offer what `read` returned, unless another program has put something there since `set_text`.
/// Nothing empties the clipboard.
pub fn put_back(which: Which, data: Vec<Data>) -> Result<()> {
    let clipboard = clipboard()?;
    let selection = clipboard.atoms.selection(which);
    let owner = clipboard
        .conn
        .get_selection_owner(selection)?
        .reply()?
        .owner;
    if owner != clipboard.window {
        return Ok(());
    }
    clipboard.offer(which, data)
}

/// The content in every format, up to `limit` bytes.
pub fn read(which: Which, limit: u64) -> Result<Vec<Data>> {
    let (conn, root) = super::connect()?;
    let atoms = Atoms::new(&conn)?.reply()?;
    let window = small_window(&conn, root)?;
    let reader = Reader {
        conn,
        window,
        atoms,
    };
    let selection = reader.atoms.selection(which);
    let until = Instant::now() + MAX_WAIT;
    if reader.conn.get_selection_owner(selection)?.reply()?.owner == x11rb::NONE {
        return Ok(Vec::new());
    }
    let targets = reader.fetch(selection, reader.atoms.TARGETS, limit)?;
    let mut left = limit;
    let mut all = Vec::new();
    for target in targets.bytes.chunks_exact(4) {
        let target = Atom::from_ne_bytes(target.try_into().expect("has four bytes"));
        let name = reader.conn.get_atom_name(target)?.reply()?.name;
        // Bookkeeping, requests to do something, and references to things in the other program.
        let not_content: [&[u8]; 12] = [
            b"TARGETS",
            b"TIMESTAMP",
            b"MULTIPLE",
            b"SAVE_TARGETS",
            b"DELETE",
            b"INSERT_SELECTION",
            b"INSERT_PROPERTY",
            b"PIXMAP",
            b"BITMAP",
            b"DRAWABLE",
            b"COLORMAP",
            // KDE puts this on what it fills an empty clipboard with.
            b"application/x-kde-onlyReplaceEmpty",
        ];
        if not_content.contains(&name.as_slice()) {
            continue;
        }
        if Instant::now() > until {
            break;
        }
        if let Ok(data) = reader.fetch(selection, target, left) {
            left -= data.bytes.len() as u64;
            all.push(data);
        }
    }
    Ok(all)
}

impl Atoms {
    fn selection(&self, which: Which) -> Atom {
        match which {
            Which::Regular => self.CLIPBOARD,
            Which::Primary => AtomEnum::PRIMARY.into(),
        }
    }
}

fn small_window(conn: &RustConnection, root: Window) -> Result<Window> {
    let window = conn.generate_id()?;
    let events = CreateWindowAux::new().event_mask(EventMask::PROPERTY_CHANGE);
    let (class, same) = (WindowClass::INPUT_ONLY, x11rb::COPY_FROM_PARENT);
    conn.create_window(0, window, root, 0, 0, 1, 1, 0, class, same, &events)?
        .check()?;
    Ok(window)
}

struct Reader {
    conn: RustConnection,
    window: Window,
    atoms: Atoms,
}

impl Reader {
    fn fetch(&self, selection: Atom, target: Atom, limit: u64) -> Result<Data> {
        let property = self.atoms.LOCALWHISPER;
        let now = x11rb::CURRENT_TIME;
        self.conn.delete_property(self.window, property)?;
        self.conn
            .convert_selection(self.window, selection, target, property, now)?;
        self.wait(|event| match event {
            Event::SelectionNotify(e) if e.target == target => Some(e.property),
            _ => None,
        })
        .and_then(|property| {
            ensure!(property != x11rb::NONE, "the clipboard lacks that format");
            Ok(())
        })?;
        let mut data = self.take(target)?;
        if data.kind == self.atoms.INCR {
            // It comes in pieces, up to an empty one.
            data.bytes = Arc::default();
            loop {
                self.wait(|event| match event {
                    Event::PropertyNotify(e) if e.atom == property => {
                        (e.state == Property::NEW_VALUE).then_some(())
                    }
                    _ => None,
                })?;
                let piece = self.take(target)?;
                if piece.bytes.is_empty() {
                    break;
                }
                (data.kind, data.format) = (piece.kind, piece.format);
                Arc::make_mut(&mut data.bytes).extend_from_slice(&piece.bytes);
                ensure!(data.bytes.len() as u64 <= limit, "too big");
            }
        }
        ensure!(data.bytes.len() as u64 <= limit, "too big");
        Ok(data)
    }

    /// Deleting it asks for the next piece.
    fn take(&self, target: Atom) -> Result<Data> {
        let (property, any) = (self.atoms.LOCALWHISPER, AtomEnum::ANY);
        let reply = self
            .conn
            .get_property(true, self.window, property, any, 0, u32::MAX / 4)?
            .reply()?;
        Ok(Data {
            target,
            kind: reply.type_,
            format: reply.format.max(8),
            bytes: Arc::new(reply.value),
        })
    }

    fn wait<T>(&self, wanted: impl Fn(&Event) -> Option<T>) -> Result<T> {
        let until = Instant::now() + PATIENCE;
        self.conn.flush()?;
        loop {
            match self.conn.poll_for_event()? {
                Some(event) => {
                    if let Some(found) = wanted(&event) {
                        return Ok(found);
                    }
                }
                None if Instant::now() > until => bail!("no answer"),
                None => std::thread::sleep(Duration::from_millis(1)),
            }
        }
    }
}

fn clipboard() -> Result<&'static Clipboard> {
    static CLIPBOARD: OnceLock<Clipboard> = OnceLock::new();
    static STARTING: Mutex<()> = Mutex::new(());
    let _alone = STARTING.lock().unwrap();
    if CLIPBOARD.get().is_none() {
        let (conn, root) = super::connect()?;
        let atoms = Atoms::new(&conn)?.reply()?;
        let window = small_window(&conn, root)?;
        let _ = CLIPBOARD.set(Clipboard {
            conn,
            window,
            atoms,
            offers: Default::default(),
        });
        std::thread::spawn(|| {
            let clipboard = CLIPBOARD.get().expect("was just set");
            if let Err(e) = clipboard.serve() {
                eprintln!("the clipboard stopped working: {e:#}");
            }
        });
    }
    CLIPBOARD.get().context("no clipboard")
}

/// Content that is handed over in pieces.
struct Transfer {
    to: Window,
    property: Atom,
    data: Data,
    sent: usize,
    last: Instant,
}

impl Clipboard {
    fn offer(&self, which: Which, data: Vec<Data>) -> Result<()> {
        let mut offers = self.offers.lock().unwrap();
        let owner = if data.is_empty() {
            x11rb::NONE
        } else {
            self.window
        };
        offers[which as usize] = data;
        let selection = self.atoms.selection(which);
        self.conn
            .set_selection_owner(owner, selection, x11rb::CURRENT_TIME)?
            .check()?;
        Ok(())
    }

    fn serve(&self) -> Result<()> {
        let mut transfers: Vec<Transfer> = Vec::new();
        loop {
            match self.conn.wait_for_event()? {
                Event::SelectionRequest(request) => {
                    transfers.retain(|t| t.last.elapsed() < Duration::from_secs(10));
                    let (property, transfer) = match self.answer(&request)? {
                        Some((property, transfer)) => (property, transfer),
                        None => (x11rb::NONE, None),
                    };
                    transfers.extend(transfer);
                    let event = SelectionNotifyEvent {
                        response_type: SELECTION_NOTIFY_EVENT,
                        sequence: 0,
                        time: request.time,
                        requestor: request.requestor,
                        selection: request.selection,
                        target: request.target,
                        property,
                    };
                    self.conn
                        .send_event(false, request.requestor, EventMask::NO_EVENT, event)?;
                }
                // The other program took a piece.
                Event::PropertyNotify(e) if e.state == Property::DELETE => {
                    let is = |t: &Transfer| (t.to, t.property) == (e.window, e.atom);
                    if let Some(at) = transfers.iter().position(is) {
                        let transfer = &mut transfers[at];
                        let rest = &transfer.data.bytes[transfer.sent..];
                        let piece = &rest[..rest.len().min(PIECE)];
                        self.hand_over(transfer.to, transfer.property, &transfer.data, piece)?;
                        transfer.sent += piece.len();
                        transfer.last = Instant::now();
                        if piece.is_empty() {
                            transfers.remove(at);
                        }
                    }
                }
                Event::SelectionClear(e) => {
                    let mut offers = self.offers.lock().unwrap();
                    // Not if it became ours again meanwhile.
                    let owner = self.conn.get_selection_owner(e.selection)?.reply()?.owner;
                    if owner != self.window {
                        let regular = e.selection == self.atoms.CLIPBOARD;
                        offers[usize::from(!regular)].clear();
                    }
                }
                _ => {}
            }
            self.conn.flush()?;
        }
    }

    /// `None` when there is no such format.
    fn answer(&self, request: &SelectionRequestEvent) -> Result<Option<(Atom, Option<Transfer>)>> {
        let regular = request.selection == self.atoms.CLIPBOARD;
        let offer = self.offers.lock().unwrap()[usize::from(!regular)].clone();
        // Very old programs leave the property out.
        let property = match request.property {
            x11rb::NONE => request.target,
            property => property,
        };
        let to = request.requestor;
        if request.target == self.atoms.TARGETS {
            let mut targets: Vec<Atom> = offer.iter().map(|d| d.target).collect();
            targets.push(self.atoms.TARGETS);
            self.conn.change_property32(
                PropMode::REPLACE,
                to,
                property,
                AtomEnum::ATOM,
                &targets,
            )?;
            return Ok(Some((property, None)));
        }
        let Some(data) = offer.into_iter().find(|d| d.target == request.target) else {
            return Ok(None);
        };
        if data.bytes.len() <= PIECE {
            self.hand_over(to, property, &data, &data.bytes)?;
            return Ok(Some((property, None)));
        }
        let events = ChangeWindowAttributesAux::new().event_mask(EventMask::PROPERTY_CHANGE);
        self.conn.change_window_attributes(to, &events)?;
        let size = [data.bytes.len() as u32];
        self.conn
            .change_property32(PropMode::REPLACE, to, property, self.atoms.INCR, &size)?;
        let transfer = Transfer {
            to,
            property,
            data,
            sent: 0,
            last: Instant::now(),
        };
        Ok(Some((property, Some(transfer))))
    }

    fn hand_over(&self, to: Window, property: Atom, data: &Data, bytes: &[u8]) -> Result<()> {
        let items = bytes.len() as u32 / (u32::from(data.format) / 8);
        let (mode, kind) = (PropMode::REPLACE, data.kind);
        self.conn
            .change_property(mode, to, property, kind, data.format, items, bytes)?;
        Ok(())
    }
}
