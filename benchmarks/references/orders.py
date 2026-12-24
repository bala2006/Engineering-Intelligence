class Orders:
    def __init__(self, store, deliver):
        self.store = store
        self.deliver = deliver

    def place(self, order_id, cents):
        agreed, pending = self.store.setdefault(order_id, (cents, True))
        if agreed != cents:
            raise ValueError("amount conflicts with earlier order")
        if pending:
            self.deliver({"id": order_id, "cents": agreed})
            self.store[order_id] = (agreed, False)
        return order_id
