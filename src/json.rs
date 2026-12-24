//! JSON reader and writer. Objects keep their order, numbers keep their source text.

use std::fmt::Write as _;

const MAX_INPUT_BYTES: usize = 32 * 1024 * 1024;
const MAX_DEPTH: usize = 128;

#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Null,
    Bool(bool),
    Number(String),
    String(String),
    Array(Vec<Value>),
    Object(Vec<(String, Value)>),
}

impl Value {
    pub fn get(&self, key: &str) -> Option<&Value> {
        match self {
            Self::Object(entries) => entries
                .iter()
                .find(|(name, _)| name == key)
                .map(|(_, value)| value),
            _ => None,
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            Self::String(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_array(&self) -> Option<&[Value]> {
        match self {
            Self::Array(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_object(&self) -> Option<&[(String, Value)]> {
        match self {
            Self::Object(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_i64(&self) -> Option<i64> {
        match self {
            Self::Number(value) => value.parse().ok(),
            _ => None,
        }
    }

    pub fn as_f64(&self) -> Option<f64> {
        match self {
            Self::Number(value) => value.parse().ok(),
            _ => None,
        }
    }

    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Self::Bool(value) => Some(*value),
            _ => None,
        }
    }
}

impl From<bool> for Value {
    fn from(value: bool) -> Self {
        Self::Bool(value)
    }
}

impl From<usize> for Value {
    fn from(value: usize) -> Self {
        Self::Number(value.to_string())
    }
}

impl From<i64> for Value {
    fn from(value: i64) -> Self {
        Self::Number(value.to_string())
    }
}

impl From<f64> for Value {
    fn from(value: f64) -> Self {
        if value.is_finite() {
            Self::Number(value.to_string())
        } else {
            Self::Null
        }
    }
}

impl From<&str> for Value {
    fn from(value: &str) -> Self {
        Self::String(value.to_owned())
    }
}

impl From<&String> for Value {
    fn from(value: &String) -> Self {
        Self::String(value.clone())
    }
}

impl From<&[String]> for Value {
    fn from(values: &[String]) -> Self {
        values.iter().collect()
    }
}

impl<T: Into<Value>> From<Option<T>> for Value {
    fn from(value: Option<T>) -> Self {
        value.map_or(Self::Null, Into::into)
    }
}

impl<T: Into<Value>> FromIterator<T> for Value {
    fn from_iter<I: IntoIterator<Item = T>>(values: I) -> Self {
        Self::Array(values.into_iter().map(Into::into).collect())
    }
}

pub fn object<const N: usize>(entries: [(&str, Value); N]) -> Value {
    let own = |(key, value): (&str, Value)| (key.to_owned(), value);
    Value::Object(entries.into_iter().map(own).collect())
}

pub fn parse(input: &str) -> Result<Value, String> {
    if input.len() > MAX_INPUT_BYTES {
        return Err("JSON input exceeds the 32 MiB limit".into());
    }
    let mut parser = Parser { input, offset: 0 };
    parser.whitespace();
    let value = parser.value(0)?;
    parser.whitespace();
    if parser.offset != input.len() {
        return Err(parser.error("trailing characters"));
    }
    Ok(value)
}

pub fn stringify(value: &Value) -> String {
    let mut output = String::new();
    write_value(value, &mut output, None, 0);
    output
}

pub fn pretty(value: &Value) -> String {
    let mut output = String::new();
    write_value(value, &mut output, Some(2), 0);
    output
}

fn write_value(value: &Value, out: &mut String, indent: Option<usize>, depth: usize) {
    match value {
        Value::Null => out.push_str("null"),
        Value::Bool(value) => out.push_str(if *value { "true" } else { "false" }),
        Value::Number(value) => out.push_str(value),
        Value::String(value) => write_string(value, out),
        Value::Array(values) => {
            out.push('[');
            for (index, item) in values.iter().enumerate() {
                if index > 0 {
                    out.push(',');
                }
                newline_indent(out, indent, depth + 1);
                write_value(item, out, indent, depth + 1);
            }
            if !values.is_empty() {
                newline_indent(out, indent, depth);
            }
            out.push(']');
        }
        Value::Object(entries) => {
            out.push('{');
            for (index, (key, value)) in entries.iter().enumerate() {
                if index > 0 {
                    out.push(',');
                }
                newline_indent(out, indent, depth + 1);
                write_string(key, out);
                out.push(':');
                if indent.is_some() {
                    out.push(' ');
                }
                write_value(value, out, indent, depth + 1);
            }
            if !entries.is_empty() {
                newline_indent(out, indent, depth);
            }
            out.push('}');
        }
    }
}

fn newline_indent(out: &mut String, indent: Option<usize>, depth: usize) {
    if let Some(width) = indent {
        out.push('\n');
        for _ in 0..width * depth {
            out.push(' ');
        }
    }
}

fn write_string(value: &str, out: &mut String) {
    out.push('"');
    for ch in value.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\u{08}' => out.push_str("\\b"),
            '\u{0c}' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            ch if ch < ' ' => write!(out, "\\u{:04x}", ch as u32).expect("string write"),
            ch => out.push(ch),
        }
    }
    out.push('"');
}

struct Parser<'a> {
    input: &'a str,
    offset: usize,
}

impl Parser<'_> {
    fn error(&self, message: &str) -> String {
        format!("invalid JSON at byte {}: {message}", self.offset)
    }

    fn whitespace(&mut self) {
        while let Some(byte) = self.input.as_bytes().get(self.offset) {
            if matches!(byte, b' ' | b'\n' | b'\r' | b'\t') {
                self.offset += 1;
            } else {
                break;
            }
        }
    }

    fn value(&mut self, depth: usize) -> Result<Value, String> {
        if depth > MAX_DEPTH {
            return Err(self.error("nesting exceeds 128 levels"));
        }
        self.whitespace();
        match self.input.as_bytes().get(self.offset).copied() {
            Some(b'n') => {
                self.keyword("null")?;
                Ok(Value::Null)
            }
            Some(b't') => {
                self.keyword("true")?;
                Ok(Value::Bool(true))
            }
            Some(b'f') => {
                self.keyword("false")?;
                Ok(Value::Bool(false))
            }
            Some(b'"') => self.string().map(Value::String),
            Some(b'[') => self.array(depth + 1),
            Some(b'{') => self.object(depth + 1),
            Some(b'-' | b'0'..=b'9') => self.number().map(Value::Number),
            Some(_) => Err(self.error("unexpected token")),
            None => Err(self.error("unexpected end of input")),
        }
    }

    fn keyword(&mut self, expected: &str) -> Result<(), String> {
        if self.input[self.offset..].starts_with(expected) {
            self.offset += expected.len();
            Ok(())
        } else {
            Err(self.error("invalid literal"))
        }
    }

    fn string(&mut self) -> Result<String, String> {
        self.offset += 1;
        let mut output = String::new();
        loop {
            let Some(ch) = self.input[self.offset..].chars().next() else {
                return Err(self.error("unterminated string"));
            };
            self.offset += ch.len_utf8();
            match ch {
                '"' => return Ok(output),
                '\\' => {
                    let Some(escape) = self.input.as_bytes().get(self.offset).copied() else {
                        return Err(self.error("incomplete escape"));
                    };
                    self.offset += 1;
                    match escape {
                        b'"' => output.push('"'),
                        b'\\' => output.push('\\'),
                        b'/' => output.push('/'),
                        b'b' => output.push('\u{08}'),
                        b'f' => output.push('\u{0c}'),
                        b'n' => output.push('\n'),
                        b'r' => output.push('\r'),
                        b't' => output.push('\t'),
                        b'u' => output.push(self.unicode_escape()?),
                        _ => return Err(self.error("invalid escape")),
                    }
                }
                ch if ch < ' ' => return Err(self.error("unescaped control character")),
                ch => output.push(ch),
            }
        }
    }

    fn unicode_escape(&mut self) -> Result<char, String> {
        let first = self.hex_quad()?;
        let scalar = if (0xd800..=0xdbff).contains(&first) {
            if !self.input[self.offset..].starts_with("\\u") {
                return Err(self.error("high surrogate without low surrogate"));
            }
            self.offset += 2;
            let second = self.hex_quad()?;
            if !(0xdc00..=0xdfff).contains(&second) {
                return Err(self.error("invalid low surrogate"));
            }
            0x10000 + ((first - 0xd800) << 10) + (second - 0xdc00)
        } else if (0xdc00..=0xdfff).contains(&first) {
            return Err(self.error("unexpected low surrogate"));
        } else {
            first
        };
        char::from_u32(scalar).ok_or_else(|| self.error("invalid Unicode scalar"))
    }

    fn hex_quad(&mut self) -> Result<u32, String> {
        if self.offset + 4 > self.input.len() {
            return Err(self.error("incomplete Unicode escape"));
        }
        let mut value = 0;
        for byte in &self.input.as_bytes()[self.offset..self.offset + 4] {
            value = value * 16
                + match byte {
                    b'0'..=b'9' => (byte - b'0') as u32,
                    b'a'..=b'f' => (byte - b'a' + 10) as u32,
                    b'A'..=b'F' => (byte - b'A' + 10) as u32,
                    _ => return Err(self.error("invalid Unicode escape")),
                };
        }
        self.offset += 4;
        Ok(value)
    }

    fn number(&mut self) -> Result<String, String> {
        let start = self.offset;
        let bytes = self.input.as_bytes();
        if bytes.get(self.offset) == Some(&b'-') {
            self.offset += 1;
        }
        match bytes.get(self.offset) {
            Some(b'0') => self.offset += 1,
            Some(b'1'..=b'9') => {
                self.offset += 1;
                while matches!(bytes.get(self.offset), Some(b'0'..=b'9')) {
                    self.offset += 1;
                }
            }
            _ => return Err(self.error("invalid number")),
        }
        if bytes.get(self.offset) == Some(&b'.') {
            self.offset += 1;
            let fraction_start = self.offset;
            while matches!(bytes.get(self.offset), Some(b'0'..=b'9')) {
                self.offset += 1;
            }
            if self.offset == fraction_start {
                return Err(self.error("invalid fraction"));
            }
        }
        if matches!(bytes.get(self.offset), Some(b'e' | b'E')) {
            self.offset += 1;
            if matches!(bytes.get(self.offset), Some(b'+' | b'-')) {
                self.offset += 1;
            }
            let exponent_start = self.offset;
            while matches!(bytes.get(self.offset), Some(b'0'..=b'9')) {
                self.offset += 1;
            }
            if self.offset == exponent_start {
                return Err(self.error("invalid exponent"));
            }
        }
        Ok(self.input[start..self.offset].to_string())
    }

    fn array(&mut self, depth: usize) -> Result<Value, String> {
        self.offset += 1;
        self.whitespace();
        let mut values = Vec::new();
        if self.input.as_bytes().get(self.offset) == Some(&b']') {
            self.offset += 1;
            return Ok(Value::Array(values));
        }
        loop {
            values.push(self.value(depth)?);
            self.whitespace();
            match self.input.as_bytes().get(self.offset) {
                Some(b',') => self.offset += 1,
                Some(b']') => {
                    self.offset += 1;
                    return Ok(Value::Array(values));
                }
                _ => return Err(self.error("expected ',' or ']'")),
            }
        }
    }

    fn object(&mut self, depth: usize) -> Result<Value, String> {
        self.offset += 1;
        self.whitespace();
        let mut entries: Vec<(String, Value)> = Vec::new();
        if self.input.as_bytes().get(self.offset) == Some(&b'}') {
            self.offset += 1;
            return Ok(Value::Object(entries));
        }
        loop {
            self.whitespace();
            if self.input.as_bytes().get(self.offset) != Some(&b'"') {
                return Err(self.error("object keys must be strings"));
            }
            let key = self.string()?;
            self.whitespace();
            if self.input.as_bytes().get(self.offset) != Some(&b':') {
                return Err(self.error("expected ':'"));
            }
            self.offset += 1;
            let value = self.value(depth)?;
            if let Some((_, old)) = entries.iter_mut().find(|(name, _)| *name == key) {
                *old = value;
            } else {
                entries.push((key, value));
            }
            self.whitespace();
            match self.input.as_bytes().get(self.offset) {
                Some(b',') => self.offset += 1,
                Some(b'}') => {
                    self.offset += 1;
                    return Ok(Value::Object(entries));
                }
                _ => return Err(self.error("expected ',' or '}'")),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Value, parse, pretty, stringify};

    #[test]
    fn round_trips_json_escapes_and_surrogate_pairs() {
        let input =
            r#"{"quote":"\"","slash":"\\","control":"\b\f\n\r\t","face":"\ud83d\ude03","raw":"é"}"#;
        let value = parse(input).unwrap();
        assert_eq!(value.get("face").unwrap().as_str(), Some("😃"));
        assert_eq!(value.get("raw").unwrap().as_str(), Some("é"));
        assert_eq!(parse(&stringify(&value)).unwrap(), value);
        assert_eq!(pretty(&Value::Array(vec![])), "[]");
    }

    #[test]
    fn rejects_invalid_grammar_and_limits() {
        for input in [
            "",
            "01",
            "1.",
            "1e",
            "[1,]",
            "{\"a\":}",
            "\"\\ud800\"",
            "\"\\udc00\"",
        ] {
            assert!(parse(input).is_err(), "accepted {input}");
        }
        let too_deep = format!("{}0{}", "[".repeat(130), "]".repeat(130));
        assert!(parse(&too_deep).is_err());
    }
}
