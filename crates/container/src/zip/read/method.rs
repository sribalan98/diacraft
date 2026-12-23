//! How an entry's bytes are kept: the two methods a package may use.

/// How an entry's bytes are kept: the two methods a package may use.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Method {
    /// Method 0: the bytes as they are.
    Stored,
    /// Method 8: raw deflate.
    Deflated,
}

impl Method {
    /// The method's number in a ZIP header: 0 or 8.
    pub const fn number(self) -> u16 {
        match self {
            Method::Stored => 0,
            Method::Deflated => 8,
        }
    }

    /// The method with this number, or `None` for any method but 0 and 8.
    pub const fn from_number(number: u16) -> Option<Method> {
        match number {
            0 => Some(Method::Stored),
            8 => Some(Method::Deflated),
            _ => None,
        }
    }
}
