use jiff::SignedDuration;

#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub struct OutboxLeaseDuration(SignedDuration);

impl OutboxLeaseDuration {
    pub fn new(value: SignedDuration) -> Self {
        Self(value)
    }

    pub fn value(&self) -> SignedDuration {
        self.0
    }
}

impl From<SignedDuration> for OutboxLeaseDuration {
    fn from(value: SignedDuration) -> Self {
        Self::new(value)
    }
}

impl From<OutboxLeaseDuration> for SignedDuration {
    fn from(value: OutboxLeaseDuration) -> Self {
        value.value()
    }
}
