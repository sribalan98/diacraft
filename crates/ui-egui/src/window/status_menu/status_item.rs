//! An item of the menu, in the menu's order.

/// An item of the menu, in the menu's order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum StatusItem {
    PageNumber,
    Width,
    Height,
    Length,
    Angle,
    Language,
    Permissions,
    MacroRecording,
    UploadStatus,
    ZoomToFit,
    PanZoomWindow,
    SwitchWindows,
    ViewShortcuts,
    ZoomSlider,
    Zoom,
}

impl StatusItem {
    /// Every item, in the menu's order. The bar's own order from left to right is another one.
    pub const ALL: [StatusItem; 15] = [
        StatusItem::PageNumber,
        StatusItem::Width,
        StatusItem::Height,
        StatusItem::Length,
        StatusItem::Angle,
        StatusItem::Language,
        StatusItem::Permissions,
        StatusItem::MacroRecording,
        StatusItem::UploadStatus,
        StatusItem::ZoomToFit,
        StatusItem::PanZoomWindow,
        StatusItem::SwitchWindows,
        StatusItem::ViewShortcuts,
        StatusItem::ZoomSlider,
        StatusItem::Zoom,
    ];

    /// The item's key: its name in the settings, in `window.statusBar` and in the window's state.
    pub const fn key(self) -> &'static str {
        match self {
            StatusItem::PageNumber => "page_number",
            StatusItem::Width => "width",
            StatusItem::Height => "height",
            StatusItem::Length => "length",
            StatusItem::Angle => "angle",
            StatusItem::Language => "language",
            StatusItem::MacroRecording => "macro_recording",
            StatusItem::Permissions => "permissions",
            StatusItem::UploadStatus => "upload_status",
            StatusItem::ViewShortcuts => "view_shortcuts",
            StatusItem::Zoom => "zoom",
            StatusItem::ZoomSlider => "zoom_slider",
            StatusItem::ZoomToFit => "zoom_to_fit",
            StatusItem::PanZoomWindow => "pan_zoom_window",
            StatusItem::SwitchWindows => "switch_windows",
        }
    }

    /// The item's name, as the menu shows it.
    pub const fn label(self) -> &'static str {
        match self {
            StatusItem::PageNumber => "Page Number",
            StatusItem::Width => "Width",
            StatusItem::Height => "Height",
            StatusItem::Length => "Length",
            StatusItem::Angle => "Angle",
            StatusItem::Language => "Language",
            StatusItem::MacroRecording => "Macro Recording",
            StatusItem::Permissions => "Permissions",
            StatusItem::UploadStatus => "Upload Status",
            StatusItem::ViewShortcuts => "View Shortcuts",
            StatusItem::Zoom => "Zoom",
            StatusItem::ZoomSlider => "Zoom Slider",
            StatusItem::ZoomToFit => "Zoom to Fit",
            StatusItem::PanZoomWindow => "Pan & Zoom Window",
            StatusItem::SwitchWindows => "Switch Windows",
        }
    }

    /// The item `name` names, by its key or by its name as the menu shows it, in any case of letters.
    pub fn find(name: &str) -> Option<StatusItem> {
        StatusItem::ALL.into_iter().find(|item| item.key().eq_ignore_ascii_case(name) || item.label().eq_ignore_ascii_case(name))
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/window/status_menu/status_item/tests.rs"]
mod tests;
