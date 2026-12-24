class Orders:
    def __init__(self, store, deliver):
        self.store = store
        self.deliver = deliver

    def place(self, order_id, cents):
        if order_id in self.store:
            return order_id
        self.store[order_id] = cents
        self.deliver({"id": order_id, "cents": cents})
        return order_id
