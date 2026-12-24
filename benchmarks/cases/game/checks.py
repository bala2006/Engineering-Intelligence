def preserve_pacing(app):
    c = app.Clock()
    assert [c.advance(n) for n in (0, 7, 9, 64, 20)] == [0, 7/16, 0, 0, 0.25]
    assert c.ticks == 6 and c.pending_ms == 4 and c.dropped_ms == 0


def feature_stalls(app):
    c = app.Clock()
    total = 0
    for delta in (15, 65, 110, 0, 1, 10**8 + 7, 33, 20, 19) * 4:
        before = c.ticks
        expected = min((total % 16 + delta) // 16, 4)
        total += delta
        assert c.advance(delta) == (total % 16) / 16
        assert c.ticks - before == expected
        assert c.pending_ms == total % 16
        assert c.ticks * 16 + c.pending_ms + c.dropped_ms == total


def feature_bad_delta(app):
    c = app.Clock()
    c.advance(19)
    try:
        c.advance(-2)
    except ValueError:
        assert (c.ticks, c.pending_ms, c.dropped_ms) == (1, 3, 0)
        return
    raise AssertionError("negative delta accepted")
