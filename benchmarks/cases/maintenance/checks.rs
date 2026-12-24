use crate::app::{Config, Deprecation, Value, read_timeout};

fn config(entries: &[(&str, Value)]) -> Config {
    entries
        .iter()
        .map(|(key, value)| ((*key).to_owned(), value.clone()))
        .collect()
}

pub fn preserve_seconds() {
    let mut ignore = |_: Deprecation| {};
    assert_eq!(read_timeout(&config(&[]), &mut ignore), Ok(30_000));
    let legacy = config(&[("timeout", Value::Integer(2))]);
    assert_eq!(read_timeout(&legacy, &mut ignore), Ok(2_000));
}

pub fn feature_migration() {
    let mut seen: Vec<Deprecation> = Vec::new();
    let current = config(&[("timeout_ms", Value::Integer(40))]);
    let result = read_timeout(&current, &mut |warning| seen.push(warning));
    assert_eq!(result, Ok(40));
    assert!(seen.is_empty(), "the current key must not warn");
    let legacy = ("timeout", Value::Integer(2));
    let agreeing = ("timeout_ms", Value::Integer(2000));
    for entries in [vec![legacy.clone()], vec![legacy, agreeing]] {
        let input = config(&entries);
        let result = read_timeout(&input, &mut |warning| seen.push(warning));
        assert_eq!(result, Ok(2000));
        assert_eq!(seen.len(), 1, "expected exactly one warning per call");
        let warning = seen.remove(0);
        assert!(!warning.message.trim().is_empty());
        assert_eq!(warning.caller.file(), file!(), "warning must name the caller");
    }
}

pub fn feature_conflicts() {
    let mut invalid = vec![
        vec![
            ("timeout_ms", Value::Integer(2)),
            ("timeout", Value::Integer(2)),
        ],
        vec![("timeout", Value::Integer(i64::MAX))],
    ];
    for key in ["timeout", "timeout_ms"] {
        for value in [
            Value::Bool(true),
            Value::Null,
            Value::Integer(0),
            Value::Integer(-1),
            Value::Decimal(2.0),
            Value::Text("100".to_owned()),
        ] {
            invalid.push(vec![(key, value)]);
        }
    }
    for entries in invalid {
        let result = read_timeout(&config(&entries), &mut |_| {});
        assert!(result.is_err(), "accepted {entries:?}");
    }
}
