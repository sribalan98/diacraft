//! The tabs of the dialog, in the order.

/// The tabs of the dialog, in the order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DialogTab {
    PrintSetup,
    PageSize,
    DrawingScale,
    PageProperties,
    LayoutAndRouting,
    AltText,
}

impl DialogTab {
    pub const ALL: [DialogTab; 6] = [
        DialogTab::PrintSetup,
        DialogTab::PageSize,
        DialogTab::DrawingScale,
        DialogTab::PageProperties,
        DialogTab::LayoutAndRouting,
        DialogTab::AltText,
    ];

    /// The tab's label.
    pub const fn name(self) -> &'static str {
        match self {
            DialogTab::PrintSetup => "Print Setup",
            DialogTab::PageSize => "Page Size",
            DialogTab::DrawingScale => "Drawing Scale",
            DialogTab::PageProperties => "Page Properties",
            DialogTab::LayoutAndRouting => "Layout and Routing",
            DialogTab::AltText => "Alt Text",
        }
    }

    /// The tab labelled `name`, in any case.
    pub fn from_name(name: &str) -> Option<DialogTab> {
        DialogTab::ALL.into_iter().find(|t| t.name().eq_ignore_ascii_case(name.trim()))
    }
}
