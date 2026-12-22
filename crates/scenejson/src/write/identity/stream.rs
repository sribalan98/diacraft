//! Where the new ids and seeds of a shape's elements are drawn from: one series for each shape of each page, the same at every save.

/// Where the new ids and seeds of a shape's elements are drawn from: one series for each shape of each page, the same at every save.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct Stream(pub(super) u64);
impl Stream {
    /// The series of shape `shape` of page `page`.
    pub fn of(page: u32, shape: u32) -> Stream {
        Stream((u64::from(page) << 32) | u64::from(shape))
    }
}
