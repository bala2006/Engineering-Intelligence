//! Case folding and word extraction for trigger matching.

use std::collections::HashMap;
use std::sync::LazyLock;

#[derive(Default)]
struct Unicode {
    ranges: Vec<(u32, u32)>,
    folds: HashMap<char, &'static str>,
}

static TABLE: LazyLock<Unicode> = LazyLock::new(|| {
    let mut table = Unicode::default();
    for line in include_str!("words.txt").lines().skip(1) {
        let mut parts = line.split(' ');
        let kind = parts.next().unwrap();
        let start = parts.next().unwrap().parse().unwrap();
        let value = parts.next().unwrap();
        match kind {
            "R" => table.ranges.push((start, value.parse().unwrap())),
            "F" => {
                table.folds.insert(char::from_u32(start).unwrap(), value);
            }
            _ => panic!("invalid Unicode snapshot"),
        }
    }
    table
});

pub fn casefold(text: &str) -> String {
    if text.is_ascii() {
        return text.to_ascii_lowercase();
    }
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        if let Some(fold) = TABLE.folds.get(&ch) {
            out.push_str(fold)
        } else {
            out.push(ch)
        }
    }
    out
}

fn alphanumeric(ch: char) -> bool {
    if ch.is_ascii() {
        return ch.is_ascii_alphanumeric();
    }
    let n = ch as u32;
    let i = TABLE.ranges.partition_point(|&(_, end)| end <= n);
    TABLE.ranges.get(i).is_some_and(|&(start, _)| start <= n)
}

/// Accented Latin letters belong to the word around them.
fn is_latin(ch: char) -> bool {
    ch < '\u{370}' || ('\u{1e00}'..='\u{1eff}').contains(&ch)
}

/// Runs of letters and digits, keeping the suffix of names such as C++ and C#.
///
/// Latin and other scripts never share a word, because many languages put no space around an
/// English term. A Chinese sentence that mentions git should still match it.
pub fn words(text: &str) -> Vec<String> {
    let folded = casefold(text);
    let mut result = Vec::new();
    let mut rest = folded.as_str();
    while let Some(start) = rest.find(alphanumeric) {
        rest = &rest[start..];
        let latin = rest.starts_with(is_latin);
        let mut end = rest
            // Keep attached non-Latin alphabetic signs (e.g. Devanagari vowel signs).
            // They cannot start a word or absorb an adjacent Latin trigger.
            .find(|ch: char| {
                is_latin(ch) != latin || !(alphanumeric(ch) || (!latin && ch.is_alphabetic()))
            })
            .unwrap_or(rest.len());
        if rest[end..].starts_with("++") {
            end += 2;
        } else if rest[end..].starts_with('#') {
            end += 1;
        }
        result.push(rest[..end].to_owned());
        rest = &rest[end..];
    }
    result
}

#[cfg(test)]
mod tests {
    use super::{casefold, words};

    #[test]
    fn folds_letters_that_lowercase_alone_would_miss() {
        assert_eq!(
            casefold("STRASSE stra\u{df}e \u{1e9e} \u{3a3}\u{3c2} \u{17f} e\u{fb03}cient \u{212a}"),
            "strasse strasse ss \u{3c3}\u{3c3} s efficient k"
        );
    }

    #[test]
    fn splits_words_and_keeps_language_suffixes() {
        assert_eq!(
            words("C++/C# async_state, swap-chain x+y ++ 3.14"),
            [
                "c++", "c#", "async", "state", "swap", "chain", "x", "y", "3", "14"
            ]
        );
        assert!(words(" -- ").is_empty());
    }

    #[test]
    fn separates_scripts_but_not_accented_letters() {
        assert_eq!(
            words("\u{4fee}\u{590d}git\u{51b2}\u{7a81} \u{926}\u{940}sync"),
            [
                "\u{4fee}\u{590d}",
                "git",
                "\u{51b2}\u{7a81}",
                "\u{926}\u{940}",
                "sync"
            ]
        );
        assert_eq!(words("r\u{e9}sum\u{e9}s"), ["r\u{e9}sum\u{e9}s"]);
    }
}

#[test]
fn unicode_15_snapshot_matches_all_scalar_values() {
    // Independent Unicode 15 baseline: one alnum byte, UTF-8 full fold and NUL per scalar.
    let mut bytes = Vec::new();
    for ch in (0..=0x10ffff).filter_map(char::from_u32) {
        bytes.push(alphanumeric(ch) as u8);
        bytes.extend(casefold(&ch.to_string()).bytes());
        bytes.push(0);
    }
    assert_eq!(
        crate::sha256::hex(&bytes),
        "ce648fb115d94548ae7d2072555bd762f57103e15e749815d798c5d2c335f20d"
    );
}
