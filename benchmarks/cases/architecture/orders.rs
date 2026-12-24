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

pub type Store = HashMap<String, i64>;

pub struct Orders<D> {
    store: Rc<RefCell<Store>>,
    deliver: D,
}

impl<D: FnMut(&Event) -> Result<(), String>> Orders<D> {
    pub fn new(store: Rc<RefCell<Store>>, deliver: D) -> Self {
        Self { store, deliver }
    }

    pub fn place(&mut self, order_id: &str, cents: i64) -> Result<String, OrderError> {
        if self.store.borrow().contains_key(order_id) {
            return Ok(order_id.to_owned());
        }
        self.store.borrow_mut().insert(order_id.to_owned(), cents);
        let event = Event {
            id: order_id.to_owned(),
            cents,
        };
        (self.deliver)(&event).map_err(OrderError::Delivery)?;
        Ok(order_id.to_owned())
    }
}
