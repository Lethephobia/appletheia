use jiff::SignedDuration;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HttpResourceCacheFallbackTtl(SignedDuration);

impl HttpResourceCacheFallbackTtl {
    pub fn new(value: SignedDuration) -> Self {
        Self(value)
    }

    pub fn value(&self) -> SignedDuration {
        self.0
    }
}
