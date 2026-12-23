//! What a person's rename of a shape keeps reading it.
//!
//! A formula or a link that read the shape by its name reads it by `Sheet.<ID>` instead, so no value changes. A formula that reads the shape's name (`NAME()`) is worked out again.
//! [`Renames`] does this for the renames of one edit: it looks at the drawing before a name is written, follows each rename once it is written, and makes what they share at the end.

#[cfg(not(test))]
#[path = "rename/uncounted.rs"]
mod counts;
mod named_links;
mod renames;

use std::sync::Arc;

use diacraft_doc::{Document, FormulaSlot, ShapeList, ShapeRef, Sheet, SheetRef, Style};
use diacraft_formula::Qualifier;

use crate::draw::change_ids::{self, Move};
use crate::draw::remap::cells;
use crate::error::shown;
pub(crate) use renames::Renames;

/// The style sheets every drawing has of its own, which keep their names.
const BUILT_IN_STYLES: [&str; 7] = ["No Style", "Text Only", "None", "Normal", "Guide", "Theme", "Connector"];

/// The most characters of a name.
const MAX_NAME_CHARS: usize = 255;
/// The longest name another shape or style may hold and still be the same name in another case, in bytes: a longer one is no name a person can type.
const MAX_COMPARED_BYTES: usize = 4_096;

/// A rename in progress: what [`Renames::plan`] read of the shape before its name was written.
pub(crate) struct Renaming {
    page: u32,
    moved: Move,
    captured: Option<(Arc<str>, u32)>,
}

/// A name a command may write: trimmed, 1 to [`MAX_NAME_CHARS`] characters and no control character.
pub(crate) fn checked_name(text: &str) -> std::result::Result<&str, &'static str> {
    let name = text.trim();
    // A name of more bytes than the longest one can hold in characters is refused without a pass over it.
    if name.is_empty() || name.len() > MAX_NAME_CHARS.saturating_mul(4) || name.chars().count() > MAX_NAME_CHARS {
        return Err("A name is 1 to 255 characters.");
    }
    if name.chars().any(char::is_control) {
        return Err("A name has no control character.");
    }
    Ok(name)
}

/// Whether `held` is `name` in any letter case.
pub(crate) fn same_name(held: Option<&str>, name: &str) -> bool {
    held.is_some_and(|held| held.len() <= MAX_COMPARED_BYTES && held.to_lowercase() == name.to_lowercase())
}

/// Why `name` cannot be the name of the shape of `ID` `id`: it reads `Sheet.<number>` with another number.
pub(crate) fn reads_as_another(name: &str, id: u32) -> Option<String> {
    let (word, number) = name.split_once('.')?;
    let other = word.eq_ignore_ascii_case("Sheet") && number.parse::<u64>().is_ok_and(|n| n != u64::from(id));
    other.then(|| format!("{} reads as the shape of that number: give the shape another name.", shown(name)))
}

/// Whether another shape of the level holds `name`, as its `Name` or its `NameU`, in any case.
pub(crate) fn held_by_a_peer(doc: &Document, at: &ShapeRef, name: &str) -> bool {
    let this = at.path.last().and_then(|p| usize::try_from(*p).ok());
    level_of(doc, at).is_some_and(|list| {
        list.iter()
            .enumerate()
            .filter(|(place, shape)| Some(*place) != this && !shape.del)
            .any(|(_, shape)| same_name(shape.name.as_deref(), name) || same_name(shape.name_u.as_deref(), name))
    })
}

/// Whether `style` is one of the style sheets that keep their names: the root, and a sheet called as a built-in one is, in any letter case.
pub fn is_built_in_style(style: &Style) -> bool {
    style.id == 0
        || [style.name.as_deref(), style.name_u.as_deref()]
            .into_iter()
            .flatten()
            .any(|held| BUILT_IN_STYLES.iter().any(|built| built.eq_ignore_ascii_case(held)))
}

/// The shapes of the level of `at`, the shape at `at` among them.
pub(crate) fn level_of<'d>(doc: &'d Document, at: &ShapeRef) -> Option<&'d ShapeList> {
    let (_, parent) = at.path.split_last()?;
    if parent.is_empty() {
        doc.shapes_of(at.owner)
    } else {
        doc.shape(&ShapeRef { owner: at.owner, path: parent.to_vec() }).map(|group| &group.children)
    }
}

/// The whole name `name` and the `ID` of the shape of its level that a formula reads by it now, as a name and an `ID` or as a master's stem and an `ID`, when the shape
/// at `at` is about to take that whole name.
fn captured(doc: &Document, at: &ShapeRef, name: &str) -> Option<(Arc<str>, u32)> {
    let (head, id) = diacraft_calc::name_and_id(name)?;
    let renamed = usize::try_from(*at.path.last()?).ok()?;
    let reads = |(place, shape): (usize, &Arc<diacraft_doc::Shape>)| {
        place != renamed
            && !shape.del
            && shape.id == id
            && match shape.name_u.as_deref().or(shape.name.as_deref()) {
                Some(held) => held == head,
                None => change_ids::stem_of(doc, shape).is_some_and(|stem| &*stem == head),
            }
    };
    level_of(doc, at)?.iter().enumerate().any(reads).then(|| (Arc::from(name), id))
}

/// The sheet a walk of page `page` is at.
fn holder_of(page: u32, path: Option<&[u32]>) -> SheetRef {
    match path {
        None => SheetRef::Page(page),
        Some(path) => SheetRef::Shape(ShapeRef { owner: diacraft_doc::Owner::Page(page), path: path.to_vec() }),
    }
}

/// Whether a formula of `sheet` reads the style of the universal name `name`, `Styles!<name>!`.
pub(crate) fn reads_style(sheet: &Arc<Sheet>, name: &str) -> bool {
    cells(sheet).into_iter().any(|(_, cell)| {
        let FormulaSlot::Local(formula) = &cell.formula else { return false };
        change_ids::holds(&formula.source, b"styles") && reads_style_named(&formula.source, name)
    })
}

/// Whether a reference of `source` names the style `name` after `Styles`.
fn reads_style_named(source: &str, name: &str) -> bool {
    let Ok(spans) = diacraft_formula::reference_spans(source) else { return false };
    spans.iter().any(|span| {
        matches!(
            span.reference.qualifiers.as_slice(),
            [Qualifier::Path(styles), Qualifier::Path(style), ..]
                if styles.len() == 1
                    && styles.first().is_some_and(|s| s.name.eq_ignore_ascii_case("Styles"))
                    && style.first().is_some_and(|s| &*s.name == name)
        )
    })
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/data/rename/counts.rs"]
mod counts;

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/data/rename/tests.rs"]
mod tests;
