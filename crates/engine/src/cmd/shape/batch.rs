//! One master dropped at many places in one edit (`data.create_shapes`): the master is found once, each shape gets what the drop of one gets, and the page grows once, after the last.
//! A page that grew under the drops moved its origin, and each later shape landed a page lower.

use std::sync::Arc;

use diacraft_doc::Document;

use super::dropping::{self, DropPlace, Landing};
use crate::Session;
use crate::cmd::params::units_per_inch;
use crate::draw::{self, Problem};
use crate::error::{Result, bad};
use crate::stencil::{self, MasterSpec};

/// Where the master is.
enum Found {
    /// A master of a built-in stencil, and the stencil it was asked of.
    BuiltIn(&'static MasterSpec, Option<String>),
    /// A master of the Document Stencil: the drawing's own.
    Own(u32),
    /// A master of a stencil opened from a file.
    Opened(Arc<stencil::OpenedStencil>, Box<stencil::MasterEntry>),
}

/// A master ready to be dropped many times on a page, with what the drops need of the session.
pub(in crate::cmd) struct Batch {
    found: Found,
    page: u32,
    above: u32,
    follow: bool,
    today: jiff::civil::Date,
    now: Option<i64>,
}

/// What a batch dropped: the shapes, in the order of the places, and the highest `ID` given on the page.
pub(in crate::cmd) struct Dropped {
    pub(in crate::cmd) ids: Vec<u32>,
    pub(in crate::cmd) highest: u32,
}

impl Batch {
    /// Finds the master as `shape.drop` does, and reads what the drops need of the session. Refusals are in the words of `cmd`.
    pub(in crate::cmd) fn find(s: &mut Session, page: u32, key: &str, from: Option<&str>, cmd: &str) -> Result<Batch> {
        let missing = |what: &str| bad(cmd, format!("no master `{}` in {what} (see stencil.list)", crate::error::shown(key)));
        let found = match from {
            Some(stencil::document_stencil::ID) => {
                let doc = s.document_or(cmd)?;
                let master = stencil::document_stencil::opened(doc).find(key).map(|entry| entry.id);
                Found::Own(master.ok_or_else(|| missing("the Document Stencil"))?)
            }
            Some(id) if stencil::named_stencil(id).is_none() => {
                let opened = crate::cmd::stencils::stencil_for_use(s, id, cmd)?.ok_or_else(|| {
                    bad(cmd, format!("no stencil `{}` is open (see stencil.list; stencil.open opens a file)", crate::error::shown(id)))
                })?;
                let entry = opened.find(key).cloned().ok_or_else(|| missing(&format!("the stencil `{}`", opened.id())))?;
                Found::Opened(opened, Box::new(entry))
            }
            Some(id) => {
                let spec = stencil::named_stencil(id).and_then(|st| stencil::find_master_in(st, key));
                Found::BuiltIn(spec.ok_or_else(|| missing(&format!("the built-in stencil `{id}`")))?, Some(id.to_owned()))
            }
            None => Found::BuiltIn(stencil::find_master(key).ok_or_else(|| missing("the built-in stencils"))?, None),
        };
        // The `ID`s of the shapes are above every one the session has given on the page and the file it saved from holds (`Session::id_floor`).
        let above = s.id_floor(page);
        let follow = s.apply_theme_to_new_shapes();
        // The day a calendar, a Gantt chart or a timeline a drop builds starts on, and the clock a field of a dropped title block reads.
        let today = crate::schedule::dates::today(s.now()).unwrap_or(jiff::civil::Date::constant(2000, 1, 1));
        Ok(Batch { found, page, above, follow, today, now: s.now() })
    }

    /// Drops a shape at each of `places`, in inches from the page's lower left corner as they stand before the drops. → the shapes; or the place (its index) whose shape could not be made, and why.
    pub(in crate::cmd) fn drop_all(&self, doc: &mut Document, places: &[(f64, f64)]) -> std::result::Result<Dropped, (usize, Problem)> {
        let k = units_per_inch(doc, self.page);
        let mut ids = Vec::with_capacity(places.len());
        let mut above = self.above;
        for (n, &at) in places.iter().enumerate() {
            let id = self.drop_at(doc, k, at, above).map_err(|problem| (n, problem))?;
            above = above.max(draw::page_stats(doc, self.page).map_or(id, |(highest, _)| highest.max(id)));
            ids.push(id);
        }
        draw::fit_page(doc, self.page, &ids).map_err(|problem| (places.len(), problem))?;
        Ok(Dropped { ids, highest: above })
    }

    /// One drop: as `shape.drop` does in its edit, but that the page does not grow (it grows once after all of them).
    fn drop_at(&self, doc: &mut Document, k: f64, (x, y): (f64, f64), above: u32) -> std::result::Result<u32, Problem> {
        let done = match &self.found {
            Found::BuiltIn(spec, from) => {
                let place = DropPlace {
                    page: self.page,
                    spec,
                    from: from.as_deref(),
                    at: (x, y),
                    above,
                    ask: None,
                    read: None,
                    follow: self.follow,
                    today: self.today,
                    now: self.now,
                    into_group: None,
                    fit: false,
                };
                return Ok(dropping::place_dropped(doc, k, &place)?.info.id);
            }
            Found::Own(master) => stencil::drop_own(doc, self.page, *master, (x * k, y * k), above, draw::Follow::Page)?,
            Found::Opened(opened, entry) => stencil::drop_opened(doc, self.page, opened, entry, x * k, y * k, above)?,
        };
        let landing = Landing { page: self.page, at: (x, y), above, ask: None, read: None, follow: self.follow, into_group: None, fit: false };
        Ok(dropping::land(doc, k, done, &landing)?.done.info.id)
    }
}
