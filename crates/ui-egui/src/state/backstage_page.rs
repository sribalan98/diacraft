//! The pages of the File view.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BackstagePage {
    Home,
    New,
    /// The Open page: its places Recent, This PC and Browse, and the list of recent drawings. Not in the browser version.
    Open,
    /// The Info page: the drawing's summary fields, edited in place, and a button for its custom properties. Needs a drawing.
    Info,
    Print,
}

impl BackstagePage {
    /// The page's name, as the rail shows it and as `window.backstage` takes it.
    pub const fn name(self) -> &'static str {
        match self {
            BackstagePage::Home => "Home",
            BackstagePage::New => "New",
            BackstagePage::Open => "Open",
            BackstagePage::Info => "Info",
            BackstagePage::Print => "Print",
        }
    }

    /// The page named `name`, in any case.
    pub fn from_name(name: &str) -> Option<BackstagePage> {
        [BackstagePage::Home, BackstagePage::New, BackstagePage::Open, BackstagePage::Info, BackstagePage::Print]
            .into_iter()
            .find(|p| p.name().eq_ignore_ascii_case(name))
    }
}
