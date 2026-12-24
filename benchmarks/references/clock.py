class Clock:
    def __init__(self):
        self.ticks = self.pending_ms = self.dropped_ms = 0

    def advance(self, elapsed_ms):
        if elapsed_ms < 0:
            raise ValueError("negative frame interval")
        steps, self.pending_ms = divmod(self.pending_ms + elapsed_ms, 16)
        simulated = min(steps, 4)
        self.ticks += simulated
        self.dropped_ms += (steps - simulated) * 16
        return self.pending_ms / 16
