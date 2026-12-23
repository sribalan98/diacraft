//! A guide point, for the commands: its `ID` and its place in paper inches.

use super::super::page::GuidePoint;

/// A guide point, for the commands: its `ID` and its place in paper inches.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GuidePointInfo {
    pub id: u32,
    pub x: f64,
    pub y: f64,
}

impl From<GuidePoint> for GuidePointInfo {
    fn from(p: GuidePoint) -> GuidePointInfo {
        GuidePointInfo { id: p.id, x: p.at.0, y: p.at.1 }
    }
}
