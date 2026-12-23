//! How a rule of an icon set compares.

/// How a rule of an icon set compares.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Operator {
    #[default]
    NotUsed,
    Equals,
    DoesNotEqual,
    GreaterThan,
    GreaterThanOrEqualTo,
    LessThan,
    LessThanOrEqualTo,
    Between,
    NotBetween,
    Contains,
    DoesNotContain,
}

impl Operator {
    /// The eleven, in the order the list shows them (ours).
    pub const ALL: [Operator; 11] = [
        Operator::NotUsed,
        Operator::Equals,
        Operator::DoesNotEqual,
        Operator::GreaterThan,
        Operator::GreaterThanOrEqualTo,
        Operator::LessThan,
        Operator::LessThanOrEqualTo,
        Operator::Between,
        Operator::NotBetween,
        Operator::Contains,
        Operator::DoesNotContain,
    ];

    pub fn word(self) -> &'static str {
        match self {
            Operator::NotUsed => "not_used",
            Operator::Equals => "equals",
            Operator::DoesNotEqual => "does_not_equal",
            Operator::GreaterThan => "greater_than",
            Operator::GreaterThanOrEqualTo => "greater_than_or_equal_to",
            Operator::LessThan => "less_than",
            Operator::LessThanOrEqualTo => "less_than_or_equal_to",
            Operator::Between => "between",
            Operator::NotBetween => "not_between",
            Operator::Contains => "contains",
            Operator::DoesNotContain => "does_not_contain",
        }
    }

    pub fn caption(self) -> &'static str {
        match self {
            Operator::NotUsed => "[Not Used]",
            Operator::Equals => "equals",
            Operator::DoesNotEqual => "does not equal",
            Operator::GreaterThan => "greater than",
            Operator::GreaterThanOrEqualTo => "greater than or equal to",
            Operator::LessThan => "less than",
            Operator::LessThanOrEqualTo => "less than or equal to",
            Operator::Between => "between",
            Operator::NotBetween => "not between",
            Operator::Contains => "contains",
            Operator::DoesNotContain => "does not contain",
        }
    }

    pub fn parse(word: &str) -> Option<Operator> {
        Operator::ALL.into_iter().find(|o| o.word() == word)
    }

    /// How many operands it compares with: none for \[Not Used\], two for between and not between, else one.
    pub fn operands(self) -> usize {
        match self {
            Operator::NotUsed => 0,
            Operator::Between | Operator::NotBetween => 2,
            _ => 1,
        }
    }
}
