//! Turns a raw transcript into text worth inserting.

use crate::config::Text;
use regex::{Captures, Regex};
use std::sync::LazyLock;

macro_rules! re {
    ($pattern:expr) => {{
        static RE: LazyLock<Regex> = LazyLock::new(|| Regex::new($pattern).unwrap());
        &*RE
    }};
}

/// Things Whisper invents when it hears noise; never real dictation.
const HALLUCINATIONS: [&str; 5] = [
    "thanks for watching",
    "thank you for watching",
    "subtitles by the amara.org community",
    "please subscribe",
    "you",
];

/// Clean a transcript. `edit` runs the language model and returns `None` when it is off or fails,
/// in which case simple rules take over.
pub fn clean(
    raw: &str,
    language: &str,
    cfg: &Text,
    edit: impl FnOnce(&str) -> Option<String>,
) -> String {
    let mut text = re!(r"\[[A-Za-z_ ]+\]|\((?i:music|applause|laughter|silence|inaudible)\)|♪")
        .replace_all(raw, "")
        .trim()
        .to_string();
    let bare = text
        .trim_matches(|c: char| !c.is_alphanumeric())
        .to_lowercase();
    if bare.is_empty() || HALLUCINATIONS.contains(&bare.as_str()) {
        return String::new();
    }
    if language == "en" {
        match edit(&text).filter(|edited| is_plausible(&text, edited)) {
            Some(edited) => text = edited,
            None if cfg.remove_fillers => text = remove_fillers(&text),
            None => {}
        }
        if cfg.voice_commands {
            text = voice_commands(&text);
        }
    }
    for (from, to) in &cfg.replacements {
        text = replace_word(&text, from, to);
    }
    re!(r"[ \t]+")
        .replace_all(&text, " ")
        .trim_matches(' ')
        .to_string()
}

/// Reject an edit that lost most of the text although the speaker corrected nothing.
fn is_plausible(before: &str, after: &str) -> bool {
    let corrected = re!(
        r"(?i)\b(scratch|delete|undo|never ?mind|forget|ignore|no|not|nope|wait|sorry|actually|mean|meant|rather|instead|correction|oops)\b"
    );
    after.len() * 2 > before.len() || before.len() < 40 || corrected.is_match(before)
}

/// "Scratch that" and nothing else: take back the previous dictation.
pub fn is_undo(raw: &str) -> bool {
    re!(r"(?i)^\W*(?:(?:actually|no|wait|oh|okay|ok|um|uh)\W+)*scratch that\W*$").is_match(raw)
}

fn remove_fillers(text: &str) -> String {
    // "So, um, I" -> "So, I"; "Um, I think" -> "I think"; "I uh think" -> "I think"
    let filler = re!(r"(?i)(^|[\s,])\s*\b(?:u+m+|u+h+|uhm+|erm+|h+mm+)\b(?:\.\.\.|…|[,.])?");
    let mut out = text.to_string();
    // Neighbouring fillers share a separator, so repeat until nothing is left.
    loop {
        let next = filler
            .replace_all(&out, |c: &Captures| c[1].to_string())
            .into_owned();
        if next == out {
            break;
        }
        out = next;
    }
    let out = re!(r"\s+")
        .replace_all(out.trim_start_matches([' ', ',']), " ")
        .into_owned();

    // Collapse stutters of words that are never doubled on purpose.
    const STUTTER: [&str; 12] = [
        "i", "the", "a", "an", "to", "and", "we", "of", "it's", "i'm", "in", "my",
    ];
    let mut words: Vec<&str> = Vec::new();
    for word in out.split(' ') {
        let key = |w: &str| w.trim_end_matches(',').to_lowercase();
        if let Some(last) = words.last()
            && key(last) == word.to_lowercase()
            && STUTTER.contains(&key(last).as_str())
        {
            let first = words.pop().unwrap();
            words.push(first.trim_end_matches(','));
            continue;
        }
        words.push(word);
    }
    capitalize_like(&words.join(" "), text)
}

/// Keep a capital first letter when the original had one.
fn capitalize_like(text: &str, original: &str) -> String {
    let mut chars = text.chars();
    match chars.next() {
        Some(c) if original.starts_with(char::is_uppercase) => {
            c.to_uppercase().collect::<String>() + chars.as_str()
        }
        _ => text.to_string(),
    }
}

/// Commands count only as a phrase of their own, so "a new line of shoes" stays as it is.
fn voice_commands(text: &str) -> String {
    let re = re!(
        r"(?i)(?P<before>^|[.,!?;:]\s*)(?:(?:actually|no|wait|oh|okay),?\s+)*(?P<cmd>new line|newline|new paragraph|scratch that)(?:[.,!?;:]\s*|$)"
    );
    let mut out = String::new();
    let mut rest = text;
    while let Some(c) = re.captures(rest) {
        let whole = c.get(0).unwrap();
        out.push_str(&rest[..whole.start()]);
        out.push_str(c["before"].trim_end());
        rest = &rest[whole.end()..];
        match c["cmd"].to_lowercase().as_str() {
            "scratch that" => {
                let body = out.trim_end_matches(|c: char| !c.is_alphanumeric());
                let keep = body.rfind(['.', '!', '?', '\n']).map_or(0, |i| i + 1);
                out.truncate(keep);
                if !out.is_empty() && !out.ends_with('\n') {
                    out.push(' ');
                }
            }
            "new paragraph" => out.push_str("\n\n"),
            _ => out.push('\n'),
        }
        let mut chars = rest.chars();
        if let Some(first) = chars.next() {
            out.extend(first.to_uppercase());
            rest = chars.as_str();
        }
    }
    out + rest
}

fn replace_word(text: &str, from: &str, to: &str) -> String {
    let from = from.trim();
    if from.is_empty() {
        return text.to_string();
    }
    // \b only means something next to a word character ("C++" ends in none).
    let edge = |c: Option<char>| {
        if c.is_some_and(|c| c.is_alphanumeric()) {
            r"\b"
        } else {
            ""
        }
    };
    let pattern = format!(
        "(?i){}{}{}",
        edge(from.chars().next()),
        regex::escape(from),
        edge(from.chars().last())
    );
    Regex::new(&pattern)
        .unwrap()
        .replace_all(text, regex::NoExpand(to))
        .into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cfg() -> Text {
        Text {
            ai_editing: false,
            remove_fillers: true,
            voice_commands: true,
            trailing_space: true,
            replacements: [("my email".to_string(), "a$1@b.c".to_string())].into(),
        }
    }

    #[track_caller]
    fn check(raw: &str, want: &str) {
        assert_eq!(clean(raw, "en", &cfg(), |_| None), want, "from {raw:?}");
    }

    #[test]
    fn fillers() {
        check("Um, I think so.", "I think so.");
        check("So, um, we should, uh, go.", "So, we should, go.");
        check("Uh, um, hello there.", "Hello there.");
        check("um... well", "well");
        check(
            "I uh think the umbrella is here.",
            "I think the umbrella is here.",
        );
        check("The the cat and and I, I went.", "The cat and I went.");
        check(
            "I said that that is fine. He had had enough.",
            "I said that that is fine. He had had enough.",
        );
    }

    #[test]
    fn fillers_are_english_only() {
        assert_eq!(
            clean("Es geht um die Wurst.", "de", &cfg(), |_| None),
            "Es geht um die Wurst."
        );
    }

    #[test]
    fn commands() {
        check("Hi Bob, new line, how are you?", "Hi Bob,\nHow are you?");
        check("Done. New paragraph. next topic", "Done.\n\nNext topic");
        check(
            "We sell a new line of shoes.",
            "We sell a new line of shoes.",
        );
        check(
            "First point. Second point. Scratch that. Third point.",
            "First point. Third point.",
        );
        check("Wrong thing. Scratch that.", "");
        check(
            "Keep this. Meet at two. Actually, scratch that. Meet at three.",
            "Keep this. Meet at three.",
        );
        check("One. New line.", "One.\n");
    }

    #[test]
    fn undo_is_only_the_bare_phrase() {
        assert!(is_undo("Scratch that."));
        assert!(is_undo(" Actually, scratch that!"));
        assert!(!is_undo("Scratch that itch."));
        assert!(!is_undo("Two. Scratch that."));
    }

    #[test]
    fn edits_that_lose_text_are_rejected() {
        let long = "The quarterly report covers sales, hiring and the new office in Lisbon.";
        let edit = |text: &str, reply: &str| clean(text, "en", &cfg(), |_| Some(reply.into()));
        assert_eq!(edit(long, "Report."), long);
        assert_eq!(
            edit(
                "Let's meet at two, actually scratch that, let's meet at three.",
                "At three."
            ),
            "At three."
        );
    }

    #[test]
    fn noise() {
        check("[BLANK_AUDIO]", "");
        check(" Thanks for watching!", "");
        check("(music) Hello.", "Hello.");
        check("Thank you.", "Thank you.");
    }

    #[test]
    fn replacements() {
        check("Send it to my email please.", "Send it to a$1@b.c please.");
        check("Send it to my emails.", "Send it to my emails.");
        assert_eq!(
            replace_word("I use c++ daily", "C++", "Rust"),
            "I use Rust daily"
        );
    }
}
