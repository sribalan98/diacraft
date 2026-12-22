//! A point of an element as JSON: its two numbers.

use serde::ser::{Serialize, Serializer};

use super::Num;

pub(super) struct Point<'a>(pub(super) &'a [f64; 2]);
impl Serialize for Point<'_> {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.collect_seq(self.0.iter().map(|n| Num(*n)))
    }
}
