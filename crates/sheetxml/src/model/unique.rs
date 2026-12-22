//! The items of a carried part whose key is theirs alone: two items for one object, or for none that can be told, name nothing.

use std::collections::HashMap;

/// How [`by_key`] sorted a list of items.
#[derive(Debug, PartialEq, Eq)]
pub struct Alone<T> {
    /// The items whose key no other item has, each with its key, in the order they were given.
    pub kept: Vec<(T, String)>,
    /// How many items have no key: the key could not be read.
    pub damaged: u64,
    /// How many items have a key that another item has, every one of them: two items for one object name neither.
    pub twice: u64,
}

/// Sorts `items` by their key, which `key` makes once for each item before any is judged, so that an object is never worked out for each of many items.
pub fn by_key<T: Copy>(items: &[T], key: impl Fn(T) -> Option<String>) -> Alone<T> {
    let keys: Vec<Option<String>> = items.iter().map(|&item| key(item)).collect();
    let counts: Vec<Option<u32>> = {
        let mut count: HashMap<&str, u32> = HashMap::with_capacity(keys.len());
        for k in keys.iter().flatten() {
            let n = count.entry(k.as_str()).or_insert(0);
            *n = n.saturating_add(1);
        }
        keys.iter().map(|k| k.as_deref().map(|k| count.get(k).copied().unwrap_or(0))).collect()
    };
    let mut alone = Alone { kept: Vec::with_capacity(items.len()), damaged: 0, twice: 0 };
    for ((&item, key), count) in items.iter().zip(keys).zip(counts) {
        match (key, count) {
            (None, _) => alone.damaged = alone.damaged.saturating_add(1),
            (Some(key), Some(1)) => alone.kept.push((item, key)),
            (Some(_), _) => alone.twice = alone.twice.saturating_add(1),
        }
    }
    alone
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/sheetxml/src/model/unique/tests.rs"]
mod tests;
