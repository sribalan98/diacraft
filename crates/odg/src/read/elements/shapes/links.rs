//! The hyperlinks round shapes: a `draw:a` is no shape. The read steps into it as if it were not there, and each shape in it holds it.

use std::borrow::Cow;

use diacraft_container::xml::{El, Node};
use diacraft_doc::{ELEMENT_IDS, Held, HeldGroup, Passthrough, RawAttrs, RawNode};

use super::level_read::{self, LevelIn, LevelOut};
use super::{Built, element_cost, raw_element_in, shape_kind};
use crate::error::OdgError;
use crate::read::values::names::{Names, Ns};
use crate::read::{Reader, cost};

/// The word a `draw:a` is counted under in the report: its attributes are kept, and no cell says them.
pub(super) const WORD: &str = "hyperlink_wrapper";

/// The namespaces a hyperlink's attributes are held in under one prefix, whatever prefix the file bound: any other prefix is declared beside the attributes.
const USUAL: [(Ns, &str); 6] =
    [(Ns::Draw, "draw"), (Ns::Svg, "svg"), (Ns::Text, "text"), (Ns::Dr3d, "dr3d"), (Ns::Xlink, "xlink"), (Ns::Office, "office")];

/// A `draw:a` the read is in: what the next shape in it holds of it.
pub(super) struct OpenLink {
    attrs: RawAttrs,
    /// Its children met since the last shape in it, which are no shapes.
    waiting: Vec<RawNode>,
}

/// Whether `el` is a hyperlink's element.
pub(super) fn is_link<'t>(names: &Names<'t>, el: &'t El) -> bool {
    names.is(el, Ns::Draw, "a")
}

/// Reads the shapes in the hyperlink `el`, a child of `parent`, into the list the hyperlink stands in. The walk has entered `el`, and found that it holds a shape.
pub(super) fn read_link<'t>(
    r: &mut Reader,
    el: &'t El,
    parent: &'t El,
    input: &mut LevelIn<'_, '_, '_, 't>,
    out: &mut LevelOut,
) -> Result<(), OdgError> {
    r.keep(WORD);
    let place = input.links.len();
    let attrs = attributes(r, input.names, el)?;
    input.links.push(OpenLink { attrs, waiting: Vec::new() });
    for node in &el.children {
        match node {
            Node::El(child) => {
                let mark = input.names.enter(child);
                let holds = shape_kind(input.names, child).is_some() || input.sc.links.contains(&(child as *const El as usize));
                if holds {
                    level_read::read_child(r, child, parent, input, out)?;
                } else {
                    r.keep("shape_child");
                    r.take_items(element_cost(child).saturating_add(cost::KEPT_SLOT))?;
                    let made = RawNode::Element(raw_element_in(r, input.names, child)?);
                    wait(input, place, made);
                }
                input.names.leave(mark);
            }
            Node::Text(t) | Node::CData(t) if !t.bytes().all(|b| b.is_ascii_whitespace()) => {
                r.keep("shape_text_node");
                r.take_items(cost::KEPT_SLOT.saturating_add(1))?;
                r.take_bytes(t.len())?;
                wait(input, place, RawNode::Text(t.as_str().into()));
            }
            _ => {}
        }
    }
    // What stands after the last shape is held by that shape, after it.
    let waiting = input.links.pop().map(|link| link.waiting).unwrap_or_default();
    if !waiting.is_empty()
        && let Some(last) = out.shapes.last_mut()
        && let Some(held) = last.shape.ext.make_mut().odf.held.iter_mut().filter(|h| h.group == HeldGroup::Link).nth(place)
    {
        for node in waiting {
            held.kept.push(1, node);
        }
    }
    Ok(())
}

/// Puts `node` among those the next shape in the hyperlink at `place` holds.
fn wait(input: &mut LevelIn<'_, '_, '_, '_>, place: usize, node: RawNode) {
    if let Some(link) = input.links.get_mut(place) {
        link.waiting.push(node);
    }
}

/// Holds the hyperlinks `links` round the shape `built` beside it, the outermost first: one value for each, charged before it is made. A list of attributes is shared by the shapes in one
/// hyperlink. **Its `xml:id` is the first shape's alone**: a file made from the model writes the hyperlink once for each shape in it, and an id is the name of one element.
pub(super) fn hold(r: &mut Reader, links: &mut [OpenLink], built: &mut Built) -> Result<(), OdgError> {
    if links.is_empty() {
        return Ok(());
    }
    if built.shape.ext.get().is_none() {
        r.take_items(cost::EXT_SHAPE)?;
    }
    r.take_items(links.len().saturating_mul(cost::HELD))?;
    let held = &mut built.shape.ext.make_mut().odf.held;
    held.reserve_exact(links.len());
    for link in links {
        let mut kept = Passthrough::new();
        for node in link.waiting.drain(..) {
            kept.push(0, node);
        }
        held.push(Held { group: HeldGroup::Link, stamp: None, attrs: link.attrs.clone(), kept });
        if ELEMENT_IDS.iter().any(|id| link.attrs.get(id).is_some()) {
            let rest: Vec<(&str, &str)> = link.attrs.iter().filter(|(name, _)| !ELEMENT_IDS.contains(name)).collect();
            charge(r, rest.iter().map(|(name, value)| name.len() + value.len()))?;
            link.attrs = RawAttrs::from_pairs(rest);
        }
    }
    Ok(())
}

/// The attributes of the hyperlink `el` as a shape holds them, charged before they are made: each under the usual prefix of its namespace ([`USUAL`]), or as written with the declaration of its prefix
/// before it. So they say what they are wherever they go: in another drawing, or in a drawing whose root binds other prefixes.
fn attributes<'t>(r: &mut Reader, names: &Names<'t>, el: &'t El) -> Result<RawAttrs, OdgError> {
    let attrs = names.attrs(el);
    r.saw_attrs(attrs.len());
    let mut declared: Vec<(String, &str)> = Vec::new();
    let mut own: Vec<(Cow<'_, str>, &str)> = Vec::new();
    for a in attrs.iter() {
        let usual = USUAL.iter().find(|(ns, _)| *ns == a.ns).map(|(_, prefix)| *prefix);
        let written = a.name.split_once(':').map(|(prefix, _)| prefix);
        let Some(prefix) = written.filter(|prefix| *prefix != "xml") else {
            own.push((Cow::Borrowed(a.name), a.value));
            continue;
        };
        let uri = names.uri_of_prefix(prefix);
        match usual {
            Some(usual) if usual == prefix => own.push((Cow::Borrowed(a.name), a.value)),
            Some(usual) if names.uri_of_prefix(usual).is_none_or(|bound| Some(bound) == uri) => {
                own.push((Cow::Owned(format!("{usual}:{}", a.local)), a.value));
            }
            _ => {
                let name = format!("xmlns:{prefix}");
                if let Some(uri) = uri.filter(|uri| crate::write::markup::kept::declaration_ok(prefix, uri))
                    && !declared.iter().any(|(held, _)| *held == name)
                {
                    declared.push((name, uri));
                }
                own.push((Cow::Borrowed(a.name), a.value));
            }
        }
    }
    let pairs = || declared.iter().map(|(name, uri)| (name.as_str(), *uri)).chain(own.iter().map(|(name, value)| (&**name, *value)));
    charge(r, pairs().map(|(name, value)| name.len() + value.len()))?;
    Ok(RawAttrs::from_pairs(pairs()))
}

/// Charges a list of attributes, each by the bytes of its name and value.
fn charge(r: &mut Reader, sizes: impl Iterator<Item = usize>) -> Result<(), OdgError> {
    let (count, bytes) = sizes.fold((0usize, 0usize), |(n, sum), size| (n.saturating_add(1), sum.saturating_add(size)));
    r.take_items(count.saturating_mul(2).saturating_add(1))?;
    r.take_bytes(bytes)
}
