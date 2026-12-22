//! The builder of one side's canonical tree: the namespaces in force, the qualified values expanded so far and the names a reference may name.

mod plain;

use std::borrow::Cow;
use std::collections::HashMap;

use crate::limits::XML_DEPTH_CEILING;
use crate::work::Work;
use crate::xml::{El, Node, XmlError};

use super::names;
use super::{
    Ctx, Hash, Item, KeyFold, KeyedEl, MAX_QUALIFIED_BYTES, Name, Para, Placed, QKind, QName, QUIET, RUN_CLOSE, RUN_OPEN, Refusal, Rules, Txt, Val,
    XML_NAMESPACE, attribute_breaks, element_name_breaks, is_space, read_number,
};

/// The OpenDocument text namespace, whose `text:s` and `text:c` the paragraph rule reads.
pub const ODF_TEXT_NAMESPACE: &str = "urn:oasis:names:tc:opendocument:xmlns:text:1.0";

/// Opens a name or a prefix in a value that nothing in scope binds.
const UNBOUND: char = '\u{3}';

/// An element in its canonical form: names expanded, attributes sorted, text joined and normalised, keyed children set apart and sorted.
#[derive(Debug)]
pub(super) struct Canon<'a> {
    pub(super) name: QName<'a>,
    pub(super) attrs: Vec<CAttr<'a>>,
    pub(super) items: Vec<Item<'a>>,
    pub(super) keyed: Vec<KeyedEl<'a>>,
    pub(super) hash: u64,
}

/// What a child of an element is before it is built.
enum Seg<'a> {
    Text(Cow<'a, str>),
    El(&'a El),
    Pi(&'a str, &'a str),
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct CAttr<'a> {
    pub(super) name: QName<'a>,
    pub(super) val: Val<'a>,
    /// Counts as nothing when only the second document has it ([`Rules::ignored_when_extra`]): not in the hash that aligns the children.
    pub(super) quiet: bool,
}

/// How the children of one parent are placed ([`Rules::placed`]): the entry, and which children it reads.
#[derive(Clone, Copy)]
pub(super) struct Placing<'r> {
    rule: &'r Placed,
    mode: Mode,
}

/// Which children of a parent have the place they leave out read ([`Placed`]).
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Mode {
    /// Every child of the name (a kind in [`Placed::always`]).
    Always,
    /// Only a child that has no name ([`Placed::named_by`]): any other kind.
    Unnamed,
}

/// An element that is about to have its children built: its name, and how they are placed.
#[derive(Clone, Copy)]
pub(super) struct Parent<'r, 'a> {
    name: QName<'a>,
    placing: Option<Placing<'r>>,
}

pub(super) struct Builder<'r, 'a, 'w> {
    rules: &'r Rules,
    /// Prefix (empty for the default namespace) to the URIs it is bound to, innermost last.
    scopes: HashMap<&'a str, Vec<&'a str>>,
    /// Bytes the qualified values have expanded to so far, on this side of this part ([`MAX_QUALIFIED_BYTES`]).
    pub(super) qualified: u64,
    pub(super) work: &'w mut Work,
    /// What [`Rules::free_names`] found for this side: the children of the container, built, and the definitions a reference may name ([`names`]). None: every name as written.
    naming: Option<names::Naming<'a>>,
    /// How many elements of [`FreeNames::scopes`] the walk is inside: a reference there is not read.
    frozen: usize,
    /// Whether an element the walk read breaks a constraint of XML Namespaces 1.0 ([`element_breaks`]): the part is then not one the rules can read, and is compared as bytes.
    pub(super) breaks: bool,
}
type Children<'a> = (Vec<Item<'a>>, Vec<KeyedEl<'a>>);

impl<'r, 'a, 'w> Builder<'r, 'a, 'w> {
    /// A builder with every name as written.
    pub(super) fn new(rules: &'r Rules, work: &'w mut Work) -> Builder<'r, 'a, 'w> {
        Builder { rules, scopes: HashMap::new(), qualified: 0, work, naming: None, frozen: 0, breaks: false }
    }

    /// A builder that reads names as `naming` says ([`names::resolve`]), the qualified values it already expanded counted, and what the definitions it built broke known.
    pub(super) fn with_naming(rules: &'r Rules, work: &'w mut Work, naming: Option<names::Naming<'a>>) -> Builder<'r, 'a, 'w> {
        let qualified = naming.as_ref().map_or(0, |n| n.qualified);
        let breaks = naming.as_ref().is_some_and(|n| n.breaks);
        Builder { rules, scopes: HashMap::new(), qualified, work, naming, frozen: 0, breaks }
    }

    /// Binds what `el` declares for the walk of its content, and gives the prefixes it bound, for [`Builder::unbind`]. Notes whether `el` breaks a constraint of XML
    /// Namespaces 1.0 ([`element_breaks`]), in the same pass over its attributes.
    pub(super) fn bind(&mut self, el: &'a El) -> Vec<&'a str> {
        let mut bound = Vec::new();
        self.breaks |= element_name_breaks(&el.name);
        for (k, v) in &el.attrs {
            self.breaks |= attribute_breaks(k, v);
            if let Some(prefix) = declared_prefix(k) {
                self.scopes.entry(prefix).or_default().push(v);
                bound.push(prefix);
            }
        }
        bound
    }

    pub(super) fn unbind(&mut self, bound: Vec<&'a str>) {
        for prefix in bound {
            if let Some(stack) = self.scopes.get_mut(prefix) {
                stack.pop();
            }
        }
    }

    pub(super) fn steps(&mut self, n: usize) {
        Work::add(&mut self.work.canon_steps, n);
    }

    pub(super) fn bytes(&mut self, n: usize) {
        Work::add(&mut self.work.canon_bytes, n);
    }

    fn lookup(&self, prefix: &str) -> Option<&'a str> {
        self.scopes.get(prefix).and_then(|stack| stack.last().copied()).filter(|uri| !uri.is_empty())
    }

    /// The expanded name of the element `el`, read through its own declarations first, then the ones in force where it stands.
    pub(super) fn expand_with(&self, el: &'a El, name: &'a str) -> QName<'a> {
        self.expand_in(&[el], name)
    }

    /// The expanded name of the element written `name`, read through the declarations of each of `els` (the innermost first), then the ones in force, as [`Builder::expand`]
    /// reads it once they are bound ([`Builder::bound_in`]): `xmlns=""` puts it in no namespace (an own declaration of the empty URI was read as no declaration, and
    /// the default namespace in force taken for it).
    fn expand_in(&self, els: &[&'a El], name: &'a str) -> QName<'a> {
        let (prefix, local) = match name.split_once(':') {
            None => ("", name),
            Some(("xml", local)) => return QName { ns: XML_NAMESPACE, local },
            Some((prefix, local)) => (prefix, local),
        };
        match self.bound_in(els, prefix) {
            Some(uri) => QName { ns: uri, local },
            None if prefix.is_empty() => QName { ns: "", local },
            None => QName { ns: "", local: name },
        }
    }

    /// The URI `prefix` (`""` for the default namespace) is bound to where the elements `els` stand: their own declarations first (the innermost first), then the ones in force,
    /// as XML Namespaces 1.0 reads them. The nearest declaration decides, and one of the empty URI binds nothing: `xmlns=""` leaves an unprefixed name in no namespace, and
    /// `xmlns:p=""`, which 1.0 does not allow (the part is then bytes, [`attribute_breaks`]), leaves `p` unbound, as [`Builder::lookup`] reads both once they are bound.
    fn bound_in(&self, els: &[&'a El], prefix: &str) -> Option<&'a str> {
        let own = els.iter().find_map(|el| el.attrs.iter().rev().find(|(k, _)| declared_prefix(k) == Some(prefix)).map(|(_, v)| v.as_str()));
        match own {
            Some(uri) => Some(uri).filter(|uri| !uri.is_empty()),
            None => self.lookup(prefix),
        }
    }

    /// The expanded name of an element or an attribute written `name`.
    pub(super) fn expand(&self, name: &'a str, attribute: bool) -> QName<'a> {
        match name.split_once(':') {
            None if attribute => QName { ns: "", local: name },
            None => QName { ns: self.lookup("").unwrap_or(""), local: name },
            Some(("xml", local)) => QName { ns: XML_NAMESPACE, local },
            Some((prefix, local)) => match self.lookup(prefix) {
                Some(uri) => QName { ns: uri, local },
                // Nothing binds the prefix: the name as written, which no bound name can be (a bound name's local part has no colon).
                None => QName { ns: "", local: name },
            },
        }
    }

    /// A value that names namespaces by prefix, as the namespaces the prefixes are bound to in scope: a bound name is `RUN_OPEN`, the URI and
    /// `RUN_CLOSE` and then the local name, and one nothing binds is the text as written after `UNBOUND`. None of the three characters can be in
    /// a value a parser gives, and every token begins with `RUN_OPEN` or `UNBOUND`, so the tokens need no separator: two values are the same
    /// string only when they are the same list of tokens (`x y` unbound is not `xy` unbound).
    ///
    /// Each token is charged before it is built ([`MAX_QUALIFIED_BYTES`]): the expansion is what the URIs make it, not what the value is long.
    fn through_scope(&mut self, value: &str, kind: QKind) -> Result<String, Refusal> {
        let mut out = String::new();
        for token in value.split(is_space).filter(|t| !t.is_empty()) {
            let (prefix, local) = match kind {
                QKind::Prefixes => (Some(token), ""),
                QKind::QNames => match token.split_once(':') {
                    Some((prefix, local)) => (Some(prefix), local),
                    None => (None, token),
                },
            };
            let uri = match prefix {
                Some("xml") => Some(XML_NAMESPACE),
                Some(prefix) => self.lookup(prefix),
                None => Some(self.lookup("").unwrap_or("")),
            };
            // The markers are one byte each.
            let len = match uri {
                Some(uri) => 2usize.saturating_add(uri.len()).saturating_add(local.len()),
                None => 1usize.saturating_add(token.len()),
            };
            self.qualified = self.qualified.saturating_add(u64::try_from(len).unwrap_or(u64::MAX));
            if self.qualified > MAX_QUALIFIED_BYTES {
                return Err(Refusal::Values);
            }
            self.bytes(len);
            match uri {
                Some(uri) => {
                    out.push(RUN_OPEN);
                    out.push_str(uri);
                    out.push(RUN_CLOSE);
                    out.push_str(local);
                }
                None => {
                    out.push(UNBOUND);
                    out.push_str(token);
                }
            }
        }
        Ok(out)
    }

    /// Whether the attribute `name`, written with `value` on `el`, is one [`Rules::twinned`] lists beside its twin of the same value on the same element (the names read through the
    /// declarations in force). The look at the element's other attributes is counted, as the walk of them is.
    fn is_twin(&mut self, el: &'a El, name: QName<'a>, value: &str) -> bool {
        let rules = self.rules;
        if !rules.twinned.iter().any(|t| name.is(&t.attr)) {
            return false;
        }
        self.steps(el.attrs.len());
        rules
            .twinned
            .iter()
            .any(|t| name.is(&t.attr) && el.attrs.iter().any(|(k, v)| v == value && !k.starts_with("xmlns") && self.expand(k, true).is(&t.with)))
    }

    /// The attributes of `el` as they compare: declarations left out, names expanded, numbers read where the rules say, sorted.
    fn attributes(&mut self, el: &'a El, owner: QName<'a>) -> Result<Vec<CAttr<'a>>, Refusal> {
        let mut attrs = Vec::with_capacity(el.attrs.len());
        for (k, v) in &el.attrs {
            if k == "xmlns" || k.starts_with("xmlns:") {
                continue;
            }
            let name = self.expand(k, true);
            // An attribute the format says counts as nothing (such as `office:version`) is no part of what the element is compared by.
            if self.rules.ignored_attributes.iter().any(|n| name.is(n)) {
                continue;
            }
            let length = self.rules.lengths.iter().any(|n| name.is(n));
            let numeric = length || self.rules.numbers.iter().any(|n| name.is(n));
            let qualified = self.rules.qnames.iter().find(|q| name.is(&q.attr) && q.on.is_none_or(|on| owner.is(&on)));
            let val = match numeric.then(|| read_number(v, length)).flatten() {
                Some((bits, unit)) => Val::Num(bits, unit),
                None => match qualified {
                    Some(q) => Val::Owned(self.through_scope(v, q.kind)?),
                    // A name that a reference gives to a definition that has a match on the other side is read as the definition's content.
                    None => match self.reference(name, owner, v) {
                        Some(read) => Val::Owned(read),
                        None => Val::Text(v),
                    },
                },
            };
            self.bytes(v.len());
            let quiet = self.rules.ignored_when_extra.contains(&name.ns) || self.is_twin(el, name, v);
            attrs.push(CAttr { name, val, quiet });
        }
        self.steps(attrs.len());
        // By name, and the copies of one name (one attribute under two prefixes of one namespace, which XML Namespaces 1.0 does not allow) in the order written: a reader takes
        // the first, so another order is another reading (they were sorted by value, and two documents that swapped the values were the same). The sort is stable.
        let mut compared = 0u64;
        attrs.sort_by(|x, y| {
            compared += 1;
            x.name.cmp(&y.name)
        });
        self.work.canon_steps = self.work.canon_steps.saturating_add(compared);
        Ok(attrs)
    }

    /// `el` in its canonical form. `depth` is the element's own depth, and the tree the parser gave is never past the ceiling.
    pub(super) fn build(&mut self, el: &'a El, ctx: Ctx, depth: usize) -> Result<Canon<'a>, Refusal> {
        if depth > XML_DEPTH_CEILING {
            return Err(XmlError::TooDeep { limit: XML_DEPTH_CEILING }.into());
        }
        self.steps(1);
        let bound = self.bind(el);
        let name = self.expand(&el.name, false);
        let attrs = self.attributes(el, name)?;
        // An element whose names are its own (an embedded document): no reference below it names a definition of this one.
        let scope = depth > 0 && self.naming.is_some() && self.rules.free_names.iter().any(|f| f.scopes.iter().any(|n| name.is(n)));
        self.frozen += usize::from(scope);
        let built = self.children(el, name, ctx, depth);
        self.frozen -= usize::from(scope);
        self.unbind(bound);
        let (items, keyed) = built?;
        Ok(seal(name, attrs, items, keyed))
    }

    /// What the attribute `attr` of the element `owner` reads as with `value` when it names a definition that has a match on the other side ([`FreeNames`]): its class, or the names of a
    /// list with each class that has one.
    fn reference(&self, attr: QName<'a>, owner: QName<'a>, value: &'a str) -> Option<String> {
        let naming = self.naming.as_ref().filter(|_| self.frozen == 0)?;
        let rule = self.rules.free_names.first()?;
        naming.read(rule.references, owner, attr, value)
    }

    /// The children of `el`: comments gone, text joined across them, split into runs and elements.
    fn segments(&mut self, el: &'a El) -> Vec<Seg<'a>> {
        fn flush<'a>(out: &mut Vec<Seg<'a>>, pending: &mut Option<Cow<'a, str>>) {
            if let Some(text) = pending.take().filter(|t| !t.is_empty()) {
                out.push(Seg::Text(text));
            }
        }
        let mut out = Vec::new();
        let mut pending: Option<Cow<'a, str>> = None;
        for node in &el.children {
            match node {
                Node::Text(t) | Node::CData(t) => match &mut pending {
                    Some(text) => text.to_mut().push_str(t),
                    None => pending = Some(Cow::Borrowed(t.as_str())),
                },
                Node::Comment(_) => {}
                Node::El(e) => {
                    flush(&mut out, &mut pending);
                    out.push(Seg::El(e));
                }
                Node::Pi { target, data } => {
                    flush(&mut out, &mut pending);
                    out.push(Seg::Pi(target, data));
                }
            }
        }
        flush(&mut out, &mut pending);
        out
    }

    fn children(&mut self, el: &'a El, name: QName<'a>, ctx: Ctx, depth: usize) -> Result<Children<'a>, Refusal> {
        let para = self.rules.paragraphs.iter().any(|n| name.is(n));
        let inner = Ctx { in_para: ctx.in_para || para };
        let segs = self.segments(el);
        let mut items = Vec::new();
        let mut keyed = Vec::new();
        if para {
            self.paragraph(segs, !ctx.in_para, inner, depth, &mut items, &mut keyed)?;
        } else {
            let parent = Parent { name, placing: self.placing(el, name) };
            self.plain(segs, parent, inner, depth, &mut items, &mut keyed)?;
        }
        let mut work = (0u64, 0u64);
        keyed.sort_by(|x: &KeyedEl<'a>, y: &KeyedEl<'a>| {
            work.0 += 1;
            work.1 += x.key_bytes.min(y.key_bytes) as u64;
            x.class.cmp(&y.class).then_with(|| x.key.cmp(&y.key))
        });
        self.work.canon_steps = self.work.canon_steps.saturating_add(work.0);
        self.work.canon_bytes = self.work.canon_bytes.saturating_add(work.1);
        Ok((items, keyed))
    }

    /// How the children of `el` (named `name`) are placed, by the first entry of [`Rules::placed`] that names it, or none: the parent's kind, read as the entry says
    /// (a parent of a kind in `never` has no placing).
    fn placing(&self, el: &'a El, name: QName<'a>) -> Option<Placing<'r>> {
        let rule = self.rules.placed.iter().find(|p| name.is(&p.parent))?;
        let kind = el.attrs.iter().find(|(k, _)| declared_prefix(k).is_none() && self.expand(k, true).is(&rule.kind)).map(|(_, v)| v.as_str());
        let mode = match kind {
            Some(k) if rule.always.contains(&k) => Mode::Always,
            Some(k) if rule.never.contains(&k) => return None,
            _ => Mode::Unnamed,
        };
        Some(Placing { rule, mode })
    }

    /// `c`, a child of the name [`Placed::child`], with the place it leaves out read as `before`, the count of the children of its name before it: when its parent's
    /// kind reads it so (`placing`) and it has no place of its own (and, in a kind that finds only the children with no name, no name). Counted.
    fn place_in_order(&mut self, c: Canon<'a>, placing: Placing<'r>, before: usize) -> Canon<'a> {
        let rule = placing.rule;
        let has = |n: &Name| c.attrs.iter().any(|a| a.name.is(n));
        if has(&rule.place) || (placing.mode == Mode::Unnamed && has(&rule.named_by)) {
            return c;
        }
        let value = before.to_string();
        self.steps(1);
        self.bytes(value.len());
        let attr = CAttr { name: QName { ns: rule.place.ns, local: rule.place.local }, val: Val::Owned(value), quiet: false };
        with_attr(c, attr)
    }

    /// The children of an [`Unordered`] set among `items`, in the set's order and each name's copies in the order written, put in the places the set's
    /// children had: every other item stays where it is. Counted: a step for each item, and one for each comparison of the sort.
    fn reorder(&mut self, items: &mut Vec<Item<'a>>, children: &[Name]) {
        let rank = |item: &Item<'a>| match item {
            Item::El(c) => children.iter().position(|n| c.name.is(n)),
            Item::Text(..) | Item::Pi(..) => None,
        };
        if items.iter().filter(|item| rank(item).is_some()).take(2).count() < 2 {
            return;
        }
        let taken = std::mem::take(items);
        self.steps(taken.len());
        // Each item, or a hole where one of the set was; the set's children, with their rank and their place.
        let mut slots: Vec<Option<Item<'a>>> = Vec::with_capacity(taken.len());
        let mut listed: Vec<(usize, usize, Item<'a>)> = Vec::new();
        for (place, item) in taken.into_iter().enumerate() {
            match rank(&item) {
                Some(r) => {
                    listed.push((r, place, item));
                    slots.push(None);
                }
                None => slots.push(Some(item)),
            }
        }
        let mut compared = 0u64;
        listed.sort_by(|x, y| {
            compared += 1;
            (x.0, x.1).cmp(&(y.0, y.1))
        });
        self.work.canon_steps = self.work.canon_steps.saturating_add(compared);
        let mut next = listed.into_iter().map(|(_, _, item)| item);
        items.reserve(slots.len());
        for slot in slots {
            match slot {
                Some(item) => items.push(item),
                None => items.extend(next.next()),
            }
        }
    }

    /// Whether `e` holds nothing: no attribute (a namespace declaration is none), no child element, no processing instruction and no text but white space.
    /// A comment is no content. Read on the tree the parser gave, so a child that the rule itself leaves out still counts as a child: only a container
    /// that was written empty is one. Counted by what it looks at: it stops at the first thing that is content, so an element that holds a great deal costs
    /// a few steps, and one that holds nothing but a great deal of white space costs what that is.
    pub(super) fn holds_nothing(&mut self, e: &'a El, name: QName<'a>) -> bool {
        let (mut empty, mut looked, mut text) = (true, 1usize, 0usize);
        for (key, _) in &e.attrs {
            looked = looked.saturating_add(1);
            if key != "xmlns" && !key.starts_with("xmlns:") && !self.is_ignored(e, key) {
                empty = false;
                break;
            }
        }
        if empty {
            for node in &e.children {
                looked = looked.saturating_add(1);
                match node {
                    Node::Comment(_) => {}
                    Node::Text(t) | Node::CData(t) => {
                        text = text.saturating_add(t.len());
                        if !is_blank(t) {
                            empty = false;
                            break;
                        }
                    }
                    // A child that counts as nothing under this parent holds nothing (the rule's generator), read through the declarations of `e` and of the document.
                    Node::El(child) if self.is_ignored_in(name, child, e) => {}
                    Node::El(_) | Node::Pi { .. } => {
                        empty = false;
                        break;
                    }
                }
            }
        }
        self.steps(looked);
        self.bytes(text);
        empty
    }

    /// Whether `child`, a child of the element `parent` (named `name`), is one [`Rules::ignored_children`] lists under that name, its prefix read through its own declarations
    /// and then `parent`'s, whose declarations are not in force any more.
    fn is_ignored_in(&self, name: QName<'a>, child: &'a El, parent: &'a El) -> bool {
        if self.rules.ignored_children.is_empty() {
            return false;
        }
        let child_name = self.expand_in(&[child, parent], &child.name);
        self.rules.ignored_children.iter().any(|u| name.is(&u.parent) && u.children.iter().any(|n| child_name.is(n)))
    }

    /// Whether `child`, a child of the element being built (named `parent`, whose declarations are in force), is one [`Rules::ignored_children`] lists under that name.
    fn is_ignored_child(&self, parent: QName<'a>, child: &'a El) -> bool {
        if self.rules.ignored_children.is_empty() {
            return false;
        }
        let child_name = self.expand_with(child, &child.name);
        self.rules.ignored_children.iter().any(|u| parent.is(&u.parent) && u.children.iter().any(|n| child_name.is(n)))
    }

    /// Whether the attribute `key` of `e` is one [`Rules::ignored_attributes`] lists: in no namespace without a prefix, its prefix read through `e`'s own declarations first, then
    /// the ones in force where `e` stands, as an element's name is ([`Builder::expand_in`]; a prefix bound to nothing is the name as written, which no list holds). A rule that
    /// lists none reads nothing.
    fn is_ignored(&self, e: &'a El, key: &'a str) -> bool {
        if self.rules.ignored_attributes.is_empty() {
            return false;
        }
        let name = if key.contains(':') { self.expand_in(&[e], key) } else { QName { ns: "", local: key } };
        self.rules.ignored_attributes.iter().any(|n| name.is(n))
    }

    /// Children of a paragraph element.
    fn paragraph(
        &mut self,
        segs: Vec<Seg<'a>>,
        outermost: bool,
        ctx: Ctx,
        depth: usize,
        items: &mut Vec<Item<'a>>,
        keyed: &mut Vec<KeyedEl<'a>>,
    ) -> Result<(), Refusal> {
        let mut para = Para::new(outermost);
        for seg in segs {
            match seg {
                Seg::Text(t) => {
                    self.bytes(t.len());
                    para.text(&t);
                }
                Seg::El(e) => {
                    let c = self.build(e, ctx, depth + 1)?;
                    if let Some(n) = spaces(&c) {
                        para.explicit(n);
                    } else {
                        self.push_text(items, para.barrier());
                        self.place(c, items, keyed);
                    }
                }
                Seg::Pi(target, data) => {
                    self.push_text(items, para.barrier());
                    items.push(pi(target, data));
                }
            }
        }
        self.push_text(items, para.finish(outermost));
        Ok(())
    }

    /// A paragraph's text, once built, goes to the items; the bytes built are counted, as the bytes read are.
    fn push_text(&mut self, items: &mut Vec<Item<'a>>, text: Option<String>) {
        if let Some(text) = text {
            self.bytes(text.len());
            let txt = Txt::Para(text);
            let h = txt.hash();
            items.push(Item::Text(txt, h));
        }
    }

    /// A built child goes to its keyed set when a rule names it, else to the items in order.
    fn place(&mut self, c: Canon<'a>, items: &mut Vec<Item<'a>>, keyed: &mut Vec<KeyedEl<'a>>) {
        // An element of a namespace that counts as nothing when extra is set apart, after the keyed ones.
        if self.rules.ignored_when_extra.contains(&c.name.ns) {
            keyed.push(KeyedEl { class: QUIET, key: Vec::new(), key_bytes: 0, el: c });
            return;
        }
        let class = self.rules.keyed.iter().position(|k| c.name.is(&k.child));
        match class.and_then(|class| self.rules.keyed.get(class).map(|rule| (class, rule))) {
            Some((class, rule)) => {
                let key: Vec<Option<Val<'a>>> =
                    rule.key.iter().map(|n| c.attrs.iter().find(|a| a.name.is(n)).map(|a| fold_key(&a.val, rule.fold))).collect();
                let key_bytes = key.iter().flatten().map(Val::len).sum();
                keyed.push(KeyedEl { class, key, key_bytes, el: c });
            }
            None => items.push(Item::El(Box::new(c))),
        }
    }
}

fn is_blank(s: &str) -> bool {
    s.chars().all(is_space)
}

/// The prefix the attribute `key` declares (`""` for the default namespace, `xmlns`), or none for an attribute that is no declaration. `xmlns:` with nothing after the colon
/// declares `""` too, as every reader of ours reads it; it is no name XML Namespaces 1.0 allows ([`attribute_breaks`]).
fn declared_prefix(key: &str) -> Option<&str> {
    if key == "xmlns" { Some("") } else { key.strip_prefix("xmlns:") }
}

/// A key as its format's reader folds it.
fn fold_key<'a>(val: &Val<'a>, fold: KeyFold) -> Val<'a> {
    match (fold, val) {
        (KeyFold::AsciiCase, Val::Text(t)) => Val::Owned(t.to_ascii_lowercase()),
        (KeyFold::PartName, Val::Text(t)) => {
            let mut name = lenient_decode(t);
            if !name.starts_with('/') {
                name.insert(0, '/');
            }
            name.make_ascii_lowercase();
            Val::Owned(name)
        }
        _ => val.clone(),
    }
}

/// The text with its `%XX` escapes decoded, when they decode to UTF-8 and none hides a slash or a backslash; as it is when they do not
/// (OPC's reader decodes the names in its rows this way, to look a part up).
fn lenient_decode(s: &str) -> String {
    if !s.contains('%') {
        return s.to_owned();
    }
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut smuggled = false;
    let mut i = 0;
    while let Some(&b) = bytes.get(i) {
        // Two hex digits after the `%` and nothing else (`u8::from_str_radix` would take a `+` before one digit, which OPC's reader does not).
        let digits = (bytes.get(i + 1).copied().and_then(hex_digit), bytes.get(i + 2).copied().and_then(hex_digit));
        match digits {
            (Some(high), Some(low)) if b == b'%' => {
                let value = high * 16 + low;
                smuggled |= value == b'/' || value == b'\\';
                out.push(value);
                i += 3;
            }
            _ => {
                out.push(b);
                i += 1;
            }
        }
    }
    if smuggled { s.to_owned() } else { String::from_utf8(out).unwrap_or_else(|_| s.to_owned()) }
}

/// The value of a hexadecimal digit (either case), or none.
fn hex_digit(b: u8) -> Option<u8> {
    char::from(b).to_digit(16).and_then(|d| u8::try_from(d).ok())
}

fn pi<'a>(target: &'a str, data: &'a str) -> Item<'a> {
    let mut h = Hash::new(b'P');
    h.str(target);
    h.str(data);
    Item::Pi(target, data, h.finish())
}

/// The number of spaces `c` stands for when it is a `text:s` that holds nothing but its `text:c` (a count of digits, with an optional `+`,
/// one when absent); none for anything else, which is then an element like any other.
fn spaces(c: &Canon<'_>) -> Option<u128> {
    let ours = c.name.ns == ODF_TEXT_NAMESPACE && c.name.local == "s";
    if !ours || !c.items.is_empty() || !c.keyed.is_empty() {
        return None;
    }
    match c.attrs.as_slice() {
        [] => Some(1),
        [CAttr { name, val: Val::Text(v), .. }] if name.ns == ODF_TEXT_NAMESPACE && name.local == "c" => {
            let digits = v.strip_prefix('+').unwrap_or(v);
            if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
            digits.parse::<u64>().ok().map(u128::from)
        }
        _ => None,
    }
}

/// `c` with one more attribute (one it has not), put in its place among the sorted ones, and sealed again.
fn with_attr<'a>(c: Canon<'a>, attr: CAttr<'a>) -> Canon<'a> {
    let Canon { name, mut attrs, items, keyed, .. } = c;
    let at = attrs.partition_point(|a| a.name < attr.name);
    attrs.insert(at, attr);
    seal(name, attrs, items, keyed)
}

/// The element with its hash.
pub(super) fn seal<'a>(name: QName<'a>, attrs: Vec<CAttr<'a>>, items: Vec<Item<'a>>, keyed: Vec<KeyedEl<'a>>) -> Canon<'a> {
    let mut h = Hash::new(b'E');
    h.str(name.ns);
    h.str(name.local);
    // What counts as nothing when extra (a quiet attribute, a quiet element) is no part of the hash: it only aligns the children, and a child that was marked is the child it was.
    h.u64(attrs.iter().filter(|a| !a.quiet).count() as u64);
    for a in attrs.iter().filter(|a| !a.quiet) {
        h.str(a.name.ns);
        h.str(a.name.local);
        a.val.feed(&mut h);
    }
    h.u64(items.len() as u64);
    for item in &items {
        h.u64(item.hash());
    }
    h.u64(keyed.iter().filter(|k| k.class != QUIET).count() as u64);
    for k in keyed.iter().filter(|k| k.class != QUIET) {
        h.u64(k.class as u64);
        h.u64(k.el.hash);
    }
    Canon { name, attrs, items, keyed, hash: h.finish() }
}
