//! The tabs of the dialog: the sections that have something behind them.

/// The section the dialog opens on.
const WORKING: &str = "Customize Ribbon";

/// The tabs of the dialog: the sections that have something behind them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum OptionsTab {
    General,
    Proofing,
    /// AutoRecover's row; the browser writes no recovery copies and has no such page.
    #[cfg(not(target_arch = "wasm32"))]
    Save,
    Language,
    CustomizeRibbon,
    Advanced,
}

impl OptionsTab {
    /// Every tab that works, in the order of the list of sections.
    pub const ALL: &'static [OptionsTab] = &[
        OptionsTab::General,
        OptionsTab::Proofing,
        #[cfg(not(target_arch = "wasm32"))]
        OptionsTab::Save,
        OptionsTab::Language,
        OptionsTab::Advanced,
        OptionsTab::CustomizeRibbon,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            OptionsTab::General => "General",
            OptionsTab::Proofing => "Proofing",
            #[cfg(not(target_arch = "wasm32"))]
            OptionsTab::Save => "Save",
            OptionsTab::Language => "Language",
            OptionsTab::CustomizeRibbon => WORKING,
            OptionsTab::Advanced => "Advanced",
        }
    }

    pub fn from_name(name: &str) -> Option<OptionsTab> {
        OptionsTab::ALL.iter().copied().find(|t| t.name().eq_ignore_ascii_case(name.trim()))
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/backstage/options_dialog/options_tab/tests.rs"]
mod tests;
