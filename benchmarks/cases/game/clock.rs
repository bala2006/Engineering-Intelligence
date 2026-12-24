#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NegativeDelta;

#[derive(Debug, Default)]
pub struct Clock {
    pub ticks: i64,
    pub pending_ms: i64,
    pub dropped_ms: i64,
}

impl Clock {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn advance(&mut self, elapsed_ms: i64) -> Result<f64, NegativeDelta> {
        self.pending_ms += elapsed_ms.min(64);
        while self.pending_ms >= 16 {
            self.ticks += 1;
            self.pending_ms -= 16;
        }
        Ok(self.pending_ms as f64 / 16.0)
    }
}
