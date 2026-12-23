//! The hyperlinks a new shape stands in, written round its element again: each `draw:a` the shape was read in, the outermost first.

use diacraft_doc::{ELEMENT_IDS, Held, HeldGroup, RawNode, Shape};

use crate::read::values::names::Ns;
use crate::write::markup::emit::Pfx;
use crate::write::markup::kept::{self, Need};
use crate::write::markup::scan::ScanPage;
use crate::write::{model, splice};

use super::{Editor, MOST_KEPT_PER_SHAPE, NewShape, WORDS_KEPT_BIG, WriteError, refuse, scope_of_new};

/// The prefixes the reader holds a hyperlink's attributes under without a declaration beside them, and the namespace each stands for (`read/elements/shapes/links.rs`).
const USUAL: [(&str, &str); 6] = [
    ("draw", crate::ns::DRAW),
    ("svg", crate::ns::SVG),
    ("text", crate::ns::TEXT),
    ("dr3d", crate::ns::DR3D),
    ("xlink", super::XLINK_URI),
    ("office", crate::ns::OFFICE),
];

/// The markup round the element of a shape that stands in hyperlinks: nothing for one that stands in none.
#[derive(Debug, Default)]
pub(super) struct Round {
    /// The start tags, the outermost first, each with what stood in the hyperlink before the shape.
    pub start: String,
    /// The end tags, the innermost first, each after what stood in the hyperlink after the shape.
    pub end: String,
    /// What the shape holds of its hyperlinks that is not written: attributes, and elements and other nodes.
    pub left: (usize, usize),
}

/// Whether `shape` stands in a hyperlink of the file it was read from.
pub(in crate::write) fn stands_in_link(shape: &Shape) -> bool {
    links_of(shape).next().is_some()
}

/// The hyperlinks round `shape`, the outermost first.
fn links_of(shape: &Shape) -> impl Iterator<Item = &Held> {
    shape.ext.get().into_iter().flat_map(|data| data.odf.held.iter()).filter(|held| held.group == HeldGroup::Link)
}

/// The hyperlinks round the new shape `n`, as markup for the place it is written at. **A save into the file writes none of their ids and none of the markup that stood in them beside the
/// shape**, as it writes none of what a copied shape keeps: an id names one element, and the shape it was copied from has it.
pub(super) fn round(ed: &mut Editor<'_, '_>, n: &NewShape, page: &ScanPage, pfx: &Pfx) -> Result<Round, WriteError> {
    let mut round = Round::default();
    for (at, link) in links_of(&n.shape).enumerate() {
        ed.work.charge_steps(link.attrs.len().saturating_add(link.kept.len()).saturating_add(1))?;
        let tag = start_tag(ed, link, (n, page, pfx), &mut round)?;
        // The prefixes the place lacks are declared once, on the outermost.
        let declare = if at == 0 { pfx.declare.as_str() } else { "" };
        round.start.push_str(&format!("<{}:a{declare}{tag}>", pfx.draw));
        let mut after = String::new();
        beside(ed, link, (page, pfx), &mut round, &mut after)?;
        round.end = format!("{after}</{}:a>{}", pfx.draw, round.end);
        if round.start.len().saturating_add(round.end.len()) > MOST_KEPT_PER_SHAPE {
            return refuse(WORDS_KEPT_BIG);
        }
    }
    Ok(round)
}

/// The declarations and the attributes of the start tag of `link`: each attribute under a prefix that stands for its namespace where the shape is written.
fn start_tag(ed: &mut Editor<'_, '_>, link: &Held, (n, page, pfx): (&NewShape, &ScanPage, &Pfx), round: &mut Round) -> Result<String, WriteError> {
    let mut declared: Vec<(String, String)> = Vec::new();
    let mut attributes = String::new();
    let mut size = 0usize;
    for (name, value) in link.attrs.iter() {
        if kept::declared_by(name).is_some() {
            continue;
        }
        if ELEMENT_IDS.contains(&name) && (!ed.work.model_path || (ed.legacy && name == "xml:id")) {
            continue;
        }
        if !kept::is_qname(name) || splice::has_bad_char(value) {
            return refuse(splice::WORDS_XML_CHAR);
        }
        size = size.saturating_add(name.len()).saturating_add(usize::try_from(splice::escaped_len(value, b'"')).unwrap_or(usize::MAX));
        if size > MOST_KEPT_PER_SHAPE {
            return refuse(WORDS_KEPT_BIG);
        }
        let value = splice::escape_value(value, b'"');
        let Some((prefix, local)) = name.split_once(':').filter(|(prefix, _)| *prefix != "xml") else {
            attributes.push_str(&format!(" {name}=\"{value}\""));
            continue;
        };
        let read = kept::own_binding(&link.attrs, prefix).filter(|uri| kept::declaration_ok(prefix, uri));
        let Some(uri) = read.or_else(|| USUAL.iter().find(|(usual, _)| *usual == prefix).map(|(_, uri)| *uri)) else {
            round.left.0 = round.left.0.saturating_add(1);
            continue;
        };
        let written = prefix_for(ed, (prefix, uri), (n, page, pfx), &mut declared);
        attributes.push_str(&format!(" {written}:{local}=\"{value}\""));
    }
    let mut tag = String::new();
    for (prefix, uri) in declared {
        tag.push_str(&format!(" xmlns:{prefix}=\"{}\"", splice::escape_value(&uri, b'"')));
    }
    tag.push_str(&attributes);
    Ok(tag)
}

/// The prefix that stands for `uri` on the hyperlink of the new shape `n`: the one the place binds to it, or one declared on the hyperlink (`declared`), which is `prefix` itself where nothing
/// in the part binds that, and else one that nothing binds: **a declaration here is in force in the shape too**, whose markup is written against the bindings of the place.
fn prefix_for(
    ed: &mut Editor<'_, '_>,
    (prefix, uri): (&str, &str),
    (n, page, pfx): (&NewShape, &ScanPage, &Pfx),
    declared: &mut Vec<(String, String)>,
) -> String {
    if let Some((held, _)) = declared.iter().find(|(_, bound)| bound == uri) {
        return held.clone();
    }
    if let Some(bound) = ed.scopes.prefix_for(scope_of_new(n, page), uri, ed.work) {
        return bound;
    }
    // (What the groups of the file bind is not known here: under one of them a prefix is taken only from the question above.)
    if n.in_group.is_none() && ed.need(page, prefix, pfx, (false, Some(uri))) == Need::Bound(uri.to_owned()) {
        return prefix.to_owned();
    }
    let writers = [Ns::Draw, Ns::Svg, Ns::Fo, Ns::Style, Ns::Text, Ns::Other].iter().any(|ns| pfx.of_ns(*ns) == prefix);
    let taken = writers || prefix == crate::ext::names::PREFIX || ed.scopes.is_declared(prefix) || declared.iter().any(|(held, _)| held == prefix);
    let mut chosen = if taken { ed.scopes.fresh_prefix(prefix, ed.work) } else { prefix.to_owned() };
    while declared.iter().any(|(held, _)| *held == chosen) {
        chosen.push('x');
    }
    declared.push((chosen.clone(), uri.to_owned()));
    chosen
}

/// Puts what stood in `link` beside the shape where it stood: before it at the end of the start (`round.start`), after it in `after`.
fn beside(ed: &mut Editor<'_, '_>, link: &Held, (page, pfx): (&ScanPage, &Pfx), round: &mut Round, after: &mut String) -> Result<(), WriteError> {
    let nodes = || link.kept.iter().filter(|placed| !matches!(&placed.node, RawNode::Text(text) if text.trim().is_empty()));
    if !ed.work.model_path {
        round.left.1 = round.left.1.saturating_add(nodes().count());
        return Ok(());
    }
    if !model::bounded(nodes().map(|placed| &placed.node), MOST_KEPT_PER_SHAPE) {
        return refuse(WORDS_KEPT_BIG);
    }
    for placed in nodes() {
        let made = match &placed.node {
            RawNode::Element(el) => ed.kept_element(el, page, pfx)?,
            _ => None,
        };
        match made {
            Some((text, _)) if placed.after == 0 => round.start.push_str(&text),
            Some((text, _)) => after.push_str(&text),
            None => round.left.1 = round.left.1.saturating_add(1),
        }
    }
    Ok(())
}
