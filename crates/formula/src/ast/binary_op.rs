//! The binary operators, with the ranks.

/// The binary operators, with the ranks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BinaryOp {
    /// `+`, `_ADD`.
    Add,
    /// `-`, `_SUB`.
    Sub,
    /// `*`, `_MUL`.
    Mul,
    /// `/`, `_DIV`.
    Div,
    /// `^`, `POW`.
    Pow,
    /// `&`, `_CAT`.
    Cat,
    /// `<`, `_FLT`: ordering with tolerance.
    Lt,
    /// `<=`, `_FLE`.
    Le,
    /// `>`, `_FGT`.
    Gt,
    /// `>=`, `_FGE`.
    Ge,
    /// `=`, `_FEQ`: equality with tolerance.
    Eq,
    /// `<>`, `_FNE`.
    Ne,
    /// `_LT_`, `LT`, `_ELT`: exact ordering.
    ExactLt,
    /// `_LE_`, `LE`, `_ELE`.
    ExactLe,
    /// `_GT_`, `GT`, `_EGT`.
    ExactGt,
    /// `_GE_`, `GE`, `_EGE`.
    ExactGe,
    /// `_EQ_`, `EQ`, `_EEQ`: exact equality.
    ExactEq,
    /// `_NE_`, `NE`, `_ENE`.
    ExactNe,
}

impl BinaryOp {
    /// The operator as printed: `+`, `<=`, `_GT_`. The word forms `GT` and the rest are read, never printed.
    pub fn symbol(self) -> &'static str {
        match self {
            BinaryOp::Add => "+",
            BinaryOp::Sub => "-",
            BinaryOp::Mul => "*",
            BinaryOp::Div => "/",
            BinaryOp::Pow => "^",
            BinaryOp::Cat => "&",
            BinaryOp::Lt => "<",
            BinaryOp::Le => "<=",
            BinaryOp::Gt => ">",
            BinaryOp::Ge => ">=",
            BinaryOp::Eq => "=",
            BinaryOp::Ne => "<>",
            BinaryOp::ExactLt => "_LT_",
            BinaryOp::ExactLe => "_LE_",
            BinaryOp::ExactGt => "_GT_",
            BinaryOp::ExactGe => "_GE_",
            BinaryOp::ExactEq => "_EQ_",
            BinaryOp::ExactNe => "_NE_",
        }
    }

    /// The function spelling of the same operation (`POW` for `^`).
    pub fn function_name(self) -> &'static str {
        match self {
            BinaryOp::Add => "_ADD",
            BinaryOp::Sub => "_SUB",
            BinaryOp::Mul => "_MUL",
            BinaryOp::Div => "_DIV",
            BinaryOp::Pow => "POW",
            BinaryOp::Cat => "_CAT",
            BinaryOp::Lt => "_FLT",
            BinaryOp::Le => "_FLE",
            BinaryOp::Gt => "_FGT",
            BinaryOp::Ge => "_FGE",
            BinaryOp::Eq => "_FEQ",
            BinaryOp::Ne => "_FNE",
            BinaryOp::ExactLt => "_ELT",
            BinaryOp::ExactLe => "_ELE",
            BinaryOp::ExactGt => "_EGT",
            BinaryOp::ExactGe => "_EGE",
            BinaryOp::ExactEq => "_EEQ",
            BinaryOp::ExactNe => "_ENE",
        }
    }

    /// The rank: 3 binds first, 8 last. Operators of one rank run left to right.
    pub fn rank(self) -> u8 {
        match self {
            BinaryOp::Pow => 3,
            BinaryOp::Mul | BinaryOp::Div => 4,
            BinaryOp::Add | BinaryOp::Sub => 5,
            BinaryOp::Cat => 6,
            BinaryOp::Lt
            | BinaryOp::Le
            | BinaryOp::Gt
            | BinaryOp::Ge
            | BinaryOp::ExactLt
            | BinaryOp::ExactLe
            | BinaryOp::ExactGt
            | BinaryOp::ExactGe => 7,
            BinaryOp::Eq | BinaryOp::Ne | BinaryOp::ExactEq | BinaryOp::ExactNe => 8,
        }
    }
}
