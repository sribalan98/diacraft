//! What a save writes of a connector's route: the path it has in the model, or the file's own.

use std::sync::Arc;

use super::super::{FrameChange, Pair};
use crate::write::WriteWork;
use crate::write::elements::own;
use crate::write::splice::shapes::route::{self, Route, draws_no_line, path_reads_back};

/// The route the save writes and the route the file holds, when it differs.
pub(in crate::write::changes::compare) fn route_change(
    pair: &Pair<'_>,
    connector: bool,
    frame: &FrameChange,
    work: &mut WriteWork,
) -> (Option<Route>, Option<Vec<(f64, f64)>>) {
    let (b, d) = (pair.base.shape, pair.doc.shape);
    // The route is written in the page's coordinates (`svg:d`), so a connector whose ends moved (it was moved itself, or its glue was) has it written again
    // even when its own route, in its frame, is as it was (else a connector moved after a save would be drawn where it stood before).
    // **Rows that spell the route another way are no new route**: a connector no edit touched has its rows rebuilt in the
    // engine's form by a later rebuild of line jumps (a hop taken away, a point on a leg dropped), and writing that would draw it elsewhere (its `draw:line-skew` goes
    // with a route written anew). The ends being as they were, its rows are compared by the corners of the route on the page ([`route::corners`]).
    // **A change of the page's height is no edit of a connector**: it keeps `PinY`, so every shape and every connector end moves down the
    // page together and the route cells, which are measured from the page's bottom, stay as they are. The connector keeps its own path through it, shifted by what the page
    // grew (`plan.rs`, `apply_shape`: the file's path is a fixed distance from the page's top), so a route whose corners are the file's is no route to write. **And it is not
    // named again**: a connector whose rows and ends are as they were is routed by nothing, whatever the page's height did; a route the save kept for a hop
    // was said in the save that kept it, and a path with two subpaths, which reads as a route with a second `MoveTo`, is no hop and was never to be said.
    let rows_same = own::route_same_to_save(&b.sheet, &d.sheet, &mut work.cells_compared);
    let ends_moved = ends_moved(pair, frame);
    // **The route the file holds is what the model's is compared with, and that is not always the baseline's**: a save that kept the file's path (a hop, said) left the
    // model as the baseline and the file as it was, so a route that lost its hop is the baseline's by its corners and not the file's.
    let mut file_route = None;
    let route = if !connector || (rows_same && !ends_moved) {
        None
    } else if draws_no_line(&b.sheet) && draws_no_line(&d.sheet) {
        // It draws nothing and drew nothing: the file has no path of it to write or to keep.
        None
    } else if ends_moved {
        let route = doc_route(pair, &mut work.cells_compared);
        if matches!(route, Route::Unreadable) {
            file_route = file_route_of(pair, &mut work.cells_compared);
        }
        Some(route)
    } else {
        let held = file_route_of(pair, &mut work.cells_compared);
        let route = spelled_route(pair, held.as_deref(), &mut work.cells_compared);
        if matches!(route, Some(Route::Unreadable)) {
            file_route = held;
        }
        route
    };
    (route, file_route)
}

/// **The rows of a route that the reader does not make of its path ride in DiaCraft's data**, as a new connector's do: a curve the router made, an arc, rows in a frame of the connector's own. The path
/// that is written is the line they draw.
pub(in crate::write::changes::compare) fn route_rows(
    pair: &Pair<'_>,
    route: Option<&Route>,
    delta: Option<own::Tier2Delta>,
) -> Option<own::Tier2Delta> {
    let sheet = &pair.doc.shape.sheet;
    if !matches!(route, Some(Route::Path(_))) || path_reads_back(sheet, &pair.doc.outer) {
        return delta;
    }
    let mut carried = delta.unwrap_or_default();
    for section in sheet.sections.iter().filter(|s| s.name.as_str() == "Geometry") {
        if !carried.sections.iter().any(|s| s.name == section.name && s.ix == section.ix) {
            carried.sections.push(Arc::clone(section));
        }
    }
    Some(carried)
}

/// The route a connector has in the model, on the page, or [`Route::Unreadable`] ([`route::in_model`]). The rows looked at are counted in `steps`.
fn doc_route(pair: &Pair<'_>, steps: &mut u64) -> Route {
    route::in_model(&pair.doc.shape.sheet, &pair.doc.outer, steps).map_or(Route::Unreadable, Route::Path)
}

/// Whether the ends of a connector are elsewhere on the page than the baseline had them: its own cells, or those of a group around it, moved them. **A change of the
/// page's height moves none** (the ends are in the model's measure, up from the page's bottom, and a height edit keeps `PinY`): the frame is `Ends` for it all the same, to
/// have the ends written against the new height, and this is what tells the two apart.
fn ends_moved(pair: &Pair<'_>, frame: &FrameChange) -> bool {
    let FrameChange::Ends(now) = frame else { return false };
    own::ends(&pair.base.shape.sheet, &pair.base.outer).is_none_or(|was| !own::same_ends(&was, now))
}

/// The corners of the route the **file** holds of the connector, **in the page as this save leaves it**: those the index kept when a save kept the file's path
/// ([`PageShapes::kept_route`]), else the baseline's (the file as it was read, or the model as a save wrote its route). `None` for a route that has none (a curve, a route
/// that is no path). The rows looked at are counted in `steps`.
///
/// **The corners are the same whatever the page's height does**: the file's path is a fixed distance from the page's top, and a save that changes the
/// height shifts every path it keeps by the change (`plan.rs`, `apply_shape`), so the corners, which are measured from the page's bottom, are where
/// they were. The page's width needs no care either: `svg:x` is from the left edge.
fn file_route_of(pair: &Pair<'_>, steps: &mut u64) -> Option<Vec<(f64, f64)>> {
    pair.held.kept_route(pair.base.id).or_else(|| route::corners(&pair.base.shape.sheet, &pair.base.outer, steps))
}

/// What a connector whose ends are as they were makes of its route, when its rows differ between the models (a connector whose rows are the baseline's is no concern of this:
/// its path is the file's, whatever the page's height did, [`classify`]): **nothing** when the corners of its route on the page are the same as those of the route the file
/// holds, `file` (the rows are the engine's spelling of the file's route, or the route without a hop it had), unless the model's route has a hop now, which the `.odg` has no
/// place for: that is said, and the file's own path is kept ([`Route::Unreadable`]). A route whose corners differ, or of which either side has none (a curve, a route
/// that is no path), is the model's route as it stands. The rows looked at are counted in `steps`.
fn spelled_route(pair: &Pair<'_>, file: Option<&[(f64, f64)]>, steps: &mut u64) -> Option<Route> {
    let route = doc_route(pair, steps);
    match (file, route::corners(&pair.doc.shape.sheet, &pair.doc.outer, steps)) {
        (Some(was), Some(now)) if route::same_corners(was, &now) => matches!(route, Route::Unreadable).then_some(route),
        _ => Some(route),
    }
}
