use super::*;

#[test]
fn a_change_that_sets_nothing_is_empty() {
    assert!(RoutingChange::default().is_empty());
    for change in [
        RoutingChange { plow: Some(false), ..RoutingChange::default() },
        RoutingChange { connector_to_shape: Pair { x: None, y: Some(0.5) }, ..RoutingChange::default() },
        RoutingChange { style: Some(RouteStyle::Network), ..RoutingChange::default() },
    ] {
        assert!(!change.is_empty(), "{change:?}");
    }
}
