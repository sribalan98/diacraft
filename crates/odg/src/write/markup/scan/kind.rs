//! What kind of drawing shape element an element is: the reader's `shape_kind`.

use crate::read::values::names::Ns;

/// What kind of drawing shape element an element is: the reader's `shape_kind`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    Rect,
    Ellipse,
    Circle,
    Line,
    Polyline,
    Polygon,
    Path,
    RegularPolygon,
    Frame,
    Custom,
    Connector,
    Group,
    Measure,
    Caption,
    Control,
    Scene,
    /// `draw:a`, a hyperlink wrapper: numbered, kept whole, and its child shape numbered with it.
    Wrapper,
}

impl Kind {
    /// The kind of the element `local` in `ns`, when it is a drawing shape.
    pub(super) fn of(ns: Ns, local: &str) -> Option<Kind> {
        Some(match (ns, local) {
            (Ns::Draw, "rect") => Kind::Rect,
            (Ns::Draw, "ellipse") => Kind::Ellipse,
            (Ns::Draw, "circle") => Kind::Circle,
            (Ns::Draw, "line") => Kind::Line,
            (Ns::Draw, "polyline") => Kind::Polyline,
            (Ns::Draw, "polygon") => Kind::Polygon,
            (Ns::Draw, "path") => Kind::Path,
            (Ns::Draw, "regular-polygon") => Kind::RegularPolygon,
            (Ns::Draw, "frame") => Kind::Frame,
            (Ns::Draw, "custom-shape") => Kind::Custom,
            (Ns::Draw, "connector") => Kind::Connector,
            (Ns::Draw, "g") => Kind::Group,
            (Ns::Draw, "measure") => Kind::Measure,
            (Ns::Draw, "caption") => Kind::Caption,
            (Ns::Draw, "control") => Kind::Control,
            (Ns::Dr3d, "scene") => Kind::Scene,
            (Ns::Draw, "a") => Kind::Wrapper,
            _ => return None,
        })
    }

    /// Whether the shape elements inside are numbered as shapes of the page too (the reader's `holds_shapes`).
    pub(super) fn holds_shapes(self) -> bool {
        matches!(self, Kind::Group | Kind::Wrapper)
    }

    /// Whether the shape is a 1-D shape: a segment between two ends (the reader's `one_d`).
    pub(crate) fn one_d(self) -> bool {
        matches!(self, Kind::Line | Kind::Connector | Kind::Measure)
    }
}
