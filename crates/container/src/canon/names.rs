//! Names that are free ([`FreeNames`]): [`resolve`] matches the definitions of two documents by what they say, before either document's
//! canonical form is built, so that a definition and every reference to it read as the definition's content and not as the name its
//! document chose. What is renamed, what is not and what it costs are on [`FreeNames`]; how it is done is on [`resolve`].

mod interner;
mod naming;
mod sig;

use std::collections::{HashMap, HashSet};

use super::{
    Builder, CAttr, Canon, Ctx, FreeNames, Item, KeyedEl, MAX_CHAIN, MAX_NAMED_BYTES, QName, QUIET, Reference, Refusal, Rules, SAME_FAMILY, Takes,
    Val, seal,
};
use crate::limits::XML_DEPTH_CEILING;
use crate::work::Work;
use crate::xml::{El, Node};
use interner::Interner;
pub(super) use naming::Naming;
use sig::Sig;

/// What a definition that has a match is called, and a reference to it: this character, which no document holds (XML 1.0 has no place for it), and the number of its class.
const MARK: char = '\u{4}';

/// What each different signature costs besides its bytes: the vector and its place in the map.
const ENTRY_BYTES: u64 = 64;

/// What each element of the container weighs besides its name, attributes and text ([`weight`]): more than a signature's fixed bytes and the place it is kept in, so that what a
/// container weighs is more than what its signatures hold.
const ELEMENT_WEIGHT: u64 = 2 * ENTRY_BYTES;

/// A child of the container as the walk that builds the whole tree finds it.
pub(super) enum Slot<'a> {
    /// Built in the first pass, its name and its references read as classes where the definition has a match.
    Built(Canon<'a>),
    /// A copy of a definition that is already there: it counts as that one, and is left out.
    Dropped,
}

/// What one name of a reference reads as: the definition it names, or the text it was.
enum Tok<'a, T> {
    Found(T),
    Raw(&'a str),
}

/// A definition of the first pass: where it is among the container's children, its key, the definitions it names, and where the walk of the references has it.
struct Def<'a> {
    at: usize,
    key: Key<'a>,
    refs: Vec<usize>,
    state: u8,
    height: usize,
    bad: bool,
}

/// A definition the first pass told: where it is among the children, its key, its class (none for one that is compared as written: a circle, a chain too long, or one that names such a
/// one), and whether it names another definition.
struct Out<'a> {
    at: usize,
    key: Key<'a>,
    class: Option<usize>,
    names_one: bool,
}

/// The definitions of one side, from the first pass.
struct Found<'a> {
    /// Every child of the container that is an element, built, in order.
    children: Vec<Canon<'a>>,
    /// The definitions that can be told from the rest: a name that two of a kind and family hold is not one.
    defs: Vec<Out<'a>>,
    qualified: u64,
    /// Whether an element the pass built breaks a constraint of XML Namespaces 1.0.
    breaks: bool,
}

enum Scan<'a> {
    /// A document with two containers, or one whose container weighs more than [`MAX_NAMED_BYTES`]: every name is read as written.
    Off,
    Found(Found<'a>),
}

/// Why a signature was not made: it would pass the budget, so every name is read as written.
struct Stop;

/// What a signature needs to write a reference as the class of the definition it names.
struct Resolver<'r, 'a> {
    refs: &'r [Reference],
    index: &'r HashMap<Key<'a>, usize>,
    class_of: &'r [Option<usize>],
    /// The family of the definition the signature is of.
    family: &'a str,
}

/// A definition's kind (its element), its family (`""` for a kind with none) and its name.
type Key<'a> = (&'a str, &'a str, &'a str, &'a str);

/// The index and key of each definition found among the container's children.
type Candidates<'a> = Vec<(usize, Key<'a>)>;

/// The name a matched definition and the references to it are read as.
pub(super) fn marker(class: usize) -> String {
    format!("{MARK}{class}")
}

/// A bound on what the content of `container` is written out as, charged before anything is built or written: for each element a fixed weight and its name, for each attribute its name
/// and value, for each text its bytes. A side whose container weighs more than [`MAX_NAMED_BYTES`] has every name read as written, **and so has the other side's**: the decision is of
/// each side alone, so that the answer is the same whichever document is first. The walk is on an explicit stack, and counted: a step for each element (its attributes and children are
/// read in the same visit, in a loop that does no more than add their lengths).
fn weight(container: &El) -> (u64, usize) {
    let (mut total, mut looked) = (0u64, 0usize);
    let mut stack = vec![container];
    while let Some(el) = stack.pop() {
        looked = looked.saturating_add(1);
        total = total.saturating_add(ELEMENT_WEIGHT).saturating_add(el.name.len() as u64);
        for (key, value) in &el.attrs {
            total = total.saturating_add((key.len() as u64).saturating_add(value.len() as u64)).saturating_add(8);
        }
        for node in &el.children {
            match node {
                Node::El(child) => stack.push(child),
                Node::Text(t) | Node::CData(t) => total = total.saturating_add(t.len() as u64).saturating_add(8),
                Node::Pi { target, data } => total = total.saturating_add((target.len() as u64).saturating_add(data.len() as u64)).saturating_add(8),
                Node::Comment(_) => {}
            }
        }
    }
    (total, looked)
}

/// The family a reference asks for, given the family of the definition it is in.
fn family_of<'f>(takes: &Takes, own: &'f str) -> &'f str {
    if takes.family == SAME_FAMILY { own } else { takes.family }
}

/// The one definition of `map` that `name` names among the kinds `takes` asks for: none when none has it, and none when more than one kind has it (the name is not told apart).
fn resolve_one<'a, T: Copy>(takes: &[Takes], own: &'a str, name: &'a str, map: &HashMap<Key<'a>, T>) -> Option<T> {
    let mut found = None;
    for t in takes {
        if let Some(&hit) = map.get(&(t.element.ns, t.element.local, family_of(t, own), name)) {
            if found.is_some() {
                return None;
            }
            found = Some(hit);
        }
    }
    found
}

/// What the attribute `a` of the element `owner` reads as: for the first of `refs` that asks for that attribute on that element, the definitions of `map` it names (a list of names
/// names each), and the text of a name that names none; none when no reference asks for it or no name in it names a definition. `own` is the family of the definition it is in.
fn resolve_attr<'a, T: Copy>(
    refs: &[Reference],
    owner: QName<'_>,
    a: &CAttr<'a>,
    own: &'a str,
    map: &HashMap<Key<'a>, T>,
) -> Option<Vec<Tok<'a, T>>> {
    let r = refs.iter().find(|r| a.name.is(&r.attr) && r.on.is_none_or(|on| owner.is(&on)))?;
    let Val::Text(value) = a.val else { return None };
    if !r.list {
        return resolve_one(r.takes, own, value, map).map(|hit| vec![Tok::Found(hit)]);
    }
    let mut any = false;
    let tokens: Vec<Tok<'a, T>> = value
        .split_ascii_whitespace()
        .map(|name| match resolve_one(r.takes, own, name, map) {
            Some(hit) => {
                any = true;
                Tok::Found(hit)
            }
            None => Tok::Raw(name),
        })
        .collect();
    any.then_some(tokens)
}

/// The kind, family and name of the definition `c` is, or none when it is not one that can be told from the rest: a kind the rule does not list, no name or more than one, a name
/// or family that is not plain text.
fn key_of<'a>(rule: &FreeNames, c: &Canon<'a>) -> Option<Key<'a>> {
    let definition = rule.definitions.iter().find(|d| c.name.is(&d.element))?;
    let plain = |a: &CAttr<'a>| match &a.val {
        Val::Text(t) => Some(*t),
        Val::Num(..) | Val::Owned(_) => None,
    };
    let mut names = c.attrs.iter().filter(|a| a.name.is(&rule.name));
    let name = plain(names.next()?)?;
    if names.next().is_some() {
        return None;
    }
    let family = match definition.family {
        None => "",
        Some(attr) => {
            let mut families = c.attrs.iter().filter(|a| a.name.is(&attr));
            match (families.next(), families.next()) {
                (None, _) => "",
                (Some(only), None) => plain(only)?,
                (Some(_), Some(_)) => return None,
            }
        }
    };
    Some((c.name.ns, c.name.local, family, name))
}

/// The definitions of `index` that `c` names, in the order the references stand (the first pass over `c` and what is below it, to the depth the parser allows; counted by `looked`).
fn named_by<'a>(
    c: &Canon<'a>,
    rule: &FreeNames,
    family: &'a str,
    index: &HashMap<Key<'a>, usize>,
    out: &mut Vec<usize>,
    looked: &mut usize,
    depth: usize,
) {
    if depth > XML_DEPTH_CEILING {
        return;
    }
    *looked = looked.saturating_add(1).saturating_add(c.attrs.len());
    for a in c.attrs.iter().filter(|a| !a.quiet) {
        if let Some(tokens) = resolve_attr(rule.definition_references, c.name, a, family, index) {
            out.extend(tokens.into_iter().filter_map(|t| if let Tok::Found(i) = t { Some(i) } else { None }));
        }
    }
    for item in &c.items {
        if let Item::El(e) = item {
            named_by(e, rule, family, index, out, looked, depth + 1);
        }
    }
    for k in c.keyed.iter().filter(|k| k.class != QUIET) {
        named_by(&k.el, rule, family, index, out, looked, depth + 1);
    }
}

/// Puts the definitions in an order in which each comes after every definition it names, and marks the others bad (`bad`): a definition in a circle, one whose chain of names is longer
/// than [`MAX_CHAIN`], and one that names a bad one. A walk on an explicit stack that visits each definition once: the answer does not depend on the order the definitions stand in.
/// Returns the order of the good ones and what it looked at.
fn put_in_order(defs: &mut [Def<'_>]) -> (Vec<usize>, usize) {
    let (mut order, mut looked) = (Vec::new(), 0usize);
    let mut stack: Vec<(usize, usize)> = Vec::new();
    for start in 0..defs.len() {
        if defs.get(start).is_none_or(|d| d.state != 0) {
            continue;
        }
        if let Some(d) = defs.get_mut(start) {
            d.state = 1;
        }
        stack.push((start, 0));
        while let Some(&(v, next)) = stack.last() {
            looked = looked.saturating_add(1);
            let named = defs.get(v).and_then(|d| d.refs.get(next)).copied();
            if let Some(r) = named {
                if let Some(top) = stack.last_mut() {
                    top.1 += 1;
                }
                match defs.get(r).map(|d| d.state) {
                    Some(0) => {
                        if let Some(d) = defs.get_mut(r) {
                            d.state = 1;
                        }
                        stack.push((r, 0));
                    }
                    // A definition that is being walked: the reference closes a circle through it and through this one.
                    Some(1) => {
                        if let Some(d) = defs.get_mut(r) {
                            d.bad = true;
                        }
                        if let Some(d) = defs.get_mut(v) {
                            d.bad = true;
                        }
                    }
                    _ => {}
                }
                continue;
            }
            // Every definition this one names is done (or is being walked, which made this one bad).
            let (mut bad, mut height) = (false, 0usize);
            let refs: Vec<usize> = defs.get(v).map(|d| d.refs.clone()).unwrap_or_default();
            for r in refs {
                match defs.get(r) {
                    Some(d) if d.state == 2 => {
                        bad |= d.bad;
                        height = height.max(d.height.saturating_add(1));
                    }
                    _ => bad = true,
                }
            }
            if let Some(d) = defs.get_mut(v) {
                d.bad |= bad || height > MAX_CHAIN;
                d.height = height;
                d.state = 2;
                if !d.bad {
                    order.push(v);
                }
            }
            stack.pop();
        }
    }
    (order, looked)
}

/// The one container child of `root`, or the scan that is its answer: an empty [`Found`] for none, and [`Scan::Off`] for more than one.
fn the_container<'r, 'a, 'w>(builder: &Builder<'r, 'a, 'w>, rule: &FreeNames, root: &'a El) -> Result<&'a El, Scan<'a>> {
    let containers: Vec<&'a El> = root
        .children
        .iter()
        .filter_map(|node| if let Node::El(child) = node { Some(child) } else { None })
        .filter(|child| {
            let child: &'a El = child;
            builder.expand_with(child, &child.name).is(&rule.container)
        })
        .collect();
    match containers.as_slice() {
        [container] => Ok(container),
        [] => Err(Scan::Found(Found { children: Vec::new(), defs: Vec::new(), qualified: 0, breaks: false })),
        _ => Err(Scan::Off),
    }
}

/// Whether `container` weighs no more than `budget`, counting the walk ([`weight`]).
fn within_budget<'r, 'a, 'w>(builder: &mut Builder<'r, 'a, 'w>, container: &El, budget: u64) -> bool {
    let (weighs, looked) = weight(container);
    builder.steps(looked);
    weighs <= budget
}

/// The children of `container`, built, with the index and key of each that `rule` says is a definition.
fn build_children<'r, 'a, 'w>(
    builder: &mut Builder<'r, 'a, 'w>,
    rule: &FreeNames,
    container: &'a El,
) -> Result<(Vec<Canon<'a>>, Candidates<'a>), Refusal> {
    let bound = builder.bind(container);
    let ctx = Ctx { in_para: false };
    let mut children: Vec<Canon<'a>> = Vec::new();
    let mut candidates: Candidates<'a> = Vec::new();
    for node in &container.children {
        let Node::El(definition) = node else { continue };
        // The depth a child of the container has in the walk that builds the whole tree.
        let built = builder.build(definition, ctx, 2)?;
        if let Some(key) = key_of(rule, &built) {
            candidates.push((children.len(), key));
        }
        children.push(built);
    }
    builder.unbind(bound);
    Ok((children, candidates))
}

/// The candidates whose key no other candidate holds, with where each key stands in the list.
fn held_once<'a>(candidates: Candidates<'a>) -> (Vec<Def<'a>>, HashMap<Key<'a>, usize>) {
    // A name two definitions of one kind and family hold is not one the check can tell apart: both are compared as written.
    let mut counts: HashMap<Key<'a>, u32> = HashMap::new();
    for (_, key) in &candidates {
        *counts.entry(*key).or_default() += 1;
    }
    let mut defs: Vec<Def<'a>> = Vec::new();
    let mut index: HashMap<Key<'a>, usize> = HashMap::new();
    for (at, key) in candidates {
        if counts.get(&key) == Some(&1) {
            index.insert(key, defs.len());
            defs.push(Def { at, key, refs: Vec::new(), state: 0, height: 0, bad: false });
        }
    }
    (defs, index)
}

/// What each definition names.
fn name_definitions<'a, 'r, 'w>(
    defs: &mut [Def<'a>],
    children: &[Canon<'a>],
    rule: &FreeNames,
    index: &HashMap<Key<'a>, usize>,
    builder: &mut Builder<'r, 'a, 'w>,
) {
    let mut looked = 0usize;
    for d in 0..defs.len() {
        let Some((at, family)) = defs.get(d).map(|def| (def.at, def.key.2)) else { continue };
        let Some(child) = children.get(at) else { continue };
        let mut named = Vec::new();
        named_by(child, rule, family, index, &mut named, &mut looked, 0);
        if let Some(def) = defs.get_mut(d) {
            def.refs = named;
        }
    }
    builder.steps(looked);
}

/// The class of each definition, after every one it names, with the signatures written and counted; none when a signature passes the budget.
fn classes_in_order<'a, 'r, 'w>(
    defs: &mut [Def<'a>],
    children: &[Canon<'a>],
    rule: &FreeNames,
    index: &HashMap<Key<'a>, usize>,
    interner: &mut Interner,
    side: usize,
    builder: &mut Builder<'r, 'a, 'w>,
) -> Option<Vec<Option<usize>>> {
    let (order, looked) = put_in_order(defs);
    builder.steps(looked);
    // The class of each, after every one it names.
    let mut class_of: Vec<Option<usize>> = vec![None; defs.len()];
    for v in order {
        let Some((at, family)) = defs.get(v).map(|def| (def.at, def.key.2)) else { continue };
        let Some(built) = children.get(at) else { continue };
        // One signature may be as long as the whole budget (the same content twice is held once), and the different ones together may not pass it.
        let mut signature = Sig {
            out: Vec::new(),
            names: &mut interner.names,
            held: &mut interner.held,
            budget: interner.budget,
            resolver: Resolver { refs: rule.definition_references, index, class_of: &class_of, family },
            nodes: 0,
        };
        if signature.element(built, Some(&rule.name), 0).is_err() {
            return None;
        }
        let (nodes, out) = (signature.nodes, signature.out);
        builder.steps(nodes);
        builder.bytes(out.len());
        let Ok(class) = interner.intern(out, side) else { return None };
        if let Some(slot) = class_of.get_mut(v) {
            *slot = Some(class);
        }
    }
    Some(class_of)
}

/// The first pass over one side: the container's children, built, and the class of each definition that can be told and is not in a circle or too deep a chain.
fn scan<'r, 'a>(
    rules: &'r Rules,
    rule: &FreeNames,
    root: &'a El,
    interner: &mut Interner,
    side: usize,
    work: &mut Work,
) -> Result<Scan<'a>, Refusal> {
    let mut builder = Builder::new(rules, work);
    let root_bound = builder.bind(root);
    let container = match the_container(&builder, rule, root) {
        Ok(container) => container,
        Err(scan) => {
            builder.unbind(root_bound);
            return Ok(scan);
        }
    };
    // What the container weighs, before anything is built for it ([`weight`]).
    if !within_budget(&mut builder, container, interner.budget) {
        builder.unbind(root_bound);
        return Ok(Scan::Off);
    }
    let (children, candidates) = build_children(&mut builder, rule, container)?;
    builder.unbind(root_bound);
    builder.steps(candidates.len());
    let (mut defs, index) = held_once(candidates);
    name_definitions(&mut defs, &children, rule, &index, &mut builder);
    let Some(class_of) = classes_in_order(&mut defs, &children, rule, &index, interner, side, &mut builder) else {
        return Ok(Scan::Off);
    };
    let found: Vec<Out<'a>> = defs
        .iter()
        .enumerate()
        .map(|(i, d)| Out { at: d.at, key: d.key, class: class_of.get(i).copied().flatten(), names_one: !d.refs.is_empty() })
        .collect();
    Ok(Scan::Found(Found { children, defs: found, qualified: builder.qualified, breaks: builder.breaks }))
}

/// `c`, a definition of the family `family`, with the value of its attribute `name` replaced by `marker`, and every reference below it to a matched definition read as the class.
fn rewritten<'a>(c: Canon<'a>, rule: &FreeNames, name: Option<&str>, family: &'a str, classes: &HashMap<Key<'a>, usize>, depth: usize) -> Canon<'a> {
    let Canon { name: element, mut attrs, items, keyed, .. } = c;
    for a in &mut attrs {
        if let Some(marker) = name.filter(|_| a.name.is(&rule.name)) {
            a.val = Val::Owned(marker.to_owned());
        } else if let Some(tokens) = resolve_attr(rule.definition_references, element, a, family, classes) {
            let joined: Vec<String> = tokens
                .iter()
                .map(|t| match t {
                    Tok::Found(class) => marker(*class),
                    Tok::Raw(text) => (*text).to_owned(),
                })
                .collect();
            a.val = Val::Owned(joined.join(" "));
        }
    }
    let below = depth + 1;
    let items = items
        .into_iter()
        .map(|item| match item {
            Item::El(e) if below <= XML_DEPTH_CEILING => Item::El(Box::new(rewritten(*e, rule, None, family, classes, below))),
            other => other,
        })
        .collect();
    let keyed = keyed
        .into_iter()
        .map(|k| {
            if k.class != QUIET && below <= XML_DEPTH_CEILING { KeyedEl { el: rewritten(k.el, rule, None, family, classes, below), ..k } } else { k }
        })
        .collect();
    // Only values were rewritten: the attributes stay in the order the comparison merges them in (by name, the copies of one name in the order written).
    seal(element, attrs, items, keyed)
}

/// What the walk that builds a side is given: the definitions that have a match on the other side, their names read as their classes, the copies of a class left out, and **the
/// references in every definition that names another read as the class of the one it names when that one has a match**: a definition that has no match keeps its name and its
/// references to what has none, and a reference of it to a definition that has one is read as its class, so that a name that stands for one definition in the first document and for
/// none in the second is a difference (and not the same text on both sides).
fn finish<'a>(rule: &FreeNames, found: Found<'a>, matched: &[bool]) -> Naming<'a> {
    let Found { children, defs, qualified, breaks } = found;
    let mut classes: HashMap<Key<'a>, usize> = HashMap::new();
    // Copies: the first definition of a class stays, and every other is left out.
    let mut first_of: HashMap<usize, usize> = HashMap::new();
    let mut dropped: HashSet<usize> = HashSet::new();
    for o in &defs {
        let Some(class) = o.class else { continue };
        if matched.get(class).copied().unwrap_or(false) {
            classes.insert(o.key, class);
        }
        if *first_of.entry(class).or_insert(o.at) != o.at {
            dropped.insert(o.at);
        }
    }
    let by_at: HashMap<usize, &Out<'a>> = defs.iter().map(|o| (o.at, o)).collect();
    let children = children
        .into_iter()
        .enumerate()
        .map(|(at, child)| {
            if dropped.contains(&at) {
                return Slot::Dropped;
            }
            let Some(o) = by_at.get(&at) else { return Slot::Built(child) };
            let name = o.class.filter(|class| matched.get(*class).copied().unwrap_or(false)).map(marker);
            Slot::Built(if name.is_some() || o.names_one { rewritten(child, rule, name.as_deref(), o.key.2, &classes, 0) } else { child })
        })
        .collect();
    Naming { children, classes, qualified, breaks }
}

/// Matches the definitions of the two documents `a` and `b` by their content, and gives each side what the walk that builds its canonical form needs; none when the rules have no
/// names to free, or the documents are such that every name is compared as written (see [`Scan::Off`]).
///
/// **The passes.** One pass over each side builds the children of the container (the definitions) as the whole check builds an element. The definitions that name one another
/// ([`FreeNames::definition_references`]) are put in order, a definition after every definition it names, by a walk of the references on an explicit stack; a definition in a
/// circle, one whose chain of references is longer than [`MAX_CHAIN`], and one that names either is compared as written. The content of each definition in the order is then
/// written into one string of bytes, its **signature**, in which a reference to a definition is the number of that definition's class. The signatures of both sides are interned
/// in one map, so two definitions with one signature, on either side, have one number, their **class**; a class with a definition on each side is matched, and definitions of one
/// class on one side are copies that count as one (the first stays). The second pass is the walk that builds the whole tree, reading each matched definition's name, and every
/// reference to it, as its class.
///
/// **Why it never calls different content the same.** Two names read alike only when the signatures of the definitions they name are the same string (the map is keyed by the
/// string, so a collision of hashes is only a slower lookup), and a reference reads as a class only when it asks for the kind and the family of a definition of that name that the
/// container holds once. **What it costs**: a step for each element and attribute and a byte for each byte of a signature, counted; the walk of the references is a step for each
/// definition and each reference, and visits no definition twice. A name is a number of four bytes in a signature, kept once, and the map keeps one copy of each signature. The
/// budget is charged before anything is built ([`weight`]).
pub(super) fn resolve<'a, 'b>(rules: &Rules, a: &'a El, b: &'b El, work: &mut Work) -> Result<Option<(Naming<'a>, Naming<'b>)>, Refusal> {
    resolve_within(rules, a, b, work, MAX_NAMED_BYTES)
}

/// [`resolve`] with a budget of `budget` bytes for what a container may weigh, for the tests that bring the budget within reach.
fn resolve_within<'a, 'b>(rules: &Rules, a: &'a El, b: &'b El, work: &mut Work, budget: u64) -> Result<Option<(Naming<'a>, Naming<'b>)>, Refusal> {
    let Some(rule) = rules.free_names.first() else { return Ok(None) };
    let mut interner = Interner::new(budget);
    let Scan::Found(first) = scan(rules, rule, a, &mut interner, 0, work)? else { return Ok(None) };
    let Scan::Found(second) = scan(rules, rule, b, &mut interner, 1, work)? else { return Ok(None) };
    // A class is matched when both sides hold a definition of it.
    let matched: Vec<bool> = interner.seen.iter().map(|sides| sides.iter().all(|held| *held)).collect();
    Work::add(&mut work.canon_steps, first.defs.len().saturating_add(second.defs.len()));
    Ok(Some((finish(rule, first, &matched), finish(rule, second, &matched))))
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/container/src/canon/names/tests.rs"]
mod tests;
