//! The data of one EMF+ record or object, little-endian.

/// The data of one EMF+ record or object, little-endian.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Data(pub(crate) Vec<u8>);

impl Data {
    pub(crate) fn with_capacity(n: usize) -> Data {
        Data(Vec::with_capacity(n))
    }

    pub(crate) fn u32(&mut self, v: u32) -> &mut Self {
        self.0.extend_from_slice(&v.to_le_bytes());
        self
    }

    pub(crate) fn i32(&mut self, v: i32) -> &mut Self {
        self.0.extend_from_slice(&v.to_le_bytes());
        self
    }

    pub(crate) fn f32(&mut self, v: f32) -> &mut Self {
        self.0.extend_from_slice(&v.to_le_bytes());
        self
    }

    pub(crate) fn bytes(&mut self, v: &[u8]) -> &mut Self {
        self.0.extend_from_slice(v);
        self
    }

    /// Zeros to a whole number of 4-byte words.
    pub(crate) fn pad(&mut self) -> &mut Self {
        let n = self.0.len().next_multiple_of(4);
        self.0.resize(n, 0);
        self
    }
}
