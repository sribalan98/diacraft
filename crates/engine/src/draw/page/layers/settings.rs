//! What a new layer is made with: `None` leaves the value.

/// What a new layer is made with: `None` leaves the value.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Settings {
    pub name: Option<String>,
    pub visible: Option<bool>,
    pub print: Option<bool>,
    pub active: Option<bool>,
    pub lock: Option<bool>,
    pub snap: Option<bool>,
    pub glue: Option<bool>,
    /// `Some(None)` is no colour (255).
    pub colour: Option<Option<(u8, u8, u8)>>,
    pub transparency: Option<f64>,
}

impl Settings {
    /// Whether the settings change nothing.
    pub fn is_empty(&self) -> bool {
        *self == Settings::default()
    }
}
