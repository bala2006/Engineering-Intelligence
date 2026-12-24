use crate::app::{Event, OrderError, Orders, Store};
use std::cell::RefCell;
use std::rc::Rc;

fn event(id: &str, cents: i64) -> Event {
    Event {
        id: id.to_owned(),
        cents,
    }
}

pub fn preserve_happy_path() {
    let store = Rc::new(RefCell::new(Store::default()));
    let mut sent = Vec::new();
    let mut orders = Orders::new(store, |event: &Event| {
        sent.push(event.clone());
        Ok(())
    });
    assert_eq!(orders.place("a", 154), Ok("a".to_owned()));
    assert_eq!(orders.place("a", 154), Ok("a".to_owned()));
    assert_eq!(orders.place("b", 154), Ok("b".to_owned()));
    drop(orders);
    assert_eq!(sent, [event("a", 154), event("b", 154)]);
}

pub fn feature_retry() {
    let store = Rc::new(RefCell::new(Store::default()));
    let seen = RefCell::new(Vec::new());
    let record = |event: &Event| {
        let stored = store.try_borrow().is_ok_and(|store| !store.is_empty());
        seen.borrow_mut().push((event.clone(), stored));
    };
    for _ in 0..2 {
        let result = Orders::new(store.clone(), |event: &Event| {
            record(event);
            Err("acknowledgment lost".to_owned())
        })
        .place("z", 0);
        assert!(
            !matches!(result, Err(OrderError::Conflict)),
            "identical retry reported as a conflict"
        );
    }
    for _ in 0..2 {
        let result = Orders::new(store.clone(), |event: &Event| {
            record(event);
            Ok(())
        })
        .place("z", 0);
        assert_eq!(result, Ok("z".to_owned()));
    }
    let attempt = (event("z", 0), true);
    assert_eq!(
        *seen.borrow(),
        [attempt.clone(), attempt.clone(), attempt],
        "expected three attempts, each after the order was stored"
    );
}

pub fn feature_conflict() {
    let store = Rc::new(RefCell::new(Store::default()));
    let sent = RefCell::new(Vec::new());
    let deliver = |event: &Event| {
        sent.borrow_mut().push(event.clone());
        Ok(())
    };
    assert!(Orders::new(store.clone(), deliver).place("a", 1).is_ok());
    let conflict = Orders::new(store, deliver).place("a", 2);
    assert_eq!(conflict, Err(OrderError::Conflict));
    assert_eq!(*sent.borrow(), [event("a", 1)]);
}
