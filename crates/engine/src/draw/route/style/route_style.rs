//! A routing style and, for the styles that have one, the direction it flows: what a page's `RouteStyle` and a connector's `ShapeRouteStyle` say (the table of 22 codes and a 0 that is the default, right angle).

use super::{Family, Flow, Way, normal};
use crate::error::shown;

/// A routing style and, for the styles that have one, the direction it flows: what a page's `RouteStyle` and a connector's `ShapeRouteStyle` say (the table of 22
/// codes and a 0 that is the default, right angle).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RouteStyle {
    /// 1, and 0 as the default.
    RightAngle,
    /// 2.
    Straight,
    /// 3, 4, 10 and 11.
    OrgChart(Flow),
    /// 5, 6, 12 and 13.
    Flowchart(Flow),
    /// 7, 8, 14 and 15.
    Tree(Flow),
    /// 9.
    Network,
    /// 16.
    CentreToCentre,
    /// 17 to 20.
    Simple(Flow),
    /// 21: level, then upright.
    SimpleLevelFirst,
    /// 22: upright, then level.
    SimpleUprightFirst,
}

impl RouteStyle {
    /// The code that says it: right angle is 1, whatever default the cell read as.
    pub const fn code(self) -> u8 {
        match self {
            RouteStyle::RightAngle => 1,
            RouteStyle::Straight => 2,
            RouteStyle::OrgChart(flow) => flow.code_in((3, 4, 10, 11)),
            RouteStyle::Flowchart(flow) => flow.code_in((5, 6, 12, 13)),
            RouteStyle::Tree(flow) => flow.code_in((7, 8, 14, 15)),
            RouteStyle::Network => 9,
            RouteStyle::CentreToCentre => 16,
            RouteStyle::Simple(flow) => flow.code_in((17, 18, 19, 20)),
            RouteStyle::SimpleLevelFirst => 21,
            RouteStyle::SimpleUprightFirst => 22,
        }
    }

    /// The word of the style apart from its direction: what `page.set_routing` and `connector.style` take as `style`.
    pub const fn family(self) -> &'static str {
        Family::of(self).word()
    }

    /// The word of its direction, for a style that has one.
    pub const fn direction(self) -> Option<&'static str> {
        match self {
            RouteStyle::OrgChart(flow) | RouteStyle::Flowchart(flow) | RouteStyle::Tree(flow) | RouteStyle::Simple(flow) => Some(flow.word()),
            RouteStyle::SimpleLevelFirst => Some("level_first"),
            RouteStyle::SimpleUprightFirst => Some("upright_first"),
            RouteStyle::RightAngle | RouteStyle::Straight | RouteStyle::Network | RouteStyle::CentreToCentre => None,
        }
    }

    /// The style the words say, as `now` is turned by them: `style` names the style (left out, it is `now`'s), and `direction` its direction (left out, a style that takes one
    /// flows from the top to the bottom). The words are read in any case, with `-` or a space for `_`. Words that are no style or no direction, a direction the style does not
    /// take, and one of the two ways of the simple style given to another style are refused in words.
    pub fn choose(style: Option<&str>, direction: Option<&str>, now: RouteStyle) -> Result<RouteStyle, String> {
        let family = match style {
            Some(text) => Family::of_word(&normal(text)).ok_or_else(|| format!("`style` must be {}, not `{}`", Family::LIST, shown(text)))?,
            None => Family::of(now),
        };
        let way = match direction {
            Some(text) => Some(Way::of_word(&normal(text)).ok_or_else(|| {
                format!(
                    "`direction` must be top_to_bottom, left_to_right, bottom_to_top or right_to_left (and level_first or upright_first for the simple style), not `{}`",
                    shown(text)
                )
            })?),
            None => None,
        };
        family.with(way, style.is_some())
    }
}
