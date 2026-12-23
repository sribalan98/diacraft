//! The unary operators.

/// The unary operators.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnaryOp {
    /// `+a`, the call `_UPLUS`.
    Plus,
    /// `-a`, the call `_UMINUS`.
    Minus,
}

impl UnaryOp {
    /// The sign.
    pub fn symbol(self) -> &'static str {
        match self {
            UnaryOp::Plus => "+",
            UnaryOp::Minus => "-",
        }
    }

    /// The function spelling of the same operation.
    pub fn function_name(self) -> &'static str {
        match self {
            UnaryOp::Plus => "_UPLUS",
            UnaryOp::Minus => "_UMINUS",
        }
    }
}
