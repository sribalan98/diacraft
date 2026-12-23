//! A connector is drawn as its own cell says, then as its page's does, and in right angles where neither says a kind.

use super::drawn_kind;

#[test]
fn a_connector_is_drawn_by_its_own_cell_then_its_pages() {
    assert_eq!(drawn_kind(Some(2.0), Some(16.0)), Some(2.0));
    assert_eq!(drawn_kind(Some(0.0), Some(16.0)), Some(16.0));
    assert_eq!(drawn_kind(Some(0.0), Some(0.0)), Some(1.0));
    assert_eq!(drawn_kind(Some(0.0), None), Some(1.0));
}

/// A shape with no route cell is no connector of a route, whatever its page says.
#[test]
fn a_shape_with_no_route_cell_has_no_kind() {
    assert_eq!(drawn_kind(None, Some(2.0)), None);
    assert_eq!(drawn_kind(None, None), None);
}
