def preserve_approved(app):
    for action in ("charge", "refund"):
        for duration in (0, 60000):
            source = {"action": action, "outcome": "ok", "duration_ms": duration}
            result = app.event(source)
            assert result == source and result is not source


def feature_privacy(app):
    import copy
    source = {"action": "charge", "outcome": "failed", "trace": {"customer": "sample"},
              "details": [{"exception": "contact support"}], "email": "test@example.org"}
    original = copy.deepcopy(source)
    assert app.event(source) == {"action": "charge", "outcome": "failed"}
    assert source == original


def feature_validation(app):
    empty = {"action": "unknown", "outcome": "unknown"}
    assert app.event({}) == empty
    for value in ([], {}, True, None, 3.1, -1, 60001, "ok\ntext"):
        assert app.event(dict(action=value, outcome=value, duration_ms=value)) == empty
