//! The macOS general pasteboard, through `objc2-app-kit`'s safe calls.
//!
//! One pasteboard item holds every format, made when the item is written (a promised type needs a class that implements the data provider protocol, which takes
//! `unsafe` code); the system keeps the data after the program ends. Each request runs in an autorelease pool of its own: the thread has none.

mod url;

use objc2::rc::autoreleasepool;
use objc2::runtime::ProtocolObject;
use objc2_app_kit::{NSPasteboard, NSPasteboardItem, NSPasteboardWriting};
use objc2_foundation::{NSArray, NSData, NSString};
use url::Url;

use std::time::Instant;

use crate::filelist::gather;
use crate::text::from_system;
use crate::{
    Backend, Capabilities, ClipboardError, Format, Item, MAX_LISTED_FORMATS, Persistence, Written,
    backend::{make_all, only_named},
};

/// A client of the general pasteboard.
#[derive(Default)]
pub struct Mac {
    /// The pasteboard's change count after our last write.
    written: Option<isize>,
}

impl Backend for Mac {
    fn capabilities(&self) -> Capabilities {
        Capabilities { name: "macOS pasteboard", late_render: false, persistence: Persistence::AfterExit }
    }

    fn write(&mut self, item: Item, deadline: Instant) -> Result<Written, ClipboardError> {
        let (made, mut left_out) = only_named(make_all(item, deadline)?, |format| !format.mac_name().is_empty())?;
        autoreleasepool(|_| {
            let held = NSPasteboardItem::new();
            let mut offered = Vec::new();
            for (format, bytes) in made {
                let data = NSData::with_bytes(&bytes);
                if held.setData_forType(&data, &NSString::from_str(format.mac_name())) {
                    offered.push(format);
                } else {
                    left_out.push((format, ClipboardError::Failed("the pasteboard refused the format".to_owned())));
                }
            }
            if offered.is_empty() {
                return Err(left_out.first().map_or_else(|| ClipboardError::Failed("nothing to write".to_owned()), |(_, why)| why.clone()));
            }
            let pasteboard = NSPasteboard::generalPasteboard();
            pasteboard.clearContents();
            let object: &ProtocolObject<dyn NSPasteboardWriting> = ProtocolObject::from_ref(&*held);
            let objects = NSArray::from_slice(&[object]);
            if !pasteboard.writeObjects(&objects) {
                return Err(ClipboardError::Failed("the pasteboard refused the item".to_owned()));
            }
            self.written = Some(pasteboard.changeCount());
            Ok(Written { offered, left_out })
        })
    }

    fn formats(&mut self, _deadline: Instant) -> Result<Vec<String>, ClipboardError> {
        autoreleasepool(|_| {
            let types = NSPasteboard::generalPasteboard().types();
            Ok(types.map(|types| types.iter().take(MAX_LISTED_FORMATS).map(|t| t.to_string()).collect()).unwrap_or_default())
        })
    }

    fn read(&mut self, format: &Format, cap: usize, deadline: Instant) -> Result<Option<Vec<u8>>, ClipboardError> {
        autoreleasepool(|_| {
            let pasteboard = NSPasteboard::generalPasteboard();
            if *format == Format::FileList {
                return file_urls(&pasteboard, cap, deadline);
            }
            let Some(data) = pasteboard.dataForType(&NSString::from_str(format.mac_name())) else { return Ok(None) };
            // The size is asked before the data is copied.
            if data.len() > cap {
                return Err(ClipboardError::TooLarge { limit: cap });
            }
            let bytes = data.to_vec();
            if *format != Format::Text {
                return Ok(Some(bytes));
            }
            let text = from_system(&String::from_utf8_lossy(&bytes)).into_bytes();
            if text.len() > cap { Err(ClipboardError::TooLarge { limit: cap }) } else { Ok(Some(text)) }
        })
    }

    fn owns(&mut self, _deadline: Instant) -> Result<bool, ClipboardError> {
        autoreleasepool(|_| Ok(self.written == Some(NSPasteboard::generalPasteboard().changeCount())))
    }

    fn change_count(&mut self) -> Option<u64> {
        autoreleasepool(|_| u64::try_from(NSPasteboard::generalPasteboard().changeCount()).ok())
    }
}

/// The file URL of each item of the pasteboard in turn ([`gather`]).
fn file_urls(pasteboard: &NSPasteboard, cap: usize, deadline: Instant) -> Result<Option<Vec<u8>>, ClipboardError> {
    let Some(items) = pasteboard.pasteboardItems() else { return Ok(None) };
    let kind = NSString::from_str(Format::FileList.mac_name());
    gather(items.count(), items.iter(), |item| item.dataForType(&kind).map(Url), cap, deadline, Instant::now)
}
