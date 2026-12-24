//! Case folding and word extraction for trigger matching.

/// Lowercase plus every full case folding that yields an ASCII letter, and the final sigma.
/// Triggers are ASCII, so the remaining Unicode foldings cannot change a match.
pub fn casefold(text: &str) -> String {
    let mut output = String::with_capacity(text.len());
    for ch in text.chars() {
        output.push_str(match ch {
            '\u{df}' | '\u{1e9e}' => "ss",
            '\u{149}' => "\u{2bc}n",
            '\u{17f}' => "s",
            '\u{1f0}' => "j\u{30c}",
            '\u{3c2}' => "\u{3c3}",
            '\u{1e96}' => "h\u{331}",
            '\u{1e97}' => "t\u{308}",
            '\u{1e98}' => "w\u{30a}",
            '\u{1e99}' => "y\u{30a}",
            '\u{1e9a}' => "a\u{2be}",
            '\u{fb00}' => "ff",
            '\u{fb01}' => "fi",
            '\u{fb02}' => "fl",
            '\u{fb03}' => "ffi",
            '\u{fb04}' => "ffl",
            '\u{fb05}' | '\u{fb06}' => "st",
            _ => {
                output.extend(ch.to_lowercase());
                continue;
            }
        });
    }
    output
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
    while let Some(start) = rest.find(char::is_alphanumeric) {
        rest = &rest[start..];
        let latin = rest.starts_with(is_latin);
        let mut end = rest
            .find(|ch: char| !ch.is_alphanumeric() || is_latin(ch) != latin)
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
