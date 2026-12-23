//! The marks at the ends of an edge, as the numbers of the model's line ends.

/// The mark of an arrow type this reader does not know, and of a directed edge that names none.
pub(crate) const USUAL: u8 = 4;

/// The mark the arrow type `name` is drawn as, and whether it is of the same kind. `None` for a type the format does not have.
pub(crate) fn mark(name: &str) -> Option<(u8, bool)> {
    Some(match name {
        "none" => (0, true),
        "standard" => (5, true),
        "delta" => (4, true),
        "white_delta" => (16, true),
        // The model's filled diamond is a short one.
        "diamond" => (22, false),
        "white_diamond" => (22, true),
        "plain" => (3, true),
        "short" => (2, true),
        "concave" => (5, false),
        "convex" => (6, true),
        "circle" => (10, true),
        "transparent_circle" | "white_circle" => (20, true),
        "dash" => (24, true),
        "skewed_dash" => (23, true),
        "t_shape" => (24, false),
        "cross" => (23, false),
        // The bar behind the triangle is lost.
        "white_delta_bar" => (16, false),
        "crows_foot_one" => (24, true),
        "crows_foot_many" => (27, true),
        "crows_foot_optional" => (20, true),
        "crows_foot_one_mandatory" => (25, true),
        "crows_foot_many_mandatory" => (28, true),
        "crows_foot_one_optional" => (30, true),
        "crows_foot_many_optional" => (29, true),
        _ => return None,
    })
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/graphml/src/arrow/tests.rs"]
mod tests;
