//! The phases of putting the document's own data into the parts the package is made with.

use std::collections::HashSet;

use diacraft_container::xml::{El, Node};
use diacraft_doc::{DefFamily, Document, KeptStyle, OdfDoc, Page, RawAttrs};

use super::super::sheets::{self, Written};
use super::{FillNames, Left};
use crate::limits::Limits;
use crate::write::markup::kept::Bindings;
use crate::write::markup::scan::PartKind;
use crate::write::styling::dash::DashKey;
use crate::write::{WriteError, WriteWork};

/// The declarations in force where each kind of piece is written, found once before the tree is changed.
pub(super) struct BindingsAt {
    pub(super) faces_at: Bindings,
    pub(super) styles_at: Bindings,
    pub(super) auto_at: Bindings,
    pub(super) masters_at: Bindings,
    pub(super) drawing_at: Bindings,
}

/// What the phases of [`super::put`] read and write as they go.
pub(super) struct State<'a, 'w> {
    pub(super) part: &'a str,
    pub(super) root: &'a mut El,
    pub(super) doc: &'a Document,
    pub(super) held: &'a OdfDoc,
    pub(super) limits: &'a Limits,
    pub(super) pictures: &'a mut FillNames,
    pub(super) slots: Vec<&'a Page>,
    /// The kept styles that repeat a name of their part, left by [`write_kept_styles`] for [`write_repeats`].
    pub(super) repeats: Vec<&'a KeptStyle>,
    pub(super) work: &'w mut WriteWork,
    pub(super) left: usize,
    pub(super) out: Left,
}

/// The bindings in force in each container a piece goes in, found once, before the tree is changed: the root's and the containers' declarations, which are the file's (each is a
/// walk of the declarations on the way, charged).
pub(super) fn container_bindings(state: &mut State<'_, '_>) -> Result<BindingsAt, WriteError> {
    state.work.charge_steps(state.root.attrs.len().saturating_mul(5))?;
    let root = &*state.root;
    Ok(BindingsAt {
        faces_at: crate::write::markup::kept::in_force(root, &["font-face-decls"]),
        styles_at: crate::write::markup::kept::in_force(root, &["styles"]),
        auto_at: crate::write::markup::kept::in_force(root, &["automatic-styles"]),
        masters_at: crate::write::markup::kept::in_force(root, &["master-styles"]),
        drawing_at: crate::write::markup::kept::in_force(root, &["body", "drawing"]),
    })
}

/// The font faces: the same declarations in both parts, as the programs that write both write them.
pub(super) fn write_font_faces(state: &mut State<'_, '_>, faces_at: &Bindings) -> Result<(), WriteError> {
    if super::faces(state.doc).next().is_some()
        && let Some(decls) = super::child_mut(state.root, "font-face-decls")
    {
        for face in super::faces(state.doc) {
            match super::face_tree(face, faces_at, state.work, state.limits, &mut state.left)? {
                Some(made) => decls.children.push(Node::El(made)),
                None => state.out.containers = state.out.containers.saturating_add(1),
            }
        }
    }
    Ok(())
}

/// The named definitions, written in `office:styles` of `styles.xml`, each fill image with its picture's entry.
pub(super) fn write_definitions(state: &mut State<'_, '_>, styles_at: &Bindings) -> Result<(), WriteError> {
    if state.part == "styles.xml"
        && let Some(styles) = super::child_mut(state.root, "styles")
    {
        for definition in state.held.definitions.iter() {
            if definition.family == DefFamily::FillImage {
                // With its picture's entry.
                match super::fill_image(definition, state.doc, styles_at, state.pictures, state.work, state.limits, &mut state.left)? {
                    Some(made) => styles.children.push(Node::El(made)),
                    None => state.out.definitions = state.out.definitions.saturating_add(1),
                }
                continue;
            }
            match super::tree(&definition.element, styles_at, state.work, state.limits, &mut state.left)? {
                Some(made) => styles.children.push(Node::El(made)),
                None => state.out.definitions = state.out.definitions.saturating_add(1),
            }
        }
    }
    Ok(())
}

/// The style sheets the `.odg` reader made, as the common styles they were (`sheets.rs`): after the kept common styles, in the model's order, which is the order the
/// reader numbers them in.
pub(super) fn common_style_sheets(state: &mut State<'_, '_>, styles_at: &Bindings) -> Result<(Vec<El>, Written), WriteError> {
    let sheets = if state.part == "styles.xml" {
        sheets::common_styles(state.doc, styles_at, state.limits, state.work, &mut state.left)?
    } else {
        (Vec::new(), Default::default())
    };
    Ok(sheets)
}

/// Each kept style goes in the part it came from. An automatic drawing-page style of the container `auto` goes in the part of the element that names it: a master page's in `styles.xml`, where the
/// master page finds it, and a page's, or one nothing names, in `content.xml`; but where `styles.xml` has one of the name (`auto-styles`), that one is the master page's and `auto` is the page's.
pub(super) fn write_kept_styles(state: &mut State<'_, '_>, styles_at: &Bindings, auto_at: &Bindings) -> Result<(), WriteError> {
    let named_by = |attrs: &RawAttrs| attrs.get("draw:style-name").map(str::to_owned);
    state.work.charge_steps(state.slots.len().saturating_add(state.held.styles.len()))?;
    let page_styles: HashSet<String> = state.slots.iter().filter_map(|p| p.ext.get().and_then(|d| named_by(&d.odf.kept.raw))).collect();
    let of_styles: HashSet<&str> = state.held.styles.iter().filter(|s| &*s.family == "auto-styles:drawing-page").map(|s| &*s.name).collect();
    let master_styles: HashSet<String> = state
        .slots
        .iter()
        .filter_map(|p| p.ext.get().and_then(|d| named_by(&d.odf.master_page_attrs)))
        .chain(state.held.styles.iter().filter(|s| &*s.family == super::MASTER_FAMILY).filter_map(|s| named_by(&s.element.attrs)))
        .filter(|name| !of_styles.contains(name.as_str()))
        .collect();
    let held = state.held;
    for kept in &held.styles {
        if super::repeated_family(&kept.family).is_some() {
            state.repeats.push(kept);
            continue;
        }
        let named = (master_styles.contains(&*kept.name), page_styles.contains(&*kept.name));
        let Some(container) = super::kept_container(state.part, &kept.family, named) else { continue };
        let bindings = if container == "styles" { styles_at } else { auto_at };
        write_kept_style(state, kept, container, bindings)?;
    }
    Ok(())
}

/// Writes the kept style `kept` whole at the end of `container`: whether it was written. One whose prefix nothing binds is left out and counted.
fn write_kept_style(state: &mut State<'_, '_>, kept: &KeptStyle, container: &str, bindings: &Bindings) -> Result<bool, WriteError> {
    let Some(target) = super::child_mut(state.root, container) else {
        state.out.containers = state.out.containers.saturating_add(1);
        return Ok(false);
    };
    let Some(mut made) = super::tree(&kept.element, bindings, state.work, state.limits, &mut state.left)? else {
        state.out.styles = state.out.styles.saturating_add(1);
        return Ok(false);
    };
    // A style written whole holds what a file of an earlier version takes and 1.4 does not: the form 1.4 takes, the file's carried ([`super::super::forms`]).
    state.out.styles = state.out.styles.saturating_add(super::super::forms::in_1_4_form(&mut made, bindings, state.work)?);
    target.children.push(Node::El(made));
    Ok(true)
}

/// The automatic styles that repeat a name of their part, **after every other style of the package**: a reference finds the first style of a name. The save puts the styles of the shapes before
/// them ([`WriteWork::written_styles`]), and looks for one more style of each such name when it reads back what it made.
pub(super) fn write_repeats(state: &mut State<'_, '_>, auto_at: &Bindings) -> Result<(), WriteError> {
    let kind = if state.part == "content.xml" { PartKind::Content } else { PartKind::Styles };
    state.work.written_styles.repeats.retain(|(part, _, _)| *part != kind);
    for kept in std::mem::take(&mut state.repeats) {
        let Some(family) = super::repeated_family(&kept.family) else { continue };
        let Some(container) = super::container_of(state.part, &kept.family) else { continue };
        if write_kept_style(state, kept, container, auto_at)? {
            state.work.written_styles.repeats.push((kind, family, kept.name.to_string()));
        }
    }
    Ok(())
}

/// The style sheets the reader made, put in `office:styles`, and the pieces of them left out counted.
pub(super) fn write_style_sheets(state: &mut State<'_, '_>, (sheet_styles, sheets_written): (Vec<El>, Written)) -> Written {
    if !sheet_styles.is_empty() {
        match super::child_mut(state.root, "styles") {
            Some(styles) => styles.children.extend(sheet_styles.into_iter().map(Node::El)),
            None => state.out.containers = state.out.containers.saturating_add(sheet_styles.len()),
        }
    }
    state.out.styles = state.out.styles.saturating_add(sheets_written.left);
    sheets_written
}

/// The dashes of DiaCraft's own name that the style sheets name get their definitions, where the definitions the model holds, as they were read, have none of that name: a
/// style sheet whose line pattern was edited names a dash the file it was read from did not define, and another program draws what the definition says.
pub(super) fn write_style_dashes(state: &mut State<'_, '_>, dashes: &[DashKey]) -> Result<(), WriteError> {
    if !dashes.is_empty()
        && let Some(styles) = super::child_mut(state.root, "styles")
    {
        let defined: HashSet<String> = styles
            .children
            .iter()
            .filter_map(|n| match n {
                Node::El(el) if super::local(&el.name) == "stroke-dash" => {
                    el.attrs.iter().find(|(k, _)| super::local(k) == "name").map(|(_, v)| v.clone())
                }
                _ => None,
            })
            .collect();
        state.work.charge_steps(styles.children.len())?;
        for key in dashes {
            if defined.contains(&key.name()) {
                continue;
            }
            state.work.charge_steps(1)?;
            if let Some(attributes) = key.attributes() {
                let attrs = attributes.into_iter().map(|(name, value)| (format!("draw:{name}"), value)).collect();
                styles.children.push(Node::El(El { name: "draw:stroke-dash".to_owned(), attrs, children: Vec::new() }));
            }
        }
    }
    Ok(())
}

/// The layer set and the master pages of `styles.xml`, and the removal of the package's page layouts when the model holds its own.
pub(super) fn write_styles_part(state: &mut State<'_, '_>, masters_at: &Bindings) -> Result<(), WriteError> {
    if state.part == "styles.xml" {
        if let Some(masters) = super::child_mut(state.root, "master-styles") {
            if !state.held.layers.is_empty() {
                // The attributes are the file's: the containers' were put on the element before this.
                let made = masters.children.iter_mut().find_map(|n| match n {
                    Node::El(el) if super::local(&el.name) == "layer-set" => Some(std::mem::take(&mut el.attrs)),
                    _ => None,
                });
                masters.children.retain(|n| !matches!(n, Node::El(el) if super::local(&el.name) == "layer-set"));
                let mut set = El { name: "draw:layer-set".to_owned(), attrs: made.unwrap_or_default(), children: Vec::new() };
                for layer in state.held.layers.iter() {
                    match super::tree(layer, masters_at, state.work, state.limits, &mut state.left)? {
                        Some(made) => set.children.push(Node::El(made)),
                        None => state.out.layers = state.out.layers.saturating_add(1),
                    }
                }
                masters.children.insert(0, Node::El(set));
            }
            super::put_master_pages(super::args::PutMasterPages {
                masters,
                held: state.held,
                slots: &state.slots,
                masters_at,
                work: state.work,
                limits: state.limits,
                left: &mut state.left,
                out: &mut state.out,
            })?;
        }
        if !state.slots.is_empty()
            && let Some(auto) = super::child_mut(state.root, "automatic-styles")
        {
            // The layout the package was made with goes when the model holds layouts of its own (the kept styles above put them in).
            let own = state.held.styles.iter().any(|s| &*s.family == "auto:page-layout");
            if own {
                // The kept layouts were pushed last: the layouts the package made are the ones before them.
                let kept = state.held.styles.iter().filter(|s| &*s.family == "auto:page-layout").count();
                let total = auto.children.iter().filter(|n| matches!(n, Node::El(el) if super::local(&el.name) == "page-layout")).count();
                let mut drop = total.saturating_sub(kept);
                auto.children.retain(|n| {
                    if drop > 0 && matches!(n, Node::El(el) if super::local(&el.name) == "page-layout") {
                        drop -= 1;
                        return false;
                    }
                    true
                });
            }
        }
    }
    Ok(())
}

/// The pages of `content.xml` written for the pages the `.odg` reader made, after the package's own are removed.
pub(super) fn write_content_pages(state: &mut State<'_, '_>, drawing_at: &Bindings) -> Result<(), WriteError> {
    if state.part == "content.xml" && !state.slots.is_empty() {
        let drawing = super::child_mut(state.root, "body").and_then(|b| super::child_mut(b, "drawing"));
        match drawing {
            Some(drawing) => {
                drawing.children.retain(|n| !matches!(n, Node::El(el) if super::local(&el.name) == "page"));
                for page in &state.slots {
                    state.work.charge_steps(1)?;
                    drawing.children.push(Node::El(super::draw_page(page, drawing_at, state.work, state.limits, &mut state.left, &mut state.out)?));
                }
            }
            None => state.out.containers = state.out.containers.saturating_add(state.slots.len()),
        }
    }
    Ok(())
}
