//! **The content stamp of a file, made when it is needed**: the fingerprint of the model as it was when the drawing was read from a foreign file.

use diacraft_doc::Document;
use diacraft_doc::stamp::Stamp;
use std::fmt;
use std::sync::{Arc, Mutex, OnceLock};

/// **The content stamp of a file, made when it is needed**: the fingerprint of the model as it was when the drawing was read from a foreign file.
///
/// * **None**: the drawing never came from a foreign file (a new one, one made from a template, a `.diacraft` file that says none, a flat `.fodg`, which Save As does not take).
/// * **Pending**: a named VSDX file or `.odg` package just read (a model writer writes the thumbnail and the generator the file had while the stamp says the
///   drawing is the one it held). **The pass that fingerprints the model is not made at the open** (it would be a third of the open's time), **and it is not made at a save of the
///   file either** (a drawing that is only saved as VSDX would pay for a stamp nothing reads). The pending stamp **keeps the document the drawing
///   was read as** ([`ContentStamp::keep`]: a clone of the `Arc`, which costs no pass and no copy), and the first thing that needs the stamp makes it from that document
///   ([`ContentStamp::resolve`]): a Save As to `.diacraft`, or the question whether the content is unchanged once it is not the document that was read. Every clone of the file sees the answer
///   (the session clones its state for each command, and the pass is made once), and **the kept document is let go of when the stamp is made**. Until then it is memory the session holds
///   beside the drawing, which it counts (`Session::model_held`).
/// * **Known**: a stamp, or none when the content could not be fingerprinted (the pass did not fit beside what the process holds, or the codec's budget refused the model).
#[derive(Clone, Default)]
pub struct ContentStamp(pub(super) Option<Arc<StampCell>>);

/// What a stamp that is made when it is asked for shares between the clones of its file.
pub(super) struct StampCell {
    /// The stamp, or `None` for a content that could not be fingerprinted: set once.
    pub(super) stamp: OnceLock<Option<Stamp>>,
    /// The document the drawing was read as, kept until the stamp is made from it (and then let go of).
    pub(super) read: Mutex<Option<Arc<Document>>>,
}

impl ContentStamp {
    /// No stamp: the drawing never came from a foreign file.
    pub(super) fn none() -> ContentStamp {
        ContentStamp(None)
    }

    /// A stamp the file says (or none, when it says none).
    pub(crate) fn known(stamp: Option<Stamp>) -> ContentStamp {
        match stamp {
            None => ContentStamp(None),
            Some(stamp) => {
                let cell = StampCell { stamp: OnceLock::new(), read: Mutex::new(None) };
                // (A cell that was just made is empty, so this is the first set.)
                let _ = cell.stamp.set(Some(stamp));
                ContentStamp(Some(Arc::new(cell)))
            }
        }
    }

    /// A stamp that is made when it is first asked for, from the document [`ContentStamp::keep`] is given (a stamp that is asked for before it has one is none).
    pub(crate) fn pending() -> ContentStamp {
        ContentStamp(Some(Arc::new(StampCell { stamp: OnceLock::new(), read: Mutex::new(None) })))
    }

    /// Keeps `doc`, the document the drawing was read as, for a stamp that is pending: the stamp is made from it, once, when it is asked for. A clone of the `Arc` the session
    /// holds already, so that nothing is copied and nothing is walked. Does nothing for a stamp that is known or none, and when one is kept already.
    pub fn keep(&self, doc: Arc<Document>) {
        let Some(cell) = self.0.as_ref().filter(|cell| cell.stamp.get().is_none()) else { return };
        if let Ok(mut read) = cell.read.lock()
            && read.is_none()
        {
            *read = Some(doc);
        }
    }

    /// The document a pending stamp keeps, as a clone of the `Arc`: `None` once the stamp is made (it let go of the document), and for a stamp that is known or none.
    pub(crate) fn read_model(&self) -> Option<Arc<Document>> {
        let cell = self.0.as_ref().filter(|cell| cell.stamp.get().is_none())?;
        cell.read.lock().ok().and_then(|read| read.clone())
    }

    /// Whether the stamp is waiting to be made.
    pub(crate) fn is_pending(&self) -> bool {
        self.0.as_ref().is_some_and(|cell| cell.stamp.get().is_none())
    }

    /// The stamp when it is known (`None` while it is pending, and when there is none).
    pub(crate) fn value(&self) -> Option<Stamp> {
        self.0.as_ref().and_then(|cell| cell.stamp.get().copied().flatten())
    }

    /// The stamp, **made by `make` from the document the drawing was read as, if it is pending** (once, whoever asks first, and the document is let go of when `make` has had it): `None`
    /// when there is none, when `make` could not make one, and when a pending stamp was kept no document.
    pub fn resolve(&self, make: impl FnOnce(&Document) -> Option<Stamp>) -> Option<Stamp> {
        self.0.as_ref().and_then(|cell| {
            *cell.stamp.get_or_init(|| {
                let read = cell.read.lock().ok().and_then(|mut read| read.take());
                read.and_then(|doc| make(&doc))
            })
        })
    }
}

impl fmt::Debug for ContentStamp {
    /// What state the stamp is in, never the document it keeps.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.0 {
            None => f.write_str("ContentStamp(none)"),
            Some(cell) => match cell.stamp.get() {
                None => f.write_str("ContentStamp(pending)"),
                Some(stamp) => f.debug_tuple("ContentStamp").field(stamp).finish(),
            },
        }
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/io/disk/file/content_stamp/tests.rs"]
mod tests;
