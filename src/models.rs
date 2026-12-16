//! Which models exist, which are installed, downloads, and the manual update check.
//! Nothing here touches the network unless a file is missing or the user asks.

use crate::paths;
use anyhow::{Context, Result, anyhow, bail};
use regex::Regex;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

const WHISPER_REPO: &str = "ggerganov/whisper.cpp";
const VAD_REPO: &str = "ggml-org/whisper-vad";
const EDITOR_REPO: &str = "hpal007/utter-dictation-cleanup-GGUF";
pub const EDITOR_FILE: &str = "utter-dictation-cleanup-qwen-q6_k.gguf";
pub const VAD_FILE: &str = "ggml-silero-v6.2.0.bin";

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Model {
    pub repo: String,
    pub file: String,
    pub size: u64,
    pub sha256: String,
}

impl Model {
    pub fn path(&self) -> PathBuf {
        paths::models().join(&self.file)
    }

    pub fn installed(&self) -> bool {
        self.path().is_file()
    }

    pub fn label(&self) -> String {
        let name = self
            .file
            .trim_start_matches("ggml-")
            .trim_end_matches(".bin");
        let nice = match name {
            "large-v3-turbo" => "Large v3 Turbo, full",
            "large-v3-turbo-q5_0" => "Large v3 Turbo, compressed",
            _ if self.file == VAD_FILE => "Silence detector",
            _ if self.file == EDITOR_FILE => "AI editor",
            other => other,
        };
        format!("{nice} ({})", human(self.size))
    }
}

pub fn human(bytes: u64) -> String {
    let mb = bytes as f64 / 1e6;
    if mb >= 1000.0 {
        format!("{:.1} GB", mb / 1000.0)
    } else {
        format!("{mb:.0} MB")
    }
}

fn builtin() -> Vec<Model> {
    let m = |repo: &str, file: &str, size, sha: &str| Model {
        repo: repo.into(),
        file: file.into(),
        size,
        sha256: sha.into(),
    };
    vec![
        m(
            WHISPER_REPO,
            "ggml-large-v3-turbo-q5_0.bin",
            574_041_195,
            "394221709cd5ad1f40c46e6031ca61bce88931e6e088c188294c6d5a55ffa7e2",
        ),
        m(
            WHISPER_REPO,
            "ggml-large-v3-turbo.bin",
            1_624_555_275,
            "1fc70f774d38eb169993ac391eea357ef47c88757ef72ee5943879b7e8e2bc69",
        ),
        m(
            VAD_REPO,
            VAD_FILE,
            885_098,
            "2aa269b785eeb53a82983a20501ddf7c1d9c48e33ab63a41391ac6c9f7fb6987",
        ),
        m(
            EDITOR_REPO,
            EDITOR_FILE,
            1_417_754_272,
            "be8d99f4659337227885b1708d4a0f0a64f634ca061fe8e2d445ffe49c3b1b0d",
        ),
    ]
}

fn catalog_path() -> PathBuf {
    paths::models().join("catalog.json")
}

/// Built-in entries, refreshed by whatever the last manual check found.
fn catalog() -> Vec<Model> {
    let mut all = builtin();
    let found: Vec<Model> = fs::read(catalog_path())
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default();
    for model in found.into_iter().filter(|m| is_plain_name(&m.file)) {
        match all.iter_mut().find(|m| m.file == model.file) {
            Some(old) => *old = model,
            None => all.push(model),
        }
    }
    all
}

/// File names come from the network and from users; never let one leave `models/`.
fn is_plain_name(file: &str) -> bool {
    !file.starts_with('.')
        && (file.ends_with(".bin") || file.ends_with(".gguf"))
        && file
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c))
}

/// Speech models to offer: known ones, plus any extra `ggml-*.bin` the user dropped in.
pub fn speech_models() -> Vec<Model> {
    let mut list: Vec<Model> = catalog()
        .into_iter()
        .filter(|m| m.repo == WHISPER_REPO)
        .collect();
    for entry in fs::read_dir(paths::models())
        .into_iter()
        .flatten()
        .flatten()
    {
        let file = entry.file_name().to_string_lossy().into_owned();
        if is_plain_name(&file)
            && file.starts_with("ggml-")
            && file.ends_with(".bin")
            && !file.starts_with("ggml-silero")
            && !list.iter().any(|m| m.file == file)
        {
            let size = entry.metadata().map_or(0, |m| m.len());
            list.push(Model {
                repo: String::new(),
                file,
                size,
                sha256: String::new(),
            });
        }
    }
    list
}

pub fn find(file: &str) -> Result<Model> {
    speech_models()
        .into_iter()
        .chain(catalog())
        .find(|m| m.file == file)
        .ok_or_else(|| anyhow!("unknown model \"{file}\". See `whisperstt models`"))
}

fn agent() -> ureq::Agent {
    // Fails when it is already installed, which is fine.
    let _ = rustls::crypto::ring::default_provider().install_default();
    ureq::Agent::config_builder()
        .timeout_connect(Some(Duration::from_secs(15)))
        .timeout_recv_response(Some(Duration::from_secs(30)))
        .user_agent("whisperstt")
        .build()
        .into()
}

/// Hugging Face, or the mirror named in the usual `HF_ENDPOINT` variable.
fn hub() -> String {
    std::env::var("HF_ENDPOINT")
        .ok()
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "https://huggingface.co".into())
        .trim_end_matches('/')
        .to_string()
}

fn sha256(path: &std::path::Path) -> Result<String> {
    let mut file = File::open(path)?;
    let mut hash = Sha256::new();
    let mut buf = vec![0; 1 << 20];
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            return Ok(hash.finalize().iter().map(|b| format!("{b:02x}")).collect());
        }
        hash.update(&buf[..n]);
    }
}

/// Download with resume, verify the checksum, then move into place. An existing file stays
/// usable until the new one is complete.
pub fn download(
    model: &Model,
    cancel: &AtomicBool,
    mut progress: impl FnMut(u64, u64),
) -> Result<()> {
    if model.repo.is_empty() || !is_plain_name(&model.file) {
        bail!("{} has no download source", model.file);
    }
    fs::create_dir_all(paths::models())?;
    // The checksum in the name keeps a half-finished old version from mixing with a new one.
    let part = paths::models().join(format!("{}.{:.8}.part", model.file, model.sha256));
    let mut out = OpenOptions::new()
        .create(true)
        .append(true)
        .read(true)
        .open(&part)?;
    let mut done = out.metadata()?.len();
    if done > model.size {
        out.set_len(0)?;
        done = 0;
    }
    if done < model.size {
        let url = format!("{}/{}/resolve/main/{}", hub(), model.repo, model.file);
        let mut request = agent().get(&url);
        if done > 0 {
            request = request.header("Range", format!("bytes={done}-"));
        }
        let response = request
            .call()
            .with_context(|| format!("downloading {}", model.file))?;
        if done > 0 && response.status() != 206 {
            out.set_len(0)?;
            done = 0;
        }
        out.seek(SeekFrom::End(0))?;
        let mut body = response.into_body().into_reader();
        let mut buf = vec![0; 1 << 18];
        loop {
            if cancel.load(Ordering::Relaxed) {
                bail!("download cancelled");
            }
            let n = body
                .read(&mut buf)
                .context("the connection dropped; try again to resume")?;
            if n == 0 {
                break;
            }
            out.write_all(&buf[..n])?;
            done += n as u64;
            if done > model.size {
                break;
            }
            progress(done, model.size);
        }
        out.sync_all()?;
    }
    if done < model.size {
        bail!("the connection dropped; try again to resume");
    }
    if sha256(&part)? != model.sha256 {
        fs::remove_file(&part)?;
        bail!(
            "{} failed its checksum and was deleted; try again",
            model.file
        );
    }
    fs::rename(&part, model.path())?;
    Ok(())
}

#[derive(Default, Debug)]
pub struct Updates {
    /// Installed files with a different version upstream.
    pub changed: Vec<Model>,
    /// Newer model generations that were not known before.
    pub new: Vec<Model>,
}

/// Ask Hugging Face what is current. Only ever called on the user's request.
pub fn check_updates() -> Result<Updates> {
    let mut remote = Vec::new();
    for repo in [WHISPER_REPO, VAD_REPO, EDITOR_REPO] {
        let url = format!("{}/api/models/{repo}/tree/main", hub());
        let json: serde_json::Value = agent()
            .get(&url)
            .call()
            .context("could not reach Hugging Face")?
            .body_mut()
            .read_json()?;
        remote.extend(parse_tree(repo, &json));
    }
    let known = catalog();
    let current: Vec<Model> = remote
        .into_iter()
        .filter(|m| known.iter().any(|k| k.file == m.file) || is_newer_generation(&m.file))
        .collect();
    if current.is_empty() {
        bail!("the model list came back empty");
    }
    let mut updates = Updates::default();
    for model in &current {
        if model.installed() {
            if sha256(&model.path())? != model.sha256 {
                updates.changed.push(model.clone());
            }
        } else if !known.iter().any(|k| k.file == model.file) {
            updates.new.push(model.clone());
        }
    }
    fs::write(catalog_path(), serde_json::to_vec_pretty(&current)?)?;
    Ok(updates)
}

fn parse_tree(repo: &str, json: &serde_json::Value) -> Vec<Model> {
    json.as_array()
        .into_iter()
        .flatten()
        .filter_map(|f| {
            Some(Model {
                repo: repo.into(),
                file: f["path"].as_str().filter(|p| is_plain_name(p))?.into(),
                size: f["size"].as_u64()?,
                sha256: f["lfs"]["oid"].as_str()?.into(),
            })
        })
        .collect()
}

/// Large models beyond v3, in full or 5-bit compressed form.
fn is_newer_generation(file: &str) -> bool {
    Regex::new(r"^ggml-large-v(\d+)(-turbo)?(-q5_0)?\.bin$")
        .unwrap()
        .captures(file)
        .and_then(|c| c[1].parse::<u32>().ok())
        .is_some_and(|v| v > 3)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_newer_large_models_count() {
        assert!(is_newer_generation("ggml-large-v4-turbo.bin"));
        assert!(is_newer_generation("ggml-large-v10-q5_0.bin"));
        assert!(!is_newer_generation("ggml-large-v3.bin"));
        assert!(!is_newer_generation("ggml-tiny.bin"));
    }

    #[test]
    fn remote_names_cannot_escape_the_folder() {
        let json = serde_json::json!([
            {"path": "../ggml-evil.bin", "size": 1, "lfs": {"oid": "x"}},
            {"path": "ggml-a/../../b.gguf", "size": 1, "lfs": {"oid": "x"}},
            {"path": "README.md", "size": 1},
            {"path": "ggml-ok.bin", "size": 1, "lfs": {"oid": "x"}},
        ]);
        let files: Vec<_> = parse_tree("r", &json).into_iter().map(|m| m.file).collect();
        assert_eq!(files, ["ggml-ok.bin"]);
    }
}
