//! The kind of route a connector is drawn in, by its own cells and its page's.

/// The number that says how a connector is drawn: its own cell's, or, where that is 0, the page's (`own` and `page`: `ShapeRouteStyle` and `RouteStyle`, or `ConLineRouteExt` and `LineRouteExt`),
/// or, where that says nothing either, 1: right angles, of straight lines. `None` for a connector with no such cell.
pub(super) fn drawn_kind(own: Option<f64>, page: Option<f64>) -> Option<f64> {
    let says = |kind: &f64| *kind != 0.0;
    own.map(|own| Some(own).filter(says).or(page.filter(says)).unwrap_or(1.0))
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/odg/src/write/elements/shapes/connector_text/route_type/tests.rs"]
mod tests;
