//! The tabs of the dialog.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SnapTab {
    General,
    Advanced,
}

impl SnapTab {
    pub const ALL: [SnapTab; 2] = [SnapTab::General, SnapTab::Advanced];

    pub const fn name(self) -> &'static str {
        match self {
            SnapTab::General => "General",
            SnapTab::Advanced => "Advanced",
        }
    }

    pub fn from_name(name: &str) -> Option<SnapTab> {
        SnapTab::ALL.into_iter().find(|t| t.name().eq_ignore_ascii_case(name.trim()))
    }

    /// The most the content of the tab is tall, in points: General holds the two columns of boxes, Advanced the thirteen extension lines and the six strength rows.
    pub(super) const fn content_max_h(self) -> f32 {
        match self {
            SnapTab::General => 340.0,
            SnapTab::Advanced => 500.0,
        }
    }
}
