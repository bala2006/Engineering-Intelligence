use std::collections::BTreeMap;
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Edit {
 pub id:String, pub doc:String, pub expected:u64, pub delta:i64
}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Receipt {pub revision:u64,pub value:i64}
#[derive(Clone,Debug,PartialEq,Eq)]
pub enum Error {Reused,Stale,Overflow}
#[derive(Default,Debug,Clone,PartialEq,Eq)]
pub struct Store { docs:BTreeMap<String,Receipt> }
impl Store{
 pub fn read(&self,account:&str,doc:&str)->Receipt{
 self.docs.get(&format!("{account}/{doc}")).cloned().unwrap_or(Receipt{revision:0,value:0})
 }
 pub fn apply(&mut self,account:&str, edits:impl IntoIterator<Item=Edit>)->Result<Vec<Receipt>,Error>{
 let mut results=Vec::new();
 for edit in edits{
 let mut value=self.read(account,&edit.doc);
 if value.revision!=edit.expected{return Err(Error::Stale)}
 value.revision+=1;
 value.value+=edit.delta;
 self.docs.insert(format!("{account}/{}",edit.doc),value.clone());
 results.push(value);
 }
 Ok(results)
 }
}
