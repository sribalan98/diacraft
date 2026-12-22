//! Text that stops at a size: what the reader takes of a file.

use std::io;

/// Text that stops at a size: what the reader takes of a file.
pub(super) struct Bounded {
    pub(super) text: Vec<u8>,
    pub(super) most: usize,
}
impl io::Write for Bounded {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        if bytes.len() > self.most.saturating_sub(self.text.len()) {
            return Err(io::ErrorKind::FileTooLarge.into());
        }
        self.text.try_reserve(bytes.len()).map_err(|_| io::ErrorKind::OutOfMemory)?;
        self.text.extend_from_slice(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
