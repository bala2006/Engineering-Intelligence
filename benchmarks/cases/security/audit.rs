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
    let mut result = record.clone();
    result.remove("email");
    result
}
