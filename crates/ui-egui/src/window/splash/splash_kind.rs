//! How the panel came: at the start of the window, with a timer, or from About, with none.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SplashKind {
    Start,
    About,
}

impl SplashKind {
    /// The name `ui.inspect` and the window state give it.
    pub const fn name(self) -> &'static str {
        match self {
            SplashKind::Start => "start",
            SplashKind::About => "about",
        }
    }
}
