//! `[interface.status_bar]`: which items of the menu are ticked, one key for each.

use serde::{Deserialize, Serialize};

use super::StatusItem;

/// The room between the fields of a shape's size on the bar (`edit::selection_summary`).
const SIZE_GAP: &str = "   ";

/// `[interface.status_bar]`: which items of the menu are ticked, one key for each. A key a file does not have reads its first-run state: ticked, but for
/// `pan_zoom_window`, which is clear. `permissions` and `upload_status` have no part on the bar to show.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct StatusBarPrefs {
    pub page_number: bool,
    pub width: bool,
    pub height: bool,
    pub length: bool,
    pub angle: bool,
    pub language: bool,
    pub permissions: bool,
    pub macro_recording: bool,
    pub upload_status: bool,
    pub zoom_to_fit: bool,
    pub pan_zoom_window: bool,
    pub switch_windows: bool,
    pub view_shortcuts: bool,
    pub zoom_slider: bool,
    pub zoom: bool,
}

impl StatusBarPrefs {
    /// The setting of `item`.
    fn slot(&mut self, item: StatusItem) -> &mut bool {
        match item {
            StatusItem::PageNumber => &mut self.page_number,
            StatusItem::Width => &mut self.width,
            StatusItem::Height => &mut self.height,
            StatusItem::Length => &mut self.length,
            StatusItem::Angle => &mut self.angle,
            StatusItem::Language => &mut self.language,
            StatusItem::Permissions => &mut self.permissions,
            StatusItem::MacroRecording => &mut self.macro_recording,
            StatusItem::UploadStatus => &mut self.upload_status,
            StatusItem::ZoomToFit => &mut self.zoom_to_fit,
            StatusItem::PanZoomWindow => &mut self.pan_zoom_window,
            StatusItem::SwitchWindows => &mut self.switch_windows,
            StatusItem::ViewShortcuts => &mut self.view_shortcuts,
            StatusItem::ZoomSlider => &mut self.zoom_slider,
            StatusItem::Zoom => &mut self.zoom,
        }
    }

    /// Whether `item` is ticked.
    pub fn shown(mut self, item: StatusItem) -> bool {
        *self.slot(item)
    }

    /// Ticks `item` or clears it.
    pub fn set(&mut self, item: StatusItem, on: bool) {
        *self.slot(item) = on;
    }

    /// The size the bar gives of the one selected shape, `summary` ("Width: …   Height: …   Angle: …", R4, or a 1-D shape's "Length: …   Angle: …"),
    /// with only the fields whose items are ticked, in their order; `None` when none is left. A field that is no item of the menu (the
    /// place of a guide selected) is always kept.
    pub(crate) fn size_fields(self, summary: &str) -> Option<String> {
        let kept: Vec<&str> = summary
            .split(SIZE_GAP)
            .filter(|field| {
                let field = field.trim_start();
                [("Width:", StatusItem::Width), ("Height:", StatusItem::Height), ("Length:", StatusItem::Length), ("Angle:", StatusItem::Angle)]
                    .into_iter()
                    .find(|(head, _)| field.starts_with(head))
                    .is_none_or(|(_, item)| self.shown(item))
            })
            .filter(|field| !field.trim().is_empty())
            .collect();
        (!kept.is_empty()).then(|| kept.join(SIZE_GAP))
    }
}

impl Default for StatusBarPrefs {
    fn default() -> StatusBarPrefs {
        StatusBarPrefs {
            page_number: true,
            width: true,
            height: true,
            length: true,
            angle: true,
            language: true,
            permissions: true,
            macro_recording: true,
            upload_status: true,
            zoom_to_fit: true,
            pan_zoom_window: false,
            switch_windows: true,
            view_shortcuts: true,
            zoom_slider: true,
            zoom: true,
        }
    }
}
