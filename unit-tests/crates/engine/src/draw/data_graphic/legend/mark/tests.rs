use super::super::{FIELD_CONTAINER, INNER_LIST, OUTER_LIST};
use super::{ICON_ITEM, SWATCH_ITEM, TEXT_ITEM};

#[test]
fn the_parts_are_in_the_legend_stencil() {
    for id in [OUTER_LIST, FIELD_CONTAINER, INNER_LIST, SWATCH_ITEM, ICON_ITEM, TEXT_ITEM] {
        assert!(crate::stencil::find_master(id).is_some_and(|m| m.id == id), "{id}");
    }
}
