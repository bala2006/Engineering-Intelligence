use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Null,
    Bool(bool),
    Integer(i64),
    Decimal(f64),
    Text(String),
    List(Vec<Value>),
    Map(Record),
}

pub type Record = BTreeMap<String, Value>;

pub fn event(record: &Record) -> Record {
    let approved = |key: &str, choices: [&str; 2]| {
        let value = match record.get(key) {
            Some(Value::Text(text)) if choices.contains(&text.as_str()) => text,
            _ => "unknown",
        };
        (key.to_owned(), Value::Text(value.to_owned()))
    };
    let mut result = Record::from([
        approved("action", ["charge", "refund"]),
        approved("outcome", ["ok", "failed"]),
    ]);
    if let Some(Value::Integer(duration @ 0..=60_000)) = record.get("duration_ms") {
        result.insert("duration_ms".to_owned(), Value::Integer(*duration));
    }
    result
}
