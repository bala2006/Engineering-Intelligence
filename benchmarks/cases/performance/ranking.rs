use std::cmp::Reverse;

pub fn top_k<T>(rows: impl IntoIterator<Item = (T, i64)>, k: i64) -> Vec<(T, i64)> {
    let mut ranked: Vec<(T, i64)> = rows.into_iter().collect();
    ranked.sort_by_key(|row| Reverse(row.1));
    ranked.truncate(k.max(0) as usize);
    ranked
}
