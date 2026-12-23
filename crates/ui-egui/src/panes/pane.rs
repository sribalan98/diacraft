//! A pane of the dock.

/// A pane of the dock.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pane {
    SizePosition,
    FormatShape,
    PanZoom,
    DrawingExplorer,
    /// The Shape Data window (`panes/shape_data.rs`).
    ShapeData,
    /// The Shape Data Sets window (`panes/shape_data_sets.rs`), which the Shape Data window's right-click menu opens.
    ShapeDataSets,
    /// The Comments pane (`features/comments.rs`).
    Comments,
    /// The Accessibility Assistant pane that Review, Accessibility, Check Accessibility opens (`panes/accessibility.rs`).
    Accessibility,
    /// The Issues pane that Process, Diagram Validation, Check Diagram opens (`panes/issues.rs`).
    Issues,
    /// The Help pane (`help.rs`), which the Help tab, F1 and `window.help` open.
    Help,
    /// The Compare pane (`features/compare.rs`), which Review, Compare, Compare Drawings opens.
    Compare,
    /// The Data Graphic Fields pane (`panes/data_graphic_fields.rs`), which Data, Show/Hide, Data Graphic Fields opens.
    DataGraphicFields,
    /// The External Data window while it docks at the right (`external_data/`): it docks below the drawing instead until its menu moves it here, so it
    /// is opened and closed through the window's own command ([`DiacraftApp::set_external_data_shown`](crate::app::DiacraftApp::set_external_data_shown)).
    ExternalData,
    /// The Refresh Conflicts pane (`refresh_conflicts.rs`), which a refresh that leaves conflicts opens.
    RefreshConflicts,
}

impl Pane {
    /// Every pane, in the order the View tab lists them (then Format Shape and Drawing Explorer, which other places open, Shape Data, which the Data tab and the shape's menu open, Shape Data Sets, which the Shape Data window's menu opens, Comments, which the Review tab and the title bar open, Accessibility, which the Review tab opens, Help, Compare, Data Graphic Fields and the External Data window, which the Data tab opens).
    pub const ALL: [Pane; 14] = [
        Pane::SizePosition,
        Pane::FormatShape,
        Pane::PanZoom,
        Pane::DrawingExplorer,
        Pane::ShapeData,
        Pane::ShapeDataSets,
        Pane::Comments,
        Pane::Accessibility,
        Pane::Issues,
        Pane::Help,
        Pane::Compare,
        Pane::DataGraphicFields,
        Pane::ExternalData,
        Pane::RefreshConflicts,
    ];

    /// The word the window's commands and the elements of `ui.elements` call it.
    pub const fn word(self) -> &'static str {
        match self {
            Pane::SizePosition => "size_position",
            Pane::FormatShape => "format_shape",
            Pane::PanZoom => "pan_zoom",
            Pane::DrawingExplorer => "drawing_explorer",
            Pane::ShapeData => "shape_data",
            Pane::ShapeDataSets => "shape_data_sets",
            Pane::Comments => "comments",
            Pane::Accessibility => "accessibility",
            Pane::Issues => "issues",
            Pane::Help => "help",
            Pane::Compare => "compare",
            Pane::DataGraphicFields => "data_graphic_fields",
            Pane::ExternalData => "external_data",
            Pane::RefreshConflicts => "refresh_conflicts",
        }
    }

    /// The pane's title.
    pub const fn title(self) -> &'static str {
        match self {
            Pane::SizePosition => "Size & Position",
            Pane::FormatShape => "Format Shape",
            Pane::PanZoom => "Pan & Zoom",
            Pane::DrawingExplorer => "Drawing Explorer",
            Pane::ShapeData => "Shape Data",
            Pane::ShapeDataSets => "Shape Data Sets",
            Pane::Comments => "Comments",
            Pane::Accessibility => "Accessibility Assistant",
            Pane::Issues => "Issues",
            Pane::Help => "Help",
            Pane::Compare => "Compare",
            Pane::DataGraphicFields => "Data Graphic Fields",
            Pane::ExternalData => "External Data",
            Pane::RefreshConflicts => "Refresh Conflicts",
        }
    }

    /// The pane that is called `name`, by its word or its title, in any case.
    pub fn from_name(name: &str) -> Option<Pane> {
        let name = name.trim();
        Pane::ALL.into_iter().find(|p| p.word().eq_ignore_ascii_case(name) || p.title().eq_ignore_ascii_case(name))
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/panes/pane/tests.rs"]
mod tests;
