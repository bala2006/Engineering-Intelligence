use std::cmp::{Ordering, Reverse};
use std::collections::BinaryHeap;

struct Ranked<T> {
    key: (i64, Reverse<usize>),
    id: T,
}

impl<T> PartialEq for Ranked<T> {
    fn eq(&self, other: &Self) -> bool {
        self.key == other.key
    }
}

impl<T> Eq for Ranked<T> {}

impl<T> PartialOrd for Ranked<T> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl<T> Ord for Ranked<T> {
    fn cmp(&self, other: &Self) -> Ordering {
        self.key.cmp(&other.key)
    }
}

pub fn top_k<T>(rows: impl IntoIterator<Item = (T, i64)>, k: i64) -> Vec<(T, i64)> {
    if k <= 0 {
        return Vec::new();
    }
    let limit = usize::try_from(k).unwrap_or(usize::MAX);
    let mut kept: BinaryHeap<Reverse<Ranked<T>>> = BinaryHeap::new();
    for (position, (id, score)) in rows.into_iter().enumerate() {
        let key = (score, Reverse(position));
        if kept.len() < limit {
            kept.push(Reverse(Ranked { key, id }));
        } else if let Some(mut worst) = kept.peek_mut() {
            if key > worst.0.key {
                *worst = Reverse(Ranked { key, id });
            }
        }
    }
    kept.into_sorted_vec()
        .into_iter()
        .map(|Reverse(row)| (row.id, row.key.0))
        .collect()
}
