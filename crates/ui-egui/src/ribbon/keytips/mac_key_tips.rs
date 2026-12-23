//! What shows KeyTips on a Mac desktop: nothing until the person chooses a key in File, Options, Advanced (`window.macKeyTips`).

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum MacKeyTips {
    #[default]
    Off,
    /// A tap of Option.
    Option,
    /// A tap of Option with Shift.
    ShiftOption,
}

impl MacKeyTips {
    /// The words of the three, as the settings file keeps them and the command takes them.
    pub(crate) const WORDS: [&'static str; 3] = ["off", "option", "shift_option"];

    pub(crate) fn from_word(word: &str) -> Option<MacKeyTips> {
        [MacKeyTips::Off, MacKeyTips::Option, MacKeyTips::ShiftOption].into_iter().find(|choice| choice.word() == word)
    }

    pub(crate) fn word(self) -> &'static str {
        let [off, option, shift_option] = MacKeyTips::WORDS;
        match self {
            MacKeyTips::Off => off,
            MacKeyTips::Option => option,
            MacKeyTips::ShiftOption => shift_option,
        }
    }
}
