//! Where the vendor's comparison of its plans puts a feature of the reference app.

/// Where the vendor's comparison of its plans puts a feature of the reference app.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Edition {
    Desktop,
    Plan1,
    Plan2,
    Mixed,
    Web,
    None,
}

impl Edition {
    pub(super) fn parse(text: &str) -> Option<Self> {
        match text {
            "desktop" => Some(Self::Desktop),
            "plan1" => Some(Self::Plan1),
            "plan2" => Some(Self::Plan2),
            "mixed" => Some(Self::Mixed),
            "web" => Some(Self::Web),
            "none" => Some(Self::None),
            _ => None,
        }
    }

    /// The caption under a cell of the reference app, and what it means. A feature with no plan mark (`desktop`) and a feature the app lacks (`none`) have none.
    pub(super) fn caption(self) -> Option<(&'static str, &'static str)> {
        match self {
            Self::Plan1 => Some(("Plans 1 and 2", "the vendor's plan comparison puts the feature in Plan 1 and in Plan 2")),
            Self::Plan2 => {
                Some(("Desktop plan", "the comparison puts the feature in the plan that includes the desktop app, and not in the two web plans"))
            }
            Self::Mixed => Some(("Varies by plan", "parts of the feature are in different plans, and the note says which")),
            Self::Web => Some(("Web app", "the feature is the web app's, or an online service's")),
            Self::Desktop | Self::None => None,
        }
    }
}
