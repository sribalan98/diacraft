//! A kind of extension line: an option of the list of Shape extension options.

use super::super::settings::SnapSettings;

/// A kind of extension line: an option of the list of Shape extension options.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Extension {
    /// A side of the shape's alignment box, run on.
    AlignmentBox,
    /// An upright or level line through the middle of the alignment box.
    CentreAxis,
    /// The tangent of a curve where the pointer came near it.
    Tangent,
    /// An end of a segment.
    SegmentEnd,
    /// The middle of a segment.
    SegmentMidpoint,
    /// A line run on from its end.
    Linear,
    /// A curve run on from its end.
    Curved,
    /// The line at right angles to a segment at its end.
    PerpendicularEnd,
    /// The line at right angles to a segment at its middle.
    PerpendicularMid,
    /// The level line through an end.
    Horizontal,
    /// The upright line through an end.
    Vertical,
    /// The centre of an ellipse.
    EllipseCentre,
    /// A line through an end at one of the isometric angles.
    Isometric,
}

impl Extension {
    /// The thirteen, in the order of the list.
    pub const ALL: [Extension; 13] = [
        Extension::AlignmentBox,
        Extension::CentreAxis,
        Extension::Tangent,
        Extension::SegmentEnd,
        Extension::SegmentMidpoint,
        Extension::Linear,
        Extension::Curved,
        Extension::PerpendicularEnd,
        Extension::PerpendicularMid,
        Extension::Horizontal,
        Extension::Vertical,
        Extension::EllipseCentre,
        Extension::Isometric,
    ];

    /// The option that turns it on: its name in `snap.settings` and `snap.set`, which a mark of it is told by.
    pub fn option(self) -> &'static str {
        match self {
            Extension::AlignmentBox => "ext_alignment_box",
            Extension::CentreAxis => "ext_centre_axes",
            Extension::Tangent => "ext_tangents",
            Extension::SegmentEnd => "ext_segment_ends",
            Extension::SegmentMidpoint => "ext_segment_midpoints",
            Extension::Linear => "ext_linear",
            Extension::Curved => "ext_curved",
            Extension::PerpendicularEnd => "ext_perpendicular_end",
            Extension::PerpendicularMid => "ext_perpendicular_mid",
            Extension::Horizontal => "ext_horizontal_end",
            Extension::Vertical => "ext_vertical_end",
            Extension::EllipseCentre => "ext_ellipse_centres",
            Extension::Isometric => "ext_isometric",
        }
    }

    /// Whether it is a place, and not a line or a curve.
    pub fn is_place(self) -> bool {
        matches!(self, Extension::SegmentEnd | Extension::SegmentMidpoint | Extension::EllipseCentre)
    }

    /// Whether the settings have it on.
    pub(super) fn on(self, s: &SnapSettings) -> bool {
        match self {
            Extension::AlignmentBox => s.ext_alignment_box,
            Extension::CentreAxis => s.ext_centre_axes,
            Extension::Tangent => s.ext_tangents,
            Extension::SegmentEnd => s.ext_segment_ends,
            Extension::SegmentMidpoint => s.ext_segment_midpoints,
            Extension::Linear => s.ext_linear,
            Extension::Curved => s.ext_curved,
            Extension::PerpendicularEnd => s.ext_perpendicular_end,
            Extension::PerpendicularMid => s.ext_perpendicular_mid,
            Extension::Horizontal => s.ext_horizontal_end,
            Extension::Vertical => s.ext_vertical_end,
            Extension::EllipseCentre => s.ext_ellipse_centres,
            Extension::Isometric => s.ext_isometric,
        }
    }
}

/// Whether the settings offer extension lines on a page that does not inhibit snapping (`InhibitSnap`).
pub(in crate::snap) fn offered(settings: &SnapSettings, inhibit: bool) -> bool {
    settings.snap && settings.snap_extensions && !inhibit && Extension::ALL.iter().any(|kind| kind.on(settings))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/snap/extend/extension/tests.rs"]
mod tests;
