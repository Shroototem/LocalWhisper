//! Turns a raw transcript into text worth inserting.

use crate::config::Text;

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
        // With a prompt of their own, users may want any other text. Only nothing at all is wrong.
        let fits = |e: &String| match cfg.prompt.trim() {
            "" => is_plausible(&text, e) && is_same_text(&text, e),
            _ => !e.trim().is_empty(),
        };
        let said = match cfg.prompt.trim() {
            "" => text.clone(),
            _ => remove_fillers(&text),
        };
        match edit(&said).filter(fits) {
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

/// Reject an edit that lost most of the text although the speaker corrected nothing.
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
    after.len() * 2 > before.len() || before.len() < 40 || corrected()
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

/// "Scratch that" and nothing else: take back the previous dictation.
pub fn is_undo(raw: &str) -> bool {
    const LEAD: [&str; 8] = ["actually", "no", "wait", "oh", "okay", "ok", "um", "uh"];
    let said = raw.trim_end_matches(|c| !is_word(c));
    // "scratch that" is the last 12 letters.
    let Some((at, _)) = said.char_indices().nth_back(11) else {
        return false;
    };
    let (lead, end) = said.split_at(at);
    // Before it, only these words, each followed by something other than a letter or digit.
    let alone = lead.is_empty() || lead.ends_with(|c| !is_word(c));
    let mut words = lead.split(|c| !is_word(c)).filter(|w| !w.is_empty());
    after(end, "scratch that") == Some("")
        && alone
        && words.all(|w| LEAD.iter().any(|l| after(w, l) == Some("")))
}

fn remove_fillers(text: &str) -> String {
    // "So, um, I" -> "So, I"; "Um, I think" -> "I think"; "I uh think" -> "I think"
    let mut out = text.to_string();
    // Neighbouring fillers share a separator, so repeat until nothing is left.
    loop {
        let next = replace(&out, |at| filler(&out, at));
        if next == out {
            break;
        }
        out = next;
    }
    let out = squeeze(out.trim_start_matches([' ', ',']), char::is_whitespace);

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

/// A filler word at `at`, with the space or comma before it and a comma or dots after it. It is
/// replaced by that space or comma.
fn filler(text: &str, at: usize) -> Option<(usize, String)> {
    let rest = &text[at..];
    let mut tries = Vec::new();
    if at == 0 {
        tries.push(0);
    }
    if let Some(c) = rest
        .chars()
        .next()
        .filter(|&c| c.is_whitespace() || c == ',')
    {
        tries.push(c.len_utf8());
    }
    tries.into_iter().find_map(|kept| {
        let word = rest[kept..].trim_start_matches(char::is_whitespace);
        let length = word.find(|c| !is_word(c)).unwrap_or(word.len());
        if !is_filler(&word[..length].to_ascii_lowercase()) {
            return None;
        }
        let tail = &word[length..];
        let tail = ["...", "…", ",", "."]
            .iter()
            .find_map(|p| tail.strip_prefix(p));
        let end = text.len() - tail.unwrap_or(&word[length..]).len();
        Some((end, rest[..kept].to_string()))
    })
}

/// "um", "uhh", "uhm", "erm", "hmm" and the like.
fn is_filler(word: &str) -> bool {
    let only = |text: &str, c| !text.is_empty() && text.chars().all(|x| x == c);
    let without = |c| word.trim_start_matches(c);
    let u = without('u');
    let h = without('h');
    u.len() < word.len() && (only(u, 'm') || only(u, 'h'))
        || word.strip_prefix("uh").is_some_and(|m| only(m, 'm'))
        || word.strip_prefix("er").is_some_and(|m| only(m, 'm'))
        || h.len() < word.len() && h.len() >= 2 && only(h, 'm')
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
    let mut out = String::new();
    let mut rest = text;
    while let Some((start, end, before, command)) = find_command(rest) {
        out.push_str(&rest[..start]);
        out.push_str(before.trim_end());
        rest = &rest[end..];
        match command {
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

/// The first command in the text: where it starts and ends, the punctuation and space before it,
/// and which one. It follows the start or punctuation, maybe after "actually," or the like, and
/// ends the text or comes before punctuation.
fn find_command(text: &str) -> Option<(usize, usize, &str, &'static str)> {
    const COMMANDS: [&str; 4] = ["new line", "newline", "new paragraph", "scratch that"];
    const LEAD: [&str; 5] = ["actually", "no", "wait", "oh", "okay"];
    let punctuation = |c: char| ".,!?;:".contains(c);
    // Where it may start, and where the punctuation and space before it end.
    let starts = text.char_indices().flat_map(|(at, c)| {
        let start = (at == 0).then_some((0, 0));
        let mark = punctuation(c).then(|| {
            let spaces = text[at + 1..].trim_start_matches(char::is_whitespace);
            (at, text.len() - spaces.len())
        });
        start.into_iter().chain(mark)
    });
    for (start, lead) in starts {
        let mut at = lead;
        'lead: loop {
            for word in LEAD {
                let Some(rest) = after(&text[at..], word) else {
                    continue;
                };
                let rest = rest.strip_prefix(',').unwrap_or(rest);
                let next = rest.trim_start_matches(char::is_whitespace);
                if next.len() < rest.len() {
                    at = text.len() - next.len();
                    continue 'lead;
                }
            }
            break;
        }
        for command in COMMANDS {
            let Some(rest) = after(&text[at..], command) else {
                continue;
            };
            let end = match rest.strip_prefix(punctuation) {
                Some(rest) => text.len() - rest.trim_start_matches(char::is_whitespace).len(),
                None if rest.is_empty() => text.len(),
                None => continue,
            };
            return Some((start, end, &text[start..lead], command));
        }
    }
    None
}

fn replace_word(text: &str, from: &str, to: &str) -> String {
    let from = from.trim();
    if from.is_empty() {
        return text.to_string();
    }
    // A word edge only means something next to a letter or digit ("C++" ends in none).
    let edges = [from.chars().next(), from.chars().next_back()]
        .map(|c| c.is_some_and(|c| c.is_alphanumeric()));
    replace(text, |at| {
        Some((phrase_at(text, at, from, edges)?, to.to_string()))
    })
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

    #[track_caller]
    fn check(raw: &str, want: &str) {
        assert_eq!(clean(raw, "en", &cfg(), |_| None), want, "from {raw:?}");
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
    fn edits_that_lose_text_are_rejected() {
        let long = "The quarterly report covers sales, hiring and the new office in Lisbon.";
        let edit = |text: &str, reply: &str| clean(text, "en", &cfg(), |_| Some(reply.into()));
        assert_eq!(edit(long, "Report."), long);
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
