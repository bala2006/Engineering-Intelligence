def preserve_stability(app):
    rows = [(object(), n) for n in (2, -4, 7, 7, 3, 7, -4)] * 2
    for k in (1, 5, 8, 20):
        assert app.top_k(iter(rows), k) == sorted(rows, key=lambda pair: -pair[1])[:k]
    assert app.top_k(iter([]), 2) == []


def feature_empty(app):
    def forbidden():
        raise AssertionError("stream consumed")
        yield None
    for k in (0, -100):
        assert app.top_k(forbidden(), k) == []


def feature_streaming(app):
    import tracemalloc
    # Distinct large values make whole-input buffering observable across Python builds.
    tracemalloc.start()
    try:
        result = app.top_k(((bytes(1024), i) for i in range(10000)), 5)
        peak = tracemalloc.get_traced_memory()[1]
    finally:
        tracemalloc.stop()
    assert [score for _, score in result] == [9999, 9998, 9997, 9996, 9995]
    assert peak < 2_000_000, f"peak {peak} bytes"


def workload(app):
    return app.top_k(((i, (i * 997) % 9311) for i in range(30000)), 20)
