//! Small command-line parser: `--name value`, `--name=value`, flags, `--` and positionals.

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Failure {
    /// The command line is wrong. Exit status 2.
    Usage(String),
    /// The command was understood and did not succeed. Exit status 1.
    Runtime(String),
}

impl From<String> for Failure {
    fn from(message: String) -> Self {
        Self::Runtime(message)
    }
}

pub fn usage(message: impl Into<String>) -> Failure {
    Failure::Usage(message.into())
}

#[derive(Debug, Default)]
pub struct Args {
    pub positionals: Vec<String>,
    values: Vec<(String, String)>,
    flags: Vec<String>,
}

impl Args {
    pub fn parse(raw: &[String], values: &[&str], flags: &[&str]) -> Result<Self, Failure> {
        let mut parsed = Self::default();
        let mut rest = raw.iter();
        while let Some(item) = rest.next() {
            if item == "--" {
                parsed.positionals.extend(rest.by_ref().cloned());
                break;
            }
            let option = item.strip_prefix("--").unwrap_or("");
            let (name, inline) = match option.split_once('=') {
                Some((name, value)) => (name, Some(value.to_owned())),
                None => (option, None),
            };
            if values.contains(&name) {
                let value = inline
                    .or_else(|| rest.next().filter(|next| !next.starts_with("--")).cloned())
                    .ok_or_else(|| usage(format!("--{name} needs a value")))?;
                parsed.values.push((name.to_owned(), value));
            } else if flags.contains(&name) && inline.is_none() {
                parsed.flags.push(name.to_owned());
            } else if item.len() > 1 && item.starts_with('-') && !item.contains(' ') {
                return Err(usage(format!("unknown option {item}")));
            } else {
                // A sentence such as "-O2 breaks the build" is a task, not an option.
                parsed.positionals.push(item.clone());
            }
        }
        Ok(parsed)
    }

    pub fn has(&self, flag: &str) -> bool {
        self.flags.iter().any(|name| name == flag)
    }

    pub fn all(&self, name: &str) -> Vec<String> {
        self.values
            .iter()
            .filter(|(key, _)| key == name)
            .map(|(_, value)| value.clone())
            .collect()
    }

    pub fn last(&self, name: &str) -> Option<&str> {
        self.values
            .iter()
            .rfind(|(key, _)| key == name)
            .map(|(_, value)| value.as_str())
    }

    pub fn positive(&self, name: &str, default: usize) -> Result<usize, Failure> {
        let Some(value) = self.last(name) else {
            return Ok(default);
        };
        match value.parse() {
            Ok(number) if number > 0 => Ok(number),
            _ => Err(usage(format!(
                "--{name} needs a positive whole number, got {value:?}"
            ))),
        }
    }

    pub fn at_most(&self, count: usize) -> Result<(), Failure> {
        match self.positionals.get(count) {
            Some(extra) => Err(usage(format!("unexpected argument {extra:?}"))),
            None => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Args, Failure};

    fn parse(raw: &[&str]) -> Result<Args, Failure> {
        let raw: Vec<String> = raw.iter().map(|item| (*item).to_owned()).collect();
        Args::parse(&raw, &["skill", "limit"], &["json"])
    }

    #[test]
    fn accepts_both_value_forms_repeats_and_the_separator() {
        let args = parse(&["--skill", "a", "task", "--skill=b", "--json"]).unwrap();
        assert_eq!(args.all("skill"), ["a", "b"]);
        assert_eq!(args.last("skill"), Some("b"));
        assert_eq!(args.positionals, ["task"]);
        assert!(args.has("json"));
        assert_eq!(args.positive("limit", 3), Ok(3));

        let args = parse(&["--", "--json", "--skill"]).unwrap();
        assert_eq!(args.positionals, ["--json", "--skill"]);
        assert!(!args.has("json"));
        assert_eq!(
            parse(&["-O2 breaks the build"]).unwrap().positionals,
            ["-O2 breaks the build"]
        );
    }

    #[test]
    fn rejects_unknown_options_and_missing_or_unusable_values() {
        for raw in [
            &["--unknown"][..],
            &["-x"],
            &["--json=yes"],
            &["--skill"],
            &["--skill", "--json"],
        ] {
            assert!(matches!(parse(raw), Err(Failure::Usage(_))), "{raw:?}");
        }
        for limit in ["0", "-1", "many", "1.5"] {
            let args = parse(&["--limit", limit]).unwrap();
            assert!(args.positive("limit", 3).is_err(), "accepted {limit}");
        }
        assert!(parse(&["one", "two"]).unwrap().at_most(1).is_err());
    }
}
