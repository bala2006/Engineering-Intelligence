class Clock:
    def __init__(self):
        self.ticks = self.pending_ms = self.dropped_ms = 0

    def advance(self, elapsed_ms):
        self.pending_ms += min(64, elapsed_ms)
        while self.pending_ms >= 16:
            self.ticks += 1
            self.pending_ms -= 16
        return self.pending_ms / 16
