use crate::app::SOURCE;
use std::collections::{BTreeMap, BTreeSet};

const VOID: [&str; 13] = [
    "area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "source", "track",
    "wbr",
];
const RAW_TEXT: [&str; 4] = ["script", "style", "textarea", "title"];

struct Node {
    tag: String,
    attributes: BTreeMap<String, String>,
    text: String,
    in_form: bool,
}

impl Node {
    fn get(&self, name: &str) -> &str {
        self.attributes.get(name).map_or("", String::as_str)
    }

    fn visible_text(&self) -> String {
        self.text.split_whitespace().collect::<Vec<_>>().join(" ")
    }
}

fn parse(source: &str) -> Vec<Node> {
    let mut nodes: Vec<Node> = Vec::new();
    let mut open: Vec<usize> = Vec::new();
    let mut rest = source;
    while let Some(first) = rest.chars().next() {
        if let Some(comment) = rest.strip_prefix("<!--") {
            rest = comment.split_once("-->").map_or("", |(_, tail)| tail);
        } else if rest.starts_with("<!") || rest.starts_with("<?") {
            rest = rest.split_once('>').map_or("", |(_, tail)| tail);
        } else if let Some(end_tag) = rest.strip_prefix("</") {
            let (name, tail) = end_tag.split_once('>').unwrap_or((end_tag, ""));
            let name = name.trim().to_ascii_lowercase();
            if let Some(depth) = open.iter().rposition(|index| nodes[*index].tag == name) {
                open.truncate(depth);
            }
            rest = tail;
        } else if first == '<' && rest[1..].starts_with(|next: char| next.is_ascii_alphabetic()) {
            let (tag, attributes, tail) = start_tag(&rest[1..]);
            let in_form = open.iter().any(|index| nodes[*index].tag == "form");
            rest = tail;
            let mut text = String::new();
            if RAW_TEXT.contains(&tag.as_str()) {
                let closing = format!("</{tag}");
                let end = rest
                    .to_ascii_lowercase()
                    .find(&closing)
                    .unwrap_or(rest.len());
                text = rest[..end].to_owned();
                rest = rest[end..].split_once('>').map_or("", |(_, tail)| tail);
            } else if !VOID.contains(&tag.as_str()) {
                open.push(nodes.len());
            }
            nodes.push(Node {
                tag,
                attributes,
                text,
                in_form,
            });
        } else {
            let end = rest[first.len_utf8()..]
                .find('<')
                .map_or(rest.len(), |index| index + first.len_utf8());
            let text = decode(&rest[..end]);
            for index in &open {
                nodes[*index].text.push_str(&text);
            }
            rest = &rest[end..];
        }
    }
    nodes
}

fn start_tag(source: &str) -> (String, BTreeMap<String, String>, &str) {
    let ends_name = |ch: char| ch.is_ascii_whitespace() || matches!(ch, '/' | '>');
    let split = source.find(ends_name).unwrap_or(source.len());
    let tag = source[..split].to_ascii_lowercase();
    let mut attributes = BTreeMap::new();
    let mut rest = &source[split..];
    loop {
        rest = rest.trim_start_matches(|ch: char| ch.is_ascii_whitespace() || ch == '/');
        if rest.is_empty() || rest.starts_with('>') {
            return (tag, attributes, rest.strip_prefix('>').unwrap_or(""));
        }
        let end = rest
            .char_indices()
            .skip(1)
            .find(|(_, ch)| ends_name(*ch) || *ch == '=')
            .map_or(rest.len(), |(index, _)| index);
        let name = rest[..end].to_ascii_lowercase();
        rest = rest[end..].trim_ascii_start();
        let mut value = "";
        if let Some(assigned) = rest.strip_prefix('=') {
            let assigned = assigned.trim_ascii_start();
            let quote = assigned.chars().next().filter(|ch| matches!(ch, '"' | '\''));
            (value, rest) = if let Some(quote) = quote {
                assigned[1..].split_once(quote).unwrap_or((&assigned[1..], ""))
            } else {
                let end = assigned
                    .find(|ch: char| ch.is_ascii_whitespace() || ch == '>')
                    .unwrap_or(assigned.len());
                assigned.split_at(end)
            };
        }
        attributes.entry(name).or_insert_with(|| decode(value));
    }
}

fn decode(source: &str) -> String {
    let mut output = String::new();
    let mut rest = source;
    while let Some((before, reference)) = rest.split_once('&') {
        output.push_str(before);
        let decoded = reference.split_once(';').and_then(|(name, tail)| {
            let ch = match name {
                "amp" => '&',
                "lt" => '<',
                "gt" => '>',
                "quot" => '"',
                "apos" => '\'',
                "nbsp" => '\u{a0}',
                _ => {
                    let digits = name.strip_prefix('#')?;
                    let code = match digits.strip_prefix(['x', 'X']) {
                        Some(hex) => u32::from_str_radix(hex, 16),
                        None => digits.parse(),
                    };
                    char::from_u32(code.ok()?)?
                }
            };
            Some((ch, tail))
        });
        let (ch, tail) = decoded.unwrap_or(('&', reference));
        output.push(ch);
        rest = tail;
    }
    output + rest
}

fn email(nodes: &[Node]) -> &Node {
    let fields: Vec<&Node> = nodes
        .iter()
        .filter(|node| node.tag == "input" && node.get("name") == "email")
        .collect();
    assert_eq!(fields.len(), 1, "expected one email field");
    fields[0]
}

pub fn preserve_contract() {
    let nodes = parse(SOURCE);
    let heading = nodes.iter().find(|node| node.tag == "h1").expect("no h1");
    assert_eq!(heading.visible_text(), "Weekly digest");
    let form = nodes.iter().find(|node| node.tag == "form").expect("no form");
    assert_eq!(form.get("action"), "/subscribe");
    assert!(form.get("method").eq_ignore_ascii_case("post"));
    assert!(
        nodes
            .iter()
            .any(|node| node.tag == "input" && node.in_form && node.get("name") == "email"),
        "no email field in the form"
    );
    assert!(
        nodes.iter().any(|node| node.tag == "button"
            && node.in_form
            && matches!(node.get("type"), "" | "submit")
            && !node.visible_text().is_empty()),
        "no native submit button"
    );
}

pub fn feature_label() {
    let nodes = parse(SOURCE);
    let field = email(&nodes);
    assert!(!field.get("id").is_empty(), "email field has no id");
    assert!(field.attributes.contains_key("required"), "not required");
    assert_eq!((field.get("type"), field.get("autocomplete")), ("email", "email"));
    assert!(
        nodes.iter().any(|node| node.tag == "label"
            && node.get("for") == field.get("id")
            && !node.visible_text().is_empty()),
        "no visible label for the email field"
    );
}

pub fn feature_description() {
    let nodes = parse(SOURCE);
    let mut ids = BTreeSet::new();
    for id in nodes.iter().filter_map(|node| node.attributes.get("id")) {
        assert!(ids.insert(id), "duplicate id {id}");
    }
    let described: Vec<&str> = email(&nodes)
        .get("aria-describedby")
        .split_whitespace()
        .collect();
    assert!(!described.is_empty(), "email field has no description");
    for target in described {
        assert!(
            nodes
                .iter()
                .any(|node| node.get("id") == target && !node.visible_text().is_empty()),
            "description {target} is missing or empty"
        );
    }
    let viewport = nodes
        .iter()
        .find(|node| node.tag == "meta" && node.get("name") == "viewport")
        .expect("no viewport declaration");
    assert!(
        viewport
            .get("content")
            .replace(' ', "")
            .contains("width=device-width")
    );
}
