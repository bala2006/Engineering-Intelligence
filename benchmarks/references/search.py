class Search:
    def __init__(self):
        self.active = None
        self.loading = False
        self.rows = []
        self.error = None

    def start(self, query):
        self.active = object()
        self.loading = True
        self.error = None
        return self.active

    def finish(self, token, rows, error=None):
        if not self.loading or token is not self.active:
            return
        self.active = None
        self.loading = False
        self.error = error
        if error is None:
            self.rows = rows
