//! Writes spoken numbers the way they are written, going by the words around them: "at three thirty
//! p.m." becomes "at 3:30 PM", "page five" becomes "page 5", but "one of them" stays. English only.
//!
//! The small language models cannot be trusted with this: they mix up numbers that follow each
//! other. As usual in print, numbers below ten stay words unless something calls for digits.
//! Whatever is not clear stays as it was heard.

use std::ops::Range;

const SMALL: [&str; 20] = [
    "zero",
    "one",
    "two",
    "three",
    "four",
    "five",
    "six",
    "seven",
    "eight",
    "nine",
    "ten",
    "eleven",
    "twelve",
    "thirteen",
    "fourteen",
    "fifteen",
    "sixteen",
    "seventeen",
    "eighteen",
    "nineteen",
];
const TENS: [&str; 8] = [
    "twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety",
];
const SCALES: [(&str, u64); 3] = [
    ("billion", 1_000_000_000),
    ("million", 1_000_000),
    ("thousand", 1000),
];
const ORDINALS: [&str; 20] = [
    "first",
    "second",
    "third",
    "fourth",
    "fifth",
    "sixth",
    "seventh",
    "eighth",
    "ninth",
    "tenth",
    "eleventh",
    "twelfth",
    "thirteenth",
    "fourteenth",
    "fifteenth",
    "sixteenth",
    "seventeenth",
    "eighteenth",
    "nineteenth",
    "twentieth",
];
const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];
const DAYS: [&str; 7] = [
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
    "Sunday",
];
/// After these, even a small number has digits.
const UNITS: [&str; 34] = [
    "milliseconds",
    "seconds",
    "minutes",
    "hours",
    "millimeters",
    "centimeters",
    "meters",
    "kilometers",
    "inches",
    "feet",
    "yards",
    "miles",
    "acres",
    "milligrams",
    "grams",
    "kilograms",
    "kilos",
    "tons",
    "ounces",
    "pounds",
    "milliliters",
    "liters",
    "gallons",
    "degrees",
    "volts",
    "watts",
    "kilobytes",
    "megabytes",
    "gigabytes",
    "terabytes",
    "pixels",
    "gigs",
    "megs",
    "mph",
];
const LABELS: [&str; 21] = [
    "page",
    "pages",
    "chapter",
    "version",
    "step",
    "number",
    "room",
    "line",
    "section",
    "figure",
    "table",
    "option",
    "level",
    "gate",
    "apartment",
    "highway",
    "route",
    "exit",
    "flight",
    "code",
    "extension",
];
/// Before a time with minutes.
const AT: [&str; 11] = [
    "at", "by", "until", "till", "before", "after", "around", "about", "from", "since", "past",
];
/// Before a year.
const IN: [&str; 14] = [
    "in", "since", "by", "until", "till", "from", "of", "before", "after", "year", "during",
    "early", "late", "mid",
];

pub fn write(text: &str) -> String {
    let words = Words::new(text);
    let mut out = String::new();
    let (mut done, mut i) = (0, 0);
    while i < words.at.len() {
        let found = match words.is_range(i) {
            true => None,
            false => (words.date(i))
                .or_else(|| words.time(i))
                .or_else(|| words.digits(i))
                .or_else(|| {
                    words
                        .year(i, false)
                        .map(|(year, next)| words.until(year, next))
                })
                .or_else(|| words.amount(i)),
        };
        if let Some((new, next, end)) = found {
            // The speech model sometimes takes a time in a list of prices for a price.
            let before = &text[done..words.at[i].start];
            let is_time = new.contains(':');
            out.push_str(
                before
                    .strip_suffix('$')
                    .filter(|_| is_time)
                    .unwrap_or(before),
            );
            out.push_str(&new);
            (done, i) = (end, next);
        } else {
            // Never start in the middle of a row of numbers.
            let row = (i..).take_while(|&j| words.is_number(i, j)).count();
            i += row.max(1);
        }
    }
    out + &text[done..]
}

struct Words<'a> {
    text: &'a str,
    /// Where each word is, without the punctuation around it.
    at: Vec<Range<usize>>,
}

/// The new text, the first word after it, and where in the text to go on.
type Found = Option<(String, usize, usize)>;

fn find(list: &[&str], word: &str) -> Option<usize> {
    list.iter().position(|w| *w == word)
}

impl<'a> Words<'a> {
    fn new(text: &'a str) -> Self {
        let mut at = Vec::new();
        for part in text.split(|c: char| c.is_whitespace() || c == '-') {
            let word = part.trim_matches(|c: char| !c.is_alphanumeric());
            if !word.is_empty() {
                let start = word.as_ptr() as usize - text.as_ptr() as usize;
                at.push(start..start + word.len());
            }
        }
        Self { text, at }
    }

    fn until(&self, new: String, next: usize) -> (String, usize, usize) {
        (new, next, self.at[next - 1].end)
    }

    fn exact(&self, i: usize) -> &'a str {
        self.at.get(i).map_or("", |at| &self.text[at.clone()])
    }

    /// Word `i` in small letters, or nothing if there is punctuation between it and word `from`.
    fn word(&self, from: usize, i: usize) -> String {
        let joined =
            |j: usize| matches!(&self.text[self.at[j - 1].end..self.at[j].start], " " | "-");
        match i < self.at.len() && (from + 1..=i).all(joined) {
            true => self.exact(i).to_lowercase().replace('’', "'"),
            false => String::new(),
        }
    }

    /// The word that many before word `i`.
    fn before(&self, i: usize, by: usize) -> String {
        match i >= by && !self.word(i - by, i).is_empty() {
            true => self.word(i - by, i - by),
            false => String::new(),
        }
    }

    fn is_number(&self, from: usize, i: usize) -> bool {
        let word = self.word(from, i);
        find(&SMALL, &word).is_some()
            || find(&TENS, &word).is_some()
            || word == "hundred"
            || SCALES.iter().any(|s| s.0 == word)
    }

    /// The end of "two or three", which only makes sense as a whole.
    fn is_range(&self, i: usize) -> bool {
        i > 1 && self.is_number(i - 2, i - 2) && ["or", "to"].contains(&self.before(i, 1).as_str())
    }

    /// Whether word `i` joins two numbers, of which the first starts at `from`.
    fn joins(&self, from: usize, i: usize) -> bool {
        match self.word(from, i).as_str() {
            "to" | "or" => true,
            "and" => self.before(from, 1) == "between",
            _ => false,
        }
    }

    /// 0 to 99.
    fn small(&self, from: usize, i: usize) -> Option<(u64, usize)> {
        let word = self.word(from, i);
        if let Some(n) = find(&SMALL, &word) {
            return Some((n as u64, i + 1));
        }
        let tens = find(&TENS, &word)? as u64 * 10 + 20;
        Some(match find(&SMALL[..10], &self.word(from, i + 1)) {
            Some(n) if n > 0 => (tens + n as u64, i + 2),
            _ => (tens, i + 1),
        })
    }

    fn whole(&self, from: usize, start: usize) -> Option<(u64, usize)> {
        let (mut total, mut i, mut limit) = (0, start, u64::MAX);
        let is_scale = |i| self.is_number(from, i) && self.small(from, i).is_none();
        loop {
            let skip = (total > 0 && self.word(from, i) == "and") as usize;
            let first = match i == start && self.word(from, i) == "a" && is_scale(i + 1) {
                true => Some((1, i + 1)),
                false => self.small(from, i + skip),
            };
            let Some((mut n, mut next)) = first else {
                break;
            };
            if self.word(from, next) == "hundred" {
                (n, next) = (n * 100, next + 1);
                let skip = (self.word(from, next) == "and") as usize;
                if let Some((rest, end)) = self.small(from, next + skip) {
                    (n, next) = (n + rest, end);
                }
            }
            let word = self.word(from, next);
            let Some((_, scale)) = SCALES.iter().find(|s| s.0 == word && s.1 < limit) else {
                (total, i) = (total + n, next);
                break;
            };
            (total, i, limit) = (total + n * scale, next + 1, *scale);
        }
        // Two numbers in a row could be anything.
        (i > start && !self.is_number(from, i)).then_some((total, i))
    }

    /// Money, percentages, measures, decimals, and numbers from ten.
    fn amount(&self, from: usize) -> Found {
        let (n, mut i) = self.whole(from, from)?;
        let (mut first, mut last) = (String::new(), written(n));
        let mut large = n >= 10;
        if self.word(from, i) == "point" && !(n == 1 && self.before(from, 1) == "at") {
            let digit = |i| find(&SMALL[..10], &self.word(from, i));
            let digits: String = (i + 1..).map_while(digit).map(|d| d.to_string()).collect();
            if !digits.is_empty() {
                i += 1 + digits.len();
                last = format!("{last}.{digits}");
                large = true;
                let word = self.word(from, i);
                if SCALES.iter().any(|s| s.0 == word) {
                    last = format!("{last} {word}");
                    i += 1;
                }
            }
        } else if self.joins(from, i)
            && let Some((m, next)) = self.whole(from, i + 1)
        {
            // "One to two hundred" may start at one or at a hundred.
            if n < 10 && (100..1_000_000).contains(&m) {
                return None;
            }
            (first, last) = (last, written(m));
            first = format!("{first} {} ", self.word(from, i));
            (large, i) = (large || m >= 10, next);
        }
        let unit = self.word(from, i);
        // "A hundred" and "half a million" are fine as they are.
        let vague = self.word(from, from) == "a" && i == from + 2;
        if vague && (self.before(from, 1) == "half" || !unit.starts_with("dollar")) {
            return None;
        }
        if let Some(day) = find(&ORDINALS[..9], &unit)
            && n >= 20
            && n % 10 == 0
        {
            return Some(self.until(ordinal(n + day as u64 + 1), i + 1));
        }
        if find(&ORDINALS, &unit).is_some() && unit != "second" {
            return None;
        }
        let new = match unit.as_str() {
            "percent" => format!("{first}{last}%"),
            "dollar" | "dollars" => {
                let mut new = format!("${last}");
                if !first.is_empty() {
                    new = format!("${first}{new}");
                }
                let skip = (self.word(from, i + 1) == "and") as usize;
                if let Some((cents, end)) = self.small(from, i + 1 + skip)
                    && ["cent", "cents"].contains(&self.word(from, end).as_str())
                {
                    return Some(self.until(format!("{new}.{cents:02}"), end + 1));
                }
                new
            }
            _ => {
                let measured = n != 1 && find(&UNITS, &unit).is_some();
                let labelled = find(&LABELS, &self.before(from, 1)).is_some();
                let new = (large || measured || labelled).then(|| first + &last)?;
                return Some(self.until(new, i));
            }
        };
        Some(self.until(new, i + 1))
    }

    /// Digits one by one: a phone number, a code, "room two oh four".
    fn digits(&self, from: usize) -> Found {
        let digit = |i| match self.word(from, i).as_str() {
            "oh" if i > from => Some(0),
            word => find(&SMALL[..10], word),
        };
        let all: String = (from..).map_while(digit).map(|d| d.to_string()).collect();
        let next = from + all.len();
        let labelled = find(&LABELS, &self.before(from, 1)).is_some();
        if all.len() < if labelled { 2 } else { 4 } || self.is_number(from, next) {
            return None;
        }
        let new = match all.len() {
            7 => format!("{}-{}", &all[..3], &all[3..]),
            10 => format!("{}-{}-{}", &all[..3], &all[3..6], &all[6..]),
            _ => all,
        };
        Some(self.until(new, next))
    }

    /// "Nineteen ninety four", "two thousand ten". `known` is for a place where a year is expected.
    fn year(&self, from: usize, known: bool) -> Option<(String, usize)> {
        let before = self.before(from, 1);
        let is_month = from > 0 && !before.is_empty() && MONTHS.contains(&self.exact(from - 1));
        if !known && !is_month && find(&IN, &before).is_none() {
            return None;
        }
        let word = self.word(from, from);
        let (year, next) = if let Some(century) = find(&["eighteen", "nineteen", "twenty"], &word) {
            let oh = (self.word(from, from + 1) == "oh") as usize;
            let (rest, next) = self.small(from, from + 1 + oh)?;
            if (rest < 10) != (oh == 1) {
                return None;
            }
            (1800 + century as u64 * 100 + rest, next)
        } else {
            self.whole(from, from)
                .filter(|(n, _)| (2001..2100).contains(n))?
        };
        (!self.is_number(from, next)).then(|| (year.to_string(), next))
    }

    /// A time without a.m. or p.m., and whether it is one like "half past two".
    fn clock(&self, from: usize, i: usize) -> Option<(String, usize, bool)> {
        let hour = |i| find(&SMALL[..13], &self.word(from, i)).filter(|h| *h > 0);
        let word = self.word(from, i);
        if word.starts_with(|c: char| c.is_ascii_digit()) {
            let (hour, minute) = word.split_once(':').unwrap_or((&word, "00"));
            let fits = |s: &str, max| s.len() < 3 && s.parse::<u8>().is_ok_and(|n| n < max);
            let fits = fits(hour, 24) && minute.len() == 2 && fits(minute, 60);
            return fits.then_some((word, i + 1, false));
        }
        if let Some(hour) = hour(i) {
            let oh = ["oh", "o"].contains(&self.word(from, i + 1).as_str()) as usize;
            return Some(match self.small(from, i + 1 + oh) {
                Some((minute, next)) if minute < 60 && (minute < 10) == (oh == 1) => {
                    (format!("{hour}:{minute:02}"), next, false)
                }
                _ => (hour.to_string(), i + 1, false),
            });
        }
        let i = i + (word == "a") as usize;
        let hour = hour(i + 2)?;
        let time = match (self.word(from, i).as_str(), self.word(from, i + 1).as_str()) {
            ("half", "past") => format!("{hour}:30"),
            ("quarter", "past" | "after") => format!("{hour}:15"),
            // A quarter to twelve p.m. could be either half of the day.
            ("quarter", "to") if hour < 12 => format!("{}:45", (hour + 10) % 12 + 1),
            _ => return None,
        };
        Some((time, i + 3, true))
    }

    fn time(&self, from: usize) -> Found {
        let is_half = |i| ["a.m", "am", "p.m", "pm"].contains(&self.word(from, i).as_str());
        let is_clock = |i| self.word(from, i) == "o'clock";
        let (mut time, mut i, past) = self.clock(from, from)?;
        if self.joins(from, i)
            && let Some((end, next, _)) = self.clock(from, i + 1)
            && (is_half(next) || is_clock(next) || time.contains(':') && end.contains(':'))
        {
            time = format!("{time} {} {end}", self.word(from, i));
            i = next;
        }
        let clock = is_clock(i);
        if is_half(i + clock as usize) {
            i += clock as usize;
            // "Which one am I?"
            if self.word(from, i) == "am" && time == "1" && !clock {
                return None;
            }
            let half = self.word(from, i)[..1].to_uppercase();
            let end = self.at[i].end + self.is_short(from, i) as usize;
            return Some((format!("{time} {half}M"), i + 1, end));
        }
        if past {
            return None;
        }
        if clock {
            return Some(self.until(format!("{time} o'clock"), i + 1));
        }
        if self.exact(from).contains(':') {
            return Some(self.until(time, i));
        }
        if self.is_number(from, i) || !self.is_number(from, from) {
            return None;
        }
        // Nothing says that it is a time, except for the words around it.
        let next = self.word(from, i);
        let part = match (next.as_str(), self.word(from, i + 1).as_str()) {
            ("in", "the") => {
                ["morning", "afternoon", "evening"].contains(&self.word(from, i + 2).as_str())
            }
            ("at", "night") | ("tonight" | "tomorrow" | "today" | "sharp", _) => true,
            _ => false,
        };
        let mut cue = self.before(from, 1);
        if time.contains(':') {
            // Not "at one twenty three Main Street".
            let named = !next.is_empty() && self.exact(i).starts_with(char::is_uppercase);
            let named = named && !DAYS.contains(&self.exact(i)) && self.exact(i) != "I";
            return (part || find(&AT, &cue).is_some() && !named).then(|| self.until(time, i));
        }
        if ["about", "around"].contains(&cue.as_str()) {
            cue = self.before(from, 2);
        }
        let ends = next.is_empty() || next == "on";
        let fits = cue == "at" && (part || ends && time != "1");
        fits.then(|| self.until(time, i))
    }

    /// Whether the dot after "p.m" only belongs to that, and does not end the sentence too.
    fn is_short(&self, from: usize, i: usize) -> bool {
        let Some(rest) = self.text[self.at[i].end..].strip_prefix('.') else {
            return false;
        };
        if rest.trim().is_empty() {
            return from == 0;
        }
        let next = self.exact(i + 1);
        !rest.starts_with(char::is_whitespace)
            || !next.starts_with(char::is_uppercase)
            || DAYS.contains(&next)
            || MONTHS.contains(&next)
            || next != "I" && !next.chars().any(char::is_lowercase)
    }

    fn date(&self, from: usize) -> Found {
        let day = |i| {
            let find = |i| find(&ORDINALS, &self.word(from, i)).map(|d| d as u64 + 1);
            match self.word(from, i).as_str() {
                "twenty" => find(i + 1).filter(|d| *d < 10).map(|d| (d + 20, i + 2)),
                "thirty" => find(i + 1).filter(|d| *d == 1).map(|d| (d + 30, i + 2)),
                "thirtieth" => Some((30, i + 1)),
                _ => find(i).map(|d| (d, i + 1)),
            }
        };
        if let Some((n, next)) = day(from) {
            let of = self.word(from, next) == "of" && MONTHS.contains(&self.exact(next + 1));
            return of.then(|| self.until(ordinal(n), next));
        }
        let month = self.exact(from);
        if !MONTHS.contains(&month) {
            return None;
        }
        let (day, next) = match day(from + 1) {
            Some((n, next)) => (ordinal(n), next),
            // "May two of us come?"
            None if month == "May" => return None,
            None => {
                let (n, next) = self.whole(from, from + 1)?;
                (1..32).contains(&n).then(|| (n.to_string(), next))?
            }
        };
        let new = format!("{month} {day}");
        let gap = self
            .at
            .get(next)
            .map_or("", |at| &self.text[self.at[next - 1].end..at.start]);
        match self.year(next, true).filter(|_| gap == " " || gap == ", ") {
            Some((year, next)) => Some(self.until(format!("{new}, {year}"), next)),
            None => Some(self.until(new, next)),
        }
    }
}

fn ordinal(n: u64) -> String {
    let ending = match (n % 100, n % 10) {
        (11..=13, _) => "th",
        (_, 1) => "st",
        (_, 2) => "nd",
        (_, 3) => "rd",
        _ => "th",
    };
    format!("{n}{ending}")
}

fn written(n: u64) -> String {
    if let Some((name, scale)) = SCALES[..2].iter().find(|s| n > 0 && n % s.1 == 0) {
        return format!("{} {name}", n / scale);
    }
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    out
}

#[cfg(test)]
#[test]
fn spoken_numbers() {
    let cases = "\
Going to the store at about eight o'clock.|Going to the store at about 8 o'clock.
Make that two o'clock p.m.|Make that 2 PM.
Three thirty p.m.|3:30 PM
From ten a.m. to eight oh five p.m., okay?|From 10 AM to 8:05 PM, okay?
At 3 p.m. Then at five p.m. Monday.|At 3 PM. Then at 5 PM Monday.
Open from two to four thirty p.m.|Open from 2 to 4:30 PM.
Half past two p.m. or a quarter to one p.m., you choose.|2:30 PM or 12:45 PM, you choose.
Wake me at six forty-five, or at seven tomorrow.|Wake me at 6:45, or at 7 tomorrow.
$1,200, $1,300, $6:48 a.m.|$1,200, $1,300, 6:48 AM.
Twelve hundred dollars, six forty eight a.m.|$1,200, 6:48 AM.
Nineteen dollars and ninety nine cents.|$19.99.
Two to three million dollars, a hundred dollars.|$2 to $3 million, $100.
Three point five percent of a hundred and fifty people.|3.5% of 150 people.
Wait five to ten minutes, then two hours.|Wait 5 to 10 minutes, then 2 hours.
Page five of version two point one.|Page 5 of version 2.1.
Born June twenty first nineteen ninety four, moved in twenty ten.|Born June 21st, 1994, moved in 2010.
The fifth of March, the twenty first century.|The 5th of March, the 21st century.
Call five five five one two three four.|Call 555-1234.
Take highway one oh one at six forty five or seven fifteen.|Take highway 101 at 6:45 or 7:15.
We need twenty-five chairs and two tables.|We need 25 chairs and two tables.";
    for case in cases.lines() {
        let (said, want) = case.split_once('|').unwrap();
        assert_eq!(write(said), want);
    }
    // What is not clear, or common in words.
    for same in [
        "One of them has two kids. Which one am I?",
        "At one point it was one to two hundred people.",
        "May two of us come? It may first take a second.",
        "Half a million people, a hundred thanks, at half past nine, on the 5th.",
        "Twelve hundred thirteen hundred, twenty four seven, one on one.",
        "I live at one twenty three Main Street.",
    ] {
        assert_eq!(write(same), same);
    }
}
