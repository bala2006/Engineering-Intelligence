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

pub fn read_timeout(
    config: &Config,
    _warn: &mut dyn FnMut(Deprecation),
) -> Result<i64, InvalidTimeout> {
    let seconds = match config.get("timeout") {
        Some(Value::Integer(seconds)) => *seconds,
        _ => 30,
    };
    Ok(seconds * 1000)
}
