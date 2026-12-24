const STEP_MS: i64 = 16;
const MAX_STEPS: i64 = 4;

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
        if elapsed_ms < 0 {
            return Err(NegativeDelta);
        }
        let remainder = self.pending_ms + elapsed_ms % STEP_MS;
        let steps = elapsed_ms / STEP_MS + remainder / STEP_MS;
        let simulated = steps.min(MAX_STEPS);
        self.pending_ms = remainder % STEP_MS;
        self.ticks += simulated;
        self.dropped_ms += (steps - simulated) * STEP_MS;
        Ok(self.pending_ms as f64 / STEP_MS as f64)
    }
}
