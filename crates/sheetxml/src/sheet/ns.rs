//! Which namespace an element is in, so that an element of another vocabulary is never read as a sheet's own.
//!
//! `container`'s tree keeps names as written (`x:note`) and resolves no namespace, so a reader that matched by local name would take a third
//! party's `<x:Cell xmlns:x="urn:z">` for a cell. The reader keeps a [`Scope`], the default namespace and the prefixes in force with each
//! element's own `xmlns` declarations applied as it is entered, and the caller's [`Vocabulary`] says which namespaces are the sheet's: a VSDX
//! part reads two and no namespace at all, an `.odg` its extension namespace and nothing else. **The cost is bounded by the file, whatever it
//! declares.** A frame holds only its own declarations and is charged ([`frame_bytes`]) before it is made, and an element that declares nothing
//! is entered at the price of a reference count. The scopes of one root share a table, by prefix, of the open frames that declare it: an unbound
//! prefix is one lookup, and a bound one is found nearest first by asking whether a candidate is an ancestor, in at most log2 of the depth steps
//! ([`Scope::lookup_steps`]); a frame keeps the answers of the first eight prefixes asked of it. Closing a frame is work too, and counted with
//! the lookups.

mod declarers;
mod frame;

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::{Rc, Weak};

use diacraft_container::xml::El;

use declarers::Declarers;
use frame::Frame;

/// The most answers a frame keeps of the prefixes asked of it. A frame is made for each element that declares a namespace, and a part can have millions: what
/// each keeps is bounded, so that what a part of them holds is bounded by what [`FRAME_BYTES`] and [`PREFIX_BYTES`] charge, and not by the names its elements use.
const ASKED_MAX: usize = 8;

/// The longest prefix whose answer a frame keeps, in bytes: the answer is kept under a copy of the prefix, and a name in a part may be a
/// mebibyte long, so that eight of them in each of sixteen frames would be 137 MiB of keys that nothing charges. A real prefix is a few bytes; a longer one is looked
/// up in the table of open frames each time it is asked, which costs its bytes and keeps none.
const ASKED_KEY_MAX: usize = 64;

/// The most prefixes one element may declare, and the decoder refuses an element that declares more. A real element declares a
/// few (the most the sample files have on one is under thirty); the declarations of one element are made into a table before anything of the element is read.
pub const MAX_PREFIXES_PER_ELEMENT: usize = 1_024;

/// What a frame costs, whatever it declares, **at the worst**: the frame itself, the pointers up to its ancestors, its tables, and the answers it may keep
/// (`ASKED_MAX` of them). Measured (`model_scopes.rs`).
pub const FRAME_BYTES: u64 = 1_808;

/// What each prefix an element declares costs, beside the bytes of its name (kept twice, in the frame and in the table of open frames) and of its namespace:
/// an entry in the frame's table, an entry in the table of open frames, and the strings' headers. Measured (`model_scopes.rs`).
pub const PREFIX_BYTES: u64 = 320;

/// The namespace an unbound prefix is in: none a vocabulary knows, so the element is not read as its own. A [`Vocabulary`] is asked about it
/// like about any other URI, and a vocabulary that reads "no namespace at all" must not read this.
pub const UNBOUND: &str = "urn:unbound-prefix";

/// The namespaces an element may be in to be read as the sheet's own.
///
/// `reads` is given the namespace URI an element's name is bound to: `None` when the name has no prefix and no default namespace is in
/// force, `Some("")` for a default namespace that was declared empty, [`UNBOUND`] for a prefix nothing binds. It is a small `Copy` value
/// (usually a unit struct), so that a [`Scope`] of it is as cheap to clone as a reference count.
pub trait Vocabulary: Copy {
    /// Whether an element in the namespace `uri` is read as this vocabulary's own.
    fn reads(self, uri: Option<&str>) -> bool;
}

/// What the frames made from one root share: the frames that are open and declare a prefix, by the prefix, and the work the lookups did.
struct Shared {
    /// For each prefix, the open frames that declare it, in the order they were made.
    declared: RefCell<HashMap<String, Declarers>>,
    /// The candidates and the ancestors looked at by prefix lookups, and the frames looked at and moved when one of several open frames of a prefix is
    /// closed: the work, counted.
    steps: Cell<u64>,
    next_id: Cell<u64>,
}

struct Declarer {
    id: u64,
    depth: usize,
    frame: Weak<Frame>,
}

/// The namespaces in force at an element, and the [`Vocabulary`] that says which of them are the sheet's own. Cheap to clone.
#[derive(Clone)]
pub struct Scope<V: Vocabulary> {
    frame: Rc<Frame>,
    vocab: V,
}

impl<V: Vocabulary + Default> Scope<V> {
    /// The scope above the root, for a vocabulary that has one value.
    #[must_use]
    pub fn empty() -> Scope<V> {
        Scope::new(V::default())
    }
}

impl<V: Vocabulary> Scope<V> {
    /// The scope above the root: no default namespace and no prefix.
    #[must_use]
    pub fn new(vocab: V) -> Scope<V> {
        let shared = Rc::new(Shared { declared: RefCell::new(HashMap::new()), steps: Cell::new(0), next_id: Cell::new(0) });
        let frame = Frame { depth: 0, up: Vec::new(), id: 0, default: None, own: HashMap::new(), asked: RefCell::new(HashMap::new()), shared };
        Scope { frame: Rc::new(frame), vocab }
    }

    /// The scope inside `el`: this one with the declarations on `el` applied. A reference count when `el` declares nothing.
    #[must_use]
    pub fn enter(&self, el: &El) -> Scope<V> {
        if !el.attrs.iter().any(|(k, _)| k == "xmlns" || k.starts_with("xmlns:")) {
            return self.clone();
        }
        let mut default = self.frame.default.clone();
        let mut own: HashMap<String, Rc<str>> = HashMap::new();
        for (k, v) in &el.attrs {
            if k == "xmlns" {
                default = Some(Rc::from(v.as_str()));
            } else if let Some(prefix) = k.strip_prefix("xmlns:") {
                // The first declaration of a prefix on one element wins, as the parser's duplicate-attribute rule would have it.
                own.entry(prefix.to_owned()).or_insert_with(|| Rc::from(v.as_str()));
            }
        }
        let shared = Rc::clone(&self.frame.shared);
        let id = shared.next_id.get().saturating_add(1);
        shared.next_id.set(id);
        // The pointers up: the parent, and then each is the one above the one before it.
        let mut up: Vec<Rc<Frame>> = vec![Rc::clone(&self.frame)];
        while let Some(last) = up.last() {
            match last.up.get(up.len() - 1) {
                Some(above) => {
                    let above = Rc::clone(above);
                    up.push(above);
                }
                None => break,
            }
        }
        let depth = self.frame.depth.saturating_add(1);
        let frame = Rc::new(Frame { depth, up, id, default, own, asked: RefCell::new(HashMap::new()), shared: Rc::clone(&shared) });
        if !frame.own.is_empty() {
            let mut declared = shared.declared.borrow_mut();
            for prefix in frame.own.keys() {
                let declarer = Declarer { id, depth, frame: Rc::downgrade(&frame) };
                match declared.get_mut(prefix) {
                    Some(list) => list.push(declarer),
                    None => {
                        declared.insert(prefix.clone(), Declarers::One(declarer));
                    }
                }
            }
        }
        Scope { frame, vocab: self.vocab }
    }

    /// What `classify` makes of the namespace of `el`, which must be the element this scope was entered for. `classify` is given what
    /// [`Vocabulary::reads`] is given: no URI for a name with no namespace, [`UNBOUND`] for a prefix nothing binds.
    pub fn classify<T>(&self, el: &El, classify: impl FnOnce(Option<&str>) -> T) -> T {
        match el.name.split_once(':') {
            None => classify(self.frame.default.as_deref()),
            // An unbound prefix is no namespace anyone knows.
            Some((prefix, _)) => match self.binding(prefix) {
                Some(uri) => classify(Some(&uri)),
                None => classify(Some(UNBOUND)),
            },
        }
    }

    /// Whether `el`, which must be the element this scope was entered for, is in a namespace the vocabulary reads as its own.
    #[must_use]
    pub fn is_ours(&self, el: &El) -> bool {
        self.classify(el, |uri| self.vocab.reads(uri))
    }

    /// Whether `el` is an element called `local` in a namespace the vocabulary reads as its own: its local name, and its namespace.
    #[must_use]
    pub fn is(&self, el: &El, local: &str) -> bool {
        el.is(local) && self.is_ours(el)
    }

    /// How many frames this scope and every scope made from the same root have visited, in prefix lookups and in taking a closed frame out of the open ones:
    /// the work they did, for a reader to hold to a limit and a test to a count (a time moves with the load on the machine).
    #[must_use]
    pub fn lookup_steps(&self) -> u64 {
        self.frame.shared.steps.get()
    }

    /// The URI `prefix` is bound to here, or `None`: the nearest open frame at or above this one that declares it. A prefix that no open frame declares is
    /// unbound at once; otherwise the frames that declare it are asked, latest first, whether they are above this one, and the answer is kept in this frame.
    fn binding(&self, prefix: &str) -> Option<Rc<str>> {
        if let Some(answer) = self.frame.asked.borrow().get(prefix) {
            return answer.clone();
        }
        let shared = &self.frame.shared;
        let answer = {
            let declared = shared.declared.borrow();
            // No open frame declares it: the answer is none, and is not kept (a part of millions of distinct prefixes would keep millions).
            let candidates = declared.get(prefix)?;
            let mut found = None;
            for candidate in candidates.latest_first() {
                shared.steps.set(shared.steps.get().saturating_add(1));
                if candidate.depth > self.frame.depth {
                    continue;
                }
                let Some(frame) = candidate.frame.upgrade() else { continue };
                if let Some(above) = self.frame.ancestor_at(candidate.depth, &shared.steps)
                    && std::ptr::eq(above, Rc::as_ptr(&frame))
                {
                    found = frame.own.get(prefix).cloned();
                    break;
                }
            }
            found
        };
        let mut asked = self.frame.asked.borrow_mut();
        if asked.len() < ASKED_MAX && prefix.len() <= ASKED_KEY_MAX {
            asked.insert(prefix.to_owned(), answer.clone());
        }
        answer
    }

    /// The namespace URI of `el`, which must be the element this scope was entered for: `None` for no namespace (and for a prefix nothing binds).
    #[must_use]
    pub fn uri_of_element(&self, el: &El) -> Option<String> {
        match el.name.split_once(':') {
            None => self.frame.default.as_deref().filter(|d| !d.is_empty()).map(str::to_owned),
            Some((prefix, _)) => self.binding(prefix).map(|uri| uri.to_string()),
        }
    }

    /// The URI `prefix` is bound to here, or `None` (an empty `prefix` asks for the default namespace, and an empty one is none): what a name that is kept
    /// and written back needs declared with it.
    #[must_use]
    pub fn bound(&self, prefix: &str) -> Option<String> {
        if prefix.is_empty() {
            return self.frame.default.as_deref().filter(|d| !d.is_empty()).map(str::to_owned);
        }
        self.binding(prefix).map(|uri| uri.to_string())
    }

    /// Whether a declaration in force here binds `prefix`: [`Scope::bound`] for a caller with no use for the URI, so that a long one is not copied for each name that uses it.
    #[must_use]
    pub fn binds(&self, prefix: &str) -> bool {
        self.binding(prefix).is_some()
    }

    /// Whether the attribute `name` is `local` in the namespace `ns` here: it has a prefix, and the prefix is bound to `ns`.
    #[must_use]
    pub fn is_attr_in(&self, name: &str, local: &str, ns: &str) -> bool {
        name.split_once(':').is_some_and(|(prefix, l)| l == local && self.binding(prefix).as_deref() == Some(ns))
    }
}

/// What a frame for an element that declares `prefixes` prefixes, `bytes` long in all (the names twice and the namespaces once), costs the model: what a decoder
/// charges before it makes the frame. An element that declares nothing makes none. Saturating.
pub fn frame_bytes(prefixes: usize, bytes: u64) -> u64 {
    FRAME_BYTES.saturating_add(u64::try_from(prefixes).unwrap_or(u64::MAX).saturating_mul(PREFIX_BYTES)).saturating_add(bytes)
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/sheetxml/src/sheet/ns/tests.rs"]
mod tests;
