use crate::app::{Record, Value, event};

fn text(value: &str) -> Value {
    Value::Text(value.to_owned())
}

fn record<const N: usize>(entries: [(&str, Value); N]) -> Record {
    entries
        .into_iter()
        .map(|(key, value)| (key.to_owned(), value))
        .collect()
}

pub fn preserve_approved() {
    for action in ["charge", "refund"] {
        for duration in [0, 60_000] {
            let source = record([
                ("action", text(action)),
                ("outcome", text("ok")),
                ("duration_ms", Value::Integer(duration)),
            ]);
            assert_eq!(event(&source), source);
        }
    }
}

pub fn feature_privacy() {
    let source = record([
        ("action", text("charge")),
        ("outcome", text("failed")),
        ("trace", Value::Map(record([("customer", text("sample"))]))),
        (
            "details",
            Value::List(vec![Value::Map(record([(
                "exception",
                text("contact support"),
            )]))]),
        ),
        ("email", text("test@example.org")),
    ]);
    let expected = record([("action", text("charge")), ("outcome", text("failed"))]);
    assert_eq!(event(&source), expected);
}

pub fn feature_validation() {
    let unknown = record([("action", text("unknown")), ("outcome", text("unknown"))]);
    assert_eq!(event(&Record::new()), unknown);
    for value in [
        Value::List(Vec::new()),
        Value::Map(Record::new()),
        Value::Bool(true),
        Value::Null,
        Value::Decimal(3.1),
        Value::Integer(-1),
        Value::Integer(60_001),
        text("ok\ntext"),
    ] {
        let source = record([
            ("action", value.clone()),
            ("outcome", value.clone()),
            ("duration_ms", value.clone()),
        ]);
        assert_eq!(event(&source), unknown, "accepted {value:?}");
    }
}
