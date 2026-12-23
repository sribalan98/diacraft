//! What is known of a DiaCraft solution part when it is judged to be the model's or not.

/// What is known of a DiaCraft solution part when it is judged to be the model's or not ([`super::solution_is_ours`]).
#[derive(Clone, Copy)]
pub(crate) struct SolutionFacts {
    /// The part holds nothing but its `Data`.
    pub(crate) only_data: bool,
    /// Its relationships are all to parts of DiaCraft's own.
    pub(crate) well_formed: bool,
    /// It has no relationships.
    pub(crate) no_rows: bool,
    /// Another relationship of the package names one of the parts it names.
    pub(crate) named_elsewhere: bool,
}
