use crate::paths;
use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use serde_json::Value as Json;
use std::collections::BTreeMap;
use toml_edit::{DocumentMut, Item, TableLike, Value, table};

/// The settings file of a fresh start.
fn default() -> String {
    let text = include_str!("config.default.toml");
    if cfg!(target_os = "linux") {
        return text.into();
    }
    // What is different on Windows.
    [
        ("./localwhisper reload", "localwhisper.exe reload"),
        ("Meta+Space", "Win+Space"),
        (
            "# Shift+Insert works in terminals as well as normal apps. Alternative: \"Ctrl+V\".",
            "# Ctrl+V works nearly everywhere. Alternatives: \"Shift+Insert\", \"Ctrl+Shift+V\".",
        ),
        ("paste_keys = \"Shift+Insert\"", "paste_keys = \"Ctrl+V\""),
        ("\n", "\r\n"),
    ]
    .iter()
    .fold(text.into(), |text: String, (old, new)| {
        text.replace(old, new)
    })
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub hotkey: Hotkey,
    pub model: Model,
    pub audio: Audio,
    pub text: Text,
    pub insert: Insert,
    pub overlay: Toggle,
    pub history: Toggle,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Hotkey {
    pub key: String,
    pub tap_ms: u64,
    pub escape_cancels: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Model {
    pub file: String,
    pub language: String,
    pub vocabulary: Vec<String>,
    pub keep_loaded: bool,
    pub unload_after_minutes: u64,
    pub use_gpu: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Audio {
    pub device: String,
    pub sounds: bool,
    pub exclusive: bool,
    pub max_minutes: u64,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Text {
    pub ai_editing: bool,
    pub model: String,
    /// Empty for the built-in one.
    pub prompt: String,
    pub remove_fillers: bool,
    pub voice_commands: bool,
    pub trailing_space: bool,
    pub replacements: BTreeMap<String, String>,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Method {
    Paste,
    Copy,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Insert {
    pub method: Method,
    pub paste_keys: String,
    pub restore_clipboard: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Toggle {
    pub enabled: bool,
}

/// User settings laid over the defaults, so a partial or older file keeps working.
fn parse(user: &str) -> Result<Config> {
    let mut merged: DocumentMut = default().parse()?;
    let mut user: DocumentMut = user.parse()?;
    // Settings of earlier versions.
    for (section, old) in [("model", "translate"), ("text", "replace_prompt")] {
        if let Some(section) = user.get_mut(section).and_then(Item::as_table_like_mut) {
            section.remove(old);
        }
    }
    merge(merged.as_table_mut(), user.as_table());
    Ok(toml_edit::de::from_document(merged)?)
}

fn merge(base: &mut dyn TableLike, over: &dyn TableLike) {
    for (key, value) in over.iter() {
        let both = (base.get_mut(key), value.as_table_like());
        if let (Some(old), Some(over)) = both
            && let Some(old) = old.as_table_like_mut()
        {
            merge(old, over);
            continue;
        }
        base.insert(key, value.clone());
    }
}

/// The settings of a fresh start.
pub fn preset() -> Config {
    parse("").expect("the defaults are valid")
}

pub fn load() -> Result<Config> {
    let path = paths::config();
    if !path.exists() {
        std::fs::write(&path, default()).with_context(|| format!("writing {}", path.display()))?;
    }
    let text =
        std::fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?;
    parse(&text).with_context(|| format!("in {}", path.display()))
}

/// What the settings file and the settings would be with one of them changed. Nothing is written.
pub fn changed(setting: &str, value: Json) -> Result<(String, Config)> {
    let text = with_value(&std::fs::read_to_string(paths::config())?, setting, value)?;
    let config = parse(&text)?;
    Ok((text, config))
}

pub fn write(text: &str) -> Result<()> {
    let path = paths::config();
    // Editing the text drops the line ends of Windows.
    #[cfg(windows)]
    let text = text.replace("\r\n", "\n").replace('\n', "\r\n");
    std::fs::write(&path, text).with_context(|| format!("writing {}", path.display()))
}

/// Change one setting, such as "model.file".
pub fn save(setting: &str, value: impl Into<Json>) -> Result<()> {
    write(&changed(setting, value.into())?.0)
}

/// Edits in place, so the user's comments and layout stay.
fn with_value(text: &str, setting: &str, value: Json) -> Result<String> {
    let (section, key) = setting.split_once('.').context("no such setting")?;
    let mut doc: DocumentMut = text.parse()?;
    let section = doc
        .entry(section)
        .or_insert_with(table)
        .as_table_like_mut()
        .context("not a settings section")?;
    if let Json::Object(entries) = value {
        let slot = section.entry(key).or_insert_with(table);
        let slot = slot.as_table_like_mut().context("not a list of pairs")?;
        slot.clear();
        for (name, value) in &entries {
            slot.insert(name, Item::Value(toml(value)?));
        }
    } else {
        let mut new = toml(&value)?;
        match section.get_mut(key) {
            Some(old) => {
                if let Some(old) = old.as_value() {
                    *new.decor_mut() = old.decor().clone();
                }
                *old = Item::Value(new);
            }
            None => {
                section.insert(key, Item::Value(new));
            }
        }
    }
    Ok(doc.to_string())
}

/// A setting as it is written in the file.
fn toml(value: &Json) -> Result<Value> {
    Ok(match value {
        Json::Bool(on) => (*on).into(),
        Json::Number(n) => match n.as_i64() {
            Some(whole) => whole.into(),
            None => n.as_f64().context("not a number")?.into(),
        },
        Json::String(text) => text.as_str().into(),
        Json::Array(items) => Value::Array(items.iter().map(toml).collect::<Result<_>>()?),
        _ => bail!("not a value a setting can have"),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saving_survives_any_layout() {
        for text in [
            &default(),
            "",
            "[audio]\nsounds = false",
            "[model]\nvocabulary = [\n  \"a\",\n  \"b\",\n]\n[audio]\nsounds = false",
        ] {
            let set = |text: &str, setting: &str, json: &str| {
                with_value(text, setting, serde_json::from_str(json).unwrap()).unwrap()
            };
            let new = set(text, "model.file", "\"x.bin\"");
            let new = set(&new, "text.ai_editing", "false");
            let new = set(&new, "model.vocabulary", r#"["Müller", "a \"b\""]"#);
            let new = set(&new, "model.unload_after_minutes", "7");
            let new = set(&new, "text.replacements", r#"{"old": "x"}"#);
            let new = set(&new, "text.replacements", r#"{"my email": "me@x.org"}"#);
            let c = parse(&new).unwrap();
            assert_eq!(c.model.file, "x.bin", "{new}");
            assert!(!c.text.ai_editing, "{new}");
            assert_eq!(c.model.vocabulary, ["Müller", "a \"b\""]);
            assert_eq!(c.model.unload_after_minutes, 7);
            assert_eq!(c.text.replacements.len(), 1);
            assert_eq!(c.text.replacements["my email"], "me@x.org");
            let comments = |t: &str| t.lines().filter(|l| l.starts_with('#')).count();
            assert_eq!(comments(text), comments(&new), "{new}");
        }
    }
}
