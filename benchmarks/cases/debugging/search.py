class Search:
    def __init__(self):
        self.active = None
        self.loading = False
        self.rows = []
        self.error = None

    def start(self, query):
        self.active = query
        self.loading = True
        self.error = None
        return query

    def finish(self, token, rows, error=None):
        self.loading = False
        if self.active == token:
            self.rows = rows
            self.error = error
