import warnings


def preserve_seconds(app):
    with warnings.catch_warnings():
        warnings.simplefilter("ignore")
        assert app.read_timeout({}) == 30000
        assert app.read_timeout({"timeout": 2}) == 2000


def feature_migration(app):
    with warnings.catch_warnings(record=True) as seen:
        warnings.simplefilter("always")
        assert app.read_timeout({"timeout_ms": 40}) == 40
        assert not seen
        for cfg in ({"timeout": 2}, {"timeout": 2, "timeout_ms": 2000}):
            old = cfg.copy()
            assert app.read_timeout(cfg) == 2000 and old == cfg
            assert len(seen) == 1
            message = seen.pop()
            assert message.category is DeprecationWarning and message.filename == __file__


def feature_conflicts(app):
    invalid = [{"timeout_ms": 2, "timeout": 2}]
    invalid.extend({key: value} for key in ("timeout", "timeout_ms")
                   for value in (True, None, 0, -1, 2.0, "100"))
    for cfg in invalid:
        try:
            app.read_timeout(cfg)
        except ValueError:
            continue
        raise AssertionError(f"accepted {cfg}")
