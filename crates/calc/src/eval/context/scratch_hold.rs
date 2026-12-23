//! The scratch memory one evaluation holds against the shared allowance, given back when it is dropped.

use std::sync::Arc;

use crate::eval::ScratchAllowance;

#[derive(Debug)]
pub(in crate::eval) struct ScratchHold {
    pub(in crate::eval) allowance: Arc<dyn ScratchAllowance>,
    pub(in crate::eval) bytes: u64,
}

impl ScratchHold {
    pub(in crate::eval) fn take(&mut self, bytes: u64) -> bool {
        let Some(total) = self.bytes.checked_add(bytes) else { return false };
        if !self.allowance.try_hold(bytes) {
            return false;
        }
        self.bytes = total;
        true
    }

    pub(in crate::eval) fn release(&mut self, bytes: u64) {
        let freed = self.bytes.min(bytes);
        self.allowance.release(freed);
        self.bytes -= freed;
    }
}

impl Drop for ScratchHold {
    fn drop(&mut self) {
        self.allowance.release(self.bytes);
    }
}
