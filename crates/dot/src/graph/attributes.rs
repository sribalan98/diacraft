//! The attributes of one object: those its statements set, over the defaults in force where it was made.

use std::collections::BTreeMap;
use std::sync::Arc;

/// The value of an attribute: its text as the file has it, and whether it was written as an HTML string (`<...>`), which only a label reads otherwise.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Value {
    pub text: Arc<str>,
    pub html: bool,
}

/// The attributes of one object: those its statements set, over the defaults in force where it was made. Objects made under the same defaults share them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Attributes {
    pub(crate) defaults: Arc<Map>,
    pub(crate) own: Arc<Map>,
}

/// Attributes by name. Names and values keep their letter case.
pub type Map = BTreeMap<Arc<str>, Value>;

impl Attributes {
    /// The value of `name`, the object's own or the default, as the file wrote it, an empty one included.
    pub fn written(&self, name: &str) -> Option<&Value> {
        self.own.get(name).or_else(|| self.defaults.get(name))
    }

    /// The text of `name` when it is set to anything: an empty value is the attribute's own default.
    pub fn text(&self, name: &str) -> Option<&str> {
        self.written(name).map(|value| value.text.as_ref()).filter(|text| !text.is_empty())
    }

    /// Every attribute the object holds, each once.
    pub fn iter(&self) -> impl Iterator<Item = (&str, &Value)> {
        let inherited = self.defaults.iter().filter(|(name, _)| !self.own.contains_key(*name));
        inherited.chain(self.own.iter()).map(|(name, value)| (name.as_ref(), value))
    }

    /// The bytes of the values the object holds.
    pub(crate) fn text_bytes(&self) -> usize {
        self.iter().map(|(_, value)| value.text.len()).fold(0, usize::saturating_add)
    }
}
