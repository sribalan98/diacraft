//! Whether the rows that DiaCraft's data carries for a connector are still of the route the file holds (`fp-s-Geometry`).

use diacraft_doc::{SectionKey, Sheet};

use super::super::moved_line::{leave_out_frame, only_route, rows_of_the_path};
use super::in_a_frame_of_its_own;
use crate::error::OdgError;
use crate::ext::fingerprint::Key;
use crate::ext::names::Gone;
use crate::ext::payload::Tier2;
use crate::ext::tier3::{route_fp, take_route_stamps};
use crate::read::Reader;

/// The section of a shape's outline.
const OUTLINE: &str = "Geometry";

/// **Rows stamped with a route that is not the file's are left out, and the path of the file stands** (`d`: its `svg:d`; another program routed the connector anew, or moved
/// it by one end). With them go the frame they were in and the place of the words, when the line was in a frame of its own (`top`: a shape of the page, whose frame is
/// its own; a member's is the group's) and the words (`words`) stand upright again. Gives the keys of what was left out, which the next save of the shape takes out of its data.
/// Only a connector (`connector`) is judged.
pub(in crate::read::elements::shapes) fn judge_route(
    r: &mut Reader,
    (connector, d, top, words): (bool, Option<&str>, bool, bool),
    native: &mut Sheet,
    tier2: &mut Tier2,
) -> Result<Vec<Key>, OdgError> {
    // (A connector of another program carries no rows: its path is not read for a fingerprint, and costs nothing.)
    if !connector || !tier2.sections.iter().any(|s| s.name.as_str() == OUTLINE) {
        return Ok(Vec::new());
    }
    r.take_bytes(d.map_or(0, str::len))?;
    if take_route_stamps(tier2, d.and_then(route_fp)) != Some(false) {
        return Ok(Vec::new());
    }
    r.take_items(tier2.sections.len().saturating_add(tier2.gone.len()).saturating_add(native.sections.len()))?;
    let mut stale: Vec<Key> = Vec::new();
    for section in tier2.sections.iter().filter(|s| s.name.as_str() == OUTLINE) {
        stale.push(Key::Section(SectionKey::new(OUTLINE, section.ix)));
    }
    let own_frame = !top || in_a_frame_of_its_own(native, tier2);
    // A shape that takes rows from a master keeps the carried section, for its flags, with the rows of the path in place of its own: a row past them is deleted, or the master's would show.
    let of_master = tier2.master.is_some() || tier2.master_shape.is_some();
    match (of_master, only_route(&tier2.sections), only_route(&native.sections)) {
        (true, Some(at), Some(public)) => {
            let rows = |sections: &[std::sync::Arc<diacraft_doc::Section>], at: usize| sections.get(at).map_or(0, |section| section.rows.len());
            r.take_items(rows(&tier2.sections, at).saturating_add(rows(&native.sections, public)))?;
            rows_of_the_path(r, native, tier2, (at, public))?;
        }
        _ => {
            tier2.sections.retain(|s| s.name.as_str() != OUTLINE);
            tier2.gone.retain(|g| !matches!(g, Gone::Section(key) if key.name.as_str() == OUTLINE));
        }
    }
    if own_frame {
        stale.extend(leave_out_frame(r, native, tier2, words)?.into_iter().map(|name| Key::Cell(name.to_owned())));
    }
    r.warn("diacraft_stale", || {
        "a connector that another program routed anew is read with the path of the drawing; the rows it had are left out".to_owned()
    });
    Ok(stale)
}
