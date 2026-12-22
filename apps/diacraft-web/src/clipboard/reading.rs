//! A read of a browser's clipboard, one step at a time: the desktop's read ([`OfferRead`]) over the browser's MIME names, so that a paste in the browser takes what a paste on the desktop takes, in the same order and within the same caps.

use diacraft_clipboard::ClipboardError;
use diacraft_ui_egui::system_clipboard::{OfferRead, Platform, ShapesOffer, Want};

use super::{MAX_STEPS, Need, browser_type, listed};

/// A read of a browser's clipboard, one step at a time: the desktop's read ([`OfferRead`]) over the browser's MIME names, so that a paste in the browser
/// takes what a paste on the desktop takes, in the same order and within the same caps.
#[derive(Debug)]
pub struct Reading {
    read: OfferRead,
}

impl Reading {
    /// A read; `trust_own`: the window holds the copy it last put there, so that finding its mark is enough.
    pub fn new(trust_own: bool) -> Reading {
        Reading { read: OfferRead::on(Platform::Unix, trust_own) }
    }

    pub fn need(&mut self) -> Need {
        for _ in 0..MAX_STEPS {
            match self.read.want() {
                Want::Owns => return Need::Owns,
                Want::Types => return Need::Types,
                // A browser keeps no count of changes: the types listed are compared instead.
                Want::Generation => self.read.generation(None),
                Want::Load(format, cap) => match browser_type(&format) {
                    Some(kind) => return Need::Load { kind, cap },
                    None => self.read.loaded(Ok(None)),
                },
                Want::Done(offer) => return Need::Done(offer),
            }
        }
        Need::Done(ShapesOffer::Unreadable("the read did not end".to_owned()))
    }

    pub fn owns(&mut self, own: bool) {
        self.read.owns(Ok(own));
    }

    pub fn types(&mut self, types: &[String]) {
        self.read.types(Ok(listed(types)));
    }

    pub fn loaded(&mut self, answer: Result<Option<Vec<u8>>, ClipboardError>) {
        self.read.loaded(answer);
    }
}
