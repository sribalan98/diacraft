//! The Snap & Glue words of `DocumentSettings`: where real files keep the document's snap and glue settings.
//!
//! `DocumentSettings` holds `GlueSettings`, `SnapSettings`, `SnapExtensions`, `SnapAngles` and `DynamicGridEnabled`, in
//! that order, in every sample. The element is one the model has no typed field for, so it lives in [`Document::passthrough`] as the file had it.
//! **There is no second copy of the words:** [`Document::snap_words`] reads them from that element, and
//! [`Document::set_snap_words`] changes them in it, and changes nothing else in it: the attributes, an unknown child, a blank between two
//! children and a word that is not changed stay as they were. What the words mean (which bit is which option) is the engine's business
//! (`diacraft-engine`'s `snap::settings`); here a word is the text the file holds.

use std::sync::Arc;

use crate::parts::document::Document;
use crate::sheet::raw::{Passthrough, Placed, RawAttrs, RawElement, RawNode, local_name};

/// The element that holds the words.
const SETTINGS: &str = "DocumentSettings";

/// The children of `DocumentSettings` that files write for snapping, in the order they write them. `SnapAngles` holds a list
/// (`SnapAngle` children) where the others hold a text.
const GLUE: &str = "GlueSettings";
const SNAP: &str = "SnapSettings";
const EXTENSIONS: &str = "SnapExtensions";
const ANGLES: &str = "SnapAngles";
const DYNAMIC: &str = "DynamicGridEnabled";
const ORDER: [&str; 5] = [GLUE, SNAP, EXTENSIONS, ANGLES, DYNAMIC];

/// An angle of the list `SnapAngles` holds.
const ANGLE: &str = "SnapAngle";

/// The most angles of the list that are read. The dialog's box takes 10; a file that lists more costs no more than this.
pub const MAX_SNAP_ANGLES_READ: usize = 64;

/// The namespaces of the target application's drawing files (the writer's `Ns`): an element in either, or in none, is the file's own.
const NS_2012: &str = "http://schemas.microsoft.com/office/visio/2012/main"; // brand-ok: a namespace the format defines
const NS_2011: &str = "http://schemas.microsoft.com/office/visio/2011/1/core"; // brand-ok: a namespace the format defines

/// The namespace a new element of the document part is written in (the 2012 one).
pub(crate) const MAIN_NAMESPACE: &str = NS_2012;

/// The text of the Snap & Glue children of `DocumentSettings`, each as the file holds it (trimmed), or `None` for a child the file lacks.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SnapWords {
    /// `GlueSettings`: the options of Glue to (a bit mask in files).
    pub glue: Option<Arc<str>>,
    /// `SnapSettings`: the options of Snap to (a bit mask in files).
    pub snap: Option<Arc<str>>,
    /// `SnapExtensions`: the options of the extension lines (a bit mask in files).
    pub extensions: Option<Arc<str>>,
    /// `DynamicGridEnabled`: 0 or 1 in files.
    pub dynamic_grid: Option<Arc<str>>,
    /// `SnapAngles`: the text of each `SnapAngle` in it, in order, at most [`MAX_SNAP_ANGLES_READ`] (the isometric angles, in degrees). None for an empty list, for settings
    /// with no list, and for a list that holds something else than angles, which is never written over.
    pub angles: Vec<Arc<str>>,
}

impl Document {
    /// The Snap & Glue words of `DocumentSettings`, as the file holds them. Every one is `None` for a document with no such element.
    pub fn snap_words(&self) -> SnapWords {
        let Some(settings) = self.passthrough.iter().find_map(|p| is_settings(&p.node)) else { return SnapWords::default() };
        SnapWords {
            glue: word(settings, GLUE),
            snap: word(settings, SNAP),
            extensions: word(settings, EXTENSIONS),
            dynamic_grid: word(settings, DYNAMIC),
            angles: angles_of(settings),
        }
    }

    /// Whether the list of isometric angles can be changed: the settings have none, or one that holds angles and nothing else.
    pub fn takes_snap_angles(&self) -> bool {
        let settings = self.passthrough.iter().find_map(|p| is_settings(&p.node));
        settings.and_then(angles_at).is_none_or(|(_, list)| lists_angles(list))
    }

    /// Whether every `DocumentSettings` the document holds is the element [`Document::set_snap_words`] makes when there is none: no attribute, and no child but
    /// a word or a blank. **The words alone (the list of angles is one) do not make an element the file's own**: a fresh VSDX write gives such a document the
    /// skeleton's settings, with their attributes and the `SnapAngles` a file holds. An element with an attribute or any other child is the file's own and is
    /// never replaced. `false` for a document with no `DocumentSettings`.
    pub fn snap_settings_are_words_only(&self) -> bool {
        let mut found = false;
        for placed in self.passthrough.iter() {
            if let Some(settings) = is_settings(&placed.node) {
                found = true;
                if !words_alone(settings) {
                    return false;
                }
            }
        }
        found
    }

    /// Makes the Snap & Glue words of `DocumentSettings` `words`: a word that is the same is not touched, one that differs is replaced where it
    /// is, one the element lacks goes in where files put it, and one that is `None` is taken out; the list of angles becomes `words.angles`. The element
    /// is made, first in the document, when there is none and a word or an angle is to be written. Nothing else in the element, or in the document, changes.
    pub fn set_snap_words(&mut self, words: &SnapWords) {
        let wanted = [(GLUE, &words.glue), (SNAP, &words.snap), (EXTENSIONS, &words.extensions), (DYNAMIC, &words.dynamic_grid)];
        if self.snap_words() == *words {
            return;
        }
        let list = self.passthrough.nodes_mut();
        let at = list.iter().position(|p| is_settings(&p.node).is_some());
        let at = match at {
            Some(at) => at,
            None => {
                if wanted.iter().all(|(_, v)| v.is_none()) && words.angles.is_empty() {
                    return;
                }
                let made = RawElement { name: Arc::from(SETTINGS), attrs: RawAttrs::new(), children: Vec::new() };
                list.insert(0, Placed { after: 0, node: RawNode::Element(made) });
                0
            }
        };
        if let Some(Placed { node: RawNode::Element(settings), .. }) = list.get_mut(at) {
            for (name, value) in wanted {
                put_word(settings, name, value.as_ref());
            }
            put_angles(settings, &words.angles);
        }
    }

    /// Whether the unknown nodes of this document and of `other` are the same but for the Snap & Glue words, compared in place: nothing is copied (the
    /// writer asks this of the two models at every save, and a document's unknown nodes may be many). A `DocumentSettings` that
    /// holds the words alone (no attribute, no other child) is not counted, as in [`Document::passthrough_but_snap_words`].
    pub fn same_but_snap_words(&self, other: &Document) -> bool {
        self.same_document_nodes(other, false)
    }

    /// The document nodes except the settings the packaged drawing's document extension carries on its own.
    pub fn same_but_snap_and_print_settings(&self, other: &Document) -> bool {
        self.same_document_nodes(other, true)
    }

    fn same_document_nodes(&self, other: &Document, print_settings: bool) -> bool {
        let left_root = self.header_root_attrs();
        let right_root = other.header_root_attrs();
        let keep = |p: &&Placed, root| !(words_only(&p.node) || print_settings && crate::print_header_footer::is_header_footer(&p.node, root));
        let mut a = self.passthrough.iter().filter(|p| keep(p, left_root));
        let mut b = other.passthrough.iter().filter(|p| keep(p, right_root));
        loop {
            match (a.next(), b.next()) {
                (None, None) => return true,
                (Some(x), Some(y)) if x.after == y.after && same_node(&x.node, &y.node) => {}
                _ => return false,
            }
        }
    }

    /// Whether the document has unknown nodes other than the Snap & Glue words (a `DocumentSettings` that holds the words alone is none).
    pub fn holds_more_than_snap_words(&self) -> bool {
        self.passthrough.iter().any(|p| !words_only(&p.node))
    }

    /// The document's unknown nodes without the Snap & Glue words: what the writer compares to know that the rest of them is as the file had it.
    /// A `DocumentSettings` that is nothing once the words are out (no attribute, no other child) is left out too, so that a document whose
    /// settings were made by the model, for the words alone, has none.
    pub fn passthrough_but_snap_words(&self) -> Passthrough {
        let mut kept: Vec<Placed> = Vec::new();
        for placed in self.passthrough.iter() {
            let Some(settings) = is_settings(&placed.node) else {
                kept.push(placed.clone());
                continue;
            };
            let mut rest = settings.clone();
            rest.children.retain(|c| !is_word(c));
            let blank = rest.children.iter().all(is_blank);
            if rest.attrs.is_empty() && blank {
                continue;
            }
            kept.push(Placed { after: placed.after, node: RawNode::Element(rest) });
        }
        Passthrough::from_nodes(kept)
    }
}

/// `name` with the prefix of `settings`'s element name, as a made child takes it.
fn child_name(settings: &RawElement, name: &str) -> Arc<str> {
    settings.name.rsplit_once(':').map_or_else(|| Arc::from(name), |(prefix, _)| Arc::from(format!("{prefix}:{name}")))
}

/// The name of the attribute that binds the prefix of an element name (`xmlns` for a name with none, `xmlns:p` for `p:name`).
pub fn namespace_attribute(name: &str) -> String {
    name.split_once(':').map_or_else(|| "xmlns".to_owned(), |(prefix, _)| format!("xmlns:{prefix}"))
}

/// Whether a namespace a start tag binds its own name to is one the target application's files do not use. **The one rule by which the model and the writer
/// agree on which element is a word**: a `SnapSettings` that declares `xmlns="urn:x"` is another application's element, whatever its
/// local name. An element whose prefix is bound out of its own tag (on the root, say) cannot be judged here; the writer, which resolves every prefix, checks
/// that its choice is the model's and leaves the words alone, with a warning, when it is not.
pub fn is_other_namespace(uri: &str) -> bool {
    !uri.is_empty() && uri != NS_2012 && uri != NS_2011
}

/// Whether `el` is the element called `name`: that local name, and not a namespace of another application declared on the element itself.
fn is_named(el: &RawElement, name: &str) -> bool {
    local_name(&el.name) == name && !el.attrs.get(&namespace_attribute(&el.name)).is_some_and(is_other_namespace)
}

fn is_settings(node: &RawNode) -> Option<&RawElement> {
    match node {
        RawNode::Element(el) if is_named(el, SETTINGS) => Some(el),
        _ => None,
    }
}

/// The first child element called `name` (by its local name) and its text, trimmed.
fn word(settings: &RawElement, name: &str) -> Option<Arc<str>> {
    settings.children.iter().find_map(|c| match c {
        RawNode::Element(el) if is_named(el, name) => Some(Arc::from(el.text().trim())),
        _ => None,
    })
}

/// Whether a node is a blank.
fn is_blank(node: &RawNode) -> bool {
    matches!(node, RawNode::Text(t) if t.trim().is_empty())
}

/// Whether an element is a list of angles and nothing else: no attribute, and no child but a `SnapAngle` that holds text alone, or a blank.
fn lists_angles(el: &RawElement) -> bool {
    let plain = |c: &RawNode| match c {
        RawNode::Element(a) => is_named(a, ANGLE) && a.attrs.is_empty() && a.children.iter().all(|n| matches!(n, RawNode::Text(_))),
        _ => is_blank(c),
    };
    is_named(el, ANGLES) && el.attrs.is_empty() && el.children.iter().all(plain)
}

/// The list of angles of the settings, whatever it holds, and its place among their children.
fn angles_at(settings: &RawElement) -> Option<(usize, &RawElement)> {
    settings.children.iter().enumerate().find_map(|(i, c)| match c {
        RawNode::Element(el) if is_named(el, ANGLES) => Some((i, el)),
        _ => None,
    })
}

/// The angles the settings list, as [`SnapWords::angles`] says.
fn angles_of(settings: &RawElement) -> Vec<Arc<str>> {
    let Some((_, list)) = angles_at(settings).filter(|(_, el)| lists_angles(el)) else { return Vec::new() };
    let texts = list.children.iter().filter_map(|c| if let RawNode::Element(a) = c { Some(Arc::from(a.text().trim())) } else { None });
    texts.take(MAX_SNAP_ANGLES_READ).collect()
}

/// Makes the list of angles of `settings` say `angles`. A list that holds something else than angles is left as it is.
fn put_angles(settings: &mut RawElement, angles: &[Arc<str>]) {
    if angles_of(settings) == angles {
        return;
    }
    let angle = child_name(settings, ANGLE);
    let list = child_name(settings, ANGLES);
    let element = |name: Arc<str>, children| RawNode::Element(RawElement { name, attrs: RawAttrs::new(), children });
    let children: Vec<RawNode> = angles.iter().map(|a| element(Arc::clone(&angle), vec![RawNode::Text(Arc::clone(a))])).collect();
    match angles_at(settings).map(|(at, el)| (at, lists_angles(el))) {
        Some((at, true)) => {
            if let Some(RawNode::Element(el)) = settings.children.get_mut(at) {
                el.children = children;
            }
        }
        Some((_, false)) => {}
        None => {
            let at = place_for(&settings.children, ANGLES);
            settings.children.insert(at, element(list, children));
        }
    }
}

/// Where a child called `name` goes in `children`: after the last known child that files write before it, else before the first they write
/// after it, else at the end.
fn place_for(children: &[RawNode], name: &str) -> usize {
    let rank = |n: &str| ORDER.iter().position(|o| *o == n);
    let Some(mine) = rank(name) else { return children.len() };
    let known = |c: &RawNode| match c {
        RawNode::Element(el) if !el.attrs.get(&namespace_attribute(&el.name)).is_some_and(is_other_namespace) => rank(local_name(&el.name)),
        _ => None,
    };
    if let Some(at) = children.iter().rposition(|c| known(c).is_some_and(|r| r < mine)) {
        return at + 1;
    }
    children.iter().position(|c| known(c).is_some_and(|r| r > mine)).unwrap_or(children.len())
}

/// Makes the word `name` of `settings` say `value` (`None` takes the child out). Does nothing when it already says that.
fn put_word(settings: &mut RawElement, name: &str, value: Option<&Arc<str>>) {
    let at = settings.children.iter().position(|c| matches!(c, RawNode::Element(el) if is_named(el, name)));
    match (at, value) {
        (Some(at), Some(v)) => {
            if let Some(RawNode::Element(el)) = settings.children.get_mut(at)
                && el.text().trim() != &**v
            {
                let first = el.children.iter().position(|node| matches!(node, RawNode::Text(_))).unwrap_or(0);
                el.children.retain(|node| !matches!(node, RawNode::Text(_)));
                if !v.is_empty() {
                    el.children.insert(first.min(el.children.len()), RawNode::Text(Arc::clone(v)));
                }
            }
        }
        (Some(at), None) => {
            settings.children.remove(at);
        }
        (None, Some(v)) => {
            let at = place_for(&settings.children, name);
            let child = RawElement { name: child_name(settings, name), attrs: RawAttrs::new(), children: vec![RawNode::Text(Arc::clone(v))] };
            settings.children.insert(at, RawNode::Element(child));
        }
        (None, None) => {}
    }
}

/// Whether a child element is one of the words, or the list of angles.
fn is_word(node: &RawNode) -> bool {
    matches!(node, RawNode::Element(el) if [GLUE, SNAP, EXTENSIONS, DYNAMIC].iter().any(|w| is_named(el, w)) || lists_angles(el))
}

/// Whether a `DocumentSettings` holds the words alone: no attribute, and no child but a word or a blank.
fn words_alone(settings: &RawElement) -> bool {
    settings.attrs.is_empty() && settings.children.iter().all(|c| is_word(c) || is_blank(c))
}

/// Whether a node is a `DocumentSettings` that holds the words alone: no attribute, and no child but a word or a blank.
fn words_only(node: &RawNode) -> bool {
    is_settings(node).is_some_and(words_alone)
}

/// Whether two unknown nodes are the same, the words of a `DocumentSettings` aside.
fn same_node(a: &RawNode, b: &RawNode) -> bool {
    match (is_settings(a), is_settings(b)) {
        (Some(x), Some(y)) => {
            x.name == y.name && x.attrs == y.attrs && x.children.iter().filter(|c| !is_word(c)).eq(y.children.iter().filter(|c| !is_word(c)))
        }
        (None, None) => a == b,
        _ => false,
    }
}
