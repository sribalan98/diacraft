//! The ScreenTip style of Options, General.

/// The ScreenTip style of Options, General.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum ScreenTipStyle {
    /// Show feature descriptions in ScreenTips.
    #[default]
    Descriptions,
    /// Don't show feature descriptions in ScreenTips: the name, and why a control is off.
    Names,
    /// Don't show ScreenTips.
    Off,
}

impl ScreenTipStyle {
    /// The three choices, in the order the dialog lists them.
    pub const ALL: [ScreenTipStyle; 3] = [ScreenTipStyle::Descriptions, ScreenTipStyle::Names, ScreenTipStyle::Off];

    /// The word the setting is kept and sent as.
    pub const fn word(self) -> &'static str {
        match self {
            ScreenTipStyle::Descriptions => "descriptions",
            ScreenTipStyle::Names => "names",
            ScreenTipStyle::Off => "none",
        }
    }

    /// The style a word names, or nothing.
    pub fn from_word(word: &str) -> Option<ScreenTipStyle> {
        ScreenTipStyle::ALL.into_iter().find(|style| style.word() == word)
    }

    /// What the dialog calls it.
    pub const fn label(self) -> &'static str {
        match self {
            ScreenTipStyle::Descriptions => "Show feature descriptions in ScreenTips",
            ScreenTipStyle::Names => "Don't show feature descriptions in ScreenTips",
            ScreenTipStyle::Off => "Don't show ScreenTips",
        }
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/help/tips/screen_tip_style/tests.rs"]
mod tests;
