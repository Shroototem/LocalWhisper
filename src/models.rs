//! Which models exist, which are installed, downloads, and the manual update check.
//! Nothing here touches the network unless a file is missing or the user asks.

use crate::paths;
use anyhow::{Context, Result, anyhow, bail};
use regex::Regex;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

const WHISPER_REPO: &str = "ggerganov/whisper.cpp";
const VAD_REPO: &str = "ggml-org/whisper-vad";
const EDITOR_REPO: &str = "hpal007/utter-dictation-cleanup-GGUF";
pub const VAD_FILE: &str = "ggml-silero-v6.2.0.bin";

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
pub enum Kind {
    /// Whisper, in the format of whisper.cpp.
    Voice,
    /// Edits what was said. GGUF, the format of llama.cpp.
    Text,
}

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

    /// `None` for the silence detector, which is not a choice.
    pub fn kind(&self) -> Option<Kind> {
        match self.file.rsplit_once('.')?.1 {
            _ if self.file.starts_with("ggml-silero") => None,
            "bin" => Some(Kind::Voice),
            "gguf" => Some(Kind::Text),
            _ => None,
        }
    }

    /// The full name, for people.
    pub fn label(&self) -> String {
        let stem = self.file.rsplit_once('.').map_or("", |(stem, _)| stem);
        let name = match self.repo.as_str() {
            WHISPER_REPO => whisper_name(stem.trim_start_matches("ggml-")),
            VAD_REPO => "Silero silence detector".into(),
            EDITOR_REPO => stem
                .replace("utter-dictation-cleanup-", "Utter Dictation Cleanup, ")
                .replace("qwen-", "Qwen3 1.7B, ")
                .replace("gemma-", "Gemma 4 E2B, ")
                .replace("q6_k", "Q6_K"),
            _ => stem.into(),
        };
        format!("{name} ({})", human(self.size))
    }
}

/// "large-v3-turbo-q5_0" to "OpenAI Whisper Large v3 Turbo, Q5_0 compressed".
fn whisper_name(stem: &str) -> String {
    let mut name = "OpenAI Whisper".to_string();
    for part in stem.split('-') {
        let versioned = |letter| {
            let number = part.strip_prefix(letter);
            number.is_some_and(|n| n.starts_with(|c: char| c.is_ascii_digit()))
        };
        if versioned('q') {
            name += &format!(", {} compressed", part.to_uppercase());
        } else if versioned('v') {
            name += &format!(" {part}");
        } else {
            let (first, rest) = part.split_at(part.len().min(1));
            name += &format!(" {}{rest}", first.to_uppercase());
        }
    }
    name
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
            WHISPER_REPO,
            "ggml-large-v3-q5_0.bin",
            1_081_140_203,
            "d75795ecff3f83b5faa89d1900604ad8c780abd5739fae406de19f23ecd98ad1",
        ),
        m(
            WHISPER_REPO,
            "ggml-large-v3.bin",
            3_095_033_483,
            "64d182b440b98d5203c4f9bd541544d84c605196c4f7b845dfa11fb23594d1e2",
        ),
        m(
            WHISPER_REPO,
            "ggml-small-q5_1.bin",
            190_085_487,
            "ae85e4a935d7a567bd102fe55afc16bb595bdb618e11b2fc7591bc08120411bb",
        ),
        m(
            VAD_REPO,
            VAD_FILE,
            885_098,
            "2aa269b785eeb53a82983a20501ddf7c1d9c48e33ab63a41391ac6c9f7fb6987",
        ),
        m(
            EDITOR_REPO,
            "utter-dictation-cleanup-qwen-q6_k.gguf",
            1_417_754_272,
            "be8d99f4659337227885b1708d4a0f0a64f634ca061fe8e2d445ffe49c3b1b0d",
        ),
        m(
            EDITOR_REPO,
            "utter-dictation-cleanup-gemma-q6_k.gguf",
            3_256_753_824,
            "9a61e4ef58a8effbf4a1ee93dee65fcb5ebcf9c364dc5359ebd9266c70bba14a",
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

/// Every model to choose from: the known ones, plus whatever the user put in the folder.
pub fn choices() -> Vec<Model> {
    let mut list = catalog();
    let files = fs::read_dir(paths::models())
        .into_iter()
        .flatten()
        .flatten();
    for entry in files {
        let file = entry.file_name().to_string_lossy().into_owned();
        if is_plain_name(&file) && !list.iter().any(|m| m.file == file) {
            list.push(Model {
                repo: String::new(),
                size: entry.metadata().map_or(0, |m| m.len()),
                file,
                sha256: String::new(),
            });
        }
    }
    list.retain(|m| m.kind().is_some());
    list
}

pub fn find(file: &str) -> Result<Model> {
    let mut known = choices().into_iter().chain(catalog());
    known
        .find(|m| m.file == file)
        .ok_or_else(|| anyhow!("unknown model \"{file}\". See `localwhisper models`"))
}

/// Copy a model of the user's own into the folder, so that it stays portable.
pub fn add(source: &Path) -> Result<Model> {
    let mut magic = [0; 4];
    File::open(source)
        .and_then(|mut f| f.read_exact(&mut magic))
        .with_context(|| format!("reading {}", source.display()))?;
    let extension = match &magic {
        b"lmgg" => "bin",
        b"GGUF" => "gguf",
        _ => bail!("this is neither a whisper.cpp voice model (.bin) nor a GGUF text model"),
    };
    let stem = source.file_stem().context("no file name")?;
    let allowed = |c: char| c.is_ascii_alphanumeric() || "-_.".contains(c);
    let stem = stem.to_string_lossy().replace(|c| !allowed(c), "-");
    let file = format!("{}.{extension}", stem.trim_start_matches('.'));
    let target = paths::models().join(&file);
    if target.exists() {
        let same = target.canonicalize()? == source.canonicalize()?
            || fs::metadata(&target)?.len() == fs::metadata(source)?.len();
        if !same {
            bail!("there already is another model named {file}; rename yours first");
        }
    } else {
        fs::create_dir_all(paths::models())?;
        let part = paths::models().join(format!("{file}.part"));
        fs::copy(source, &part)
            .and_then(|_| fs::rename(&part, &target))
            .inspect_err(|_| drop(fs::remove_file(&part)))
            .context("copying the model")?;
    }
    find(&file)
}

fn agent() -> ureq::Agent {
    // Fails when it is already installed, which is fine.
    let _ = rustls::crypto::ring::default_provider().install_default();
    ureq::Agent::config_builder()
        .timeout_connect(Some(Duration::from_secs(15)))
        .timeout_recv_response(Some(Duration::from_secs(30)))
        .user_agent("localwhisper")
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

fn sha256(path: &Path) -> Result<String> {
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
#[test]
fn remote_names_cannot_escape_the_folder() {
    let json = serde_json::json!([
        {"path": "../ggml-evil.bin", "size": 1, "lfs": {"oid": "x"}},
        {"path": "ggml-a/../../b.gguf", "size": 1, "lfs": {"oid": "x"}},
        {"path": "ggml-ok.bin", "size": 1, "lfs": {"oid": "x"}},
    ]);
    let files: Vec<_> = parse_tree("r", &json).into_iter().map(|m| m.file).collect();
    assert_eq!(files, ["ggml-ok.bin"]);
}
