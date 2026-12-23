//! The phases of reading the children of a page or a group: the shape elements, those in hyperlinks among them, and the page's own markup.

use diacraft_container::xml::{El, Node};
use diacraft_doc::Passthrough;

use super::links::{self, OpenLink};
use super::{Built, Cx, Kindof, Numbered, PageCx, Scope, ShapeInput, keep_element, kept_word, read_shape, shape_kind};
use crate::error::OdgError;
use crate::ext::docfile::Binding;
use crate::index::{GivenAlt, PageShapes, PageSource};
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
    /// The hyperlinks the walk of the level is in, the outermost first.
    pub(super) links: Vec<OpenLink>,
}

/// What one level holds while it is read.
pub(super) struct LevelOut {
    pub(super) shapes: Vec<Built>,
    pub(super) passthrough: Passthrough,
    pub(super) face: Option<(Built, FaceMark)>,
    pub(super) layer_sets: usize,
}

/// Reads the children of `parent`: each shape element read, the other children kept in the passthrough. What each child of a page cost is measured ([`Reader::child_done`]), and a read that
/// keeps no shapes lets go of what it made before the next is read.
pub(super) fn read_children<'t>(r: &mut Reader, parent: &'t El, input: &mut LevelIn<'_, '_, '_, 't>, out: &mut LevelOut) -> Result<(), OdgError> {
    for node in &parent.children {
        let Node::El(child) = node else { continue };
        let mark = input.names.enter(child);
        let start = input.is_page.then(|| r.child_start());
        read_child(r, child, parent, input, out)?;
        if let Some(start) = start {
            if !r.keeps_shapes() {
                let_go(input, out);
            }
            r.child_done(start);
        }
        input.names.leave(mark);
    }
    Ok(())
}

/// Lets go of what a child of a page made: its shapes and kept markup, its glued ends, its places in the index and its comment. The steps that follow the page's children are given a page that has none
/// of them.
fn let_go(input: &mut LevelIn<'_, '_, '_, '_>, out: &mut LevelOut) {
    out.shapes.clear();
    out.passthrough = Passthrough::new();
    let scope = &mut input.sc;
    scope.connects.clear();
    scope.glued.clear();
    scope.index = PageShapes::new(scope.index.source);
    input.pcx.annotations.taken.clear();
}

/// One child element of a level, or of a hyperlink in it (`parent` is the page's or the group's element all the same).
pub(super) fn read_child<'t>(
    r: &mut Reader,
    child: &'t El,
    parent: &'t El,
    input: &mut LevelIn<'_, '_, '_, 't>,
    out: &mut LevelOut,
) -> Result<(), OdgError> {
    let modelled_before = out.shapes.len();
    match shape_kind(input.names, child) {
        Some(kind) => read_shape_child(r, child, parent, kind, input, out),
        None if input.sc.links.contains(&(child as *const El as usize)) => links::read_link(r, child, parent, input, out),
        // A hyperlink round no shape is markup of the page or of the group.
        None if links::is_link(input.names, child) => {
            r.keep(links::WORD);
            keep_element(r, input.names, &mut out.passthrough, modelled_before, child)
        }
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
    input: &mut LevelIn<'_, '_, '_, 't>,
    out: &mut LevelOut,
) -> Result<(), OdgError> {
    let Numbered { ordinal, id, copy, bound, face: figure, .. } = input.sc.numbers.get(&(child as *const El as usize)).copied().unwrap_or(Numbered {
        ordinal: 0,
        id: 0,
        copy: false,
        modelled: false,
        bound: Binding::No,
        face: None,
    });
    let mut built = read_shape(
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
    )?;
    // A group's face is the group's, and no shape of the level.
    if let Some(mark) = figure {
        let group = input.sc.numbers.get(&(parent as *const El as usize)).map_or(0, |g| g.ordinal);
        input.sc.index.note_face(ordinal, group);
        out.face = Some((built, mark));
        return Ok(());
    }
    links::hold(r, &mut input.links, &mut built)?;
    // A deleted-member marker on an element (item 7): no shape of the index, of the high-water mark or of any count.
    if built.shape.del {
        input.sc.index.note_marker(ordinal);
        r.holds_shape();
        out.shapes.push(built);
        return Ok(());
    }
    input.sc.index.note(ordinal, id);
    if copy {
        input.sc.index.note_copy(id);
    }
    if built.tier2 {
        input.sc.index.note_tier2(id);
        input.sc.index.note_shape_colour_formulas(id, &built.shape.sheet, |n| r.take_items(n))?;
        input.sc.index.note_run_colour_rows(id, &built.shape.sheet, |n| r.take_items(n))?;
    }
    if let Some((link, rows)) = built.given_alt.take() {
        input.sc.index.note_given_alt(GivenAlt { id, link, rows });
    }
    if input.is_page {
        built.index_stale(&mut input.sc.index);
    }
    if let Some(natives) = built.natives.take() {
        input.sc.index.note_natives(id, natives);
    }
    r.report.stats.shapes = r.report.stats.shapes.saturating_add(1);
    r.holds_shape();
    out.shapes.push(built);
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
