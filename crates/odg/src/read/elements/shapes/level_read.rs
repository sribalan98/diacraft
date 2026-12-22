//! The phases of reading the children of a page or a group: the shape elements, the page's own markup and the kept shapes.

use diacraft_container::xml::{El, Node};
use diacraft_doc::Passthrough;

use super::{Built, Cx, Kindof, Numbered, PageCx, Scope, ShapeInput, keep_element, kept_word, note_kept, read_shape, shape_kind};
use crate::error::OdgError;
use crate::ext::docfile::Binding;
use crate::index::PageSource;
use crate::read::Reader;
use crate::read::document::comments;
use crate::read::document::layers;
use crate::read::values::names::{Names, Ns};
use crate::write::elements::groups::FaceMark;

/// What reading one level needs.
pub(super) struct LevelIn<'a, 'c, 's, 't> {
    pub(super) names: &'a mut Names<'t>,
    pub(super) cx: &'a mut Cx<'c>,
    pub(super) pcx: &'a mut PageCx,
    pub(super) sc: &'a mut Scope<'s, 't>,
    pub(super) is_page: bool,
}

/// What one level holds while it is read.
pub(super) struct LevelOut {
    pub(super) shapes: Vec<Built>,
    pub(super) passthrough: Passthrough,
    pub(super) face: Option<(Built, FaceMark)>,
    pub(super) layer_sets: usize,
    pub(super) kept_shapes: Vec<usize>,
}

/// Reads the children of `parent`: each shape element read or kept, the other children kept in the passthrough.
pub(super) fn read_children<'t>(r: &mut Reader, parent: &'t El, input: &mut LevelIn<'_, '_, '_, 't>, out: &mut LevelOut) -> Result<(), OdgError> {
    for node in &parent.children {
        let Node::El(child) = node else { continue };
        let mark = input.names.enter(child);
        let modelled_before = out.shapes.len();
        read_child(r, child, parent, modelled_before, input, out)?;
        input.names.leave(mark);
    }
    Ok(())
}

/// One child element of a level.
fn read_child<'t>(
    r: &mut Reader,
    child: &'t El,
    parent: &'t El,
    modelled_before: usize,
    input: &mut LevelIn<'_, '_, '_, 't>,
    out: &mut LevelOut,
) -> Result<(), OdgError> {
    match shape_kind(input.names, child) {
        Some(kind) => read_shape_child(r, child, parent, kind, modelled_before, input, out),
        None if input.is_page => read_page_child(r, child, modelled_before, input, out),
        None => {
            r.keep(kept_word(input.names, child, false));
            keep_element(r, input.names, &mut out.passthrough, modelled_before, child)
        }
    }
}

/// A shape element of the level.
fn read_shape_child<'t>(
    r: &mut Reader,
    child: &'t El,
    parent: &'t El,
    kind: Kindof,
    modelled_before: usize,
    input: &mut LevelIn<'_, '_, '_, 't>,
    out: &mut LevelOut,
) -> Result<(), OdgError> {
    let Numbered { ordinal, id, copy, bound, face: figure, .. } = input.sc.numbers.get(&(child as *const El as usize)).copied().unwrap_or(Numbered {
        ordinal: 0,
        id: 0,
        copy: false,
        kind,
        modelled: false,
        bound: Binding::No,
        face: None,
    });
    match read_shape(
        r,
        ShapeInput {
            names: &mut *input.names,
            cx: &mut *input.cx,
            el: child,
            kind,
            pcx: &mut *input.pcx,
            sc: &mut *input.sc,
            numbered: (ordinal, id, copy, bound),
        },
    )? {
        // A group's face is the group's, and no shape of the level.
        Some(built) if figure.is_some() => {
            let group = input.sc.numbers.get(&(parent as *const El as usize)).map_or(0, |g| g.ordinal);
            input.sc.index.note_face(ordinal, group);
            out.face = figure.map(|mark| (built, mark));
        }
        // A deleted-member marker on an element (item 7): no shape of the index, of the high-water mark or of any count.
        Some(built) if built.shape.del => {
            input.sc.index.note_marker(ordinal);
            out.shapes.push(built);
        }
        Some(mut built) => {
            input.sc.index.note(ordinal, id, true);
            if copy {
                input.sc.index.note_copy(id);
            }
            if built.tier2 {
                input.sc.index.note_tier2(id);
                input.sc.index.note_shape_colour_formulas(id, &built.shape.sheet, |n| r.take_items(n))?;
                input.sc.index.note_run_colour_rows(id, &built.shape.sheet, |n| r.take_items(n))?;
            }
            if input.is_page {
                built.index_stale(&mut input.sc.index);
            }
            if let Some(natives) = built.natives.take() {
                input.sc.index.note_natives(id, natives);
            }
            r.report.stats.shapes = r.report.stats.shapes.saturating_add(1);
            out.shapes.push(built);
        }
        None => {
            note_kept(r, child, input.sc.numbers, &mut input.sc.index);
            keep_element(r, input.names, &mut out.passthrough, modelled_before, child)?;
            out.kept_shapes.push(modelled_before);
        }
    }
    Ok(())
}

/// A child of a page that is no shape element.
fn read_page_child<'t>(
    r: &mut Reader,
    child: &'t El,
    modelled_before: usize,
    input: &mut LevelIn<'_, '_, '_, 't>,
    out: &mut LevelOut,
) -> Result<(), OdgError> {
    match input.names.element(child) {
        // A page's own layer set is read for its `Layer` rows, and held whole beside them, as the page's other markup is.
        (Ns::Draw, "layer-set") => {
            // Only the first is read, and it is held beside its rows unless they say all of it.
            out.layer_sets += 1;
            if out.layer_sets > 1 || !layers::rows_say_all(input.names, child) {
                keep_element(r, input.names, &mut out.passthrough, modelled_before, child)?;
            }
        }
        // A page's comment is the document's, and no markup is kept beside it, unless the model cannot hold it exactly.
        (ns, "annotation") if comments::is_annotation(ns, "annotation") && matches!(input.sc.index.source, PageSource::Page(_)) => {
            if !comments::take(r, input.names, child, &mut input.pcx.annotations)? {
                r.keep("annotation");
                keep_element(r, input.names, &mut out.passthrough, modelled_before, child)?;
            }
        }
        _ => {
            r.keep("page_child");
            keep_element(r, input.names, &mut out.passthrough, modelled_before, child)?;
        }
    }
    Ok(())
}

/// A copy written from the model puts the shapes it keeps unmodelled after the ones it models: one that had a modelled shape over it is then drawn over that shape, and
/// the open names it.
pub(super) fn warn_moved(r: &mut Reader, out: &LevelOut) {
    let moved = out.kept_shapes.iter().filter(|before| **before < out.shapes.len()).count();
    if moved > 0 {
        r.not_kept("shape_order", moved as u64);
    }
}
