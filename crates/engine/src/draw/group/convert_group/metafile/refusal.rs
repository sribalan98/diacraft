//! Why a picture is not converted.

use crate::draw::Problem;

/// Why a picture is not converted.
pub(in crate::draw::group::convert_group) enum Refusal {
    /// What there is to say of this picture.
    Words(String),
    /// The call is past a budget.
    Budget(Problem),
}

impl From<Problem> for Refusal {
    fn from(problem: Problem) -> Refusal {
        Refusal::Budget(problem)
    }
}
