//! The desktop's own "open file" window, through the standard portal.

use anyhow::{Context, Result, bail};
use std::collections::HashMap;
use std::ffi::OsString;
use std::os::unix::ffi::OsStringExt;
use std::path::PathBuf;
use zbus::blocking::{Connection, Proxy};
use zbus::zvariant::{OwnedValue, Value};

const PORTAL: &str = "org.freedesktop.portal.Desktop";
const PATH: &str = "/org/freedesktop/portal/desktop";

/// Waits for the user. `None` when they cancel.
pub fn file(title: &str, kind: &str, patterns: &[&str]) -> Result<Option<PathBuf>> {
    let conn = Connection::session()?;
    let name = conn.unique_name().context("no bus name")?;
    let sender = name.trim_start_matches(':').replace('.', "_");
    let token = format!("localwhisper{}", std::process::id());
    // The answer arrives as a signal, so listen before asking.
    let request = format!("{PATH}/request/{sender}/{token}");
    let request = Proxy::new(&conn, PORTAL, request, "org.freedesktop.portal.Request")?;
    let mut answers = request.receive_signal("Response")?;

    let patterns: Vec<_> = patterns.iter().map(|pattern| (0u32, *pattern)).collect();
    let filters = vec![(kind, patterns), ("All files", vec![(0, "*")])];
    let options: HashMap<&str, Value> = [
        ("handle_token", Value::from(token)),
        ("filters", Value::from(filters)),
    ]
    .into();
    conn.call_method(
        Some(PORTAL),
        PATH,
        Some("org.freedesktop.portal.FileChooser"),
        "OpenFile",
        &("", title, options),
    )
    .context("this desktop has no file picker; copy the model into models/ instead")?;

    let answer = answers.next().context("the file picker went away")?;
    let (code, mut results): (u32, HashMap<String, OwnedValue>) = answer.body().deserialize()?;
    match code {
        0 => {}
        1 => return Ok(None),
        _ => bail!("the file picker was closed"),
    }
    let uris: Vec<String> = results.remove("uris").context("no file")?.try_into()?;
    let uri = uris.first().context("no file")?;
    let path = uri.strip_prefix("file://").context("not a local file")?;
    Ok(Some(decode(path).into()))
}

/// Undo the %20 style of file addresses.
fn decode(path: &str) -> OsString {
    let mut out = Vec::new();
    let mut rest = path.as_bytes();
    while let Some((&byte, tail)) = rest.split_first() {
        let code = tail.get(..2).and_then(|hex| std::str::from_utf8(hex).ok());
        match code.and_then(|hex| u8::from_str_radix(hex, 16).ok()) {
            Some(decoded) if byte == b'%' => {
                out.push(decoded);
                rest = &tail[2..];
            }
            _ => {
                out.push(byte);
                rest = tail;
            }
        }
    }
    OsString::from_vec(out)
}
