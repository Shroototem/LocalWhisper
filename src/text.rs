//! Turns a raw transcript into text worth inserting.

use crate::config::Text;
use crate::numbers;

/// Things Whisper invents when it hears noise; never real dictation.
const HALLUCINATIONS: [&str; 5] = [
    "thanks for watching",
    "thank you for watching",
    "subtitles by the amara.org community",
    "please subscribe",
    "you",
];

/// Clean a transcript. `edit` runs the language model and returns `None` when it is off or fails.
/// Then the words stay as they were heard.
pub fn clean(
    raw: &str,
    language: &str,
    cfg: &Text,
    edit: impl FnOnce(&str) -> Option<String>,
) -> String {
    let mut text = replace(raw, |at| Some((at + noise(&raw[at..])?, String::new())))
        .trim()
        .to_string();
    let bare = text
        .trim_matches(|c: char| !c.is_alphanumeric())
        .to_lowercase();
    if bare.is_empty() || HALLUCINATIONS.contains(&bare.as_str()) {
        return String::new();
    }
    if language == "en" {
        text = numbers::write(&text);
        // With a prompt of their own, users may want any other text. Only nothing at all is wrong.
        let fits = |e: &String| match cfg.prompt.trim() {
            "" => is_plausible(&text, e) && is_same_text(&text, e),
            _ => !e.trim().is_empty(),
        };
        if let Some(edited) = edit(&text).filter(fits) {
            text = edited;
        }
    }
    squeeze(&text, |c| c == ' ' || c == '\t')
        .trim_matches(' ')
        .to_string()
}

/// What `\w` matches: letters, digits and the underscore.
pub fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// The same letter, in any case.
fn same(a: char, b: char) -> bool {
    a == b || a.to_lowercase().eq(b.to_lowercase()) || a.to_uppercase().eq(b.to_uppercase())
}

/// The rest of `text` after `start`, in any case.
fn after<'a>(text: &'a str, start: &str) -> Option<&'a str> {
    let mut rest = text.chars();
    for wanted in start.chars() {
        if !same(rest.next()?, wanted) {
            return None;
        }
    }
    Some(rest.as_str())
}

/// Whether a word starts or ends between the two.
fn edge(before: Option<char>, after: Option<char>) -> bool {
    before.is_some_and(is_word) != after.is_some_and(is_word)
}

/// Where `phrase` ends if it is at `at`, in any case. `edges` asks for a word to start or end on
/// either side, like `\b`.
fn phrase_at(text: &str, at: usize, phrase: &str, edges: [bool; 2]) -> Option<usize> {
    let rest = after(&text[at..], phrase)?;
    let end = text.len() - rest.len();
    let ok = |edge_wanted: bool, at: usize| {
        !edge_wanted || edge(text[..at].chars().next_back(), text[at..].chars().next())
    };
    (ok(edges[0], at) && ok(edges[1], end)).then_some(end)
}

/// Whether the text has `phrase` as words of their own.
fn has_words(text: &str, phrase: &str) -> bool {
    let mut starts = text.char_indices().map(|(at, _)| at);
    starts.any(|at| phrase_at(text, at, phrase, [true; 2]).is_some())
}

/// Every match from the left, replaced, the way regular expressions do it. `find` gets where to
/// look and says where its match ends and what to put there instead.
fn replace(text: &str, find: impl Fn(usize) -> Option<(usize, String)>) -> String {
    let mut out = String::with_capacity(text.len());
    let mut at = 0;
    while let Some(c) = text[at..].chars().next() {
        match find(at).filter(|(end, _)| *end > at) {
            Some((end, instead)) => {
                out += &instead;
                at = end;
            }
            None => {
                out.push(c);
                at += c.len_utf8();
            }
        }
    }
    out
}

/// Each run of blanks as one space.
fn squeeze(text: &str, blank: impl Fn(char) -> bool) -> String {
    let mut out = String::with_capacity(text.len());
    let mut blanks = false;
    for c in text.chars() {
        match blank(c) {
            true if blanks => {}
            true => out.push(' '),
            false => out.push(c),
        }
        blanks = blank(c);
    }
    out
}

/// How long the mark of a noise is that `text` starts with: "[BLANK_AUDIO]", "(music)" or "♪".
fn noise(text: &str) -> Option<usize> {
    if text.starts_with('♪') {
        return Some('♪'.len_utf8());
    }
    if let Some(inner) = text.strip_prefix('[') {
        let name = inner.find(|c: char| !(c.is_ascii_alphabetic() || c == '_' || c == ' '));
        let name = name.unwrap_or(inner.len());
        if name > 0 && inner[name..].starts_with(']') {
            return Some(name + 2);
        }
    }
    let inner = text.strip_prefix('(')?;
    let names = ["music", "applause", "laughter", "silence", "inaudible"];
    let rest = names
        .iter()
        .find_map(|n| after(inner, n)?.strip_prefix(')'))?;
    Some(text.len() - rest.len())
}

/// For voice models that do not say which language they heard: look for words that are common in
/// English and rare in others.
pub fn is_english(text: &str) -> bool {
    const COMMON: [&str; 22] = [
        "I", "I'm", "the", "and", "you", "your", "that", "this", "what", "with", "have", "not",
        "are", "be", "can", "for", "it", "it's", "let's", "how", "they", "there",
    ];
    let words = text.split(|c: char| !c.is_alphanumeric() && c != '\'');
    let words: Vec<_> = words.filter(|w| !w.is_empty()).collect();
    let known = |w: &&&str| {
        COMMON
            .iter()
            .any(|c| c == *w || c.eq_ignore_ascii_case(w) && *c != "I")
    };
    words.iter().filter(known).count() * 7 >= words.len().max(1)
}

/// Reject an edit that lost most of the text, or a digit, although the speaker corrected nothing.
fn is_plausible(before: &str, after: &str) -> bool {
    const CORRECTIONS: [&str; 19] = [
        "scratch",
        "delete",
        "undo",
        "never mind",
        "nevermind",
        "forget",
        "ignore",
        "no",
        "not",
        "nope",
        "wait",
        "sorry",
        "actually",
        "mean",
        "meant",
        "rather",
        "instead",
        "correction",
        "oops",
    ];
    let corrected = || CORRECTIONS.iter().any(|w| has_words(before, w));
    let digit = |c: &char| c.is_ascii_digit();
    let mut digits = after.chars().filter(digit);
    let same = before.chars().filter(digit).all(|d| digits.any(|a| a == d));
    same && (after.len() * 2 > before.len() || before.len() < 40) || corrected()
}

/// Reject an answer to the text: an edit has few words that were not said.
fn is_same_text(before: &str, after: &str) -> bool {
    let words = |text: &str| -> Vec<String> {
        let words = text.split(|c: char| !c.is_alphanumeric());
        // Numbers may have been said as words.
        let words = words.filter(|w| w.chars().any(char::is_alphabetic));
        words.map(str::to_lowercase).collect()
    };
    let (before, after) = (words(before), words(after));
    let new = after.iter().filter(|w| !before.contains(w)).count();
    new * 2 <= after.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cfg() -> Text {
        Text {
            ai_editing: false,
            ..crate::config::preset().text
        }
    }

    #[test]
    fn edits_that_lose_text_are_rejected() {
        let long = "The quarterly report covers sales, hiring and the new office in Lisbon.";
        let edit = |text: &str, reply: &str| clean(text, "en", &cfg(), |_| Some(reply.into()));
        assert_eq!(edit(long, "Report."), long);
        let raw = "Um, I, I think so, new line, scratch that.";
        assert_eq!(clean(raw, "en", &cfg(), |_| None), raw);
        let code = "Um, the code is 4 8 1 5.";
        assert_eq!(edit(code, "The code is 485."), code);
        assert_eq!(edit(code, "The code is 4815."), "The code is 4815.");
        let question = "What is the capital of France?";
        assert_eq!(edit(question, "Paris."), question);
        assert_eq!(
            edit(
                "Let's meet at two, actually scratch that, let's meet at three.",
                "At three."
            ),
            "At three."
        );
    }
}
