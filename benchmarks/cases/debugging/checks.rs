use crate::app::Search;

pub fn preserve_serial() {
    let mut search = Search::new();
    let token = search.start("A");
    search.finish(&token, vec![1], None);
    assert_eq!(search.rows, [1]);
    assert!(!search.loading && search.error.is_none());
    search.start("B");
    assert!(search.rows == [1] && search.loading);
}

pub fn feature_repeated_query() {
    let mut search = Search::new();
    let [old, middle, latest] = ["A", "B", "A"].map(|query| search.start(query));
    search.finish(&middle, vec![2], None);
    assert!(
        search.loading && search.rows.is_empty(),
        "superseded response changed the state"
    );
    search.finish(&old, vec![1], Some("late".to_owned()));
    assert!(
        search.loading && search.rows.is_empty() && search.error.is_none(),
        "repeated query accepted an older response"
    );
    search.finish(&latest, vec![3], None);
    search.finish(&old, vec![4], None);
    search.finish(&latest, vec![5], None);
    assert_eq!(search.rows, [3]);
    assert!(!search.loading && search.error.is_none());
}

pub fn feature_failure() {
    let mut search = Search::new();
    let first = search.start("A");
    search.finish(&first, vec![1], None);
    let failure = Some("network failure".to_owned());
    let failed = search.start("B");
    search.finish(&failed, Vec::new(), failure.clone());
    assert_eq!(search.rows, [1], "failure removed the last good rows");
    assert!(search.error == failure && !search.loading);
    search.finish(&failed, vec![2], None);
    assert_eq!(search.rows, [1], "duplicate terminal callback applied");
    assert_eq!(search.error, failure);
    let retried = search.start("B");
    search.finish(&retried, vec![3], None);
    assert_eq!(search.rows, [3]);
    assert!(search.error.is_none());
}
