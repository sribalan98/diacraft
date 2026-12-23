//! The units of a part that the model shares, **by value**: how many places hold each class of equal units, and the name each class was given when it was first written.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::Sheet;

/// The units of a part that the model shares, **by value**: how many places hold each class of equal units, and the name each class was given when it was first
/// written. A class is named by the address of its first allocation ([`super::byvalue`](crate::model::byvalue)), and every allocation of the class is looked up by it. A unit that one place holds
/// is written in full and has no name; one that several hold (as one allocation or as equal ones) is written in full once, with the name (`def`), and as a `same` that names
/// it everywhere after, so that what the model holds once, or says in many places alike, the file says once.
#[derive(Default)]
pub(in crate::model) struct Units {
    /// The class of an allocation that is not the first of its class.
    class: HashMap<usize, usize>,
    /// The places that hold each shared class (two or more).
    pub(super) held: HashMap<usize, u32>,
    /// The name each shared class was given when it was written.
    pub(super) named: HashMap<usize, u32>,
    /// The names given so far.
    pub(super) given: u32,
    /// The fingerprint of each unit that was named, by its name: what a `same` inside a later unit is to the fingerprint of that unit ([`super::unitfp`](crate::model::unitfp)).
    pub(super) fps: HashMap<String, diacraft_doc::stamp::Stamp>,
}

impl Units {
    /// The units of `sheets` (a part's own sheets and its shapes' sheets), found by a walk of the shapes with a stack of its own, and the sections of each, in classes of
    /// equal units.
    pub(in crate::model) fn scan<'a>(own: impl Iterator<Item = &'a Arc<Sheet>>, lists: &[&'a diacraft_doc::ShapeList]) -> Units {
        let mut classes = super::super::byvalue::Classifier::new();
        for s in own {
            classes.place(s);
        }
        classes.shapes(lists);
        let super::super::byvalue::Classes { class, held } = classes.finish();
        Units { class, held, named: HashMap::new(), given: 0, fps: HashMap::new() }
    }

    /// The class of the unit at `addr`: its own address when it is the first of its class, or a unit that was not met.
    pub(super) fn class_of(&self, addr: usize) -> usize {
        self.class.get(&addr).copied().unwrap_or(addr)
    }
}
