//! The data an item gave.

use objc2::rc::Retained;
use objc2_foundation::NSData;

use crate::filelist::UrlData;

/// The data an item gave.
pub(super) struct Url(pub(super) Retained<NSData>);

impl UrlData for Url {
    fn len(&self) -> usize {
        self.0.len()
    }

    fn copy(&self) -> Vec<u8> {
        self.0.to_vec()
    }
}
