//! Where the value of an operand comes from: a value as typed, a date, a ShapeSheet expression or another field.

/// Where the value of an operand comes from: a value as typed, a date, a ShapeSheet expression or another field.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OperandKind {
    Value,
    Date,
    Expression,
    Field,
}

impl OperandKind {
    pub const ALL: [OperandKind; 4] = [OperandKind::Value, OperandKind::Date, OperandKind::Expression, OperandKind::Field];

    pub fn word(self) -> &'static str {
        match self {
            OperandKind::Value => "value",
            OperandKind::Date => "date",
            OperandKind::Expression => "expression",
            OperandKind::Field => "field",
        }
    }

    pub fn parse(word: &str) -> Option<OperandKind> {
        OperandKind::ALL.into_iter().find(|k| k.word() == word)
    }
}
