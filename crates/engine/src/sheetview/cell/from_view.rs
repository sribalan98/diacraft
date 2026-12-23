//! The sheet an inherited cell comes from: "From the master Process (ID 3)", "From the style Normal".

use serde_json::{Value, json};

/// The sheet an inherited cell comes from: "From the master Process (ID 3)", "From the style Normal".
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FromView {
    /// `master` or `style`.
    pub kind: &'static str,
    /// The master's or the style's `ID`.
    pub id: u32,
    pub name: Option<String>,
    /// The `ID` of the master's shape the cell is on.
    pub shape: Option<u32>,
    /// The family of the style link the cell was reached along: `line`, `fill` or `text`; none for the root style.
    pub family: Option<&'static str>,
}

impl FromView {
    pub fn json(&self) -> Value {
        let mut out = json!({"kind": self.kind, "id": self.id, "name": self.name});
        if let (Some(map), Some(shape)) = (out.as_object_mut(), self.shape) {
            map.insert("shape".into(), json!(shape));
        }
        if let (Some(map), Some(family)) = (out.as_object_mut(), self.family) {
            map.insert("family".into(), json!(family));
        }
        out
    }
}
