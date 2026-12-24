use std::collections::BTreeMap;
use std::panic::Location;

#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Null,
    Bool(bool),
    Integer(i64),
    Decimal(f64),
    Text(String),
}

pub type Config = BTreeMap<String, Value>;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InvalidTimeout(pub String);

#[derive(Clone, Debug)]
pub struct Deprecation {
    pub message: String,
    pub caller: &'static Location<'static>,
}

#[track_caller]
pub fn read_timeout(
    config: &Config,
    warn: &mut dyn FnMut(Deprecation),
) -> Result<i64, InvalidTimeout> {
    let current = positive(config, "timeout_ms", 1)?;
    let Some(legacy) = positive(config, "timeout", 1000)? else {
        return Ok(current.unwrap_or(30_000));
    };
    if current.is_some_and(|value| value != legacy) {
        return Err(InvalidTimeout("timeout fields disagree".to_owned()));
    }
    warn(Deprecation {
        message: "migrate timeout to timeout_ms".to_owned(),
        caller: Location::caller(),
    });
    Ok(legacy)
}

fn positive(config: &Config, key: &str, scale: i64) -> Result<Option<i64>, InvalidTimeout> {
    let Some(declared) = config.get(key) else {
        return Ok(None);
    };
    let milliseconds = match declared {
        Value::Integer(value) if *value > 0 => value.checked_mul(scale),
        _ => None,
    };
    milliseconds
        .map(Some)
        .ok_or_else(|| InvalidTimeout(format!("{key} must be a positive integer in range")))
}
