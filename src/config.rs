use crate::paths;
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

const DEFAULT: &str = include_str!("config.default.toml");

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
    pub translate: bool,
    pub vocabulary: Vec<String>,
    pub unload_after_minutes: u64,
    pub use_gpu: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Audio {
    pub device: String,
    pub sounds: bool,
    pub max_minutes: u64,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Text {
    pub ai_editing: bool,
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
    let mut merged: toml::Table = DEFAULT.parse()?;
    merge(&mut merged, user.parse()?);
    Ok(merged.try_into()?)
}

fn merge(base: &mut toml::Table, over: toml::Table) {
    for (key, value) in over {
        match (base.get_mut(&key), value) {
            (Some(toml::Value::Table(b)), toml::Value::Table(o)) => merge(b, o),
            (_, value) => {
                base.insert(key, value);
            }
        }
    }
}

/// The settings of a fresh start.
pub fn preset() -> Config {
    parse("").expect("the defaults are valid")
}

pub fn load() -> Result<Config> {
    let path = paths::config();
    if !path.exists() {
        std::fs::write(&path, DEFAULT).with_context(|| format!("writing {}", path.display()))?;
    }
    let text =
        std::fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?;
    parse(&text).with_context(|| format!("in {}", path.display()))
}

/// What the settings file and the settings would be with one of them changed. Nothing is written.
pub fn changed(setting: &str, value: toml::Value) -> Result<(String, Config)> {
    let text = with_value(&std::fs::read_to_string(paths::config())?, setting, value)?;
    let config = parse(&text)?;
    Ok((text, config))
}

pub fn write(text: &str) -> Result<()> {
    let path = paths::config();
    std::fs::write(&path, text).with_context(|| format!("writing {}", path.display()))
}

/// Change one setting, such as "model.file".
pub fn save(setting: &str, value: impl Into<toml::Value>) -> Result<()> {
    write(&changed(setting, value.into())?.0)
}

/// Edits in place, so the user's comments and layout stay.
fn with_value(text: &str, setting: &str, value: toml::Value) -> Result<String> {
    use toml_edit::{DocumentMut, Item, Value, table};
    let (section, key) = setting.split_once('.').context("no such setting")?;
    let mut doc: DocumentMut = text.parse()?;
    let section = doc
        .entry(section)
        .or_insert_with(table)
        .as_table_like_mut()
        .context("not a settings section")?;
    if let toml::Value::Table(entries) = value {
        let slot = section.entry(key).or_insert_with(table);
        let slot = slot.as_table_like_mut().context("not a list of pairs")?;
        slot.clear();
        for (name, value) in entries {
            slot.insert(&name, Item::Value(value.to_string().parse()?));
        }
    } else {
        let mut new: Value = value.to_string().parse()?;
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_parse_and_partial_files_merge() {
        assert_eq!(parse("").unwrap().hotkey.key, "Meta+Space");
        let c = parse("[model]\nlanguage = \"de\"\n[text.replacements]\nfoo = \"bar\"").unwrap();
        assert_eq!(c.model.language, "de");
        assert!(c.model.use_gpu);
        assert_eq!(c.text.replacements["foo"], "bar");
    }

    #[test]
    fn typos_are_reported() {
        assert!(parse("[model]\nlangauge = \"de\"").is_err());
    }

    #[test]
    fn saving_survives_any_layout() {
        for text in [
            DEFAULT,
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
