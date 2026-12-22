//! The markup a drawing kept of the file it was read from, checked before the model writer puts it in a part (the security scan's findings on the
//! model writer): its names are qualified names of XML Namespaces 1.0, its declarations are ones that standard allows, and the prefixes it uses but
//! does not declare are found, so that a writer puts it only where each stands for the namespace the markup was read in.
//!
//! The reader keeps a name as written, prefix and all, with the declarations of the roots of the parts and of their containers (`OdfDoc::roots`) and
//! those a kept element makes itself, and not one a page, a group or a shape makes on its own start tag. The model writer writes those declarations
//! on the root and the containers of the part it makes, so the binding in force where the pages are (`office:drawing`, `office:master-styles`) is the
//! one a shape's kept name was read with. **A prefix they do not bind has a namespace the model does not know** ([`need_of`], [`declared_by`]): the
//! markup is left out and said, never written where its prefix is unbound or bound to a namespace it may not have had. Every walk keeps its own stack
//! (no input makes it recurse) and counts what it walks for the caller to charge; the caller bounded the trees first.

use std::collections::{BTreeSet, HashMap};

use diacraft_container::xml::{El, Node, is_name};
use diacraft_doc::{RawAttrs, RawElement, RawNode};

/// The XML namespace, which the prefix `xml` is bound to without a declaration (XML Namespaces 1.0, section 3).
pub(crate) use crate::ns::XML as XML_URI;

/// The namespace of the declarations themselves, to which no prefix may be bound.
const XMLNS_URI: &str = "http://www.w3.org/2000/xmlns/";

/// What [`free_of`] found.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Free {
    /// The prefixes the names use where no element of the markup declares them (the element's own declarations count), in order: `""` stands for the default namespace of an element
    /// name with no prefix (an attribute with none is in no namespace, and needs nothing). `xml` is never one: it is bound everywhere.
    pub prefixes: BTreeSet<String>,
    /// The elements, attributes and other nodes walked: each a step of the save, for the caller to charge.
    pub steps: usize,
}

/// What a prefix of a new shape's kept markup needs where the shape is written ([`need_of`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Need {
    /// The place binds it to the namespace it was read in, this one: it is written as it is.
    Bound(String),
    /// The place binds it otherwise: it is written with a declaration of its own, binding it to the namespace it was read in, this one.
    Declare(String),
    /// Its namespace is not known, or it cannot be declared where it is used: the markup is left out and said.
    Unknown,
}

/// The bindings in force at a place, by prefix (`""` for the default namespace).
pub(crate) type Bindings = HashMap<String, String>;

/// Whether `s` is an NCName: an XML name with no colon.
pub(crate) fn is_ncname(s: &str) -> bool {
    !s.is_empty() && !s.contains(':') && is_name(s)
}

/// Whether `name` is a qualified name of XML Namespaces 1.0: an NCName, or two of them joined by one colon. An XML name with two colons, or one that starts or ends with a colon, is not
/// one: no namespace-aware reader can read it.
pub(crate) fn is_qname(name: &str) -> bool {
    match name.split_once(':') {
        None => is_ncname(name),
        Some((prefix, local)) => is_ncname(prefix) && is_ncname(local),
    }
}

/// The prefix the attribute `name` declares: `Some("")` for `xmlns`, the default namespace, the prefix for `xmlns:p`, `None` for an attribute that declares nothing.
pub(crate) fn declared_by(name: &str) -> Option<&str> {
    if name == "xmlns" { Some("") } else { name.strip_prefix("xmlns:") }
}

/// Whether XML Namespaces 1.0 allows a declaration that binds `prefix` (`""`, the default namespace) to `uri`: the prefix `xml` only to the XML namespace and no other prefix to it, no
/// prefix to the namespace of the declarations nor `xmlns` itself, and a prefix never to the empty name (which only the default namespace may be bound to, to undo it).
pub(crate) fn declaration_ok(prefix: &str, uri: &str) -> bool {
    if prefix.is_empty() {
        return uri != XML_URI && uri != XMLNS_URI;
    }
    is_ncname(prefix) && prefix != "xmlns" && !uri.is_empty() && uri != XMLNS_URI && ((prefix == "xml") == (uri == XML_URI))
}

/// The prefix of an element's name: `""` for one with none, which is in the default namespace in force.
fn element_prefix(name: &str) -> &str {
    name.split_once(':').map_or("", |(prefix, _)| prefix)
}

/// The prefixes an element of the name `name`, the attributes `attrs` and the children `children` uses that it does not declare where it uses them (see [`Free`]), or `None` when a name is
/// not a qualified name or a declaration is not one XML Namespaces allows ([`declaration_ok`]): such markup cannot be written so that a namespace-aware reader reads it.
pub(crate) fn free_of<'a>(name: &'a str, attrs: &'a RawAttrs, children: impl Iterator<Item = &'a RawNode>) -> Option<Free> {
    let mut free = Free::default();
    let mut scope: HashMap<&'a str, usize> = HashMap::new();
    // The root's declarations stay in force for all of its children.
    enter(name, attrs, &mut scope, &mut free)?;
    for child in children {
        match child {
            RawNode::Element(el) => subtree(el, &mut scope, &mut free)?,
            _ => free.steps = free.steps.saturating_add(1),
        }
    }
    Some(free)
}

/// [`free_of`] for a kept element.
pub(crate) fn free_prefixes(el: &RawElement) -> Option<Free> {
    free_of(&el.name, &el.attrs, el.children.iter())
}

/// Walks the element `el` and everything in it with a stack of its own, taking its declarations into `scope` while inside it and out again after.
fn subtree<'a>(el: &'a RawElement, scope: &mut HashMap<&'a str, usize>, free: &mut Free) -> Option<()> {
    let declared = enter(&el.name, &el.attrs, scope, free)?;
    // (element, the place of its next child, the prefixes it declared)
    let mut stack: Vec<(&'a RawElement, usize, Vec<&'a str>)> = vec![(el, 0, declared)];
    while let Some(last) = stack.last_mut() {
        let here: &'a RawElement = last.0;
        let at = last.1;
        last.1 = at.saturating_add(1);
        match here.children.get(at) {
            Some(RawNode::Element(child)) => {
                let declared = enter(&child.name, &child.attrs, scope, free)?;
                stack.push((child, 0, declared));
            }
            Some(_) => free.steps = free.steps.saturating_add(1),
            None => {
                if let Some((_, _, declared)) = stack.pop() {
                    for prefix in declared {
                        if let Some(count) = scope.get_mut(prefix) {
                            *count = count.saturating_sub(1);
                        }
                    }
                }
            }
        }
    }
    Some(())
}

/// Enters an element: checks its names and declarations, puts its declarations in `scope`, and notes the prefixes it uses that nothing in scope binds. Gives the prefixes it declared.
fn enter<'a>(name: &'a str, attrs: &'a RawAttrs, scope: &mut HashMap<&'a str, usize>, free: &mut Free) -> Option<Vec<&'a str>> {
    free.steps = free.steps.saturating_add(1).saturating_add(attrs.len());
    let mut declared = Vec::new();
    for (key, value) in attrs.iter() {
        if !is_qname(key) {
            return None;
        }
        if let Some(prefix) = declared_by(key) {
            if !declaration_ok(prefix, value) {
                return None;
            }
            let count = scope.entry(prefix).or_insert(0);
            *count = count.saturating_add(1);
            declared.push(prefix);
        }
    }
    if !is_qname(name) {
        return None;
    }
    let element = element_prefix(name);
    // An element is never in the namespace of the declarations.
    if element == "xmlns" {
        return None;
    }
    let bound = |scope: &HashMap<&str, usize>, prefix: &str| prefix == "xml" || scope.get(prefix).is_some_and(|n| *n > 0);
    if !bound(scope, element) {
        free.prefixes.insert(element.to_owned());
    }
    for (key, _) in attrs.iter() {
        if declared_by(key).is_some() {
            continue;
        }
        if let Some((prefix, _)) = key.split_once(':')
            && !bound(scope, prefix)
        {
            free.prefixes.insert(prefix.to_owned());
        }
    }
    Some(declared)
}

/// The URI the element `el` itself binds `prefix` to (`""`: its default namespace), when it declares it.
pub(crate) fn own_binding<'a>(attrs: &'a RawAttrs, prefix: &str) -> Option<&'a str> {
    attrs.iter().find(|(key, _)| declared_by(key) == Some(prefix)).map(|(_, uri)| uri)
}

/// Puts the declarations among `attrs` into `bindings`, over what it holds.
pub(crate) fn declare_into<'a>(bindings: &mut Bindings, attrs: impl Iterator<Item = (&'a str, &'a str)>) {
    for (key, value) in attrs {
        if let Some(prefix) = declared_by(key) {
            bindings.insert(prefix.to_owned(), value.to_owned());
        }
    }
}

/// The local name of an element name as written.
fn local(name: &str) -> &str {
    name.split_once(':').map_or(name, |(_, l)| l)
}

/// The bindings in force inside the element of `root` at `path` (the local names of the elements from the root down, each the first child of that name of the one before; the
/// root's own children are found by the first): each element's declarations over its parent's. A path that leaves the tree gives what was in force where it left.
pub(crate) fn in_force(root: &El, path: &[&str]) -> Bindings {
    let mut bindings = Bindings::new();
    let mut here = Some(root);
    let mut rest = path.iter();
    while let Some(el) = here {
        declare_into(&mut bindings, el.attrs.iter().map(|(k, v)| (k.as_str(), v.as_str())));
        here = rest.next().and_then(|name| {
            el.children.iter().find_map(|n| match n {
                Node::El(child) if local(&child.name) == *name => Some(child),
                _ => None,
            })
        });
    }
    bindings
}

/// Whether `bindings` bind `prefix`: `xml` always, `""` always (an element name with no prefix is in the default namespace in force, or in none, as it was where it was read), and any
/// other prefix when it is bound to a namespace (a binding to the empty name undoes one).
pub(crate) fn binds(bindings: &Bindings, prefix: &str) -> bool {
    prefix.is_empty() || prefix == "xml" || bindings.get(prefix).is_some_and(|uri| !uri.is_empty())
}

/// Whether the kept node `node` can be put where `bindings` are in force: every prefix it uses and does not declare itself is bound there ([`binds`]). With the steps the walk took;
/// `None` when a name or a declaration in it is not one XML Namespaces allows. A node that is no element is always placeable.
pub(crate) fn placeable(node: &RawNode, bindings: &Bindings) -> Option<(bool, usize)> {
    let RawNode::Element(el) = node else { return Some((true, 1)) };
    let free = free_prefixes(el)?;
    Some((free.prefixes.iter().all(|p| binds(bindings, p)), free.steps))
}

/// The text of the kept element `el` as it stands in a part, with `declare` (prefix and URI, `""` the default namespace) declared on its start tag before its own attributes: `None`
/// when it holds what XML cannot (a name that is no XML name, a character XML 1.0 does not allow, an attribute twice).
pub(crate) fn element_text(el: &RawElement, declare: &[(String, String)]) -> Option<String> {
    let mut tree = diacraft_sheetxml::passthrough::to_tree(el);
    if !declare.is_empty() {
        let mut attrs: Vec<(String, String)> =
            declare.iter().map(|(p, uri)| (if p.is_empty() { "xmlns".to_owned() } else { format!("xmlns:{p}") }, uri.clone())).collect();
        attrs.append(&mut tree.attrs);
        tree.attrs = attrs;
    }
    let mut out: Vec<u8> = Vec::new();
    diacraft_container::xml::write_element(&mut out, &tree).ok()?;
    String::from_utf8(out).ok()
}

/// What a prefix needs, from the namespace it was read in (`read`: `None` when the model does not know it), the one the place binds it to (`here`: `None` for no binding), and whether
/// it is one of the writer's own prefixes **on the start tag the writer writes** (`writer_on_tag`: a declaration there would bind the writer's own names too). **A prefix bound at the
/// place to another namespace than the one it was read in is never taken as the same**: it is declared again, or, where it cannot be, the markup is left out.
pub(crate) fn need_of(read: Option<&str>, here: Option<&str>, writer_on_tag: bool) -> Need {
    let Some(read) = read else { return Need::Unknown };
    if here == Some(read) {
        Need::Bound(read.to_owned())
    } else if writer_on_tag {
        Need::Unknown
    } else {
        Need::Declare(read.to_owned())
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/write/markup/kept/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/odg/src/write/markup/kept/kani_proofs.rs"]
mod kani_proofs;
