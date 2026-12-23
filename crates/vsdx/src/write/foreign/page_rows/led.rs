//! Where the relationship a shape names leads, found from the parts of the pages the shape may have come from. **A shape for which two of them lead to different places is given neither**
//! ([`Led::Unclear`]): a wrong object in the file is worse than a picture alone, which the save says ([`Carried::words`](super::Carried::words)).

use std::sync::Arc;

use diacraft_doc::{ForeignData, Placed};

use super::sources::Origin;
use super::{Lead, Leads, R};

/// Where the relationship a shape names leads.
#[derive(Clone, Debug)]
pub(in crate::write) enum Led {
    /// To nothing that is found.
    Nowhere,
    To(Lead),
    /// To two places or more that differ, and nothing says which is the shape's.
    Unclear,
}

impl Led {
    /// With one more place it may lead to.
    pub(super) fn or(self, lead: Lead) -> Led {
        match self {
            Led::Nowhere => Led::To(lead),
            Led::To(there) if there.key() == lead.key() => Led::To(there),
            Led::To(_) | Led::Unclear => Led::Unclear,
        }
    }
}

/// Where the `Rel` of a `ForeignData` leads. `said` is the part the shape says its ids belong to ([`diacraft_doc::Shape::rel_source`]). A shape that says none that is there, known by its looks
/// alone, may have come from a page taken out too, so those are looked at beside the pages there are ([`Leads::gone`]).
pub(super) fn of_foreign<L: Leads>(leads: &mut L, foreign: &Arc<ForeignData>, said: Option<&str>) -> R<Led> {
    let Some(id) = foreign.rel_id.as_deref() else { return Ok(Led::Nowhere) };
    let origin = leads.sources().of(foreign);
    if let Some(part) = known_part(leads, origin.as_ref(), said) {
        return Ok(leads.row(&part, id)?.map_or(Led::Nowhere, Led::To));
    }
    let led = match origin {
        Some(Origin::Alike(at)) => alike(leads, at, id, L::row)?,
        _ => Led::Nowhere,
    };
    let Some(shown) = foreign.picture.as_ref().filter(|_| !foreign.is_picture()) else { return Ok(led) };
    Ok(match (leads.gone(id, shown), led) {
        (Led::Nowhere, led) => led,
        (Led::To(lead), led) => led.or(lead),
        (Led::Unclear, _) => Led::Unclear,
    })
}

/// Where a relationship id of a shape's kept markup leads (`kept.rs`): `list` is the kept nodes the shape holds, `at` the place among them of the node with the id, and `said` the part the shape says
/// its ids belong to. For a shape that says none, a page taken out before the save is not searched: with no picture read, the rows that led to it cannot be told apart.
pub(super) fn of_kept<L: Leads>(leads: &mut L, list: &Arc<Vec<Placed>>, at: usize, id: &str, said: Option<&str>) -> R<Led> {
    let origin = leads.sources().of_kept(list, at, id);
    if let Some(part) = known_part(leads, origin.as_ref(), said) {
        return Ok(leads.kept_row(&part, id)?.map_or(Led::Nowhere, Led::To));
    }
    match origin {
        Some(Origin::Alike(at)) => alike(leads, at, id, L::kept_row),
        _ => Ok(Led::Nowhere),
    }
}

/// The one part that the ids of a shape are known to belong to: the part of the page it shares what it shows with, else the part it says, when that is there.
fn known_part<L: Leads>(leads: &mut L, origin: Option<&Origin>, said: Option<&str>) -> Option<Arc<str>> {
    if let Some(Origin::Page(part)) = origin {
        return Some(Arc::clone(part));
    }
    said.filter(|part| leads.has_source(part)).map(Arc::from)
}

/// Where `id` leads in the parts of the pages that hold what looks like the shape, group `at` of the sources. Answered once for each group, however many shapes ask, and no part is looked at
/// after a second place is found.
fn alike<L: Leads>(leads: &mut L, at: usize, id: &str, row: fn(&mut L, &str, &str) -> R<Option<Lead>>) -> R<Led> {
    if let Some(led) = leads.sources().led(at) {
        return Ok(led);
    }
    let mut led = Led::Nowhere;
    let mut next = 0usize;
    while let Some(part) = leads.sources().part(at, next) {
        next = next.saturating_add(1);
        if let Some(lead) = row(leads, &part, id)? {
            led = led.or(lead);
        }
        if matches!(led, Led::Unclear) {
            break;
        }
    }
    leads.sources().settle(at, led.clone());
    Ok(led)
}
