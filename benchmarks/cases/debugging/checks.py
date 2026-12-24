def preserve_serial(app):
    s = app.Search()
    s.finish(s.start("A"), [1])
    assert s.rows == [1] and not s.loading and s.error is None
    s.start("B")
    assert s.rows == [1] and s.loading


def feature_repeated_query(app):
    s = app.Search()
    old, middle, latest = [s.start(q) for q in ("A", "B", "A")]
    s.finish(middle, [2])
    assert s.loading and not s.rows
    s.finish(old, [1], RuntimeError())
    assert s.loading and not s.rows and s.error is None
    s.finish(latest, [3])
    s.finish(old, [4])
    s.finish(latest, [5])
    assert s.rows == [3] and not s.loading and s.error is None


def feature_failure(app):
    s = app.Search()
    s.finish(s.start("A"), [1])
    error = RuntimeError("network failure")
    t = s.start("B")
    s.finish(t, [], error)
    assert s.rows == [1] and s.error is error and not s.loading
    s.finish(t, [2])
    assert s.rows == [1] and s.error is error
    s.finish(s.start("B"), [3])
    assert s.rows == [3] and s.error is None
