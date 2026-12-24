def preserve_happy_path(app):
    sent = []
    orders = app.Orders({}, sent.append)
    assert orders.place("a", 154) == "a"
    orders.place("a", 154)
    orders.place("b", 154)
    assert sent == [{"id": key, "cents": 154} for key in ("a", "b")]


def feature_retry(app):
    store, seen = {}, []

    def transient(event):
        seen.append((dict(event), bool(store)))
        raise OSError("acknowledgment lost")

    for _ in range(2):
        try:
            app.Orders(store, transient).place("z", 0)
        except OSError:
            pass
    for _ in range(2):
        app.Orders(store, lambda e: seen.append((e, bool(store)))).place("z", 0)
    assert seen == [({"id": "z", "cents": 0}, True)] * 3


def feature_conflict(app):
    store, sent = {}, []
    app.Orders(store, sent.append).place("a", 1)
    try:
        app.Orders(store, sent.append).place("a", 2)
    except ValueError:
        assert sent == [{"id": "a", "cents": 1}]
        return
    raise AssertionError("conflicting order accepted")
