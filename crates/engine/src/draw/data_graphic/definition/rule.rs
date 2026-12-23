//! One of the five rules of an icon set.

use super::{OperandKind, Operator};

/// One of the five rules of an icon set. An operand left blank is `None`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Rule {
    pub operator: Operator,
    pub first: Option<Operand>,
    pub second: Option<Operand>,
}

/// One operand of a rule: what to compare with and where it comes from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Operand {
    pub kind: OperandKind,
    pub text: String,
}

impl Rule {
    /// Whether the rule is used: it has an operator that compares and at least one operand. A rule with no operand meets nothing and is saved as [Not Used] (DiaCraft's rule until
    /// the reference's is read), as a new Icon Set item offers five rules each equals with no operand.
    pub fn is_used(&self) -> bool {
        self.operator != Operator::NotUsed && (self.first.is_some() || self.second.is_some())
    }
}
