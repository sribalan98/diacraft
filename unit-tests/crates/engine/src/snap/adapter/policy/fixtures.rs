//! Test-only policies of the snapping adapter.

use craft_snap as cs;

use super::Policy;

impl Policy {
    /// The snapping as it was before the library, which the harness holds the adapter equal to.
    pub(in crate::snap) const TODAY: Policy = Policy {
        matching: cs::Matching::AnyToAny,
        align_anywhere: false,
        spacing_row: cs::SpacingRow::Beyond,
        spacing_gaps: cs::SpacingGaps::Neighbour,
        no_line_is_no_target: false,
        marks: cs::MarkRule::HitsOnly,
        line_span: cs::LineSpan::Every,
        size_match: false,
        path_boxes: false,
        locked_places: cs::TravelPlaces::Ignore,
        nudge_places: cs::TravelPlaces::Ignore,
        turned_sides: false,
        points_to_guides: false,
        room_lines: false,
    };
}
