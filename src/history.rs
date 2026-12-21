//! Transcripts, one JSON object per line, readable only by the user.

use crate::paths;
use anyhow::{Context, Result};
use std::io::Write;
use std::time::{SystemTime, UNIX_EPOCH};

pub fn add(text: &str, raw: &str) -> Result<()> {
    let time = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();
    let mut options = std::fs::OpenOptions::new();
    options.create(true).append(true);
    // On Windows the user's folders are closed to others anyway.
    #[cfg(target_os = "linux")]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    let mut file = options.open(paths::history())?;
    writeln!(
        file,
        "{}",
        serde_json::json!({ "time": time, "text": text, "heard": raw.trim() })
    )?;
    Ok(())
}

pub fn last() -> Result<String> {
    let all = std::fs::read_to_string(paths::history()).context("no transcripts yet")?;
    let line = all.lines().last().context("no transcripts yet")?;
    let value: serde_json::Value = serde_json::from_str(line)?;
    Ok(value["text"].as_str().unwrap_or_default().to_string())
}
