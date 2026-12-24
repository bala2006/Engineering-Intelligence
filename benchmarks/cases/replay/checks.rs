use crate::app::{Edit, Error, Receipt, Store};
fn edit(id: &str, doc: &str, expected: u64, delta: i64) -> Edit {
    Edit {
        id: id.into(),
        doc: doc.into(),
        expected,
        delta,
    }
}
fn r(revision: u64, value: i64) -> Receipt {
    Receipt { revision, value }
}
pub fn preserve_sequence() {
    let mut s = Store::default();
    assert_eq!(s.apply("a", []), Ok(vec![]));
    assert_eq!(
        s.apply(
            "a",
            [
                edit("1", "d", 0, 4),
                edit("2", "d", 1, -4),
                edit("3", "d", 2, 0)
            ]
        ),
        Ok(vec![r(1, 4), r(2, 0), r(3, 0)])
    );
    assert_eq!(s.read("a", "d"), r(3, 0));
}
pub fn feature_restart() {
    let mut s = Store::default();
    let e = edit("1", "d", 0, 7);
    let f = edit("2", "d", 1, -2);
    assert_eq!(
        s.apply("a", [e.clone(), f.clone(), e.clone(), f.clone()]),
        Ok(vec![r(1, 7), r(2, 5), r(1, 7), r(2, 5)])
    );
    let mut restarted = s.clone();
    assert_eq!(restarted.apply("a", [e, f]), Ok(vec![r(1, 7), r(2, 5)]));
    assert_eq!(s, restarted);
}
pub fn feature_scope() {
    let mut s = Store::default();
    s.apply("a/b", [edit("", "c", 0, 1)]).unwrap();
    s.apply("a", [edit("", "b/c", 0, 2)]).unwrap();
    assert_eq!(s.read("a/b", "c"), r(1, 1));
    assert_eq!(s.read("a", "b/c"), r(1, 2));
    assert_eq!(s.apply("a", [edit("", "other", 8, 1)]), Err(Error::Reused));
}
pub fn feature_rollback() {
    let mut s = Store::default();
    s.apply("a", [edit("a", "x", 0, i64::MAX)]).unwrap();
    let initial = s.clone();
    for (bad, why) in [
        (edit("a", "x", 1, 1), Error::Reused),
        (edit("b", "x", 0, 1), Error::Stale),
        (edit("b", "x", 1, 1), Error::Overflow),
        (edit("c", "y", 1, 2), Error::Reused),
    ] {
        assert_eq!(s.apply("a", [edit("c", "y", 0, 3), bad]), Err(why));
        assert_eq!(s, initial);
    }
    assert_eq!(s.apply("a", [edit("c", "y", 0, 9)]), Ok(vec![r(1, 9)]));
}
pub fn feature_lazy() {
    let mut s = Store::default();
    let mut n = 0;
    let iter = std::iter::from_fn(|| {
        n += 1;
        assert!(n <= 2);
        Some(edit("q", "z", 0, n))
    });
    assert_eq!(s.apply("a", iter), Err(Error::Reused));
    assert_eq!(s, Store::default());
}
pub fn feature_panic() {
    let mut s = Store::default();
    let iter =
        std::iter::once(edit("q", "z", 0, 9)).chain(std::iter::from_fn(|| panic!("input failure")));
    assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| s.apply("a", iter))).is_err());
    assert_eq!(s, Store::default());
}
pub fn feature_scaling() {
    let mut s = Store::default();
    for i in 0..25000 {
        let k = i.to_string();
        s.apply("a", [edit(&k, &k, 0, -1)]).unwrap();
    }
    assert_eq!(s.read("a", "24999"), r(1, -1));
}
