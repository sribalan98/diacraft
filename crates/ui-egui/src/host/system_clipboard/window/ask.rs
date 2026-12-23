//! A paste asked for: where it goes.

use serde_json::{Value, json};

/// A paste asked for: where it goes.
#[derive(Clone, Copy)]
pub(crate) struct Ask {
    pub page: u32,
    pub at: Option<(f64, f64)>,
}

impl Ask {
    /// The params of a paste command where this asks.
    pub(crate) fn params(self) -> Value {
        let mut params = json!({"page": self.page});
        if let (Some((x, y)), Some(map)) = (self.at, params.as_object_mut()) {
            map.insert("x".to_owned(), json!(x));
            map.insert("y".to_owned(), json!(y));
        }
        params
    }
}
