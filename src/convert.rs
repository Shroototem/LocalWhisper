//! Turns a model in the safetensors format into GGUF, once, when it is added. Such a model is a
//! folder: besides the numbers it needs the settings and the word list that came with it.
//!
//! The names and settings follow the conversion scripts of transcribe.cpp and llama.cpp. Large
//! tables are stored with 8 bits per number, which halves the size and costs next to no accuracy.

use crate::gguf::{self, Tensor, Value};
use anyhow::{Context, Result, anyhow, bail, ensure};
use llama_cpp_sys_2 as ggml;
use serde_json::Value as Json;
use std::collections::{BTreeMap, HashMap};
use std::fs::File;
use std::io::{BufWriter, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

type Values = Vec<(String, Value)>;

/// Where the numbers of one tensor are in the source.
struct Source {
    file: PathBuf,
    format: String,
    /// Starts with the number of rows, the other way round from GGUF.
    shape: Vec<u64>,
    start: u64,
    bytes: u64,
}

/// What the large tables are stored as.
pub const QUANTIZATION: &str = "Q8_0";

enum Numbers {
    Copy(Source),
    Changed(Source, Box<dyn Fn(Vec<f32>) -> Vec<f32>>),
    /// Not in the source, but always the same.
    Computed(Vec<f32>),
}

/// What kind of model it is, if it can be converted.
pub fn check(config: &Json) -> Result<&str> {
    ensure!(
        config["quantization_config"].is_null() && config["quantization"].is_null(),
        "this model is already compressed in a way LocalWhisper cannot read; get the original, \
         or its GGUF version"
    );
    match config["model_type"].as_str() {
        Some(kind @ ("whisper" | "cohere_asr_v2" | "qwen2" | "qwen3")) => Ok(kind),
        Some("qwen3_5" | "qwen3_5_text") => Ok("qwen3_5"),
        other => bail!(
            "from safetensors, LocalWhisper can use Whisper, Cohere Transcribe 2, Qwen2, Qwen3 \
             and Qwen3.5 models, but this one is \"{}\"; look for its GGUF version instead",
            other.unwrap_or("unknown")
        ),
    }
}

/// Write `source` to `target` as GGUF. `name` is for people.
pub fn to_gguf(source: &Path, target: &Path, name: &str) -> Result<()> {
    let folder = source.parent().context("no folder")?;
    let config = json(folder, "config.json")?;
    let kind = check(&config)?;
    let all = sources(source)?;
    let (architecture, mut values, tensors) = match kind {
        "whisper" => whisper(folder, &config, all)?,
        "cohere_asr_v2" => cohere(folder, &config, all)?,
        _ => qwen(folder, kind, &config, all)?,
    };
    let mut head = vec![
        set("general.architecture", architecture),
        set("general.name", name),
    ];
    head.append(&mut values);
    write(target, &head, tensors)
}

fn set(name: impl Into<String>, value: impl Into<Value>) -> (String, Value) {
    (name.into(), value.into())
}

impl From<&str> for Value {
    fn from(v: &str) -> Self {
        Value::Text(v.into())
    }
}
impl From<bool> for Value {
    fn from(v: bool) -> Self {
        Value::Bool(v)
    }
}
impl From<u32> for Value {
    fn from(v: u32) -> Self {
        Value::U32(v)
    }
}
impl From<f32> for Value {
    fn from(v: f32) -> Self {
        Value::F32(v)
    }
}
impl From<Vec<String>> for Value {
    fn from(v: Vec<String>) -> Self {
        Value::Texts(v)
    }
}
impl From<Vec<i32>> for Value {
    fn from(v: Vec<i32>) -> Self {
        Value::Numbers(v)
    }
}

// ---- reading

fn json(folder: &Path, file: &str) -> Result<Json> {
    let bytes = std::fs::read(folder.join(file)).with_context(|| {
        format!(
            "{file} is missing; a safetensors model needs the .json files from the same download \
             page next to it"
        )
    })?;
    serde_json::from_slice(&bytes).with_context(|| format!("reading {file}"))
}

fn number(json: &Json, name: &str) -> Result<u32> {
    let value = json[name].as_u64().and_then(|n| n.try_into().ok());
    value.with_context(|| format!("no \"{name}\" in the settings of this model"))
}

fn real(json: &Json, name: &str) -> Result<f64> {
    let value = json[name].as_f64();
    value.with_context(|| format!("no \"{name}\" in the settings of this model"))
}

fn numbers(json: &Json) -> Vec<i32> {
    let list = json.as_array().into_iter().flatten();
    list.filter_map(|n| n.as_i64()?.try_into().ok()).collect()
}

fn texts(json: &Json) -> Vec<String> {
    let list = json.as_array().into_iter().flatten();
    list.filter_map(|t| t.as_str().map(String::from)).collect()
}

/// Every tensor of the model. Big models are split over several files, with a list next to them.
fn sources(picked: &Path) -> Result<BTreeMap<String, Source>> {
    let folder = picked.parent().context("no folder")?;
    let name = picked.file_name().unwrap_or_default().to_string_lossy();
    let mut files = vec![picked.to_path_buf()];
    if name.contains("-of-") {
        let list = json(folder, "model.safetensors.index.json")?;
        let parts = list["weight_map"].as_object().context("an odd file list")?;
        let mut parts: Vec<_> = parts.values().filter_map(Json::as_str).collect();
        parts.sort();
        parts.dedup();
        ensure!(
            !parts.iter().any(|p| p.contains(['/', '\\', ':'])),
            "an odd file list"
        );
        files = parts.iter().map(|part| folder.join(part)).collect();
    }
    let mut all = BTreeMap::new();
    for path in files {
        let mut file = File::open(&path).with_context(|| format!("opening {}", path.display()))?;
        let size = file.metadata()?.len();
        let mut length = [0; 8];
        read_at(&mut file, &mut length, 0)?;
        let length = u64::from_le_bytes(length);
        ensure!(length < 100_000_000 && length < size, "the file is damaged");
        let mut header = vec![0; length as usize];
        read_at(&mut file, &mut header, 8)?;
        let header: BTreeMap<String, Json> = serde_json::from_slice(&header)?;
        for (name, info) in header
            .into_iter()
            .filter(|(name, _)| name != "__metadata__")
        {
            let at = |i: usize| info["data_offsets"][i].as_u64().context("a damaged file");
            let shape = info["shape"].as_array().context("a damaged file")?;
            let (start, end) = (at(0)?, at(1)?);
            let source = Source {
                file: path.clone(),
                format: info["dtype"].as_str().unwrap_or_default().into(),
                shape: shape.iter().filter_map(Json::as_u64).collect(),
                start: 8 + length + start,
                bytes: end.checked_sub(start).context("a damaged file")?,
            };
            ensure!(
                source.start + source.bytes <= size,
                "the file is incomplete"
            );
            all.insert(name, source);
        }
    }
    Ok(all)
}

fn read_at(file: &mut File, buffer: &mut [u8], start: u64) -> std::io::Result<()> {
    file.seek(SeekFrom::Start(start))?;
    file.read_exact(buffer)
}

impl Source {
    fn read(&self) -> Result<Vec<f32>> {
        let mut raw = vec![0; self.bytes as usize];
        read_at(&mut File::open(&self.file)?, &mut raw, self.start)?;
        let count: u64 = self.shape.iter().product();
        let width = if self.format == "F32" { 4 } else { 2 };
        ensure!(count * width == self.bytes, "the file is damaged");
        if self.format == "F32" {
            let parts = raw.as_chunks::<4>().0.iter();
            return Ok(parts.map(|b| f32::from_le_bytes(*b)).collect());
        }
        let parts = raw.as_chunks::<2>().0.iter();
        let halves: Vec<u16> = parts.map(|b| u16::from_le_bytes(*b)).collect();
        let mut out = vec![0.0; halves.len()];
        // Both half formats are plain 16-bit numbers in C.
        unsafe {
            if self.format == "F16" {
                ggml::ggml_fp16_to_fp32_row(
                    halves.as_ptr().cast(),
                    out.as_mut_ptr(),
                    out.len() as i64,
                );
            } else {
                ggml::ggml_bf16_to_fp32_row(
                    halves.as_ptr().cast(),
                    out.as_mut_ptr(),
                    out.len() as i64,
                );
            }
        }
        Ok(out)
    }
}

// ---- writing

fn write(target: &Path, values: &Values, tensors: Vec<(String, Vec<u64>, Numbers)>) -> Result<()> {
    let infos: Vec<Tensor> = tensors
        .iter()
        .map(|(name, shape, _)| {
            let format = format(name, shape);
            let row = unsafe { ggml::ggml_row_size(format, shape[0] as i64) } as u64;
            Tensor {
                name: name.clone(),
                shape: shape.clone(),
                format,
                bytes: row * shape[1..].iter().product::<u64>(),
            }
        })
        .collect();
    let mut out = BufWriter::new(File::create(target)?);
    out.write_all(&gguf::header(values, &infos))?;
    for ((name, _, numbers), info) in tensors.into_iter().zip(infos) {
        let numbers = match numbers {
            Numbers::Copy(source) => source.read().with_context(|| format!("reading {name}"))?,
            Numbers::Changed(source, change) => {
                change(source.read().with_context(|| format!("reading {name}"))?)
            }
            Numbers::Computed(numbers) => numbers,
        };
        let row = info.shape[0] as usize;
        let mut bytes = if info.format == ggml::GGML_TYPE_F32 {
            numbers.iter().flat_map(|n| n.to_le_bytes()).collect()
        } else {
            let mut bytes = vec![0u8; info.bytes as usize];
            unsafe {
                ggml::ggml_quantize_chunk(
                    info.format,
                    numbers.as_ptr(),
                    bytes.as_mut_ptr().cast(),
                    0,
                    (numbers.len() / row) as i64,
                    row as i64,
                    std::ptr::null(),
                );
            }
            bytes
        };
        ensure!(bytes.len() as u64 == info.bytes, "{name} has an odd size");
        gguf::pad(&mut bytes);
        out.write_all(&bytes)?;
    }
    out.into_inner()?.sync_all()?;
    Ok(())
}

/// Tables that are multiplied with are compressed. The rest is small, or needs every digit.
fn format(name: &str, shape: &[u64]) -> ggml::ggml_type {
    let exact = ["ts.", "frontend."].iter().any(|p| name.starts_with(p))
        || name.contains("pos_emb")
        || !name.ends_with(".weight");
    if shape.len() == 2 && shape[0] % 32 == 0 && !exact {
        ggml::GGML_TYPE_Q8_0
    } else {
        ggml::GGML_TYPE_F32
    }
}

/// Give every tensor its new name. `None` drops it.
fn rename(
    all: BTreeMap<String, Source>,
    to: impl Fn(&str) -> Option<String>,
) -> Result<Vec<(String, Vec<u64>, Numbers)>> {
    let mut out = Vec::new();
    for (name, source) in all {
        let Some(new) = to(&name) else { continue };
        ensure!(
            ["F32", "F16", "BF16"].contains(&source.format.as_str()),
            "this model is compressed in a way LocalWhisper cannot read ({}); get the original, \
             or its GGUF version",
            source.format
        );
        ensure!(
            (1..=4).contains(&source.shape.len()),
            "{name} has an odd shape"
        );
        let mut shape: Vec<u64> = source.shape.iter().rev().copied().collect();
        // A filter that looks at one step at a time is the same as a table.
        if shape.len() == 3 && shape[0] == 1 {
            shape.remove(0);
        }
        out.push((new, shape, Numbers::Copy(source)));
    }
    out.sort_by_cached_key(|(name, ..)| order(name));
    Ok(out)
}

/// The engine joins some neighbours into one table, if they are neighbours in the file.
fn order(name: &str) -> (String, u8, bool, String) {
    let (stem, kind) = name.rsplit_once('.').unwrap_or((name, ""));
    let (parent, leaf) = stem.rsplit_once('.').unwrap_or(("", stem));
    let rank = match leaf {
        "q" | "linear_q" => "0",
        "k" | "linear_k" => "1",
        "v" | "linear_v" => "2",
        "gate_proj" => "0",
        "up_proj" => "1",
        _ => return (parent.into(), 1, false, name.into()),
    };
    (parent.into(), 0, kind == "bias", rank.into())
}

fn replace(name: &str, pairs: &[(&str, &str)]) -> String {
    let mut name = name.to_string();
    for (from, to) in pairs {
        name = name.replace(from, to);
    }
    name
}

// ---- word lists

struct Words {
    tokens: Vec<String>,
    types: Vec<i32>,
    merges: Vec<String>,
    ids: HashMap<String, u32>,
    json: Json,
}

const NORMAL: i32 = 1;
const UNKNOWN: i32 = 2;
const CONTROL: i32 = 3;
const USER_DEFINED: i32 = 4;
const UNUSED: i32 = 5;
const BYTE: i32 = 6;

impl Words {
    /// `size` is what the model was made for, which can be more than there are words.
    fn read(folder: &Path, size: u32) -> Result<Self> {
        let json = json(folder, "tokenizer.json")?;
        let model = &json["model"];
        ensure!(model["type"] == "BPE", "an unknown kind of word list");
        let mut tokens: Vec<String> = (0..size).map(|i| format!("<|unused_{i}|>")).collect();
        let mut types = vec![UNUSED; tokens.len()];
        let mut ids = HashMap::new();
        let mut add = |token: &str, id: Option<u64>, kind: i32| -> Result<()> {
            let id = id.context("a word without a number")? as usize;
            *tokens.get_mut(id).context("more words than expected")? = token.into();
            types[id] = kind;
            ids.insert(token.to_string(), id as u32);
            Ok(())
        };
        for (token, id) in model["vocab"].as_object().context("no word list")? {
            add(token, id.as_u64(), NORMAL)?;
        }
        for extra in json["added_tokens"].as_array().into_iter().flatten() {
            let special = extra["special"] == true;
            let kind = if special { CONTROL } else { USER_DEFINED };
            let token = extra["content"].as_str().context("an odd word list")?;
            add(token, extra["id"].as_u64(), kind)?;
        }
        let merges = model["merges"].as_array().into_iter().flatten();
        let merges = merges
            .map(|m| match m {
                Json::Array(_) => texts(m).join(" "),
                _ => m.as_str().unwrap_or_default().into(),
            })
            .collect();
        Ok(Self {
            tokens,
            types,
            merges,
            ids,
            json,
        })
    }

    fn id(&self, token: &str) -> Result<u32> {
        let id = self.ids.get(token).copied();
        id.with_context(|| format!("no \"{token}\" in the word list of this model"))
    }

    fn values(self, kind: &str) -> Values {
        vec![
            set("tokenizer.ggml.model", kind),
            set("tokenizer.ggml.add_bos_token", false),
            set("tokenizer.ggml.tokens", self.tokens),
            set("tokenizer.ggml.token_type", self.types),
            set("tokenizer.ggml.merges", self.merges),
        ]
    }
}

// ---- what the models listen to

/// How much each of the `bins` frequencies counts for each of the `bands`, on the Slaney scale.
fn filters(bands: usize, bins: usize) -> Vec<f32> {
    const NYQUIST: f64 = 8000.0;
    let step = 6.4f64.ln() / 27.0;
    let top = 15.0 + (NYQUIST / 1000.0).ln() / step;
    let edge = |i: usize| {
        let mel = top * i as f64 / (bands + 1) as f64;
        if mel < 15.0 {
            mel * 200.0 / 3.0
        } else {
            1000.0 * ((mel - 15.0) * step).exp()
        }
    };
    let mut out = Vec::with_capacity(bands * bins);
    for band in 0..bands {
        let (low, middle, high) = (edge(band), edge(band + 1), edge(band + 2));
        for bin in 0..bins {
            let hertz = NYQUIST * bin as f64 / (bins - 1) as f64;
            let up = (hertz - low) / (middle - low);
            let down = (high - hertz) / (high - middle);
            out.push((up.min(down).max(0.0) * 2.0 / (high - low)) as f32);
        }
    }
    out
}

/// A Hann window that repeats after `period` samples.
fn window(length: usize, period: usize) -> Vec<f32> {
    let angle = |i| std::f64::consts::TAU * i as f64 / period as f64;
    (0..length)
        .map(|i| (0.5 - 0.5 * angle(i).cos()) as f32)
        .collect()
}

type Converted = (&'static str, Values, Vec<(String, Vec<u64>, Numbers)>);

fn add_frontend(
    values: &mut Values,
    tensors: &mut Vec<(String, Vec<u64>, Numbers)>,
    bands: u32,
    fft: u32,
    window: Vec<f32>,
) {
    let bins = fft / 2 + 1;
    let f = |name: &str| format!("stt.frontend.{name}");
    values.extend([
        set(f("type"), "mel"),
        set(f("num_mels"), bands),
        set(f("sample_rate"), 16000),
        set(f("n_fft"), fft),
        set(f("win_length"), window.len() as u32),
        set(f("hop_length"), 160),
        set(f("dither"), 0.0),
        set(f("f_min"), 0.0),
        set(f("f_max"), 8000.0),
    ]);
    tensors.push((
        "frontend.mel_filterbank".into(),
        vec![bins.into(), bands.into()],
        Numbers::Computed(filters(bands as usize, bins as usize)),
    ));
    tensors.push((
        "frontend.window".into(),
        vec![window.len() as u64],
        Numbers::Computed(window),
    ));
}

// ---- Whisper

fn whisper(folder: &Path, config: &Json, all: BTreeMap<String, Source>) -> Result<Converted> {
    let c = |name: &str| number(config, name);
    let size = c("vocab_size")?;
    let words = Words::read(folder, size)?;
    // Fine-tuned models do not always have this file. The basics are in the other one, too.
    let generation = json(folder, "generation_config.json").unwrap_or_default();
    let suppressed = |name: &str| {
        let list = numbers(&generation[name]);
        let list = if list.is_empty() {
            numbers(&config[name])
        } else {
            list
        };
        list.into_iter().filter(|&id| id >= 0).collect::<Vec<_>>()
    };

    let start = words.id("<|startoftranscript|>")?;
    let translate = words.id("<|translate|>")?;
    // The models for English only are one word short.
    let languages: Vec<String> = if size >= 51865 {
        let tokens = words.tokens.get(start as usize + 1..translate as usize);
        let tokens = tokens.context("an odd word list")?.iter();
        tokens
            .map(|t| t.trim_matches(['<', '|', '>']).to_string())
            .collect()
    } else {
        vec!["en".into()]
    };
    let multilingual = languages.len() > 1;
    let activation = config["activation_function"].as_str().unwrap_or("gelu");
    let bands = c("num_mel_bins")?;
    let end = words.id("<|endoftext|>")?;
    let w = |name: &str| format!("stt.whisper.{name}");
    let mut values = vec![
        set("general.languages", languages),
        set("stt.capability.lang_detect", multilingual),
        set("stt.capability.timestamps", true),
        set("tokenizer.ggml.pre", "gpt2"),
        set("tokenizer.ggml.bos_token_id", end),
        set("tokenizer.ggml.eos_token_id", end),
        set("tokenizer.ggml.padding_token_id", end),
        set(w("encoder.n_layers"), c("encoder_layers")?),
        set(w("encoder.d_model"), c("d_model")?),
        set(w("encoder.n_heads"), c("encoder_attention_heads")?),
        set(w("encoder.ffn_dim"), c("encoder_ffn_dim")?),
        set(w("encoder.num_mel_bins"), bands),
        set(
            w("encoder.max_source_positions"),
            c("max_source_positions")?,
        ),
        set(w("encoder.activation"), activation),
        set(w("decoder.n_layers"), c("decoder_layers")?),
        set(w("decoder.d_model"), c("d_model")?),
        set(w("decoder.n_heads"), c("decoder_attention_heads")?),
        set(w("decoder.ffn_dim"), c("decoder_ffn_dim")?),
        set(
            w("decoder.max_target_positions"),
            c("max_target_positions")?,
        ),
        set(w("decoder.vocab_size"), size),
        set(w("decoder.activation"), activation),
        set(w("decoder.tie_word_embeddings"), true),
        set(
            w("decoder.scale_embedding"),
            config["scale_embedding"] == true,
        ),
        set(w("decoder_start_token_id"), start),
        set(w("sot_token_id"), start),
        set(w("no_timestamps_token_id"), words.id("<|notimestamps|>")?),
        set(w("transcribe_token_id"), words.id("<|transcribe|>")?),
        set(w("prev_sot_token_id"), words.id("<|startofprev|>")?),
        set("stt.frontend.window", "hann_periodic"),
        set("stt.frontend.normalize", "whisper_logmel"),
        set("stt.frontend.pre_emphasis", 0.0),
        set("stt.frontend.pad_mode", "reflect"),
        set("stt.frontend.center", true),
        set("stt.frontend.mel_norm", "slaney"),
        set("stt.frontend.chunk_length", 30),
        set("stt.frontend.n_samples", 480_000),
        set("stt.frontend.nb_max_frames", 3000),
    ];
    for name in ["suppress_tokens", "begin_suppress_tokens"] {
        let list = suppressed(name);
        if !list.is_empty() {
            values.push(set(w(name), list));
        }
    }
    values.extend(words.values("gpt2"));

    let mut tensors = rename(all, |name| {
        let name = name.strip_prefix("model.").unwrap_or(name);
        let name = replace(
            name,
            &[
                ("layers.", "blocks."),
                ("embed_tokens", "token_embd"),
                ("embed_positions", "pos_emb"),
                ("encoder_attn_layer_norm", "norm_cross"),
                ("final_layer_norm", "norm_ffn"),
                ("encoder_attn.", "cross_attn."),
                ("_proj.", "."),
                (".fc", ".ffn.fc"),
            ],
        );
        if let Some(name) = name.strip_prefix("encoder.") {
            let names = [
                ("conv1", "conv.0"),
                ("conv2", "conv.1"),
                ("self_attn_layer_norm", "norm_attn"),
                ("self_attn", "attn"),
                ("layer_norm", "final_norm"),
            ];
            return Some(format!("enc.{}", replace(name, &names)));
        }
        let name = name.strip_prefix("decoder.")?;
        let names = [
            ("self_attn_layer_norm", "norm_self"),
            ("layer_norm", "final_norm"),
        ];
        Some(format!("dec.{}", replace(name, &names)))
    })?;
    add_frontend(&mut values, &mut tensors, bands, 400, window(400, 400));
    Ok(("whisper", values, tensors))
}

// ---- Cohere Transcribe 2

fn cohere(folder: &Path, config: &Json, all: BTreeMap<String, Source>) -> Result<Converted> {
    let processor = json(folder, "processor_config.json")?;
    let (enc, dec) = (&config["encoder_config"], &config["decoder_config"]);
    let heads = &config["alignment_head_config"];
    let sound = &processor["feature_extractor"];
    let (e, d) = (|n: &str| number(enc, n), |n: &str| number(dec, n));
    for part in [enc, dec] {
        let rope = part["rope_parameters"]["rope_type"].as_str();
        ensure!(
            rope.unwrap_or("default") == "default" && part["hidden_act"] == "silu",
            "this variant of Cohere Transcribe is not supported"
        );
    }
    let size = number(config, "vocab_size")?;
    let mut words = Words::read(folder, size)?;
    let unknown = words.id("<unk>")?;
    for (token, kind) in words.tokens.iter().zip(&mut words.types) {
        if token.len() == 6 && token.starts_with("<0x") {
            *kind = BYTE;
        }
    }
    words.types[unknown as usize] = UNKNOWN;
    let steps = words.json["normalizer"]["normalizers"].as_array();
    let spelling = steps
        .into_iter()
        .flatten()
        .find_map(|step| step["precompiled_charsmap"].as_str())
        .context("an odd word list")?;
    let spelling = base64(spelling)?;

    // What to say before the text: fixed tokens, the style, the language.
    let template = texts(&processor["prompt_template"]);
    let prefix = template
        .strip_suffix(&["<|{transcript_mode}|>".into(), "<|{language}|>".into()])
        .context("this variant of Cohere Transcribe is not supported")?;
    let ids = |tokens: &mut dyn Iterator<Item = String>| -> Result<Vec<i32>> {
        tokens.map(|t| Ok(words.id(&t)? as i32)).collect()
    };
    let prefix = ids(&mut prefix.iter().cloned())?;
    let slots = &processor["prompt_slots"];
    let languages = texts(&slots["language"]["values"]);
    let language_ids = ids(&mut languages.iter().map(|l| format!("<|{l}|>")))?;
    let styles = texts(&slots["transcript_mode"]["values"]);
    let style_ids = ids(&mut styles.iter().map(|s| format!("<|{s}|>")))?;
    let any = slots["language"]["auto"].as_str().unwrap_or("unklang");
    let any = words.id(&format!("<|{any}|>"))?;
    let style = slots["transcript_mode"]["default"].as_str();

    let bands = e("num_mel_bins")?;
    let width = e("hidden_size")?;
    let classes = number(heads, "vocab_size")?;
    let generation = json(folder, "generation_config.json").unwrap_or_default();
    let w = |name: &str| format!("stt.cohere_v2.{name}");
    // Small limits are stored twice, as the rounded number and as the exact one.
    let limit = |name: &str, value: f64| {
        [
            set(w(name), value as f32),
            (w(&format!("{name}_f64")), Value::F64(value)),
        ]
    };
    let rope = |part: &Json| real(&part["rope_parameters"], "rope_theta").map(|r| r as f32);
    let flag = |part: &Json, name: &str| part[name] == true;
    let mut values = vec![
        set("general.languages", languages.clone()),
        set("stt.capability.translate", false),
        set("stt.capability.lang_detect", true),
        set("stt.capability.streaming", false),
        set("stt.capability.speaker_diarization", false),
        // The tables for this are in the file, but the word list for it is not.
        set("stt.capability.timestamps", false),
        set("stt.capability.word_timestamps", false),
        set("tokenizer.ggml.unknown_token_id", unknown),
        set(
            "tokenizer.ggml.bos_token_id",
            number(config, "bos_token_id")?,
        ),
        set(
            "tokenizer.ggml.eos_token_id",
            number(config, "eos_token_id")?,
        ),
        set(
            "tokenizer.ggml.padding_token_id",
            number(config, "pad_token_id")?,
        ),
        set("tokenizer.ggml.add_space_prefix", true),
        set("tokenizer.ggml.remove_extra_whitespaces", false),
        (
            "tokenizer.ggml.precompiled_charsmap".into(),
            Value::Bytes(spelling),
        ),
        set(w("encoder.n_layers"), e("num_hidden_layers")?),
        set(w("encoder.d_model"), width),
        set(w("encoder.n_heads"), e("num_attention_heads")?),
        set(
            w("encoder.head_dim"),
            width / e("num_attention_heads")?.max(1),
        ),
        set(w("encoder.d_ff"), e("intermediate_size")?),
        set(w("encoder.ffn_act"), "swiglu_silu"),
        set(w("encoder.mlp_bias"), flag(enc, "mlp_bias")),
        set(
            w("encoder.ffn_residual_scale"),
            real(enc, "feed_forward_residual_scale")? as f32,
        ),
        set(w("encoder.norm"), "rms_norm"),
        set(w("encoder.attention_bias"), flag(enc, "attention_bias")),
        set(
            w("encoder.attention_output_bias"),
            flag(enc, "attention_output_bias"),
        ),
        set(w("encoder.qk_norm"), flag(enc, "qk_norm")),
        set(w("encoder.rope_theta"), rope(enc)?),
        set(w("encoder.rope_style"), "neox"),
        set(
            w("encoder.max_position_embeddings"),
            e("max_position_embeddings").unwrap_or(5000),
        ),
        set(w("encoder.conv_kernel"), e("conv_kernel_size")?),
        set(w("encoder.conv_bias"), flag(enc, "convolution_bias")),
        set(w("encoder.conv_act"), "silu"),
        set(w("encoder.subsampling_factor"), e("subsampling_factor")?),
        set(
            w("encoder.subsampling_channels"),
            e("subsampling_conv_channels")?,
        ),
        set(
            w("encoder.subsampling_kernel"),
            e("subsampling_conv_kernel_size")?,
        ),
        set(
            w("encoder.subsampling_stride"),
            e("subsampling_conv_stride")?,
        ),
        set(w("encoder.subsampling_act"), "silu"),
        set(w("encoder.num_mel_bins"), bands),
        set(w("decoder.n_layers"), d("num_hidden_layers")?),
        set(w("decoder.d_model"), d("hidden_size")?),
        set(w("decoder.n_heads"), d("num_attention_heads")?),
        set(w("decoder.n_kv_heads"), d("num_key_value_heads")?),
        set(w("decoder.head_dim"), d("head_dim")?),
        set(w("decoder.cross_n_heads"), d("num_attention_heads")?),
        set(w("decoder.d_ff"), d("intermediate_size")?),
        set(w("decoder.ffn_act"), "swiglu_silu"),
        set(w("decoder.mlp_bias"), flag(dec, "mlp_bias")),
        set(w("decoder.attention_bias"), flag(dec, "attention_bias")),
        set(w("decoder.qk_norm"), true),
        set(w("decoder.rope_theta"), rope(dec)?),
        set(w("decoder.rope_style"), "neox"),
        set(
            w("decoder.max_position_embeddings"),
            d("max_position_embeddings")?,
        ),
        set(w("decoder.encoder_d_model"), d("encoder_hidden_size")?),
        set(w("decoder.tied_head"), true),
        set(w("decoder.vocab_size"), size),
        set(
            w("decoder_start_token_id"),
            number(config, "decoder_start_token_id")?,
        ),
        set(
            w("generation.max_length"),
            number(&generation, "max_length").unwrap_or(512),
        ),
        set(w("generation.strategy"), "greedy"),
        set(w("prompt.template"), template.clone()),
        set(w("prompt.prefix_token_ids"), prefix),
        set(w("prompt.languages"), languages),
        set(w("prompt.language_token_ids"), language_ids),
        set(w("prompt.auto_language_token_id"), any),
        set(w("prompt.transcript_styles"), styles),
        set(w("prompt.transcript_style_token_ids"), style_ids),
        set(
            w("prompt.default_transcript_style"),
            style.unwrap_or("verbatim"),
        ),
        set(
            w("no_space_languages"),
            vec!["ja".to_string(), "zh".to_string()],
        ),
        set(
            w("chunk.max_audio_clip_s"),
            real(sound, "max_audio_clip_s")? as f32,
        ),
        set(
            w("chunk.overlap_s"),
            real(sound, "overlap_chunk_second")? as f32,
        ),
        set(w("chunk.energy_window_samples"), 1600),
        set(w("ts.ctc.layer"), number(heads, "word_timestamp_layer")?),
        set(w("ts.ctc.n_classes"), classes),
        set(
            w("ts.boundary.layer"),
            number(heads, "word_boundary_layer")?,
        ),
        set(w("ts.boundary.hidden_size"), number(heads, "hidden_size")?),
        set(w("ts.boundary.kernel_size"), number(heads, "kernel_size")?),
        set(
            w("ts.boundary.dilations"),
            numbers(&heads["word_boundary_dilations"]),
        ),
        set(w("ts.boundary.mel_proj_kernel"), 5),
        set(w("ts.boundary.group_norm_groups"), 1),
        set(w("ts.boundary.act"), "gelu_erf"),
        set(
            w("ts.subsampling_factor"),
            number(&processor, "subsampling_factor")?,
        ),
        set(
            w("ts.window_frames"),
            number(&processor, "word_boundary_window_frames")?,
        ),
        set(
            w("ts.penalty"),
            real(&processor, "word_boundary_penalty")? as f32,
        ),
        set(
            w("ts.min_duration_frames"),
            number(&processor, "word_boundary_min_duration_frames")?,
        ),
        set(w("ctc.blank_id"), classes.saturating_sub(1)),
        set(w("ctc.vocab_size"), classes.saturating_sub(1)),
        // No word gets a label for its time.
        set(w("ctc.token_to_label"), vec![-1; size as usize]),
        set(w("frontend.log_zero_guard"), 2f32.powi(-24)),
        set(w("frontend.mel_scale"), "slaney"),
        set(w("frontend.mel_norm"), "slaney"),
        set("stt.frontend.window", "hann"),
        set("stt.frontend.normalize", "per_feature"),
        set(
            "stt.frontend.pre_emphasis",
            real(sound, "preemphasis")? as f32,
        ),
        set("stt.frontend.pad_mode", "constant"),
    ];
    values.extend(limit("encoder.rms_norm_eps", real(enc, "rms_norm_eps")?));
    values.extend(limit("encoder.conv_bn_eps", 1e-5));
    values.extend(limit("decoder.rms_norm_eps", real(dec, "rms_norm_eps")?));
    values.extend(limit("ts.boundary.group_norm_eps", 1e-5));
    values.extend(limit("frontend.normalize_eps", 1e-5));
    values.extend(words.values("bpe"));

    let labels = format!(
        "aux_ctc.heads.{}.net.1.",
        number(heads, "word_timestamp_layer")?
    );
    let mut tensors = rename(all, |name| {
        if name.ends_with(".num_batches_tracked") {
            return None;
        }
        if let Some(name) = name.strip_prefix("encoder.") {
            let names = [
                ("layers.", "blocks."),
                ("norm_feed_forward", "norm_ff"),
                ("feed_forward", "ff"),
                ("norm_self_att", "norm_attn"),
                ("self_attn", "attn"),
                ("pointwise_conv", "pointwise"),
                ("depthwise_conv", "depthwise"),
                ("batch_norm", "bn"),
            ];
            return Some(format!("enc.{}", replace(name, &names)));
        }
        if let Some(name) = name.strip_prefix("transf_decoder._decoder.") {
            if name == "encoder_bridge.weight" {
                return Some("enc_dec_proj.weight".into());
            }
            let names = [
                ("layers.", "blocks."),
                ("embedding.token_embedding", "embed.token"),
                ("self_norm", "norm_self"),
                ("cross_norm", "norm_cross"),
                ("ffn_norm", "norm_ff"),
                ("_attention.", "_attn."),
                (".q_proj", ".q"),
                (".k_proj", ".k"),
                (".v_proj", ".v"),
                (".o_proj", ".out"),
            ];
            return Some(format!("dec.{}", replace(name, &names)));
        }
        if let Some(name) = name.strip_prefix(&labels) {
            return Some(format!("ts.ctc.{name}"));
        }
        let name = name.strip_prefix("aux_ctc.boundary_head.")?;
        Some(match name {
            "sub" => "ts.boundary.subframe_emb".into(),
            _ => format!("ts.boundary.{}", name.replace("out.", "classifier.")),
        })
    })?;
    let (fft, length) = (number(sound, "n_fft")?, number(sound, "win_length")?);
    let window = window(length as usize, length as usize - 1);
    add_frontend(&mut values, &mut tensors, bands, fft, window);
    Ok(("cohere_v2", values, tensors))
}

fn base64(text: &str) -> Result<Vec<u8>> {
    let mut out = Vec::with_capacity(text.len() / 4 * 3);
    let (mut bits, mut have) = (0u32, 0);
    for byte in text.trim_end_matches('=').bytes() {
        let value = match byte {
            b'A'..=b'Z' => byte - b'A',
            b'a'..=b'z' => byte - b'a' + 26,
            b'0'..=b'9' => byte - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => bail!("an odd word list"),
        };
        bits = bits << 6 | u32::from(value);
        have += 6;
        if have >= 8 {
            have -= 8;
            out.push((bits >> have) as u8);
        }
    }
    Ok(out)
}

// ---- Qwen2, Qwen3 and Qwen3.5, for editing

fn qwen(
    folder: &Path,
    kind: &str,
    config: &Json,
    all: BTreeMap<String, Source>,
) -> Result<Converted> {
    let architecture = match kind {
        "qwen3_5" => "qwen35",
        "qwen3" => "qwen3",
        _ => "qwen2",
    };
    // Models that also see pictures keep the part for text in a group of its own.
    let config = match &config["text_config"] {
        Json::Null => config,
        text => text,
    };
    let c = |name: &str| number(config, name);
    // Newer files keep these two in a group of their own.
    let rope = [&config["rope_parameters"], &config["rope_scaling"]];
    let plain = rope.iter().all(|r| {
        let kind = r["rope_type"].as_str().or(r["type"].as_str());
        kind.unwrap_or("default") == "default"
    });
    ensure!(
        plain && config["use_sliding_window"] != true,
        "this variant of Qwen is not supported; look for its GGUF version instead"
    );
    let theta = real(config, "rope_theta").or_else(|_| real(rope[0], "rope_theta"))?;
    let words = Words::read(folder, c("vocab_size")?)?;
    let settings = json(folder, "tokenizer_config.json").unwrap_or_default();
    let template = match settings["chat_template"].as_str() {
        Some(template) => Some(template.to_string()),
        None => std::fs::read_to_string(folder.join("chat_template.jinja")).ok(),
    };
    let end = match &config["eos_token_id"] {
        Json::Array(all) => all.first().and_then(Json::as_u64),
        one => one.as_u64(),
    };
    // A conversation ends with this, whatever the settings say about other texts.
    let end = words
        .id("<|im_end|>")
        .or_else(|_| end.map(|id| id as u32).ok_or(anyhow!("no end token")))?;
    let heads = c("num_attention_heads")?;
    let head = c("head_dim").unwrap_or(c("hidden_size")? / heads.max(1));
    let q = |name: &str| format!("{architecture}.{name}");
    let mut values = vec![
        set(q("block_count"), c("num_hidden_layers")?),
        set(q("context_length"), c("max_position_embeddings")?),
        set(q("embedding_length"), c("hidden_size")?),
        set(q("feed_forward_length"), c("intermediate_size")?),
        set(q("attention.head_count"), heads),
        set(q("attention.head_count_kv"), c("num_key_value_heads")?),
        set(q("attention.key_length"), head),
        set(q("attention.value_length"), head),
        set(
            q("attention.layer_norm_rms_epsilon"),
            real(config, "rms_norm_eps")? as f32,
        ),
        set(q("rope.freq_base"), theta as f32),
        set(
            "tokenizer.ggml.pre",
            if kind == "qwen3_5" { "qwen35" } else { "qwen2" },
        ),
        set("tokenizer.ggml.eos_token_id", end),
    ];
    if let Some(template) = template {
        values.push(set("tokenizer.chat_template", template.as_str()));
    }
    values.extend(words.values("gpt2"));

    if kind == "qwen3_5" {
        let interval = c("full_attention_interval").unwrap_or(4);
        let kinds = texts(&config["layer_types"]);
        let regular = (1..).zip(&kinds).all(|(i, kind)| {
            let full = i % interval.max(1) == 0;
            kind == if full {
                "full_attention"
            } else {
                "linear_attention"
            }
        });
        ensure!(regular, "this variant of Qwen3.5 is not supported");
        let sections = numbers(&rope[0]["mrope_section"]);
        let mut sections = if sections.is_empty() {
            vec![11, 11, 10]
        } else {
            sections
        };
        sections.resize(4, 0);
        let part = real(rope[0], "partial_rotary_factor").unwrap_or(0.25);
        let v_heads = c("linear_num_value_heads")?;
        values.extend([
            set(q("rope.dimension_sections"), sections),
            set(q("rope.dimension_count"), (f64::from(head) * part) as u32),
            set(q("ssm.conv_kernel"), c("linear_conv_kernel_dim")?),
            set(q("ssm.state_size"), c("linear_key_head_dim")?),
            set(q("ssm.group_count"), c("linear_num_key_heads")?),
            set(q("ssm.time_step_rank"), v_heads),
            set(q("ssm.inner_size"), c("linear_value_head_dim")? * v_heads),
            set(q("full_attention_interval"), interval),
        ]);
    }

    let after = if kind == "qwen3_5" {
        "post_attention_norm"
    } else {
        "ffn_norm"
    };
    let tied = config["tie_word_embeddings"] == true;
    let mut tensors = rename(all, |name| {
        match &*name.replace("model.language_model.", "model.") {
            "lm_head.weight" => (!tied).then(|| "output.weight".into()),
            "model.embed_tokens.weight" => Some("token_embd.weight".into()),
            "model.norm.weight" => Some("output_norm.weight".into()),
            name => Some(replace(
                name.strip_prefix("model.")
                    .filter(|name| name.starts_with("layers."))?,
                &[
                    ("linear_attn.A_log", "ssm_a"),
                    ("linear_attn.dt_bias", "ssm_dt.bias"),
                    ("linear_attn.conv1d", "ssm_conv1d"),
                    ("linear_attn.in_proj_a", "ssm_alpha"),
                    ("linear_attn.in_proj_b", "ssm_beta"),
                    ("linear_attn.in_proj_qkv", "attn_qkv"),
                    ("linear_attn.in_proj_z", "attn_gate"),
                    ("linear_attn.norm", "ssm_norm"),
                    ("linear_attn.out_proj", "ssm_out"),
                    ("layers.", "blk."),
                    ("input_layernorm", "attn_norm"),
                    ("post_attention_layernorm", after),
                    ("self_attn.", "attn_"),
                    ("mlp.", "ffn_"),
                    ("o_proj", "output"),
                    ("_proj", ""),
                ],
            )),
        }
    })?;
    if kind == "qwen3_5" {
        tensors = tensors
            .into_iter()
            .map(|tensor| qwen35(config, tensor))
            .collect::<Result<_>>()?;
    }
    Ok((architecture, values, tensors))
}

/// The engine wants some numbers of Qwen3.5 in another form.
fn qwen35(
    config: &Json,
    (name, mut shape, numbers): (String, Vec<u64>, Numbers),
) -> Result<(String, Vec<u64>, Numbers)> {
    let Numbers::Copy(source) = numbers else {
        return Ok((name, shape, numbers));
    };
    let c = |name: &str| number(config, name).map(|n| n as usize);
    let groups = c("linear_num_key_heads")?.max(1);
    let heads = c("linear_num_value_heads")?;
    let before = 2 * groups * c("linear_key_head_dim")?;
    if shape.len() == 3 {
        // A filter for one channel at a time.
        shape.remove(1);
    }
    let row = shape[0] as usize;
    let kind = name.splitn(3, '.').nth(2).unwrap_or_default();
    if name.ends_with("norm.weight") && kind != "ssm_norm.weight" {
        // These are stored as the difference from 1.
        let change = Box::new(|n: Vec<f32>| n.iter().map(|n| n + 1.0).collect());
        return Ok((name, shape, Numbers::Changed(source, change)));
    }
    let sort = move |numbers: &[f32], skip| regroup(numbers, skip, groups, heads / groups);
    let change: Box<dyn Fn(Vec<f32>) -> Vec<f32>> = match kind {
        "ssm_a" => Box::new(move |n| sort(&n, 0).iter().map(|n| -n.exp()).collect()),
        "ssm_dt.bias" | "ssm_alpha.weight" | "ssm_beta.weight" | "attn_gate.weight" => {
            Box::new(move |n| sort(&n, 0))
        }
        "attn_qkv.weight" | "ssm_conv1d.weight" => Box::new(move |n| sort(&n, before * row)),
        "ssm_out.weight" => Box::new(move |n| n.chunks(row).flat_map(|n| sort(n, 0)).collect()),
        _ => return Ok((name, shape, Numbers::Copy(source))),
    };
    Ok((name, shape, Numbers::Changed(source, change)))
}

/// From all heads of the first group, then all of the second, to the first head of every group,
/// then the second of every group.
fn regroup(numbers: &[f32], skip: usize, groups: usize, each: usize) -> Vec<f32> {
    let (before, heads) = numbers.split_at(skip);
    let size = heads.len() / (groups * each);
    let mut out = before.to_vec();
    for head in 0..each {
        for group in 0..groups {
            out.extend(&heads[(group * each + head) * size..][..size]);
        }
    }
    out
}
