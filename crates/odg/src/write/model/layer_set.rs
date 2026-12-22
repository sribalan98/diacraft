//! The layers of the model's pages, declared in the layer set of `styles.xml` ("Pages, layers,
//! package").
//!
//! [`declare`] writes the union by name of the pages' `Layer` rows: the layers the set declares keep their bytes and order, and new names go at the
//! end. A declared layer is written again only where a row says another `Visible`, `Print` or `Lock` than the declaration, and the row that decides
//! is [`chosen`]'s. LibreOffice's five layers are never added from a row, and a drawing with no layer row leaves the part as it came. What the format
//! cannot say (`Active`, `Snap`, `Glue`, `Color`, `ColorTrans`, a page whose layers differ from the union) stays in DiaCraft's document file.
//!
//! Every row is a step charged before it is looked at; the part is parsed and written again only when something is to be declared.

use diacraft_container::xml::{El, Node};
use diacraft_doc::{Document, SectionKey};

use super::containers::Dressed;
use crate::limits::Limits;
use crate::read::{document::layers::PRODUCER_LAYERS, values};
use crate::write::elements::layers::{Flags, deciding, flags_of};
use crate::write::{WriteError, WriteWork};

/// A layer of the model that the layer set is to declare: its name, and the first row of it on each page that has it, in the pages' order (`Visible`, `Print`, `Lock`).
struct Wanted {
    name: String,
    rows: Vec<Flags>,
}

/// The flags a layer is written with.
struct Chosen {
    visible: bool,
    print: bool,
    protected: bool,
}

fn local(name: &str) -> &str {
    name.rsplit_once(':').map_or(name, |(_, l)| l)
}

/// The layers of the pages' tables, each name once, in the order the pages and the rows give them, with the first row of it on each page: not a vacant row, not a name that is
/// empty, holds a control character or is one of LibreOffice's five.
fn wanted(doc: &Document, work: &mut WriteWork) -> Result<Vec<Wanted>, WriteError> {
    let key = SectionKey::new("Layer", None);
    let mut out: Vec<Wanted> = Vec::new();
    let mut at: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    for page in doc.pages.iter() {
        let Some(section) = page.sheet.section(&key) else { continue };
        let mut on_page: std::collections::HashSet<&str> = std::collections::HashSet::new();
        for row in section.rows.iter() {
            work.charge_steps(1)?;
            let Some(name) = row.cells.get("Name").and_then(|c| c.value.as_ref()).map(|v| v.text()) else { continue };
            if name.is_empty() || name.chars().any(char::is_control) || PRODUCER_LAYERS.contains(&name) || !on_page.insert(name) {
                continue;
            }
            let flags = flags_of(row);
            match at.get(name).and_then(|i| out.get_mut(*i)) {
                Some(w) => w.rows.push(flags),
                None => {
                    at.insert(name.to_owned(), out.len());
                    out.push(Wanted { name: name.to_owned(), rows: vec![flags] });
                }
            }
        }
    }
    Ok(out)
}

/// The flags the declaration `el` of a layer gives, as the reader reads them (`read::layers::layer_rows`: `always` and `screen` are visible, `always` and `printer` print, a
/// missing `draw:display` is `always`, and `draw:protected` is a boolean, false when it is missing or is none).
fn declared_flags(el: &El) -> Flags {
    let display = attr_at(el, "display").and_then(|i| el.attrs.get(i)).map_or("always", |(_, v)| v.as_str());
    let protected = attr_at(el, "protected").and_then(|i| el.attrs.get(i)).and_then(|(_, v)| values::units::boolean(v)).unwrap_or(false);
    let (visible, print) = crate::read::document::layers::display_flags(display);
    (visible, print, protected)
}

/// The row that decides a layer's flags ([`deciding`]): `was` is what the set declares of it, `None` when it declares none. The last row that differs from the declaration
/// decides; with none (and for a layer the set does not declare), the first page's row.
fn chosen(w: &Wanted, was: Option<Flags>) -> Chosen {
    let (visible, print, protected) = chosen_flags(&w.rows, was);
    Chosen { visible, print, protected }
}

/// The flags of the row of `rows` (the first row of a layer on each page) that [`chosen`] takes: the last that differs from `was`, else the first; a visible, printed and unlocked
/// layer for no row.
fn chosen_flags(rows: &[Flags], was: Option<Flags>) -> Flags {
    let changed = was.and_then(|was| deciding(&rows.iter().map(|now| (*now, was)).collect::<Vec<_>>()));
    rows.get(changed.unwrap_or(0)).copied().unwrap_or((true, true, false))
}

/// The `draw:display` word of a layer that is visible and prints as given.
fn display_of(visible: bool, print: bool) -> &'static str {
    match (visible, print) {
        (true, true) => "always",
        (true, false) => "screen",
        (false, true) => "printer",
        (false, false) => "none",
    }
}

/// What a `draw:display` word says: whether the layer is visible, and whether it prints. `None` for a word the standard does not give.
fn says(display: &str) -> Option<(bool, bool)> {
    match display {
        "always" => Some((true, true)),
        "screen" => Some((true, false)),
        "printer" => Some((false, true)),
        "none" => Some((false, false)),
        _ => None,
    }
}

fn attr_at(el: &El, name: &str) -> Option<usize> {
    el.attrs.iter().position(|(k, _)| local(k) == name)
}

/// A new `draw:layer` named `name`. `draw:display` is written when it is not the default, and `draw:protected` when it is true.
fn new_layer(name: &str, w: &Chosen) -> El {
    let mut el = El { name: "draw:layer".to_owned(), attrs: vec![("draw:name".to_owned(), name.to_owned())], children: Vec::new() };
    let display = display_of(w.visible, w.print);
    if display != "always" {
        el.attrs.push(("draw:display".to_owned(), display.to_owned()));
    }
    if w.protected {
        el.attrs.push(("draw:protected".to_owned(), "true".to_owned()));
    }
    el
}

/// Declares the layers of the model's pages in the layer set of the dressed `styles.xml`.
pub(super) fn declare(dressed: Dressed, doc: &Document, limits: &Limits, work: &mut WriteWork) -> Result<Dressed, WriteError> {
    let wanted = wanted(doc, work)?;
    if wanted.is_empty() {
        return Ok(dressed);
    }
    let mut root = diacraft_container::xml::parse(&dressed.bytes).map_err(|e| WriteError::SelfCheck(format!("the package made is not XML: {e}")))?;
    let Some(masters) = root.children.iter_mut().find_map(|n| match n {
        Node::El(el) if local(&el.name) == "master-styles" => Some(el),
        _ => None,
    }) else {
        return Ok(dressed);
    };
    let at = masters.children.iter().position(|n| matches!(n, Node::El(el) if local(&el.name) == "layer-set"));
    let at = match at {
        Some(at) => at,
        None => {
            masters.children.insert(0, Node::El(El { name: "draw:layer-set".to_owned(), attrs: Vec::new(), children: Vec::new() }));
            0
        }
    };
    let Some(Node::El(set)) = masters.children.get_mut(at) else { return Ok(dressed) };
    let mut changed = false;
    // The layers the set declares, by name (the first of a name), found once: a table of thousands of layers is no quadratic walk.
    let mut declared: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    for (i, node) in set.children.iter().enumerate() {
        work.charge_steps(1)?;
        if let Node::El(el) = node
            && local(&el.name) == "layer"
            && let Some((_, name)) = attr_at(el, "name").and_then(|at| el.attrs.get(at))
        {
            declared.entry(name.clone()).or_insert(i);
        }
    }
    for wanted in &wanted {
        work.charge_steps(1)?;
        let Some(declared) = declared.get(&wanted.name).copied() else {
            set.children.push(Node::El(new_layer(&wanted.name, &chosen(wanted, None))));
            changed = true;
            continue;
        };
        let Some(Node::El(el)) = set.children.get_mut(declared) else { continue };
        let w = chosen(wanted, Some(declared_flags(el)));
        let display_at = attr_at(el, "display");
        let display = display_at.and_then(|i| el.attrs.get(i)).map_or("always", |(_, v)| v.as_str());
        if says(display).is_some_and(|(visible, print)| (visible, print) != (w.visible, w.print)) {
            let name = display_at.and_then(|i| el.attrs.get(i)).map_or_else(|| "draw:display".to_owned(), |(name, _)| name.clone());
            el.set_attr(&name, display_of(w.visible, w.print));
            changed = true;
        }
        let protected_at = attr_at(el, "protected");
        let protected = protected_at.and_then(|i| el.attrs.get(i)).map(|(_, v)| v.as_str());
        let says_protected = match protected {
            None | Some("false") => Some(false),
            Some("true") => Some(true),
            Some(_) => None,
        };
        if says_protected.is_some_and(|p| p != w.protected) {
            let name = protected_at.and_then(|i| el.attrs.get(i)).map_or_else(|| "draw:protected".to_owned(), |(name, _)| name.clone());
            el.set_attr(&name, if w.protected { "true" } else { "false" });
            changed = true;
        }
    }
    if !changed {
        // A set that was made for nothing (the part had none and no layer was wanted) is not possible here: a set is made only with a layer to put in it.
        return Ok(dressed);
    }
    let bytes = diacraft_container::xml::to_bytes(&root, b"<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n", b"\n", true)
        .map_err(|_| WriteError::Unsupported("a layer name the layer set cannot hold"))?;
    work.charge_copy(bytes.len(), limits)?;
    Ok(Dressed { bytes, left: dressed.left })
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/write/model/layer_set/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/odg/src/write/model/layer_set/kani_proofs.rs"]
mod kani_proofs;
