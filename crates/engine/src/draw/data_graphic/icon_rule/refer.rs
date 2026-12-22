//! A rule's operand as the chain of a definition's member refers to it, and whether it is compared as a number.

use super::super::definition::Operator;

/// A rule's operand as the chain of a definition's member refers to it, and whether it is compared as a number.
pub(in crate::draw::data_graphic) struct Refer {
    pub refer: String,
    pub numeric: bool,
    /// The operand as a number written in a formula, where it is a plain number: the bounds of between and not between are written so.
    pub inline: Option<String>,
}

/// One rule that is used, for [`master_formula`]: the number of the icon it shows (counted from 0) and what it compares with.
pub(in crate::draw::data_graphic) struct Used {
    pub value: usize,
    pub operator: Operator,
    pub first: Refer,
    pub second: Refer,
}

impl Refer {
    /// What a bound of between or not between is in the formula: the number itself where the operand is a plain number, else a reference to its row.
    fn bound(&self) -> &str {
        self.inline.as_deref().unwrap_or(&self.refer)
    }
}

/// The test of one rule of over the field's row `f`.
fn master_test(f: &str, rule: &Used) -> Option<String> {
    let a = &rule.first.refer;
    let (low, high) = (rule.first.bound(), rule.second.bound());
    Some(match rule.operator {
        Operator::NotUsed => return None,
        Operator::Equals if rule.first.numeric => format!("{f}={a}"),
        Operator::Equals => format!("STRSAME({f},{a})"),
        Operator::DoesNotEqual if rule.first.numeric => format!("{f}<>{a}"),
        Operator::DoesNotEqual => format!("NOT(STRSAME({f},{a}))"),
        Operator::GreaterThan => format!("{f}>{a}"),
        Operator::GreaterThanOrEqualTo => format!("{f}>={a}"),
        Operator::LessThan => format!("{f}<{a}"),
        Operator::LessThanOrEqualTo => format!("{f}<={a}"),
        Operator::Between => format!("AND({f}>={low},{f}<={high})"),
        Operator::NotBetween => format!("OR({f}<{low},{f}>{high})"),
        Operator::Contains => format!("NOT(ISERRVALUE(FIND({a},{f})))"),
        Operator::DoesNotContain => format!("ISERRVALUE(FIND({a},{f}))"),
    })
}

/// The formula of `visDGCalloutIconNumber`: an IF for each used rule in the order given, the innermost else -1.
pub(in crate::draw::data_graphic) fn master_formula(field: &str, rules: &[Used]) -> String {
    let mut text = "-1".to_owned();
    for rule in rules.iter().rev() {
        if let Some(test) = master_test(field, rule) {
            text = format!("IF({test},{},{text})", rule.value);
        }
    }
    text
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/data_graphic/icon_rule/refer/tests.rs"]
mod tests;
