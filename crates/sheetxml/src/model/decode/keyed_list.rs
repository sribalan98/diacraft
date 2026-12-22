//! The unknown content of the records of one owner, and the keys the records have had so far.

use std::collections::HashSet;

use diacraft_doc::RawElement;

use super::super::stamp::Digest;

/// The unknown content of the records of one owner, and the keys the records have had so far.
///
/// The first record of a key (in the order they are read, and then in the order they are written) is the one that takes the entry named by it: a record
/// with the same key after it is a record of the same name and its unknown content is not kept, and is counted, so that the entries are one for each name
/// and the records that take them back are the ones that had them.
#[derive(Default)]
pub(in crate::model) struct KeyedList {
    /// The kept elements, named by kind and key.
    pub(in crate::model) entries: Vec<RawElement>,
    /// The hashes of the keys seen, so that a second record of a key is known.
    seen: HashSet<u64>,
    /// The hashes added to `seen`, in order, so that the records of a part that is dropped can be taken back.
    added: Vec<u64>,
}

impl KeyedList {
    /// What to give [`KeyedList::rollback`] to take back what is added from now on.
    pub(in crate::model) fn mark(&self) -> (usize, usize) {
        (self.entries.len(), self.added.len())
    }

    /// Takes back every record added since `mark`: a record that is dropped (a part whose bytes are lost) takes its relationships' unknown content with it.
    pub(in crate::model) fn rollback(&mut self, mark: (usize, usize)) {
        self.entries.truncate(mark.0);
        while self.added.len() > mark.1 {
            if let Some(h) = self.added.pop() {
                self.seen.remove(&h);
            }
        }
    }

    /// Whether `kind` and `key` have not been seen in this owner; they are, from now on.
    pub(in crate::model) fn first(&mut self, kind: &str, key: &str) -> bool {
        let h = Digest::new("keyed").text(kind).text(key).finish().0;
        let first = self.seen.insert(h);
        if first {
            self.added.push(h);
        }
        first
    }
}
