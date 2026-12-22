//! A record being written: its fields go in with the methods, and dropping it pads it to its size.

/// A record being written: its fields go in with the methods, and dropping it pads it to its size.
pub(crate) struct Rec<'a> {
    pub(super) bytes: &'a mut Vec<u8>,
    pub(super) end: usize,
}

impl Rec<'_> {
    pub(crate) fn u32(&mut self, v: u32) -> &mut Self {
        self.bytes.extend_from_slice(&v.to_le_bytes());
        self
    }

    pub(crate) fn i32(&mut self, v: i32) -> &mut Self {
        self.bytes.extend_from_slice(&v.to_le_bytes());
        self
    }

    pub(crate) fn u16(&mut self, v: u16) -> &mut Self {
        self.bytes.extend_from_slice(&v.to_le_bytes());
        self
    }

    pub(crate) fn f32(&mut self, v: f32) -> &mut Self {
        self.bytes.extend_from_slice(&v.to_le_bytes());
        self
    }

    pub(crate) fn bytes(&mut self, v: &[u8]) -> &mut Self {
        self.bytes.extend_from_slice(v);
        self
    }

    pub(crate) fn zeros(&mut self, n: usize) -> &mut Self {
        self.bytes.resize(self.bytes.len().saturating_add(n), 0);
        self
    }
}

impl Drop for Rec<'_> {
    /// The record ends exactly at its size: short fields are padded with zeros, and nothing past the size is kept.
    fn drop(&mut self) {
        self.bytes.resize(self.end, 0);
    }
}
