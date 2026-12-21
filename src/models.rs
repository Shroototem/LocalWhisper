//! Which models exist, which are installed, downloads, and the manual update check.
//! Nothing here touches the network unless a file is missing or the user asks.

use crate::{convert, gguf, hub, paths, text};
use anyhow::{Context, Result, anyhow, bail, ensure};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs::{self, File, OpenOptions};
use std::io::{BufReader, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

const VAD_REPO: &str = "ggml-org/whisper-vad";
const COHERE_REPO: &str = "handy-computer/cohere-transcribe-2.0-nano-gguf";
const EDITOR_REPO: &str = "unsloth/Qwen3.5-2B-GGUF";
pub const VAD_FILE: &str = "ggml-silero-v6.2.0.bin";

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
pub enum Kind {
    /// Turns speech into text.
    Voice,
    /// Edits what was said.
    Text,
}

impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Self::Voice => "voice",
            Self::Text => "text",
        }
    }

    pub fn parse(name: &str) -> Option<Self> {
        match name {
            "voice" => Some(Self::Voice),
            "text" => Some(Self::Text),
            _ => None,
        }
    }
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
            let mut buf = vec![0; STEP];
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
    let (stem, extension) = file.split_at(file.rfind('.')?);
    let plain = extension.len() > 1 && extension[1..].chars().all(text::is_word);
    // "-00001-of-00003" is 15 characters.
    let name = stem.len().checked_sub(15).filter(|&n| n > 0 && plain)?;
    let tail = stem.get(name..)?.as_bytes();
    let digits = |part: &[u8]| part.iter().all(u8::is_ascii_digit);
    let numbered = tail[0] == b'-' && digits(&tail[1..6]) && &tail[6..10] == b"-of-";
    let count = std::str::from_utf8(&tail[10..])
        .ok()
        .filter(|c| digits(c.as_bytes()))?;
    let count = count.parse().ok().filter(|count| numbered && *count > 0)?;
    Some((&stem[..name], count, extension))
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
    /// A model that Hugging Face has in `parts`. The files are often just called "model", so then it
    /// gets the name of its page. The quantization is always part of the name.
    pub fn remote(repo: &str, name: &str, parts: Vec<Part>) -> Self {
        let first = parts[0].name();
        let total = parts.iter().map(|part| part.size).sum();
        let converts = first.ends_with(".safetensors");
        let stem = bare(first);
        let full = stem.to_lowercase().contains(&name.to_lowercase());
        let name = &match quantization(stem) {
            _ if converts => format!("{name}-{}", convert::QUANTIZATION),
            _ if full || first.ends_with(".bin") => stem.to_string(),
            Some(quantization) => format!("{name}-{quantization}"),
            None => name.to_string(),
        };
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
            Some((name, count, _)) if count > 1 => format!("{name} ({size} in {count} files)"),
            _ => format!("{first} ({size})"),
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
        forget_kind(&self.file)?;
        Ok(())
    }

    /// `None` for the silence detector, which is not a choice. A model the user put in a section
    /// keeps that section, whatever its header says.
    pub fn kind(&self) -> Option<Kind> {
        if self.repo == VAD_REPO || self.file == VAD_FILE {
            return None;
        }
        let kinds = saved_kinds();
        if let Some(kind) = kinds.get(&self.file) {
            return Some(*kind);
        }
        match self.repo.as_str() {
            COHERE_REPO => Some(Kind::Voice),
            EDITOR_REPO => Some(Kind::Text),
            _ if self.file.ends_with(".bin") => Some(Kind::Voice),
            _ => gguf::kind(BufReader::new(File::open(self.path()).ok()?)).ok()?,
        }
    }

    /// A readable name, then the exact one, which tells the version and the quantization.
    pub fn label(&self) -> String {
        let size = human(self.size);
        if self.repo == VAD_REPO {
            return format!("Silero silence detector ({size})");
        }
        let exact = bare(&self.file);
        format!("{} - {exact} ({size})", readable(exact))
    }
}

/// "ggml-large-v3-turbo-q5_0" to "Whisper Large v3 Turbo".
fn readable(exact: &str) -> String {
    let end = quantization(exact).map_or(exact.len(), |q| exact.len() - q.len() - 1);
    let name = exact[..end].replacen("ggml-", "whisper-", 1);
    let words = name.split(['-', '_']).filter(|word| !word.is_empty());
    let words = words.map(|word| {
        let version = word.starts_with('v') && word[1..].starts_with(|c: char| c.is_ascii_digit());
        match word.chars().next() {
            Some(first) if !version => first.to_uppercase().to_string() + &word[first.len_utf8()..],
            _ => word.into(),
        }
    });
    words.collect::<Vec<_>>().join(" ")
}

/// Without the number of the part and the extension.
fn bare(file: &str) -> &str {
    match split(file) {
        Some((name, ..)) => name,
        None => file.rsplit_once('.').map_or(file, |(stem, _)| stem),
    }
}

/// "Q4_K_M" in "SmolLM3-Q4_K_M": what follows the first "-", "." or "_" that is followed by
/// only that, like "UD-IQ4_XS", "Q8_0" or "BF16".
fn quantization(stem: &str) -> Option<&str> {
    let mut starts = stem
        .match_indices(['-', '.', '_'])
        .map(|(at, _)| &stem[at + 1..]);
    starts.find(|rest| {
        let unsloth = rest.get(..3).is_some_and(|p| p.eq_ignore_ascii_case("UD-"));
        is_quantization(rest) || unsloth && is_quantization(&rest[3..])
    })
}

/// "Q4_K_M", "IQ3_XXS", "TQ1_0", "BF16", "F16", "F32", in any case.
fn is_quantization(name: &str) -> bool {
    let upper = name.to_ascii_uppercase();
    if ["BF16", "F16", "F32"].contains(&upper.as_str()) {
        return true;
    }
    let b = upper.as_bytes();
    (0..=3.min(b.len())).any(|letters| {
        b[..letters].iter().all(u8::is_ascii_uppercase)
            && b.get(letters) == Some(&b'Q')
            && b.get(letters + 1).is_some_and(u8::is_ascii_digit)
            && upper[letters + 2..].chars().all(text::is_word)
    })
}

/// The most that is read from a download at once.
pub const STEP: usize = 1 << 18;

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
            VAD_REPO,
            VAD_FILE,
            885_098,
            "2aa269b785eeb53a82983a20501ddf7c1d9c48e33ab63a41391ac6c9f7fb6987",
        ),
        m(
            EDITOR_REPO,
            "Qwen3.5-2B-Q4_0.gguf",
            1_214_873_856,
            "cd70221bebaee0503e0f6717e174250cd7825aa88438b3aabec9ad55731d9bb1",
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

/// The sections the user put their own models in, kept across settings changes and restarts.
fn kinds_path() -> PathBuf {
    paths::models().join("kinds.json")
}

fn saved_kinds() -> BTreeMap<String, Kind> {
    fs::read(kinds_path())
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default()
}

pub fn set_kind(file: &str, kind: Kind) -> Result<()> {
    let mut kinds = saved_kinds();
    if kinds.get(file) == Some(&kind) {
        return Ok(());
    }
    kinds.insert(file.into(), kind);
    let data = serde_json::to_vec_pretty(&kinds)?;
    place("kinds.json", |part| {
        fs::write(part, data)?;
        Ok(())
    })
}

pub fn forget_kind(file: &str) -> Result<()> {
    let mut kinds = saved_kinds();
    if kinds.remove(file).is_some() {
        let data = serde_json::to_vec_pretty(&kinds)?;
        place("kinds.json", |part| {
            fs::write(part, data)?;
            Ok(())
        })?;
    }
    Ok(())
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
    if let Some(model) = known.find(|m| m.file == file) {
        return Ok(model);
    }
    // A file in the folder can still be tried even if its header was not recognized.
    if is_plain_name(file) && parts(file)[0] == file && paths::models().join(file).is_file() {
        return Ok(Model {
            repo: String::new(),
            file: file.into(),
            size: size(file),
            sha256: String::new(),
            parts: Vec::new(),
        });
    }
    Err(anyhow!(
        "unknown model \"{file}\". See `localwhisper models`"
    ))
}

/// Copy a model of the user's own into the folder, so that it stays portable. Safetensors models
/// become a GGUF file on the way. `kind` is the section the user added it to, if known.
pub fn add(source: &Path, kind: Option<Kind>) -> Result<Model> {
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
        [b'G', b'G', b'U', b'F', ..] => (false, "gguf"),
        [.., b'{'] => (true, "gguf"),
        _ => bail!("this is not a GGUF, safetensors or whisper.cpp (.bin) model"),
    };
    let name = match (convert, split(file)) {
        (true, _) => {
            let name = folder_name(source).context("no file name")?;
            format!("{name}-{}", convert::QUANTIZATION)
        }
        (false, Some((name, ..))) => name.into(),
        _ => stem(source).context("no file name")?,
    };
    let plain = name.replace(|c| !is_plain(c), "-");
    let plain = plain.trim_start_matches('.');
    let targets = match sources.len() {
        count if count > 1 && !convert => numbered(plain, count, ".gguf"),
        _ => vec![format!("{plain}.{extension}")],
    };
    let model = if convert {
        let free = !paths::models().join(&targets[0]).exists();
        ensure!(free, "there already is a model named {}", targets[0]);
        converted(first, &targets[0], &name)?
    } else {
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
        find(&targets[0])?
    };
    if let Some(kind) = kind {
        set_kind(&model.file, kind)?;
    }
    Ok(model)
}

/// Let `write` make a file in the models folder. It only gets its name when it is complete.
fn place(file: &str, write: impl FnOnce(&Path) -> Result<()>) -> Result<()> {
    fs::create_dir_all(paths::models())?;
    let part = paths::models().join(format!("{file}.part"));
    write(&part)
        .and_then(|_| replace(&part, &paths::models().join(file)))
        .inspect_err(|_| drop(fs::remove_file(&part)))
}

#[cfg(target_os = "linux")]
fn replace(new: &Path, old: &Path) -> Result<()> {
    Ok(fs::rename(new, old)?)
}

/// Windows does not let go of a model that is loaded, but it can get another name meanwhile.
#[cfg(windows)]
fn replace(new: &Path, old: &Path) -> Result<()> {
    if fs::rename(new, old).is_ok() {
        return Ok(());
    }
    let mut aside = old.as_os_str().to_owned();
    aside.push(OLD);
    let aside = PathBuf::from(aside);
    let _ = fs::remove_file(&aside);
    fs::rename(old, &aside).with_context(|| format!("{} is in use", old.display()))?;
    if let Err(e) = fs::rename(new, old) {
        let _ = fs::rename(&aside, old);
        return Err(e.into());
    }
    Ok(())
}

#[cfg(windows)]
const OLD: &str = ".replaced";

/// Delete the models that were still loaded when a newer version came. Call this before loading any.
#[cfg(windows)]
pub fn tidy() {
    for file in fs::read_dir(paths::models())
        .into_iter()
        .flatten()
        .flatten()
    {
        if file.file_name().to_string_lossy().ends_with(OLD) {
            let _ = fs::remove_file(file.path());
        }
    }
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
        replace(path, &folder.join(name))?;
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
}

/// Ask Hugging Face what is current. Only ever called on the user's request.
pub fn check_updates() -> Result<Updates> {
    let mut remote = Vec::new();
    for repo in [COHERE_REPO, VAD_REPO, EDITOR_REPO] {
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
        .filter(|m| known.iter().any(|k| k.file == m.file))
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
        }
    }
    fs::write(catalog_path(), serde_json::to_vec_pretty(&current)?)?;
    Ok(updates)
}

#[cfg(test)]
#[test]
fn kinds_round_trip() {
    for kind in [Kind::Voice, Kind::Text] {
        assert_eq!(Kind::parse(kind.name()), Some(kind));
    }
    assert_eq!(Kind::parse("something else"), None);
}

#[cfg(test)]
#[test]
fn readable_names() {
    assert_eq!(
        readable("ggml-large-v3-turbo-q5_0"),
        "Whisper Large v3 Turbo"
    );
    assert_eq!(
        readable("cohere-transcribe-2.0-nano-Q4_K_M"),
        "Cohere Transcribe 2.0 Nano"
    );
    assert_eq!(readable("Qwen3.5-2B-UD-Q4_K_XL"), "Qwen3.5 2B");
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
    assert_eq!(file(&["Q4/a-Q4_K_M.gguf"]), "new-Q4_K_M.gguf");
    assert_eq!(file(&["New-UD-Q4_K_XL.gguf"]), "New-UD-Q4_K_XL.gguf");
    assert_eq!(file(&["model.safetensors", "config.json"]), "new-Q8_0.gguf");
}
