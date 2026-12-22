//! The phases of restyling one shape's automatic style.

use std::sync::Arc;

use diacraft_doc::Sheet;

use crate::ext::payload::Tier2;
use crate::read::values::names::Ns;
use crate::write::elements::own::Tier2Edit;
use crate::write::markup::scan::{Fam, ScanShape};
use crate::write::splice::attrs::TagEdit;
use crate::write::styling::stylemap::{GRAPHIC, Op, StyleEdit, Val};
use crate::write::{WriteError, elements};

use super::{MergedDia, ops_of};

type DiaWritten = (Option<Vec<(String, String)>>, Option<Arc<Tier2>>);

/// The restyle of a shape, phase by phase: the style edit's operations, and the style or its copy written with them.
pub(super) fn restyle(
    ed: &mut elements::frame::Editor<'_, '_>,
    shape: &ScanShape,
    edit: &StyleEdit,
    grow: bool,
    tier2: Option<&Tier2Edit>,
    page_at: usize,
    extra: Vec<Op>,
) -> Result<Option<Arc<Tier2>>, WriteError> {
    let (mut ops, more) = restyle_ops(edit, extra)?;
    // The parent the shape's automatic style names after the edit, when its links changed: the name of the style sheet the links name, or none for the root.
    let parent = restyle_parent(ed, edit)?;
    let mut tag = TagEdit::new(ed.bytes, shape.open, shape.scope, ed.work)?;
    let at = tag.find(&mut ed.scopes, Ns::Draw, "style-name", ed.work);
    let current = at.map(|a| tag.text(a));
    let (held, live) = restyle_held(ed, current.as_deref())?;
    let shadow = restyle_shadow(ed, held, tier2, &ops)?;
    let (dia, carried) = restyle_dia(ed, held, tier2, page_at, shadow.as_ref())?;
    // A change of the line's weight changes the width of a marker of DiaCraft's own that the style names (the row: the width is the spread times `S`, which has the
    // weight in it); a marker of another make, or one the style does not name itself, keeps the width the file gives it.
    if let Some(i) = held {
        ops.extend(restyle_weight(ed, i, edit)?);
    }
    // The markers the style names after the edit (those of the cells that changed, and those the weight wrote again) are the save's to put in `office:styles`.
    ed.note_markers(&ops);
    let has_grow = restyle_has_grow(ed, held)?;
    if grow && !has_grow {
        ops.push(Op { prop: GRAPHIC, ns: Ns::Draw, local: "auto-grow-height", val: Val::Text("false".to_owned()) });
    } else if edit.is_empty() && dia.is_none() && !more {
        return Ok(None);
    }
    let mut wrote: Vec<(Ns, &'static str)> = Vec::new();
    match held {
        // The shape alone names the style: it is edited where it stands.
        Some(i) if live <= 1 => {
            let def = ed.def_of(i)?;
            // What was decoded of the style stays in the book: a decode reads the attributes **the file has** (`owned_dia` reads the part as it was, and the splice
            // holds every edit apart from it), so the style as it will be is never what a second decode would see, and an entry for it is what a fresh decode
            // gives (the statement that took the entry out here changed nothing and no test could tell it, so it is gone).
            ed.edit_in_place(&def, &ops, dia.as_deref())?;
            ed.set_parent(&def, parent.as_ref())?;
        }
        // Others name it too: the shape gets a copy, put after the original.
        Some(i) => {
            let def = ed.def_of(i)?;
            // The copy holds the whole style: charged against what the reader reads of one part before it is made.
            let items = ed.style_items(&def)?.saturating_add(ops.len() as u64);
            ed.work.charge_tree_items(items, ed.limits)?;
            let book = ed.book_mut()?;
            let name = book.names.next(Fam::Graphic);
            if let Some(slot) = book.live.get_mut(i) {
                *slot -= 1;
            }
            let copy = ed.clone_style(&def, &name, &ops, dia.as_deref(), parent.as_ref(), &mut wrote)?;
            ed.splicer.insert(def.end, copy);
            ed.name_style(&mut tag, at, &name)?;
            ed.noted(&name, wrote)?;
        }
        // A common style, or none: a new automatic style that names it as its parent, put at the end of `office:automatic-styles`.
        None => {
            let name = ed.book_mut()?.names.next(Fam::Graphic);
            // The parent is the common style the shape names, or the one its links name now.
            let parent_name = match &parent {
                Some(now) => now.as_deref(),
                None => current.as_deref(),
            };
            let text = ed.new_style(&name, parent_name, &ops, dia.as_deref().unwrap_or(&[]), &mut wrote)?;
            ed.put_style(text)?;
            ed.name_style(&mut tag, at, &name)?;
            ed.noted(&name, wrote)?;
        }
    }
    Ok(carried)
}

/// What the caller says besides the restyle: a flipped picture's `style:mirror` and the colour of an extrusion's sides.
fn restyle_ops(edit: &StyleEdit, extra: Vec<Op>) -> Result<(Vec<Op>, bool), WriteError> {
    let mut ops = ops_of(edit)?;
    let more = !extra.is_empty();
    ops.extend(extra);
    Ok((ops, more))
}

/// The parent the shape's automatic style names after the edit, when its links changed: the name of the style sheet the links name, or none for the root.
fn restyle_parent(ed: &elements::frame::Editor<'_, '_>, edit: &StyleEdit) -> Result<Option<Option<String>>, WriteError> {
    match edit.parent {
        None => Ok(None),
        Some(0) => Ok(Some(None)),
        Some(id) => Ok(Some(Some(
            ed.style_names.get(&id).cloned().ok_or(WriteError::Unsupported("a shape's links naming a style sheet whose name the file cannot say"))?,
        ))),
    }
}

fn restyle_held(ed: &elements::frame::Editor<'_, '_>, current: Option<&str>) -> Result<(Option<usize>, i64), WriteError> {
    let book = ed.book.as_ref().ok_or(WriteError::Mismatch("a restyle without the styles of the part"))?;
    let held = current.and_then(|n| book.graphic(n));
    if let Some(name) = current
        && held.is_none()
        && book.is_automatic(name)
    {
        return Err(WriteError::Unsupported("a shape whose style names an automatic style that is not one of the graphic family"));
    }
    Ok((held, held.and_then(|i| book.live.get(i).copied()).unwrap_or(0)))
}

/// The shadow the style says after the edit, where the edit changed it: DiaCraft's data of the shadow is made against it.
fn restyle_shadow(
    ed: &mut elements::frame::Editor<'_, '_>,
    held: Option<usize>,
    tier2: Option<&Tier2Edit>,
    ops: &[Op],
) -> Result<Option<Sheet>, WriteError> {
    match tier2 {
        Some(t) if t.shadow => Ok(Some(ed.shadow_after(held, ops)?)),
        _ => Ok(None),
    }
}

/// What DiaCraft's extension carries of the shape after this edit, when it is not what the style carries now.
fn restyle_dia(
    ed: &mut elements::frame::Editor<'_, '_>,
    held: Option<usize>,
    tier2: Option<&Tier2Edit>,
    page_at: usize,
    shadow: Option<&Sheet>,
) -> Result<DiaWritten, WriteError> {
    let merged: Option<MergedDia> = match tier2 {
        Some(t) => ed.merged_dia(held, t, page_at, shadow)?,
        None => None,
    };
    Ok(match merged {
        Some((attrs, carried)) => (Some(attrs), Some(Arc::new(carried))),
        None => (None, None),
    })
}

/// The operations a change of the line's weight makes: the widths and the dashes of DiaCraft's own markers and dashes.
fn restyle_weight(ed: &mut elements::frame::Editor<'_, '_>, i: usize, edit: &StyleEdit) -> Result<Vec<Op>, WriteError> {
    // The same for the form of a dash of DiaCraft's own, which follows the cap.
    let mut ops = ed.marker_widths_after_weight(i, edit)?;
    let dash = ed.dash_after_cap(i, edit)?;
    ops.extend(dash);
    Ok(ops)
}

/// The style says already whether the frame grows with its text, or it does not: only an attribute of its own counts ("has none").
fn restyle_has_grow(ed: &mut elements::frame::Editor<'_, '_>, held: Option<usize>) -> Result<bool, WriteError> {
    match held {
        Some(i) => {
            let def = ed.def_of(i)?;
            match def.props.first().copied().flatten() {
                Some(props) => {
                    let style_tag = TagEdit::untracked(ed.bytes, props.open, props.scope, ed.work)?;
                    Ok(style_tag.find(&mut ed.scopes, Ns::Draw, "auto-grow-height", ed.work).is_some())
                }
                None => Ok(false),
            }
        }
        None => Ok(false),
    }
}
