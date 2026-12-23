use super::*;

/// How many layers a picture of `def` would have, with no cap: what the family's test holds to [`MAX_PICTURE_MEMBERS`].
pub(in crate::stencil::families::drawn::family_workflow) fn layer_count(def: &Def) -> usize {
    match drawn(def) {
        Some((parts, canvas)) if matches!(def.kind, Kind::Relief(_)) => relief_layers(&parts, canvas, def.mm).0.len(),
        Some((parts, canvas)) => flat_layers(&parts, canvas, def.mm).0.len(),
        None => 0,
    }
}
