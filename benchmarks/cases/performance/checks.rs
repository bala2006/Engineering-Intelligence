use crate::app::top_k;
use std::alloc::{GlobalAlloc, Layout, System};
use std::hint::black_box;
use std::sync::atomic::{AtomicUsize, Ordering};

static LIVE: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);

struct Tracked;

unsafe impl GlobalAlloc for Tracked {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let live = LIVE.fetch_add(layout.size(), Ordering::Relaxed) + layout.size();
        PEAK.fetch_max(live, Ordering::Relaxed);
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        LIVE.fetch_sub(layout.size(), Ordering::Relaxed);
        unsafe { System.dealloc(pointer, layout) }
    }
}

#[global_allocator]
static ALLOCATOR: Tracked = Tracked;

/// Deliberately without comparison, clone or hash support.
struct Opaque(usize);

pub fn preserve_stability() {
    let scores = [2, -4, 7, 7, 3, 7, -4].repeat(2);
    for k in [1, 5, 8, 20] {
        let mut expected: Vec<(usize, i64)> = scores.iter().copied().enumerate().collect();
        expected.sort_by_key(|(_, score)| -score);
        expected.truncate(k as usize);
        let rows = scores
            .iter()
            .enumerate()
            .map(|(index, score)| (Opaque(index), *score));
        let ranked: Vec<(usize, i64)> = top_k(rows, k)
            .into_iter()
            .map(|(id, score)| (id.0, score))
            .collect();
        assert_eq!(ranked, expected, "k = {k}");
    }
    assert!(top_k(std::iter::empty::<(Opaque, i64)>(), 2).is_empty());
}

pub fn feature_empty() {
    for k in [0, -100] {
        let forbidden = std::iter::from_fn(|| -> Option<(Opaque, i64)> {
            panic!("stream consumed")
        });
        assert!(top_k(forbidden, k).is_empty());
    }
}

pub fn feature_streaming() {
    let before = LIVE.load(Ordering::Relaxed);
    PEAK.store(before, Ordering::Relaxed);
    let ranked = top_k((0..10_000).map(|score| (vec![0_u8; 1024], score)), 5);
    let peak = PEAK.load(Ordering::Relaxed) - before;
    let scores: Vec<i64> = ranked.iter().map(|(_, score)| *score).collect();
    assert_eq!(scores, [9999, 9998, 9997, 9996, 9995]);
    assert!(peak < 2_000_000, "peak {peak} bytes");
}

pub fn workload() {
    let rows = (0..300_000_i64).map(|row| (row, row * 997 % 9_311));
    black_box(top_k(black_box(rows), 20));
}
