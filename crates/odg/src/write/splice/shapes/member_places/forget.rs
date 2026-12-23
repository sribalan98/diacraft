//! Take out of a file the position records of group members whose positions the save did not measure.
//!
//! A record says where an earlier save put a member, from the corner of its group. A save that changes the group moves that corner or the member, and a read that found the old record would take the change
//! for another program's and leave the member's formula out. A member without a record is judged by nothing, and keeps its formula. The members of every other group keep their records.
//!
//! What this holds is what the edit held, whose buffers are gone by now: a part twice, and the package made again.
use std::collections::HashSet;

use super::super::super::super::markup::scan::{Ask, Fam, PartKind, Scan, scan_part_asking};
use super::super::super::super::{Changes, Limits, Source, WriteError, WriteWork, splice::package::archive};
use super::super::super::Splicer;
use super::super::super::attrs::TagEdit;
use super::Members;
use crate::ext::member_positions::ATTR;
use crate::index::PageSource;
use crate::package::Opened;
use crate::read::values::names::Ns;

/// The file of `bytes`, the package `package` or a flat document where there is none, without the records of the members `selected`, and of the members of the groups among them. `None` where it has none.
pub(super) fn forget(
    bytes: &[u8],
    package: Option<&mut Opened<'_>>,
    selected: &Members,
    limits: &Limits,
    work: &mut WriteWork,
) -> Result<Option<Vec<u8>>, WriteError> {
    let Some(opened) = package else { return forget_in_part(&mut Source::Flat(bytes), PartKind::Content, selected, limits, work) };
    let mut changes = Changes::default();
    for (kind, name) in [(PartKind::Content, "content.xml"), (PartKind::Styles, "styles.xml")] {
        if let Some(part) = forget_in_part(&mut Source::Package(opened), kind, selected, limits, work)? {
            changes.replace.insert(name.to_owned(), part);
        }
    }
    if changes.replace.is_empty() { Ok(None) } else { archive::assemble(opened, &changes, limits, work).map(Some) }
}

/// The part `kind` without the records in the styles that the members `selected` name.
fn forget_in_part(
    source: &mut Source<'_, '_>,
    kind: PartKind,
    selected: &Members,
    limits: &Limits,
    work: &mut WriteWork,
) -> Result<Option<Vec<u8>>, WriteError> {
    let flat = source.is_flat();
    let Some(bytes) = source.part(if kind == PartKind::Content { "content.xml" } else { "styles.xml" }, work)? else { return Ok(None) };
    if !bytes.windows(ATTR.len()).any(|at| at == ATTR.as_bytes()) {
        return Ok(None);
    }
    let mut scan = scan_part_asking(&bytes, kind, &Ask { styles: true, ..Ask::default() }, limits, work)?;
    let mut names = styles_of(&bytes, kind, &mut scan, selected, work)?;
    if flat {
        // The master pages of a flat drawing are in the one part too, with their styles among the others.
        let mut masters = scan_part_asking(&bytes, PartKind::Styles, &Ask::default(), limits, work)?;
        names.extend(styles_of(&bytes, PartKind::Styles, &mut masters, selected, work)?);
    }
    let mut splice = Splicer::new(&bytes);
    work.charge_steps(scan.defs.len())?;
    for def in scan.defs.iter().filter(|def| def.family == Fam::Graphic && names.contains(&def.name)) {
        let Some(props) = def.props.first().copied().flatten() else { continue };
        let tag = TagEdit::untracked(&bytes, props.open, props.scope, work)?;
        if let Some(at) = tag.find(&mut scan.scopes, Ns::Diacraft, ATTR, work) {
            tag.remove(&mut splice, at)?;
        }
    }
    splice.apply_if_changed(work, limits)
}

/// The names of the styles of the shapes `selected` of a part's pages, and of the members of the groups among them.
fn styles_of(bytes: &[u8], kind: PartKind, scan: &mut Scan, selected: &Members, work: &mut WriteWork) -> Result<HashSet<String>, WriteError> {
    let mut names = HashSet::new();
    for (at, page) in scan.pages.iter().enumerate() {
        let source = if kind == PartKind::Content { PageSource::Page(at) } else { PageSource::MasterPage(at) };
        work.charge_steps(page.shapes.len())?;
        for (shape, ordinal) in page.shapes.iter().zip(1u32..) {
            if !selected.contains(&(source, ordinal)) && !selected.contains(&(source, shape.parent)) {
                continue;
            }
            let tag = TagEdit::untracked(bytes, shape.open, shape.scope, work)?;
            if let Some(at) = tag.find(&mut scan.scopes, Ns::Draw, "style-name", work) {
                names.insert(tag.read_text(at));
            }
        }
    }
    Ok(names)
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/odg/src/write/splice/shapes/member_places/forget/tests.rs"]
mod tests;
