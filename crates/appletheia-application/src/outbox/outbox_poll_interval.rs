use jiff::SignedDuration;

use super::{OutboxPollBackoffMultiplier, OutboxPollJitterRatio};

#[derive(Copy, Clone, Debug, PartialEq)]
pub struct OutboxPollInterval(SignedDuration);

impl OutboxPollInterval {
    pub fn new(value: SignedDuration) -> Self {
        Self(value)
    }

    pub fn value(&self) -> SignedDuration {
        self.0
    }

    pub fn next(
        self,
        multiplier: OutboxPollBackoffMultiplier,
        jitter: OutboxPollJitterRatio,
        max: OutboxPollInterval,
    ) -> Self {
        let current = self.value();
        let mut next_ms = current.as_millis() as f64;
        let max_ms = max.value().as_millis() as f64;

        let m = multiplier.value();
        next_ms = (next_ms * m).max(0.0);

        let jitter_ratio = jitter.value();
        if jitter_ratio > 0.0 {
            let jitter_factor = 1.0 + jitter_ratio;
            next_ms *= jitter_factor;
        }

        if next_ms > max_ms {
            next_ms = max_ms;
        }

        let clamped_ms = next_ms.round() as i64;
        let next_duration = SignedDuration::from_millis(clamped_ms.max(0));

        OutboxPollInterval::new(next_duration)
    }
}

impl From<SignedDuration> for OutboxPollInterval {
    fn from(value: SignedDuration) -> Self {
        OutboxPollInterval::new(value)
    }
}

impl From<OutboxPollInterval> for SignedDuration {
    fn from(value: OutboxPollInterval) -> Self {
        value.value()
    }
}
