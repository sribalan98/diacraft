//! A JSON object from a list of pairs, built in one place.

use serde_json::{Map, Value};

/// The object of `pairs`, the map `pairs.into_iter().collect()` makes: of two equal keys the last wins.
///
/// `Map`'s `FromIterator` is `BTreeMap`'s, which sorts the pairs, and the standard library writes that sort out again for every kind of iterator it is given. Collect an object
/// from an iterator through here, so that they share one.
pub fn json_object(pairs: impl IntoIterator<Item = (String, Value)>) -> Map<String, Value> {
    json_object_of_list(pairs.into_iter().collect())
}

#[inline(never)]
fn json_object_of_list(pairs: Vec<(String, Value)>) -> Map<String, Value> {
    pairs.into_iter().collect()
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/engine/src/json_object/tests.rs"]
mod tests;
