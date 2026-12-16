//! Which models exist, which are installed, downloads, and the manual update check.
//! Nothing here touches the network unless a file is missing or the user asks.

use crate::{convert, gguf, hub, paths};
use anyhow::{Context, Result, anyhow, bail, ensure};
use regex::Regex;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs::{self, File, OpenOptions};
use std::io::{BufReader, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use std::sync::atomic::{AtomicBool, Ordering};

const WHISPER_REPO: &str = "ggerganov/whisper.cpp";
const VAD_REPO: &str = "ggml-org/whisper-vad";
const COHERE_REPO: &str = "handy-computer/cohere-transcribe-2.0-nano-gguf";
const EDITOR_REPO: &str = "hpal007/utter-dictation-cleanup-GGUF";
pub const VAD_FILE: &str = "ggml-silero-v6.2.0.bin";

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
pub enum Kind {
    /// Turns speech into text.
    Voice,
    /// Edits what was said.
    Text,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Model {
    pub repo: String,
    pub file: String,
    pub size: u64,
    pub sha256: String,
    /// What to download, if that is not simply `file`: a model of the user's choice.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub parts: Vec<Part>,
}

/// A file on Hugging Face.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Part {
    pub path: String,
    pub size: u64,
    /// Empty for small files.
    pub sha256: String,
}

impl Part {
    /// Without the folders.
    pub fn name(&self) -> &str {
        self.path.rsplit('/').next().unwrap_or_default()
    }

    pub fn is_safe(&self) -> bool {
        self.path.split('/').all(is_safe)
    }

    /// Get this file into `folder` with resume, verify the checksum, and return where it is. It is
    /// up to the caller to give it its real name.
    fn download(
        &self,
        repo: &str,
        folder: &Path,
        cancel: &AtomicBool,
        mut progress: impl FnMut(u64),
    ) -> Result<PathBuf> {
        const DROPPED: &str = "the connection dropped; try again to resume";
        // The checksum in the name keeps a half-finished old version from mixing with a new one.
        let target = folder.join(format!("{}.{:.8}.part", self.name(), self.sha256));
        let mut out = OpenOptions::new()
            .create(true)
            .append(true)
            .read(true)
            .open(&target)?;
        let mut done = out.metadata()?.len();
        if done > self.size || self.sha256.is_empty() {
            out.set_len(0)?;
            done = 0;
        }
        if done < self.size {
            let response = hub::get(&hub::file(repo, &self.path), done)
                .with_context(|| format!("downloading {}", self.name()))?;
            if done > 0 && response.status() != 206 {
                out.set_len(0)?;
                done = 0;
            }
            out.seek(SeekFrom::End(0))?;
            let mut body = response.into_body().into_reader();
            let mut buf = vec![0; 1 << 18];
            while done <= self.size {
                if cancel.load(Ordering::Relaxed) {
                    bail!("download cancelled");
                }
                let n = body.read(&mut buf).context(DROPPED)?;
                if n == 0 {
                    break;
                }
                out.write_all(&buf[..n])?;
                done += n as u64;
                progress(done.min(self.size));
            }
            out.sync_all()?;
        }
        if done < self.size {
            bail!(DROPPED);
        }
        let right = match self.sha256.as_str() {
            "" => done == self.size,
            sum => sha256(&target)? == sum,
        };
        if !right {
            fs::remove_file(&target)?;
            bail!("{} arrived damaged and was deleted; try again", self.name());
        }
        Ok(target)
    }
}

/// The rest of a name that ends in "-00001-of-00003.gguf", and the number of parts.
fn split(file: &str) -> Option<(&str, usize, &str)> {
    static NUMBERED: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^(.+)-\d{5}-of-(\d{5})(\.\w+)$").unwrap());
    let (_, [name, count, extension]) = NUMBERED.captures(file)?.extract();
    let count = count.parse().ok().filter(|count| *count > 0)?;
    Some((name, count, extension))
}

/// Big models come in numbered files. This names all of them, starting with the first. That one is
/// the model as far as this program is concerned, and loading it loads the others.
pub fn parts(file: &str) -> Vec<String> {
    match split(file) {
        Some((name, count, extension)) => numbered(name, count, extension),
        None => vec![file.into()],
    }
}

fn numbered(name: &str, count: usize, extension: &str) -> Vec<String> {
    let number = |i| format!("{name}-{i:05}-of-{count:05}{extension}");
    (1..=count).map(number).collect()
}

fn size(file: &str) -> u64 {
    let sizes = parts(file).into_iter().map(|part| {
        let file = fs::metadata(paths::models().join(part));
        file.map_or(0, |file| file.len())
    });
    sizes.sum()
}

impl Model {
    /// A model that Hugging Face has in `parts`. It gets the name of its page, because the files
    /// themselves are often just called "model".
    pub fn remote(repo: &str, name: &str, parts: Vec<Part>) -> Self {
        let first = parts[0].name();
        let total = parts.iter().map(|part| part.size).sum();
        let converts = first.ends_with(".safetensors");
        let called = |name: &str| match (split(first), first.rsplit_once('.')) {
            _ if converts => format!("{name}.gguf"),
            (Some((_, count, extension)), _) => numbered(name, count, extension).swap_remove(0),
            (None, Some((_, extension))) => format!("{name}.{extension}"),
            (None, None) => name.into(),
        };
        // Another version of the same model may already be there.
        let free = |file: &String| {
            !paths::models().join(file).exists() || !converts && size(file) == total
        };
        let others = (2..).map(|i| called(&format!("{name}-{i}")));
        let file = std::iter::once(called(name)).chain(others).find(free);
        Self {
            repo: repo.into(),
            file: file.unwrap_or_default(),
            size: total,
            sha256: String::new(),
            parts,
        }
    }

    /// Whether it has to be turned into GGUF after the download.
    pub fn converts(&self) -> bool {
        let first = self.parts.first();
        first.is_some_and(|part| part.path.ends_with(".safetensors"))
    }

    /// Which of the files on the page this is, for people.
    pub fn source(&self) -> String {
        let first = self.parts.first().map_or(self.file.as_str(), Part::name);
        let size = human(self.size);
        match split(first) {
            Some((name, count, _)) => format!("{name} ({size} in {count} files)"),
            None => format!("{first} ({size})"),
        }
    }

    pub fn path(&self) -> PathBuf {
        paths::models().join(&self.file)
    }

    pub fn installed(&self) -> bool {
        let mut parts = parts(&self.file).into_iter();
        parts.all(|part| paths::models().join(part).is_file())
    }

    /// Delete the files. Once the first one is gone, the model no longer counts as installed.
    pub fn delete(&self) -> Result<()> {
        for part in parts(&self.file) {
            let path = paths::models().join(part);
            fs::remove_file(&path).with_context(|| format!("deleting {}", path.display()))?;
        }
        Ok(())
    }

    /// `None` for the silence detector, which is not a choice.
    pub fn kind(&self) -> Option<Kind> {
        match self.repo.as_str() {
            WHISPER_REPO | COHERE_REPO => Some(Kind::Voice),
            EDITOR_REPO => Some(Kind::Text),
            VAD_REPO => None,
            _ if self.file.ends_with(".bin") => Some(Kind::Voice),
            _ => gguf::kind(BufReader::new(File::open(self.path()).ok()?)).ok()?,
        }
    }

    /// The full name, for people.
    pub fn label(&self) -> String {
        let stem = match split(&self.file) {
            Some((name, ..)) => name,
            None => self.file.rsplit_once('.').map_or("", |(stem, _)| stem),
        };
        let name = match self.repo.as_str() {
            WHISPER_REPO => whisper_name(stem.trim_start_matches("ggml-")),
            COHERE_REPO => {
                stem.replace("cohere-transcribe-2.0-nano-", "Cohere Transcribe 2 Nano, ")
                    + " compressed"
            }
            VAD_REPO => "Silero silence detector".into(),
            EDITOR_REPO => stem
                .replace("utter-dictation-cleanup-", "Utter Dictation Cleanup, ")
                .replace("qwen-", "Qwen3 1.7B, ")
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
        parts: Vec::new(),
    };
    vec![
        m(
            COHERE_REPO,
            "cohere-transcribe-2.0-nano-Q4_K_M.gguf",
            334_728_224,
            "96685bb54510d43e6cd7c729d02931a232466721cc4de3cec5d5d4f3438bcf81",
        ),
        m(
            WHISPER_REPO,
            "ggml-large-v3-turbo-q5_0.bin",
            574_041_195,
            "394221709cd5ad1f40c46e6031ca61bce88931e6e088c188294c6d5a55ffa7e2",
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
            None if is_newer_generation(&model.file) => all.push(model),
            // An earlier version of the app offered more models.
            None => {}
        }
    }
    all
}

/// File names come from the network and from users; never let one leave `models/`.
pub fn is_safe(name: &str) -> bool {
    !name.is_empty() && !name.starts_with('.') && name.chars().all(is_plain)
}

fn is_plain(c: char) -> bool {
    c.is_ascii_alphanumeric() || "-_.".contains(c)
}

fn is_plain_name(file: &str) -> bool {
    is_safe(file) && (file.ends_with(".bin") || file.ends_with(".gguf"))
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
        let known = list.iter().any(|m| m.file == file);
        if is_plain_name(&file) && !known && parts(&file)[0] == file {
            list.push(Model {
                repo: String::new(),
                size: size(&file),
                file,
                sha256: String::new(),
                parts: Vec::new(),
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

/// Copy a model of the user's own into the folder, so that it stays portable. Safetensors models
/// become a GGUF file on the way.
pub fn add(source: &Path) -> Result<Model> {
    let file = source.file_name().and_then(|name| name.to_str());
    let file = file.context("no file name")?;
    // Any part of a model will do, but the first one has the description.
    let sources = parts(file)
        .into_iter()
        .map(|part| source.with_file_name(part));
    let sources: Vec<PathBuf> = sources.collect();
    let first = &sources[0];
    // Safetensors files start with a length and then some JSON.
    let mut start = [0; 9];
    File::open(first)
        .and_then(|mut f| f.read_exact(&mut start))
        .with_context(|| format!("reading {}", first.display()))?;
    let (convert, extension) = match &start {
        [b'l', b'm', b'g', b'g', ..] => (false, "bin"),
        [b'G', b'G', b'U', b'F', ..] => {
            if gguf::kind(BufReader::new(File::open(first)?))?.is_none() {
                bail!("this GGUF file is not a model for speech recognition or text");
            }
            (false, "gguf")
        }
        [.., b'{'] => (true, "gguf"),
        _ => bail!("this is not a GGUF, safetensors or whisper.cpp (.bin) model"),
    };
    let name = match (convert, split(file)) {
        (true, _) => folder_name(source).context("no file name")?,
        (false, Some((name, ..))) => name.into(),
        _ => stem(source).context("no file name")?,
    };
    let plain = name.replace(|c| !is_plain(c), "-");
    let plain = plain.trim_start_matches('.');
    let targets = match sources.len() {
        count if count > 1 && !convert => numbered(plain, count, ".gguf"),
        _ => vec![format!("{plain}.{extension}")],
    };
    if convert {
        let free = !paths::models().join(&targets[0]).exists();
        ensure!(free, "there already is a model named {}", targets[0]);
        return converted(first, &targets[0], &name);
    }
    // The first one last, because it is the one that counts.
    for (source, file) in sources.iter().zip(&targets).rev() {
        let target = paths::models().join(file);
        if !target.exists() {
            place(file, |part| {
                fs::copy(source, part).context("copying the model")?;
                Ok(())
            })?;
        } else if target.canonicalize()? != source.canonicalize()?
            && fs::metadata(&target)?.len() != fs::metadata(source)?.len()
        {
            bail!("there already is a model named {file}; rename or delete one of them first");
        }
    }
    find(&targets[0])
}

/// Let `write` make a file in the models folder. It only gets its name when it is complete.
fn place(file: &str, write: impl FnOnce(&Path) -> Result<()>) -> Result<()> {
    fs::create_dir_all(paths::models())?;
    let part = paths::models().join(format!("{file}.part"));
    write(&part)
        .and_then(|_| Ok(fs::rename(&part, paths::models().join(file))?))
        .inspect_err(|_| drop(fs::remove_file(&part)))
}

fn converted(source: &Path, file: &str, name: &str) -> Result<Model> {
    place(file, |part| convert::to_gguf(source, part, name))?;
    find(file)
}

fn stem(path: &Path) -> Option<String> {
    Some(path.file_stem()?.to_string_lossy().into_owned())
}

/// Safetensors files are mostly called "model", so the folder has the better name.
fn folder_name(source: &Path) -> Option<String> {
    let stem = stem(source)?;
    if !stem.starts_with("model") {
        return Some(stem);
    }
    let folder = source.parent()?;
    // The cache of Hugging Face: models--openai--whisper-tiny/snapshots/169d4a4.../
    let cached = folder.ancestors().find_map(|dir| {
        let dir = dir.file_name()?.to_str()?.strip_prefix("models--")?;
        Some(dir.rsplit("--").next()?.to_string())
    });
    cached.or_else(|| Some(folder.file_name()?.to_string_lossy().into_owned()))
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

/// Download a model. An existing file stays usable until the new one is complete.
pub fn download(
    model: &Model,
    cancel: &AtomicBool,
    mut progress: impl FnMut(u64, u64),
) -> Result<()> {
    let whole = Part {
        path: model.file.clone(),
        size: model.size,
        sha256: model.sha256.clone(),
    };
    let parts = match model.parts.as_slice() {
        [] => std::slice::from_ref(&whole),
        parts => parts,
    };
    if model.repo.is_empty() || !is_plain_name(&model.file) || !parts.iter().all(Part::is_safe) {
        bail!("{} has no download source", model.file);
    }
    let converts = model.converts();
    let folder = match converts {
        true => paths::models().join(format!("{}.download", model.file)),
        false => paths::models(),
    };
    fs::create_dir_all(&folder)?;
    let mut before = 0;
    let mut arrived = Vec::new();
    for part in parts {
        let path = part.download(&model.repo, &folder, cancel, |done| {
            progress(before + done, model.size)
        })?;
        arrived.push(path);
        before += part.size;
    }
    let names = match converts {
        true => parts.iter().map(|part| part.name().to_string()).collect(),
        false => self::parts(&model.file),
    };
    ensure!(names.len() == arrived.len(), "an odd number of files");
    // The first one last, because it is the one that counts.
    for (path, name) in arrived.iter().zip(&names).rev() {
        fs::rename(path, folder.join(name))?;
    }
    if converts {
        let name = model.file.trim_end_matches(".gguf");
        let result = converted(&folder.join(&names[0]), &model.file, name);
        fs::remove_dir_all(&folder)?;
        result?;
    }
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
    for repo in [WHISPER_REPO, COHERE_REPO, VAD_REPO, EDITOR_REPO] {
        let files = hub::files(repo)?.into_iter();
        let files = files.filter(|f| is_plain_name(&f.path) && !f.sha256.is_empty());
        remote.extend(files.map(|f| Model {
            repo: repo.into(),
            file: f.path,
            size: f.size,
            sha256: f.sha256,
            parts: Vec::new(),
        }));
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

/// Successors of Whisper Large v3 Turbo.
fn is_newer_generation(file: &str) -> bool {
    Regex::new(r"^ggml-large-v(\d+)-turbo-q5_0\.bin$")
        .unwrap()
        .captures(file)
        .and_then(|c| c[1].parse::<u32>().ok())
        .is_some_and(|v| v > 3)
}

#[cfg(test)]
#[test]
fn split_models() {
    let all = ["a-00001-of-00002.gguf", "a-00002-of-00002.gguf"];
    assert_eq!(parts(all[1]), all);
    assert_eq!(parts("a.gguf"), ["a.gguf"]);
    let part = |path: &str| Part {
        path: path.into(),
        size: 1,
        sha256: String::new(),
    };
    let file = |paths: &[&str]| {
        Model::remote("x/new", "new", paths.iter().copied().map(part).collect()).file
    };
    assert_eq!(file(&all), "new-00001-of-00002.gguf");
    assert_eq!(file(&["Q4/a-Q4_K_M.gguf"]), "new.gguf");
    assert_eq!(file(&["model.safetensors", "config.json"]), "new.gguf");
}
