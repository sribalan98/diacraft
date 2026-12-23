//! What a connector's end landed on.

/// What a connector's end landed on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Glue {
    ConnectionPoint { shape: u32, point: u32 },
    Vertex { shape: u32 },
    Handle { shape: u32 },
    Outline { shape: u32 },
}

impl Glue {
    /// The shape the end landed on.
    pub fn shape(self) -> u32 {
        match self {
            Glue::ConnectionPoint { shape, .. } | Glue::Vertex { shape } | Glue::Handle { shape } | Glue::Outline { shape } => shape,
        }
    }
}
