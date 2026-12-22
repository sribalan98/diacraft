//! The tabs of the pane.

/// The tabs of the pane.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum FormatTab {
    #[default]
    FillLine,
    Effects,
    /// The Alt Text section (`alt_text.rs`): a third tab, as the area A specification pictures the pane.
    AltText,
}

impl FormatTab {
    /// The tab's name, as the pane shows it and as `format.options` takes it.
    pub const fn name(self) -> &'static str {
        match self {
            FormatTab::FillLine => "Fill & Line",
            FormatTab::Effects => "Effects",
            FormatTab::AltText => "Alt Text",
        }
    }

    /// The tab named `name`, in any case. **Size & Properties** is the name the Microsoft page gives the tab that holds the Alt Text section: it opens this tab, which holds
    /// that section alone (Size & Position is a pane of its own here).
    pub fn from_name(name: &str) -> Option<FormatTab> {
        let name = name.trim();
        if name.eq_ignore_ascii_case("Size & Properties") {
            return Some(FormatTab::AltText);
        }
        [FormatTab::FillLine, FormatTab::Effects, FormatTab::AltText].into_iter().find(|t| t.name().eq_ignore_ascii_case(name))
    }
}
