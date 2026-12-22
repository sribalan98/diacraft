//! The picture a position holds, if any: its width over its height, whether it is hidden, and whether its `frame` member holds it (the group form), whose box is the member's own and which writes no text block.

use super::super::org_picture;
use diacraft_doc::Document;
use diacraft_doc::ShapeRef;

/// The picture a position holds, if any: its width over its height, whether it is hidden, and whether its `frame` member holds it (the group form), whose
/// box is the member's own and which writes no text block.
#[derive(Clone, Copy)]
pub(super) struct Held {
    pub(super) aspect: f64,
    pub(super) hidden: bool,
    pub(super) on_frame: bool,
}

impl Held {
    pub(super) fn of(doc: &Document, at: &ShapeRef) -> Option<Held> {
        let (holder, on_frame) = match org_picture::holder(doc, at) {
            org_picture::Holder::Own(own) => (own, false),
            org_picture::Holder::Frame { frame, .. } => (frame, true),
            org_picture::Holder::None => return None,
        };
        let foreign = doc.shape(&holder)?.foreign.as_ref().filter(|f| f.picture.is_some())?;
        Some(Held { aspect: org_picture::aspect_of(foreign), hidden: org_picture::state(doc, at).hidden, on_frame })
    }
}
