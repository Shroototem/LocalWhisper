//! Finds the files of a model on Hugging Face from nothing but its name. Only ever used when the
//! user asks.

use crate::models::{self, Kind, Model, Part};
use crate::{convert, gguf};
use anyhow::{Context, Result, bail, ensure};
use serde_json::Value as Json;
use std::io::{BufReader, Read};
use std::time::Duration;

/// They make transcribe.cpp, so their voice models are sure to work.
const TRUSTED: &str = "handy-computer/";
/// What to suggest, best first: a good balance of size and quality.
const BEST: [&str; 9] = [
    "Q4_K_M", "Q5_K_M", "Q5_0", "Q5_1", "Q4_K", "Q6_K", "Q8_0", "Q4_0", "F16",
];

/// What can be downloaded for a name.
pub struct Offer {
    /// The page the files are on, which can be another one than was asked for.
    pub repo: String,
    /// The page that was asked for, if it has nothing that works.
    pub instead_of: Option<String>,
    pub files: Vec<Model>,
    pub best: usize,
}

/// Hugging Face, or the mirror named in the usual `HF_ENDPOINT` variable.
fn site() -> String {
    std::env::var("HF_ENDPOINT")
        .ok()
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "https://huggingface.co".into())
        .trim_end_matches('/')
        .to_string()
}

/// Ask for a page or file, from byte `from` on.
pub fn get(path: &str, from: u64) -> Result<ureq::http::Response<ureq::Body>> {
    // Fails when it is already installed, which is fine.
    // Deprecated for its lack of post-quantum algorithms. The library that has them is far bigger,
    // and all that goes over the line here is public.
    #[allow(deprecated)]
    let _ = rustls::crypto::ring::default_provider().install_default();
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_connect(Some(Duration::from_secs(15)))
        .timeout_recv_response(Some(Duration::from_secs(30)))
        // Not for the whole file: only for a connection that has gone silent.
        .timeout_per_read(Some(Duration::from_secs(30)))
        .user_agent("localwhisper")
        .build()
        .into();
    let mut request = agent.get(format!("{}/{path}", site()));
    if from > 0 {
        request = request.header("Range", format!("bytes={from}-"));
    }
    match request.call() {
        Err(ureq::Error::StatusCode(401 | 403 | 404)) => bail!(
            "Hugging Face does not have that, or only for people who signed in and accepted its terms"
        ),
        other => other.context("could not reach Hugging Face"),
    }
}

/// The address of a file, for [`get`]. `version` is "main" for the newest.
pub fn file(repo: &str, version: &str, path: &str) -> String {
    format!("{repo}/resolve/{version}/{path}")
}

fn json(path: &str) -> Result<Json> {
    Ok(get(path, 0)?.body_mut().read_json()?)
}

/// Everything on the page of a model.
pub fn files(repo: &str) -> Result<Vec<Part>> {
    let list = json(&format!("api/models/{repo}/tree/main?recursive=true"))?;
    Ok(parse_tree(&list))
}

fn parse_tree(list: &Json) -> Vec<Part> {
    let files = list.as_array().into_iter().flatten();
    files
        .filter_map(|f| {
            Some(Part {
                path: f["path"].as_str()?.into(),
                size: f["size"].as_u64()?,
                // Small files have none.
                sha256: f["lfs"]["oid"].as_str().unwrap_or_default().into(),
            })
        })
        .filter(Part::is_safe)
        .collect()
}

/// `owner/name`, or the address of its page. An address can also point at one of the files.
fn parse(pasted: &str) -> Option<(String, Option<String>)> {
    let text = pasted.trim_matches(|c: char| c.is_whitespace() || "\"'`".contains(c));
    let text = text.split(['?', '#']).next()?.trim_end_matches('/');
    let bare = text
        .trim_start_matches("https://")
        .trim_start_matches("www.");
    let hosts = ["huggingface.co/", "hf.co/"];
    let page = hosts.iter().find_map(|host| bare.strip_prefix(host));
    let mut parts = page.unwrap_or(text).split('/');
    let repo = [parts.next()?, parts.next()?];
    let rest: Vec<_> = parts.collect();
    if !repo.iter().all(|part| models::is_safe(part)) || page.is_none() && !rest.is_empty() {
        return None;
    }
    let file = match rest.as_slice() {
        ["blob" | "resolve", _, file @ ..] if !file.is_empty() => Some(file.join("/")),
        _ => None,
    };
    Some((repo.join("/"), file))
}

/// Whether this looks like the name of a model on Hugging Face.
pub fn is_name(text: &str) -> bool {
    parse(text).is_some()
}

/// Look up what was pasted. With a section chosen, its files are accepted there whatever their
/// header says.
pub fn look(pasted: &str, wanted: Option<Kind>) -> Result<Offer> {
    let (repo, file) = parse(pasted).context(
        "that is not the name of a model on Hugging Face, such as nvidia/parakeet-tdt-0.6b-v3",
    )?;
    let name = repo.split('/').next_back().unwrap_or_default();
    let name = match name.to_lowercase().strip_suffix("-gguf") {
        Some(short) => &name[..short.len()],
        None => name,
    };
    // Such a page shows its list of files to everyone. Its terms are for the user to accept, so do
    // not look for copies elsewhere either.
    let page = json(&format!("api/models/{repo}"))?;
    ensure!(
        matches!(page["gated"], Json::Null | Json::Bool(false)),
        "{repo} is only for people who accepted its terms on Hugging Face; download it there, then \
         use \"Add your own...\""
    );
    let here = files(&repo)?;
    if let Some(offer) = ready_made(&repo, name, &here, file.as_deref(), wanted)? {
        return Ok(offer);
    }
    if let Some((model, _)) = convertible(&repo, name, &here)? {
        let files = vec![model];
        return Ok(Offer {
            repo,
            instead_of: None,
            files,
            best: 0,
        });
    }
    for other in versions(&repo)? {
        // One that went away or makes no sense is no reason to give up.
        if let Ok(files) = files(&other)
            && let Ok(Some(offer)) = ready_made(&other, name, &files, None, wanted)
        {
            return Ok(Offer {
                instead_of: Some(repo),
                ..offer
            });
        }
    }
    bail!("{repo} has no files that LocalWhisper can use, and no GGUF version that works was found")
}

/// Other people's GGUF versions of exactly this model, the most popular first. Many more are listed
/// as such, but were changed and have names of their own.
fn versions(repo: &str) -> Result<Vec<String>> {
    let list = json(&format!(
        "api/models?filter=base_model:quantized:{repo}&filter=gguf&sort=downloads&direction=-1&limit=100"
    ))?;
    let names = list.as_array().into_iter().flatten();
    let names = names.filter_map(|m| Some(parse(m["id"].as_str()?)?.0));
    let mut names: Vec<_> = names.collect();
    let owner = repo.split_inclusive('/').next().unwrap_or_default();
    names.retain(|other| same(repo, other));
    names.sort_by_key(|n| !(n.starts_with(TRUSTED) || n.starts_with(owner)));
    Ok(names)
}

/// Whether a GGUF page says that it has the model of another page, and not one made from it.
fn same(repo: &str, gguf: &str) -> bool {
    let repo = repo.to_lowercase();
    let gguf = gguf.to_lowercase();
    let (Some((_, name)), Some((_, other))) = (repo.split_once('/'), gguf.split_once('/')) else {
        return false;
    };
    let other = other
        .trim_end_matches("gguf")
        .trim_end_matches(['-', '_', '.']);
    other == name || other == repo.replace('/', "_") || other == repo.replace('/', "-")
}

/// The GGUF and whisper.cpp files of a page, if this program can use them.
fn ready_made(
    repo: &str,
    name: &str,
    all: &[Part],
    only: Option<&str>,
    wanted: Option<Kind>,
) -> Result<Option<Offer>> {
    let mut files = Vec::new();
    for first in all {
        let file = first.name();
        let whisper = file.starts_with("ggml-") && file.ends_with(".bin");
        // These only help other files.
        let helper = ["mmproj", "imatrix"].iter().any(|h| file.contains(h));
        let parts = models::parts(&first.path);
        if !(file.ends_with(".gguf") || whisper) || helper || parts[0] != first.path {
            continue;
        }
        if only.is_some_and(|path| !parts.iter().any(|part| part == path)) {
            continue;
        }
        let parts = parts
            .iter()
            .map(|path| all.iter().find(|f| f.path == *path));
        // Skip it if a part is missing.
        if let Some(parts) = parts.map(Option::<&Part>::cloned).collect() {
            files.push(Model::remote(repo, name, parts));
        }
    }
    let rank = |model: &Model| {
        let file = model.parts[0].name().to_uppercase();
        let place = BEST.iter().position(|kind| file.contains(kind));
        (place.unwrap_or(BEST.len()), model.size)
    };
    files.sort_by_key(|model| model.size);
    let Some(best) = (0..files.len()).min_by_key(|&i| rank(&files[i])) else {
        return Ok(None);
    };
    // All files of a page are made for the same program, so one tells enough. If the user picked a
    // section, it decides instead; a loader error says more than the header does.
    let usable = wanted.is_some() || kind(&files[best])?.is_some();
    Ok(usable.then_some(Offer {
        repo: repo.into(),
        instead_of: None,
        files,
        best,
    }))
}

/// Read only the start of a file, to see what it is for.
fn kind(model: &Model) -> Result<Option<Kind>> {
    let first = &model.parts[0].path;
    let answer = get(&file(&model.repo, "main", first), 0)?;
    let mut start = BufReader::new(answer.into_body().into_reader());
    if first.ends_with(".bin") {
        let mut magic = [0; 4];
        start.read_exact(&mut magic)?;
        return Ok((&magic == b"lmgg").then_some(Kind::Voice));
    }
    let kind = gguf::kind(start)?;
    ensure!(
        kind != Some(Kind::Voice) || model.parts.len() == 1,
        "voice models in several GGUF files are not supported"
    );
    Ok(kind)
}

/// A safetensors model that can be turned into GGUF, with the files that belong to it.
fn convertible(repo: &str, name: &str, all: &[Part]) -> Result<Option<(Model, Kind)>> {
    let whole = all.iter().find(|f| f.path == "model.safetensors");
    let first = whole.or_else(|| {
        let mut files = all.iter();
        files.find(|f| {
            let path = &f.path;
            path.starts_with("model")
                && path.contains("-00001-of-")
                && path.ends_with(".safetensors")
        })
    });
    let Some(first) = first.filter(|_| all.iter().any(|f| f.path == "config.json")) else {
        return Ok(None);
    };
    let kind = match convert::check(&json(&file(repo, "main", "config.json"))?) {
        Ok("qwen2" | "qwen3" | "qwen3_5") => Kind::Text,
        Ok(_) => Kind::Voice,
        Err(_) => return Ok(None),
    };
    let mut parts = Vec::new();
    for path in models::parts(&first.path) {
        let part = all.iter().find(|f| f.path == path);
        parts.push(part.context("a part of this model is missing")?.clone());
    }
    let extra = |f: &&Part| {
        !f.path.contains('/') && (f.path.ends_with(".json") || f.path == "chat_template.jinja")
    };
    parts.extend(all.iter().filter(extra).cloned());
    Ok(Some((Model::remote(repo, name, parts), kind)))
}

#[cfg(test)]
#[test]
fn pasted_names() {
    let repo = |text: &str| parse(text).map(|(repo, _)| repo);
    let name = Some("nvidia/parakeet-tdt-0.6b-v3".to_string());
    for text in [
        "nvidia/parakeet-tdt-0.6b-v3",
        " \"nvidia/parakeet-tdt-0.6b-v3\"\n",
        "https://huggingface.co/nvidia/parakeet-tdt-0.6b-v3/tree/main?x=y",
    ] {
        assert_eq!(repo(text), name);
    }
    for text in [
        "parakeet",
        "../secret",
        "/etc/passwd",
        "a/b/c",
        "https://example.com/a/b",
    ] {
        assert_eq!(repo(text), None, "{text}");
    }
    let (_, file) = parse("https://huggingface.co/a/b/blob/main/x/y.gguf").unwrap();
    assert_eq!(file.as_deref(), Some("x/y.gguf"));
}

#[cfg(test)]
#[test]
fn only_the_same_model() {
    let same = |other| same("Qwen/Qwen3.5-2B", other);
    assert!(same("unsloth/Qwen3.5-2B-GGUF"));
    assert!(same("bartowski/Qwen_Qwen3.5-2B-GGUF"));
    assert!(!same("prism-ml/Ternary-Bonsai-2-2B-gguf"));
    assert!(!same("someone/Qwen3.5-2B-Artemis-GGUF"));
}

#[cfg(test)]
#[test]
fn remote_names_cannot_escape_the_folder() {
    let list = serde_json::json!([
        {"path": "../ggml-evil.bin", "size": 1},
        {"path": "ggml-a/../../b.gguf", "size": 1},
        {"path": "/b.gguf", "size": 1},
        {"path": "Q4/ok.gguf", "size": 1},
    ]);
    let files: Vec<_> = parse_tree(&list).into_iter().map(|f| f.path).collect();
    assert_eq!(files, ["Q4/ok.gguf"]);
}
