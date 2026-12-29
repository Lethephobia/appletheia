use jiff::Timestamp;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HttpResourceFetchedAt(Timestamp);

impl HttpResourceFetchedAt {
    pub fn new(value: Timestamp) -> Self {
        Self(value)
    }

    pub fn value(&self) -> Timestamp {
        self.0
    }
}
