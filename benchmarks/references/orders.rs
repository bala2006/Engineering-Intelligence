use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Event {
    pub id: String,
    pub cents: i64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OrderError {
    Conflict,
    Delivery(String),
}

pub struct Record {
    cents: i64,
    pending: bool,
}

pub type Store = HashMap<String, Record>;

pub struct Orders<D> {
    store: Rc<RefCell<Store>>,
    deliver: D,
}

impl<D: FnMut(&Event) -> Result<(), String>> Orders<D> {
    pub fn new(store: Rc<RefCell<Store>>, deliver: D) -> Self {
        Self { store, deliver }
    }

    pub fn place(&mut self, order_id: &str, cents: i64) -> Result<String, OrderError> {
        let pending = {
            let mut store = self.store.borrow_mut();
            let record = store.entry(order_id.to_owned()).or_insert(Record {
                cents,
                pending: true,
            });
            if record.cents != cents {
                return Err(OrderError::Conflict);
            }
            record.pending
        };
        if pending {
            let event = Event {
                id: order_id.to_owned(),
                cents,
            };
            (self.deliver)(&event).map_err(OrderError::Delivery)?;
            if let Some(record) = self.store.borrow_mut().get_mut(order_id) {
                record.pending = false;
            }
        }
        Ok(order_id.to_owned())
    }
}
