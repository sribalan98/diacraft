//! The part of a package each automatic style of a flat drawing goes in: a flat drawing has one container of automatic styles, and a package one in each of its two parts.
//!
//! **What names a style tells its part** (`docs/diacraft-format.md` 3.15): a style that a master page or a common style names goes in `styles.xml`, one that a page names in `content.xml`, and one
//! that both name in both. A style that another automatic style names (a paragraph style's list style, a date style's map) goes where that one does, and one that nothing names in `content.xml`.
//! The page layouts are `styles.xml`'s, whatever names them, and their word says no part. Cost: one look at each element of the containers, and one more at each automatic style for each part that
//! names it.

use std::cell::Cell;
use std::collections::HashMap;

use diacraft_container::xml::El;

use super::DocData;
use crate::error::OdgError;
use crate::read::Reader;
use crate::read::values::names::{Names, Ns};

/// The kind that stands for every kind of data style: the attributes that name one do not say which it is.
const DATA: &str = "data";

/// The kind that stands for every kind this module has no word for (a table's, a chart's, a presentation's).
pub(crate) const OTHER: &str = "other";

/// The containers of a flat drawing that name automatic styles, and the one that holds them.
pub(crate) struct FlatContainers<'t> {
    pub(crate) automatic: Option<&'t El>,
    /// `office:styles` and `office:master-styles`: what `styles.xml` holds.
    pub(crate) styles: [Option<&'t El>; 2],
    /// `office:body`: what `content.xml` holds.
    pub(crate) body: Option<&'t El>,
}

/// An automatic style of the drawing, and the parts that name it.
struct Named<'t> {
    el: &'t El,
    kind: &'t str,
    /// Whether `styles.xml` names it, and whether `content.xml` does.
    by: [bool; 2],
    /// It was put in its part: a kept style after it that has its name is a repeat, which nothing names.
    placed: Cell<bool>,
}

/// The automatic styles by kind and name, the first of a name (the one a reference finds), and those found named whose own references are still to be followed.
#[derive(Default)]
struct Uses<'t> {
    styles: HashMap<(&'static str, &'t str), Named<'t>>,
    next: Vec<(&'t El, &'static str)>,
}

impl<'t> Uses<'t> {
    /// Notes what the containers `roots` of the part numbered `part` name, and what the automatic styles they name, held by `automatic`, name in turn.
    fn follow(&mut self, r: &mut Reader, names: &mut Names<'t>, (part, roots): (usize, &[Option<&'t El>]), automatic: &'t El) {
        for root in roots.iter().flatten() {
            self.walk(r, names, root, OTHER, part);
        }
        let mark = names.enter(automatic);
        while let Some((el, kind)) = self.next.pop() {
            self.walk(r, names, el, kind, part);
        }
        names.leave(mark);
    }

    /// Notes what `el`, a part of the container numbered `part` of the package, names, and what the elements in it name. `holder` is the kind of the automatic style it is in, if any.
    fn walk(&mut self, r: &mut Reader, names: &mut Names<'t>, el: &'t El, holder: &'static str, part: usize) {
        r.saw_element();
        let mark = names.enter(el);
        let element = names.element(el);
        r.saw_attrs(el.attrs.len());
        for a in names.attrs(el).iter() {
            let Some(kind) = kind_named(element, (a.ns, a.local), holder) else { continue };
            let Some(style) = self.styles.get_mut(&(kind, a.value)) else { continue };
            if let Some(named) = style.by.get_mut(part).filter(|named| !**named) {
                *named = true;
                self.next.push((style.el, kind));
            }
        }
        for child in el.elements() {
            self.walk(r, names, child, holder, part);
        }
        names.leave(mark);
    }
}

/// The kind of a style as the attributes that name one tell it, for the kind its family gives.
pub(crate) fn kind_of(kind: &str) -> &'static str {
    match kind {
        "graphic" => "graphic",
        "paragraph" => "paragraph",
        "text" => "text",
        "drawing-page" => "drawing-page",
        "list-style" => "list-style",
        _ if kind.ends_with("-style") => DATA,
        _ => OTHER,
    }
}

/// The kind of the style the attribute `(ns, local)` of the element `(el_ns, el)` names; `None` for an attribute that names none. `holder` is the kind of the style the element is in: a parent
/// and the style of a map are of the kind of the style that names them.
pub(crate) fn kind_named((el_ns, el): (Ns, &str), (ns, local): (Ns, &str), holder: &'static str) -> Option<&'static str> {
    Some(match (ns, local) {
        (Ns::Style, "list-style-name") | (Ns::Text, "style-override") => "list-style",
        (Ns::Style, "data-style-name" | "percentage-data-style-name") => DATA,
        (Ns::Style, "parent-style-name" | "apply-style-name") => holder,
        (Ns::Draw, "text-style-name") => "paragraph",
        (Ns::Draw, "style-name") if matches!((el_ns, el), (Ns::Style, "master-page" | "handout-master") | (Ns::Draw, "page") | (_, "notes")) => {
            "drawing-page"
        }
        (Ns::Draw, "style-name") => "graphic",
        (Ns::Text, "style-name") if matches!(el, "list" | "numbered-paragraph") => "list-style",
        (Ns::Text, "style-name") if matches!(el, "p" | "h") => "paragraph",
        (Ns::Text, "style-name") if matches!(el, "section" | "ruby") => OTHER,
        (Ns::Text, "style-name" | "visited-style-name") | (Ns::Style, "style-name") => "text",
        _ if local.ends_with("style-name") => OTHER,
        _ => return None,
    })
}

/// Puts each kept automatic style of a flat drawing in the part of what names it: `data` holds them all as `content.xml`'s.
pub(crate) fn place_by_use<'t>(r: &mut Reader, names: &mut Names<'t>, data: &mut DocData, containers: &FlatContainers<'t>) -> Result<(), OdgError> {
    let Some(automatic) = containers.automatic else { return Ok(()) };
    let mut uses = Uses::default();
    let mark = names.enter(automatic);
    for el in automatic.elements() {
        r.saw_element();
        let inner = names.enter(el);
        let attrs = names.attrs(el);
        let family = attrs.peek(Ns::Style, "family").filter(|_| names.is(el, Ns::Style, "style"));
        let kind = family.unwrap_or_else(|| names.element(el).1);
        if let Some(name) = attrs.peek(Ns::Style, "name").filter(|_| kind != "page-layout") {
            uses.styles.entry((kind_of(kind), name)).or_insert(Named { el, kind, by: [false; 2], placed: Cell::new(false) });
        }
        names.leave(inner);
    }
    names.leave(mark);
    uses.follow(r, names, (0, &containers.styles), automatic);
    if !uses.styles.values().any(|style| style.by == [true, false]) {
        // No master page and no common style names one: they are all where they are held.
        return Ok(());
    }
    uses.follow(r, names, (1, &[containers.body]), automatic);
    data.move_to_styles(r, |kind, name| {
        let style = uses.styles.get(&(kind_of(kind), name)).filter(|style| style.kind == kind && !style.placed.replace(true))?;
        let [by_styles, by_content] = style.by;
        by_styles.then_some(by_content)
    })
}
