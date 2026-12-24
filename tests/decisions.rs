//! Executable counterexamples for the six interrupted reviews.
//! These test decision models, not production compilers, device firmware or network stacks.
use std::borrow::Cow;

#[test]
fn networking_transport_reserve_before_read() {
    let limit = 4 * 1024 * 1024;
    let frame = 65536;
    let mut free = limit - 63 * frame;
    free -= frame;
    assert!(free < frame);
    free += frame;
    for _ in 0..2 {
        free -= frame / 2;
    }
    assert_eq!(free, 0);
}

#[test]
fn software_cpp_partial_construction_trace() {
    // Model completed subobjects only, using equivalent lexical cleanup in Rust.
    use std::cell::RefCell;
    struct Owner<'a>(&'a RefCell<Vec<&'static str>>, &'static str);
    impl Drop for Owner<'_> {
        fn drop(&mut self) {
            self.0.borrow_mut().push(self.1);
        }
    }
    for fail in [1, 2] {
        let trace = RefCell::new(Vec::new());
        let build = || -> Result<(), ()> {
            let _file = Owner(&trace, "file");
            if fail == 1 {
                return Err(());
            }
            let _registration = Owner(&trace, "registration");
            Err(())
        };
        assert!(build().is_err());
        let expected = if fail == 1 {
            vec!["file"]
        } else {
            vec!["registration", "file"]
        };
        assert_eq!(trace.into_inner(), expected);
    }
}

#[test]
fn software_rust_detached_queue() {
    let mut source = String::from("alpha");
    let names = [
        Cow::Borrowed(source.as_str()),
        Cow::Owned(String::from("beta")),
    ];
    let queue = names.map(Cow::into_owned);
    source.clear();
    source.push_str(&"z".repeat(65536));
    assert_eq!(queue, ["alpha", "beta"]);
}

#[test]
fn software_compilers_observe_effects() {
    for left in [false, true] {
        let mut calls = 0;
        let mut mark = || {
            calls += 1;
            true
        };
        let result = left || mark();
        assert!(result);
        assert_eq!(calls, usize::from(!left));
        let eager = mark_for_eager(left);
        assert_eq!(result, eager.0);
        assert_eq!(calls != eager.1, left);
    }
    fn mark_for_eager(left: bool) -> (bool, usize) {
        let count = std::cell::Cell::new(0);
        let right = {
            count.set(count.get() + 1);
            true
        };
        (left || right, count.get())
    }
}

#[test]
fn data_pipelines_superseded_publication() {
    let ledger = [("A", 41, "first"), ("B", 42, "second")];
    let reconcile = |id: &str, digest: &str| match ledger.iter().find(|item| item.0 == id) {
        Some((_, revision, known)) if *known == digest => Ok(Some(*revision)),
        Some(_) => Err("conflict"),
        None => Ok(None),
    };
    assert_eq!(reconcile("A", "first"), Ok(Some(41)));
    assert_eq!(reconcile("A", "changed"), Err("conflict"));
    assert_eq!(reconcile("C", "third"), Ok(None));
    assert_eq!(ledger.last().unwrap().1, 42);
}

#[test]
fn systems_embedded_deadline() {
    let reuse_us = 256 * 1_000_000 / 20_000;
    let can_borrow = |wake, copy, jitter| wake + copy + jitter < reuse_us;
    assert!(!can_borrow(12000, 1000, 0));
    assert!(!can_borrow(4000, 10000, 0));
    assert!(can_borrow(4000, 8000, 100));
    assert!(!can_borrow(4000, 8000, 800));
}
