//! What kind of drawing shape element an element is: the one table, which the writer's scan and the reader's `shape_kind` ask.

use diacraft_container::xml::El;

use crate::read::values::names::{Names, Ns};

/// What kind of drawing shape element an element is.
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
}

impl Kind {
    /// The kind of the element `local` in `ns`, when it is a drawing shape.
    pub(crate) fn of(ns: Ns, local: &str) -> Option<Kind> {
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
            _ => return None,
        })
    }

    /// The kind of `el`, its name read under `names`, when it is a drawing shape.
    pub(crate) fn of_element(names: &Names<'_>, el: &El) -> Option<Kind> {
        let (ns, local) = names.element(el);
        Kind::of(ns, local)
    }

    /// Whether the shape is a 1-D shape: a segment between two ends (the reader's `one_d`).
    pub(crate) fn one_d(self) -> bool {
        matches!(self, Kind::Line | Kind::Connector | Kind::Measure)
    }
}
