//! Whether a kept attribute or element names a part of the stencil's package by a relationship (`docs/commands/stencils.md`).
//!
//! The model keeps names as written, prefix and all (`passthrough.rs` of `crates/vsdx`), so a prefix is judged by the URI it is bound to ([`NS_REL`],
//! [`NS_REL_STRICT`]), not by the letter `r`: a binding inside the kept text is believed ([`Scope::enter`]), an outer one only adds
//! ([`Scope::enter_outer`]), and a prefix bound nowhere is judged closed ([`Scope::is_relationship`]).
//!
//! The work is bounded by what the kept text holds, however it is shaped: one stack of bindings for a whole walk, one hash-map lookup per attribute,
//! and caps of [`MAX_XMLNS_PER_ELEMENT`] and [`MAX_XMLNS_IN_SCOPE`], past which the master is refused ([`TooManyBindings`]) before anything is
//! pushed.

use std::collections::HashMap;

use diacraft_doc::{Ext, Kept, Master, OdfPage, Page, Passthrough, RawAttrs, RawElement, RawNode};

/// The namespace of `r:id` and its kin (ECMA-376 Part 1, relationships, Transitional).
pub(crate) const NS_REL: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";

/// The same namespace in the Strict form of the standard, which Part 1 uses from the 3rd edition on.
pub(crate) const NS_REL_STRICT: &str = "http://purl.oclc.org/ooxml/officeDocument/relationships";

/// The local names of the attributes the relationships namespace declares in the 1st edition of ECMA-376.
pub(crate) const REL_LOCALS: [&str; 10] = ["id", "embed", "link", "dm", "lo", "qs", "cs", "blip", "pict", "href"];

/// Four more local names the namespace declares from the 2nd edition on (WordprocessingML's art page borders use them), refused under an
/// unbound prefix as [`REL_LOCALS`] are. R33 checks them, whatever the name says. A false refusal costs one
/// master and a word of explanation, and a missed reference would be written into a drawing that does not have the part.
pub(crate) const REL_LOCALS_PENDING: [&str; 4] = ["topLeft", "topRight", "bottomLeft", "bottomRight"];

/// The most prefixes one kept element may declare. Real parts declare one or two.
pub(crate) const MAX_XMLNS_PER_ELEMENT: usize = 64;

/// The most prefixes in scope at once in kept text, the declarations of an element and of all above it counted.
pub(crate) const MAX_XMLNS_IN_SCOPE: usize = 256;

/// How deep a kept element is followed when what the slot keeps is made again without its references: deeper than any kept markup a file has, and the bound of the walk (a
/// subtree past it, in an entry that holds a reference, is left out and counted with the references).
const MAX_STRIP_DEPTH: usize = 256;

/// An element declared more prefixes than a copy reads, or the text nested more than it reads at once.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct TooManyBindings;

/// What a prefix is bound to, and whether the copy carries the declaration with the kept text.
#[derive(Clone, Copy, Debug)]
struct Binding<'a> {
    uri: &'a str,
    /// Declared on an element of the kept text itself (the kept element, or one above it inside the kept text), or on the attributes the judgment
    /// is of: the copy gives the declaration back at the same element. Not so for an **outer** declaration, on the element the model has a field
    /// for that the kept text sits in.
    carried: bool,
}

/// The prefixes bound at the place a walk has reached: **one stack and one map for the whole walk**.
#[derive(Debug, Default)]
pub(crate) struct Scope<'a> {
    /// What each prefix is bound to, the nearest last.
    by_prefix: HashMap<&'a str, Vec<Binding<'a>>>,
    /// The prefixes in the order they were bound, so that leaving an element takes back exactly what it declared.
    log: Vec<&'a str>,
}

impl<'a> Scope<'a> {
    pub(crate) fn new() -> Scope<'a> {
        Scope::default()
    }

    /// A place to cut back to: leaving the element entered after this call takes back what it declared.
    pub(crate) fn mark(&self) -> usize {
        self.log.len()
    }

    /// Takes back every binding made since `mark`.
    pub(crate) fn cut_back(&mut self, mark: usize) {
        while self.log.len() > mark {
            let Some(prefix) = self.log.pop() else { break };
            if let Some(stack) = self.by_prefix.get_mut(prefix) {
                stack.pop();
                if stack.is_empty() {
                    self.by_prefix.remove(prefix);
                }
            }
        }
    }

    /// The `xmlns:` declarations of one element, counted (one pass over its attributes, nothing pushed).
    fn declarations(attrs: &RawAttrs) -> usize {
        attrs.iter().filter(|(name, _)| name.strip_prefix("xmlns:").is_some_and(|p| !p.is_empty())).count()
    }

    /// Binds the prefixes `attrs` declares, on an element of the kept text or on the attributes being judged: the copy carries the declaration, so
    /// a binding to another namespace is believed. Past [`MAX_XMLNS_PER_ELEMENT`] on the element, or [`MAX_XMLNS_IN_SCOPE`] in scope with it,
    /// nothing is bound.
    pub(crate) fn enter(&mut self, attrs: &'a RawAttrs) -> Result<(), TooManyBindings> {
        self.push(attrs, true)
    }

    /// Binds the prefixes `attrs` declares, on an **outer** element, one the model has a field for that the kept text sits in. Nothing makes the
    /// writer give such a declaration back at the same element, so **it may add a relationship binding and never lift the closed default**: a prefix
    /// bound there to another namespace is judged as if unbound (`r`, and the names the namespace defines, stay relationships) unless a nearer
    /// binding of the kept text says otherwise.
    pub(crate) fn enter_outer(&mut self, attrs: &'a RawAttrs) -> Result<(), TooManyBindings> {
        self.push(attrs, false)
    }

    fn push(&mut self, attrs: &'a RawAttrs, carried: bool) -> Result<(), TooManyBindings> {
        let count = Scope::declarations(attrs);
        if count == 0 {
            return Ok(());
        }
        if count > MAX_XMLNS_PER_ELEMENT || self.log.len().saturating_add(count) > MAX_XMLNS_IN_SCOPE {
            return Err(TooManyBindings);
        }
        for (name, value) in attrs.iter() {
            if let Some(prefix) = name.strip_prefix("xmlns:").filter(|p| !p.is_empty()) {
                crate::tally::stencil::binding_pushed();
                self.by_prefix.entry(prefix).or_default().push(Binding { uri: value, carried });
                self.log.push(prefix);
            }
        }
        Ok(())
    }

    /// Whether the attribute `name` is in the relationships namespace at this place. A prefix bound nowhere in the kept text was bound above it, by
    /// the part's root or an element the model has a field for, and the reader keeps no such binding, so it is judged **closed**: `r`, which every
    /// VSDX part's root binds to the namespace, makes every attribute a relationship, and any other prefix each attribute whose local name the
    /// namespace defines ([`REL_LOCALS`], [`REL_LOCALS_PENDING`]).
    pub(crate) fn is_relationship(&self, name: &str) -> bool {
        let Some((prefix, local)) = name.split_once(':') else {
            return false;
        };
        if prefix == "xmlns" || prefix == "xml" {
            return false;
        }
        let closed = prefix == "r" || REL_LOCALS.contains(&local) || REL_LOCALS_PENDING.contains(&local);
        match self.by_prefix.get(prefix).and_then(|bindings| bindings.last()) {
            Some(binding) if is_rel_namespace(binding.uri) => true,
            // Another namespace, said where the copy carries the declaration: believed.
            Some(binding) if binding.carried => false,
            // Another namespace, said by an outer element: not believed.
            _ => closed,
        }
    }

    /// Whether any attribute of `attrs` is a relationship here (the element's own declarations are bound first by [`Scope::enter`]).
    pub(crate) fn any_relationship(&self, attrs: &RawAttrs) -> bool {
        attrs.iter().any(|(name, _)| self.is_relationship(name))
    }
}

/// Whether `uri` is the relationships namespace, in either form of the standard.
fn is_rel_namespace(uri: &str) -> bool {
    let uri = uri.trim();
    uri == NS_REL || uri == NS_REL_STRICT
}

/// Whether any of the attributes `attrs` of one element is a relationship, the element's own declarations counting. One pass to count the
/// declarations, and past the caps nothing more: [`TooManyBindings`].
pub(crate) fn attrs_refer(attrs: &RawAttrs) -> Result<bool, TooManyBindings> {
    if attrs.is_empty() {
        return Ok(false);
    }
    let mut scope = Scope::new();
    scope.enter(attrs)?;
    Ok(scope.any_relationship(attrs))
}

/// **A master that leaves its package, made fit for another** (the one step every caller takes: a master brought from a stencil, and a
/// master a paste puts back). It is `Master::leave_package`, which takes out what names a place in the package it was read from, and then **every attribute of the relationships namespace
/// among what its slot keeps is taken out**: the nodes of its part's `Shapes` and `Connects`, the prefixes the root declared, its ODF data and unknown `.diacraft` content. Such an
/// attribute names a row of the part the master had, which the package it is written into does not hold for it (the master is given a part of its own, with no rows), so it would dangle
/// or lead to another part. It is judged as a copy judges kept text (the root's prefixes are in scope for the other entries, an element's own
/// declarations for it and what it holds). **Taken out, not refused**: the rest of what the master keeps stays, and the caller says how many were taken out. An entry whose declarations
/// are past the caps cannot be judged and is left out whole, counted as one. Nothing is copied when the slot holds no reference. → how many were taken out.
pub(crate) fn leave_package_for_another(master: &mut Master) -> usize {
    master.leave_package();
    strip_slot(&mut master.ext, "MasterContents", |odf| odf, |odf| odf)
}

/// **A page that is copied inside its drawing's package** (`page.duplicate`): the same step for a page as [`leave_package_for_another`] is for a master. It is
/// `Page::leave_package`, and then **every attribute of the relationships namespace among what the page's slot keeps is taken out**: the nodes of its part's `Shapes` and `Connects`,
/// the prefixes the root declared, its ODF markup and unknown `.diacraft` content. Such an attribute names a row of the part the page had, and the copy is given a part of its own with
/// no rows, so it would dangle. **Taken out, not refused**, and judged as the master's are. → how many were taken out.
pub(crate) fn leave_package_for_copy(page: &mut Page) -> usize {
    page.leave_package();
    strip_slot(&mut page.ext, "PageContents", |odf: &OdfPage| &odf.kept, |odf: &mut OdfPage| &mut odf.kept)
}

/// The work both steps share: the relationship attributes of every entry a slot keeps, taken out. `root_key` is the entry the part's root is kept under (`MasterContents`,
/// `PageContents`), whose prefixes are in scope for the other entries; `kept` and `kept_mut` give the markup the slot's ODF data holds (the data itself for a master).
fn strip_slot<T: Default + Clone + PartialEq>(ext: &mut Ext<T>, root_key: &str, kept: fn(&T) -> &Kept, kept_mut: fn(&mut T) -> &mut Kept) -> usize {
    let Some(slot) = ext.get() else { return 0 };
    let root = slot.vsdx.0.iter().find(|(key, _)| &**key == root_key).map(|(_, held)| held.raw.clone());
    let mut changes: Vec<(usize, Option<Kept>, usize)> = Vec::new();
    for (at, (key, held)) in slot.vsdx.0.iter().enumerate() {
        let outer = if &**key == root_key { None } else { root.as_ref() };
        if let Some(change) = stripped(held, outer) {
            changes.push((at, change.0, change.1));
        }
    }
    let odf = stripped(kept(&slot.odf), None);
    let native = stripped(&slot.native, None);
    if changes.is_empty() && odf.is_none() && native.is_none() {
        return 0;
    }
    let mut count = 0_usize;
    let data = ext.make_mut();
    // From the last, so that an entry left out does not move the places of the ones before it.
    for (at, held, n) in changes.into_iter().rev() {
        count = count.saturating_add(n);
        match held {
            Some(held) => {
                if let Some(entry) = data.vsdx.0.get_mut(at) {
                    entry.1 = held;
                }
            }
            None => {
                if at < data.vsdx.0.len() {
                    data.vsdx.0.remove(at);
                }
            }
        }
    }
    if let Some((held, n)) = odf {
        count = count.saturating_add(n);
        *kept_mut(&mut data.odf) = held.unwrap_or_default();
    }
    if let Some((held, n)) = native {
        count = count.saturating_add(n);
        data.native = held.unwrap_or_default();
    }
    ext.tidy();
    count
}

/// The attributes and kept nodes of one element without their relationship attributes (the element's own declarations in scope, and what is declared nowhere judged closed), for a copy that
/// leaves its drawing: `None` when there is none to take out. An element whose declarations are past the caps cannot be judged and gives up what it kept.
pub(crate) fn without_relationships(raw: &RawAttrs, kept: &Passthrough) -> Option<(RawAttrs, Passthrough)> {
    let held = Kept { raw: raw.clone(), kept: kept.clone() };
    let (made, _) = stripped(&held, None)?;
    let made = made.unwrap_or_default();
    Some((made.raw, made.kept))
}

/// `kept` made again without its relationship attributes, and how many were taken out: `None` when it holds none (nothing to change), `Some((None, 1))` when its declarations are past
/// the caps and it is left out whole.
fn stripped(kept: &Kept, outer: Option<&RawAttrs>) -> Option<(Option<Kept>, usize)> {
    if kept.raw.is_empty() && kept.kept.is_empty() {
        return None;
    }
    let mut scope = Scope::new();
    let judged = (|| -> Result<Option<(Kept, usize)>, TooManyBindings> {
        if let Some(outer) = outer {
            scope.enter_outer(outer)?;
        }
        scope.enter(&kept.raw)?;
        let mut found = kept.raw.iter().filter(|(name, _)| scope.is_relationship(name)).count();
        for placed in kept.kept.iter() {
            found = found.saturating_add(references(&mut scope, &placed.node, 0)?);
        }
        if found == 0 {
            return Ok(None);
        }
        let mut count = 0_usize;
        let raw = without_references(&scope, &kept.raw, &mut count);
        let mut nodes = Passthrough::new();
        for placed in kept.kept.iter() {
            if let Some(node) = rebuilt(&mut scope, &placed.node, 0, &mut count)? {
                nodes.push(placed.after, node);
            }
        }
        Ok(Some((Kept { raw, kept: nodes }, count)))
    })();
    match judged {
        Ok(None) => None,
        Ok(Some((kept, count))) => Some((Some(kept), count)),
        Err(TooManyBindings) => Some((None, 1)),
    }
}

/// How many relationship attributes `node` and what it holds carry, in `scope` (left as it was). A subtree past [`MAX_STRIP_DEPTH`] counts as one, as [`rebuilt`] leaves it out.
fn references<'a>(scope: &mut Scope<'a>, node: &'a RawNode, depth: usize) -> Result<usize, TooManyBindings> {
    let RawNode::Element(element) = node else { return Ok(0) };
    if depth >= MAX_STRIP_DEPTH {
        return Ok(1);
    }
    let mark = scope.mark();
    scope.enter(&element.attrs)?;
    let mut found = element.attrs.iter().filter(|(name, _)| scope.is_relationship(name)).count();
    for child in &element.children {
        found = found.saturating_add(references(scope, child, depth + 1)?);
    }
    scope.cut_back(mark);
    Ok(found)
}

/// `node` made again without its relationship attributes, in `scope` (left as it was), counting what is taken out in `count`; `None` for a subtree past [`MAX_STRIP_DEPTH`].
fn rebuilt<'a>(scope: &mut Scope<'a>, node: &'a RawNode, depth: usize, count: &mut usize) -> Result<Option<RawNode>, TooManyBindings> {
    let RawNode::Element(element) = node else { return Ok(Some(node.clone())) };
    if depth >= MAX_STRIP_DEPTH {
        *count = count.saturating_add(1);
        return Ok(None);
    }
    let mark = scope.mark();
    scope.enter(&element.attrs)?;
    let attrs = without_references(scope, &element.attrs, count);
    let mut children = Vec::with_capacity(element.children.len());
    for child in &element.children {
        if let Some(child) = rebuilt(scope, child, depth + 1, count)? {
            children.push(child);
        }
    }
    scope.cut_back(mark);
    Ok(Some(RawNode::Element(RawElement { name: element.name.clone(), attrs, children })))
}

/// `attrs` without those `scope` judges to be relationships, counting them in `count`.
fn without_references(scope: &Scope<'_>, attrs: &RawAttrs, count: &mut usize) -> RawAttrs {
    let before = *count;
    let kept: Vec<(&str, &str)> = attrs
        .iter()
        .filter(|(name, _)| {
            let goes = scope.is_relationship(name);
            if goes {
                *count = count.saturating_add(1);
            }
            !goes
        })
        .collect();
    if *count == before { attrs.clone() } else { RawAttrs::from_pairs(kept) }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/stencil/model/refs/tests.rs"]
mod tests;
