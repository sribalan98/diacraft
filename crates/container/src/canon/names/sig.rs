//! The content of a definition written out: unambiguous (every text is led by its length, every name is a number and every reference to a definition is the number of its class), and equal for two definitions exactly when the whole check compares them as equal with what they name resolved.

use std::collections::HashMap;

use crate::limits::XML_DEPTH_CEILING;

use super::super::{CAttr, Canon, Item, KeyedEl, Name, QName, QUIET, Txt, Val};
use super::{ENTRY_BYTES, Resolver, Stop, Tok, resolve_attr};

/// The content of a definition written out: unambiguous (every text is led by its length, every name is a number and every reference to a definition is the number of its class), and
/// equal for two definitions exactly when the whole check compares them as equal with what they name resolved.
pub(super) struct Sig<'i, 'a> {
    pub(super) out: Vec<u8>,
    /// The names of the signatures, and what they and the signatures hold ([`Interner`]).
    pub(super) names: &'i mut HashMap<String, u32>,
    pub(super) held: &'i mut u64,
    pub(super) budget: u64,
    pub(super) resolver: Resolver<'i, 'a>,
    /// Elements and attributes written, for the count of the work.
    pub(super) nodes: usize,
}

impl<'a> Sig<'_, 'a> {
    fn put(&mut self, data: &[u8]) -> Result<(), Stop> {
        let after = (self.out.len() as u64).saturating_add(data.len() as u64);
        if after > self.budget.saturating_mul(2) {
            return Err(Stop);
        }
        self.out.extend_from_slice(data);
        Ok(())
    }

    fn num(&mut self, n: usize) -> Result<(), Stop> {
        self.put(&u32::try_from(n).map_err(|_| Stop)?.to_le_bytes())
    }

    fn text(&mut self, s: &str) -> Result<(), Stop> {
        self.num(s.len())?;
        self.put(s.as_bytes())
    }

    /// A name, as its number.
    fn word(&mut self, s: &str) -> Result<(), Stop> {
        let id = match self.names.get(s) {
            Some(&id) => id,
            None => {
                let cost = (s.len() as u64).saturating_add(ENTRY_BYTES);
                let held = self.held.saturating_add(cost);
                if held > self.budget.saturating_mul(4) {
                    return Err(Stop);
                }
                let id = u32::try_from(self.names.len()).map_err(|_| Stop)?;
                self.names.insert(s.to_owned(), id);
                *self.held = held;
                id
            }
        };
        self.put(&id.to_le_bytes())
    }

    fn name(&mut self, n: QName<'_>) -> Result<(), Stop> {
        self.word(n.ns)?;
        self.word(n.local)
    }

    pub(super) fn val(&mut self, v: &Val<'_>) -> Result<(), Stop> {
        match v {
            // A text and an owned text of one string are one value ([`Val`]).
            Val::Text(s) => {
                self.put(&[0])?;
                self.text(s)
            }
            Val::Owned(s) => {
                self.put(&[0])?;
                self.text(s)
            }
            Val::Num(bits, unit) => {
                self.put(&[1])?;
                self.put(&bits.to_le_bytes())?;
                self.text(unit)
            }
        }
    }

    /// An attribute's value: the classes of the definitions it names when it is a reference to some, else as the value is.
    fn value(&mut self, owner: QName<'_>, a: &CAttr<'a>) -> Result<(), Stop> {
        let tokens = resolve_attr(self.resolver.refs, owner, a, self.resolver.family, self.resolver.index);
        let Some(tokens) = tokens else { return self.val(&a.val) };
        let mut classes = Vec::with_capacity(tokens.len());
        for token in &tokens {
            classes.push(match token {
                // The definition it names has a class: it was put in order before this one. A definition with none is a bug of the order, and is refused.
                Tok::Found(i) => Tok::Found(self.resolver.class_of.get(*i).copied().flatten().ok_or(Stop)?),
                Tok::Raw(text) => Tok::Raw(text),
            });
        }
        self.put(&[2])?;
        self.num(classes.len())?;
        for token in classes {
            match token {
                Tok::Found(class) => {
                    self.put(&[1])?;
                    self.num(class)?;
                }
                Tok::Raw(text) => {
                    self.put(&[0])?;
                    self.text(text)?;
                }
            }
        }
        Ok(())
    }

    /// `c`, without its attribute `skip` (a definition's name) and what counts as nothing when extra, the children after it, to the depth the parser allows.
    pub(super) fn element(&mut self, c: &Canon<'a>, skip: Option<&Name>, depth: usize) -> Result<(), Stop> {
        if depth > XML_DEPTH_CEILING {
            return Err(Stop);
        }
        self.nodes = self.nodes.saturating_add(1).saturating_add(c.attrs.len());
        self.put(b"E")?;
        self.name(c.name)?;
        let counted = |a: &&CAttr<'_>| !a.quiet && !skip.is_some_and(|n| a.name.is(n));
        let held = c.attrs.iter().filter(counted).count();
        self.num(held)?;
        for a in c.attrs.iter().filter(counted) {
            self.name(a.name)?;
            self.value(c.name, a)?;
        }
        self.num(c.items.len())?;
        for item in &c.items {
            match item {
                Item::El(e) => {
                    self.put(b"e")?;
                    self.element(e, None, depth + 1)?;
                }
                Item::Text(Txt::Plain(t), _) => {
                    self.put(b"t")?;
                    self.text(t)?;
                }
                Item::Text(Txt::Para(t), _) => {
                    self.put(b"u")?;
                    self.text(t)?;
                }
                Item::Pi(target, data, _) => {
                    self.put(b"p")?;
                    self.text(target)?;
                    self.text(data)?;
                }
            }
        }
        let keyed: Vec<&KeyedEl<'_>> = c.keyed.iter().filter(|k| k.class != QUIET).collect();
        self.num(keyed.len())?;
        for k in keyed {
            self.num(k.class)?;
            self.num(k.key.len())?;
            for v in &k.key {
                match v {
                    None => self.put(&[0])?,
                    Some(v) => {
                        self.put(&[1])?;
                        self.val(v)?;
                    }
                }
            }
            self.element(&k.el, None, depth + 1)?;
        }
        Ok(())
    }
}
