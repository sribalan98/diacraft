//! The rules that the engine decides besides its pulls, as data: `Policy::TODAY` is the snapping with none of the spec rows below built (what the harness holds the adapter equal to), and [`Policy::ADOPTED`] is what the engine does, each field moved by one spec row.

use craft_snap as cs;

/// The rules that the engine decides besides its pulls, as data: `Policy::TODAY` is the snapping with none of the spec rows below built (what the
/// harness holds the adapter equal to), and [`Policy::ADOPTED`] is what the engine does, each field moved by one spec row.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::snap) struct Policy {
    /// Which side of a box meets which line of another shape.
    pub matching: cs::Matching,
    /// Whether a box lines up with every shape of the page, and not only those within reach of it.
    pub align_anywhere: bool,
    /// The row of equal gaps: `TODAY`'s rule is the strip as wide across as the subject, the neighbour on each side, then the next box wholly beyond it.
    pub spacing_row: cs::SpacingRow,
    pub spacing_gaps: cs::SpacingGaps,
    /// A shape that draws no line (`LinePattern` 0) offers no alignment lines.
    pub no_line_is_no_target: bool,
    /// Which marks are given: only what was snapped to (`TODAY`), or every target the landed box lies on.
    pub marks: cs::MarkRule,
    /// How far a line mark runs: across every shape on it (`TODAY`), or from the box to the nearest.
    pub line_span: cs::LineSpan,
    /// A resize stops at the width or height of another shape, looking at the shapes in the view when the call has one.
    pub size_match: bool,
    /// A turned shape lines up by the box round its paths, not round its corners.
    pub path_boxes: bool,
    /// Places (connection points, vertices, outlines, crossings) pull a move held to a page axis where they lie on the line it travels along.
    pub locked_places: cs::TravelPlaces,
    /// Places stop an arrow key where they lie on the line it travels along.
    pub nudge_places: cs::TravelPlaces,
    /// A turned shape lines up by its own sides with the like sides of shapes turned the same way and with slanted guides parallel to them, and a turned or flipped shape's resize
    /// snaps along its own axes: the objects offer their own lines, the library's own directions are on, and a call that is told its subject's frame
    /// ([`Extras::frame`](crate::snap::Extras::frame)) is asked by it.
    pub turned_sides: bool,
    /// A connection point of the moving shapes is pulled to a line guide as an edge or a middle is (`guide_point.rs`).
    pub points_to_guides: bool,
    /// The lines of the room of the container the subject would join are targets of the dynamic grid (`room.rs`).
    pub room_lines: bool,
}

impl Policy {
    /// Each spec row that is built moves one field: a side lines up with the same side of another shape; a box lines up with shapes anywhere on the page; a box may repeat any gap of its row; a shape with no line is no alignment target.
    pub(in crate::snap) const ADOPTED: Policy = Policy {
        matching: cs::Matching::SameSide,
        align_anywhere: true,
        // A row is the shapes whose boxes share a band across the axis, and the subject may repeat any gap of it. The spec names the band and
        // documents no staircase chain, so the library's `Linked` mode is not used; `Beyond` is `TODAY`'s rule only.
        spacing_row: cs::SpacingRow::Band,
        spacing_gaps: cs::SpacingGaps::Row,
        // A shape with no line is no alignment target; it stays in equal-gap rows.
        no_line_is_no_target: true,
        // Every line the landed box lies on is marked, each from the nearest shape on one side of the box to the nearest on the other.
        marks: cs::MarkRule::Coincident,
        line_span: cs::LineSpan::EachSide,
        // A resize stops at the width or height of a shape in the view.
        size_match: true,
        // A turned shape lines up by the box round its paths.
        path_boxes: true,
        locked_places: cs::TravelPlaces::OnLine,
        nudge_places: cs::TravelPlaces::OnLine,
        // A turned shape lines up by its own sides and snaps to slanted guides parallel to them.
        turned_sides: true,
        // A connection point of the shape lines up with a guide as its edges do, and the dynamic grid draws the room of a container.
        points_to_guides: true,
        room_lines: true,
    };
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/snap/adapter/policy/fixtures.rs"]
mod fixtures;
