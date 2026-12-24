use crate::app::{Clock, NegativeDelta};

pub fn preserve_pacing() {
    let mut clock = Clock::new();
    let fractions = [0, 7, 9, 64, 20].map(|delta| clock.advance(delta).unwrap());
    assert_eq!(fractions, [0.0, 7.0 / 16.0, 0.0, 0.0, 0.25]);
    assert_eq!((clock.ticks, clock.pending_ms, clock.dropped_ms), (6, 4, 0));
}

pub fn feature_stalls() {
    let mut clock = Clock::new();
    let mut total = 0;
    for delta in [15, 65, 110, 0, 1, 100_000_007, 33, 20, 19].repeat(4) {
        let before = clock.ticks;
        let expected = ((total % 16 + delta) / 16).min(4);
        total += delta;
        assert_eq!(clock.advance(delta), Ok((total % 16) as f64 / 16.0));
        assert_eq!(clock.ticks - before, expected, "steps after {delta} ms");
        assert_eq!(clock.pending_ms, total % 16);
        assert_eq!(
            clock.ticks * 16 + clock.pending_ms + clock.dropped_ms,
            total,
            "elapsed time is unaccounted for"
        );
    }
}

pub fn feature_bad_delta() {
    let mut clock = Clock::new();
    clock.advance(19).unwrap();
    assert_eq!(clock.advance(-2), Err(NegativeDelta));
    assert_eq!((clock.ticks, clock.pending_ms, clock.dropped_ms), (1, 3, 0));
}
