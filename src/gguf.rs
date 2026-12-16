//! What is in a GGUF file. Voice and text models both come as GGUF.

use crate::models::Kind;
use anyhow::{Result, bail, ensure};
use std::io::Read;

/// The speech recognition models of transcribe.cpp, which is also what its files call them.
const VOICE: [&str; 19] = [
    "canary",
    "canary_qwen",
    "cohere_asr",
    "cohere_v2",
    "funasr_nano",
    "gigaam",
    "granite_speech",
    "granite_speech5_ctc",
    "granite_speech_nar",
    "medasr",
    "moonshine",
    "moonshine_streaming",
    "moss",
    "parakeet",
    "qwen3_asr",
    "sensevoice",
    "voxtral",
    "voxtral_realtime",
    "whisper",
];
/// Files that are only a part of a model, or do something else.
const NEITHER: [&str; 9] = [
    "asr",
    "clip",
    "ecapa_tdnn",
    "nemotron3_diar",
    "sava",
    "silero_vad",
    "smart_turn",
    "sortformer",
    "t5encoder",
];

/// `None` if it can neither transcribe nor edit. Reads no more than it needs.
pub fn kind(mut file: impl Read) -> Result<Option<Kind>> {
    let file = &mut file;
    let mut magic = [0; 4];
    file.read_exact(&mut magic)?;
    ensure!(&magic == b"GGUF", "not a GGUF file");
    ensure!(number(file, 4)? >= 2, "this GGUF file is too old");
    let _tensors = number(file, 8)?;
    let mut architecture = None;
    for _ in 0..number(file, 8)? {
        let name = text(file)?;
        let kind = number(file, 4)? as u32;
        if name == "general.architecture" && kind == TEXT {
            architecture = Some(text(file)?);
            continue;
        }
        let shared = ["general.", "tokenizer.", "split."];
        if let Some(architecture) = &architecture
            && !shared.iter().any(|group| name.starts_with(group))
        {
            let architecture = architecture.as_str();
            return Ok(if VOICE.contains(&architecture) {
                // Other programs have files for the same models, but call their settings otherwise.
                name.starts_with("stt.").then_some(Kind::Voice)
            } else if NEITHER.contains(&architecture) {
                None
            } else {
                Some(Kind::Text)
            });
        }
        skip(file, kind)?;
    }
    bail!("the file does not say what kind of model it is")
}

const TEXT: u32 = 8;
const LIST: u32 = 9;

fn number(file: &mut impl Read, bytes: usize) -> Result<u64> {
    let mut value = [0; 8];
    file.read_exact(&mut value[..bytes])?;
    Ok(u64::from_le_bytes(value))
}

fn text(file: &mut impl Read) -> Result<String> {
    let length = number(file, 8)?;
    ensure!(length < 1 << 16, "the file is damaged");
    let mut value = vec![0; length as usize];
    file.read_exact(&mut value)?;
    Ok(String::from_utf8_lossy(&value).into_owned())
}

fn skip(file: &mut impl Read, kind: u32) -> Result<()> {
    let length = match kind {
        0 | 1 | 7 => 1,
        2 | 3 => 2,
        4..=6 => 4,
        10..=12 => 8,
        TEXT => number(file, 8)?,
        LIST => {
            let kind = number(file, 4)? as u32;
            ensure!(kind != LIST, "the file is damaged");
            for _ in 0..number(file, 8)? {
                skip(file, kind)?;
            }
            return Ok(());
        }
        _ => bail!("the file is damaged"),
    };
    std::io::copy(&mut file.take(length), &mut std::io::sink())?;
    Ok(())
}

/// A value in the header of a new file.
pub enum Value {
    U32(u32),
    F32(f32),
    Bool(bool),
    Text(String),
    F64(f64),
    Bytes(Vec<u8>),
    Numbers(Vec<i32>),
    Texts(Vec<String>),
}

impl Value {
    fn write(&self, out: &mut Vec<u8>) {
        let mut put = |kind: u32, value: &[u8]| {
            out.extend(kind.to_le_bytes());
            out.extend(value);
        };
        match self {
            Value::U32(v) => put(4, &v.to_le_bytes()),
            Value::F32(v) => put(6, &v.to_le_bytes()),
            Value::Bool(v) => put(7, &[u8::from(*v)]),
            Value::F64(v) => put(12, &v.to_le_bytes()),
            Value::Text(v) => {
                put(TEXT, &[]);
                put_text(v, out);
            }
            Value::Bytes(v) => {
                put(LIST, &0u32.to_le_bytes());
                out.extend((v.len() as u64).to_le_bytes());
                out.extend(v);
            }
            Value::Numbers(v) => {
                put(LIST, &5u32.to_le_bytes());
                out.extend((v.len() as u64).to_le_bytes());
                out.extend(v.iter().flat_map(|n| n.to_le_bytes()));
            }
            Value::Texts(v) => {
                put(LIST, &TEXT.to_le_bytes());
                out.extend((v.len() as u64).to_le_bytes());
                v.iter().for_each(|text| put_text(text, out));
            }
        }
    }
}

fn put_text(text: &str, out: &mut Vec<u8>) {
    out.extend((text.len() as u64).to_le_bytes());
    out.extend(text.as_bytes());
}

/// What the new file says about one tensor. The shape starts with the length of a row.
pub struct Tensor {
    pub name: String,
    pub shape: Vec<u64>,
    /// A `ggml_type`.
    pub format: u32,
    pub bytes: u64,
}

/// Every tensor starts at a multiple of this.
const ALIGN: u64 = 32;

/// Everything before the tensors.
pub fn header(values: &[(String, Value)], tensors: &[Tensor]) -> Vec<u8> {
    let mut out = b"GGUF".to_vec();
    out.extend(3u32.to_le_bytes());
    out.extend((tensors.len() as u64).to_le_bytes());
    out.extend((values.len() as u64).to_le_bytes());
    for (name, value) in values {
        put_text(name, &mut out);
        value.write(&mut out);
    }
    let mut at = 0u64;
    for tensor in tensors {
        put_text(&tensor.name, &mut out);
        out.extend((tensor.shape.len() as u32).to_le_bytes());
        out.extend(tensor.shape.iter().flat_map(|n| n.to_le_bytes()));
        out.extend(tensor.format.to_le_bytes());
        out.extend(at.to_le_bytes());
        at = (at + tensor.bytes).next_multiple_of(ALIGN);
    }
    pad(&mut out);
    out
}

/// Fill up to where the next tensor starts.
pub fn pad(out: &mut Vec<u8>) {
    out.resize((out.len() as u64).next_multiple_of(ALIGN) as usize, 0);
}
