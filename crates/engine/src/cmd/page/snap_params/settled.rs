//! A read of a page whose index of the shapes and set of targets were made of the document as it is before the edit that will ask it ([`read_before_edit`]), so that the edit's draft can ask it and make nothing in it: the type is what a command that snaps inside its edit takes.

use std::sync::Arc;

use crate::session::Session;
use crate::snap::{Kind, SnapPage, SnapSettings, make_ready};

/// A read of a page whose index of the shapes and set of targets were made of the document as it is before the edit that will ask it ([`read_before_edit`]), so that the edit's
/// draft can ask it and make nothing in it: the type is what a command that snaps inside its edit takes.
pub(in crate::cmd) struct Settled(Arc<SnapPage>);

impl Settled {
    pub(in crate::cmd) fn page(&self) -> &SnapPage {
        &self.0
    }
}

/// The read of `page` that a command snaps on: **the one the session kept** (`Session::kept_snap_page`: the window's reader made its index of the shapes and its targets there,
/// so the command builds none), else a read of its own, which is what a command did before the cache and costs what it did (a cold page). `None` for a page that is not there.
///
/// **Ask it with the document the command has before its edit.** The read has an index of the shapes and a set of targets that are made once, lazily, by whoever asks first, and the
/// session keeps the read for its revision past a command that fails (a batch whose next step does puts the revision back): what was made of a draft of the document that was
/// thrown away would stay in it. A command that snaps inside its own edit, with the draft, takes [`read_before_edit`] instead.
pub(in crate::cmd) fn read_for(s: &Session, page: u32) -> Option<Arc<SnapPage>> {
    s.kept_snap_page(page).or_else(|| s.document().and_then(|doc| SnapPage::read(doc, page)).map(Arc::new))
}

/// [`read_for`] for a command that snaps **inside its own edit**, with the draft of the document (a drop snaps the shape it has just made, which the draft holds and the document does
/// not): the page is made ready here, **before the edit, of the document as it is**, for the one query the drop makes (a box, put down, no frame: [`Kind::Box`], moving nothing the
/// index holds), as the window's reader makes it ready for a drop's preview. The draft then asks a read that has what it needs made, and makes nothing in it (the index made of the
/// draft would hold the new shape in a read the session kept past a batch that failed, and the next snapped move would line up with a shape that was not
/// there). Made ready, a page costs what the command's own query would have made of it, and nothing where the settings snap to no shape.
pub(in crate::cmd) fn read_before_edit(s: &Session, page: u32) -> Option<Settled> {
    let read = read_for(s, page)?;
    if let Some(doc) = s.document() {
        make_ready(doc, &read, &SnapSettings::of(doc), &[], Kind::Box { framed: false });
    }
    Some(Settled(read))
}
