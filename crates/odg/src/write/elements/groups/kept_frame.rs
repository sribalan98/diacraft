//! **A group's frame that is not the box of its members, kept in DiaCraft's document file**.

use super::super::own;
use crate::write::elements::groups::ATTR_FRAME;
use crate::write::elements::groups::ATTR_MEMBERS_BOX;
use crate::write::elements::groups::ATTR_TURN;
use crate::write::elements::groups::Box4;
use crate::write::elements::groups::four_numbers;
use crate::write::elements::groups::parse_turn;
use crate::write::elements::groups::tolerance;

/// **A group's frame that is not the box of its members, kept in DiaCraft's document file**. A `draw:g` has no frame, and the reader makes a group's frame the
/// box of its members, so a group whose frame is something else (its own geometry drawn wider than its members, as a face's disc round its two eyes; a margin; a pin set away
/// from the middle) read back as that box, and the figure it draws itself was drawn in the wrong frame. The group's entry keeps the frame: the box its members take up in its own frame,
/// which is also **the stamp the frame is read by** (the reader rebuilds that box from the members it finds, and keeps the frame only while the box is the same size: another program
/// that moved or resized a member made another group, and the box wins), and the group's size and local pin. Other programs read the group as its members, as before: the frame is
/// DiaCraft's alone.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct KeptFrame {
    /// The box the members take up in the group's own frame, `(x0, y0, x1, y1)`.
    pub members: Box4,
    /// The group's `Width` and `Height`.
    pub size: (f64, f64),
    /// The group's `LocPinX` and `LocPinY`.
    pub pin: (f64, f64),
    /// The group's turn and flips on the page, when it is turned or flipped there.
    pub turn: Option<own::PageTurn>,
    /// The group's own `Angle` in the group round it, when it is another number than the same turn in (-pi, pi]: a half turn the other way round, or more than a half turn.
    pub own_turn: Option<f64>,
}

impl KeptFrame {
    /// The attributes of the group's entry that hold it ([`ATTR_MEMBERS_BOX`], [`ATTR_FRAME`], and [`ATTR_TURN`] for a turned or flipped group), each number as the shortest text that
    /// reads back as it.
    pub(crate) fn attrs(&self) -> Vec<(String, String)> {
        // **Each number to a trillionth of an inch**: the box is worked out again from the members a file gives back, whose places carry the last bits of their sums, so
        // `0.14` came back as `0.1400000000000003` and a save of what was read wrote the entry again, an edit of nothing. The reader holds the stamp to a billionth ([`SAME_FRAME_NUMBER`]).
        // The turn is not rounded: its text is the shortest that reads back as the number.
        let (x0, y0, x1, y1) = self.members;
        let ((w, h), (lx, ly)) = (self.size, self.pin);
        let [x0, y0, x1, y1, w, h, lx, ly] = [x0, y0, x1, y1, w, h, lx, ly].map(trillionth);
        let mut out = vec![(ATTR_MEMBERS_BOX.to_owned(), format!("{x0} {y0} {x1} {y1}")), (ATTR_FRAME.to_owned(), format!("{w} {h} {lx} {ly}"))];
        if let Some(turn) = self.turn {
            let (fx, fy) = turn.mirrors();
            let angle = own::wrap_turn(turn.angle);
            let own_turn = self.own_turn.map_or_else(String::new, |own| format!(" {own}"));
            out.push((ATTR_TURN.to_owned(), format!("{angle} {} {}{own_turn}", u8::from(fx), u8::from(fy))));
        }
        out
    }

    /// The frame the attribute values say: four numbers each for the box and the frame, finite and within `MOST_FRAME_NUMBER`, a box whose far corner is not before its near one, a size
    /// that may be below 0 (a line drawn to the left is a group of a negative width), and the turn when there is a `turn` ([`parse_turn`]). `None` for anything else (a file another program or a person changed), which keeps no frame.
    pub(crate) fn parse(members: &str, frame: &str, turn: Option<&str>) -> Option<KeptFrame> {
        let [x0, y0, x1, y1] = four_numbers(members)?;
        let [w, h, lx, ly] = four_numbers(frame)?;
        let (turn, own_turn) = match turn {
            Some(text) => parse_turn(text).map(|(turn, own_turn)| (Some(turn), own_turn))?,
            None => (None, None),
        };
        (x1 >= x0 && y1 >= y0).then_some(KeptFrame { members: (x0, y0, x1, y1), size: (w, h), pin: (lx, ly), turn, own_turn })
    }

    /// Whether the box of the members the reader rebuilt, `(w, h)`, is the size of the one the frame was written beside, at [`tolerance`]: the stamp the frame is kept by.
    pub(crate) fn fits(&self, (w, h): (f64, f64)) -> bool {
        let (x0, y0, x1, y1) = self.members;
        let (mw, mh) = (x1 - x0, y1 - y0);
        let tol = tolerance(w.abs().max(h.abs()).max(mw.abs()).max(mh.abs()));
        (w - mw).abs() <= tol && (h - mh).abs() <= tol
    }
}

/// A number of a kept frame as its entry writes it: to a trillionth of an inch, with no negative zero. A number of a million inches or more, or one that is not finite, is as it is.
pub(super) fn trillionth(v: f64) -> f64 {
    let rounded = (v * 1e12).round() / 1e12;
    let kept = if rounded.is_finite() && v.abs() < 1e6 { rounded } else { v };
    if kept == 0.0 { 0.0 } else { kept }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/write/elements/groups/kept_frame/tests.rs"]
mod tests;
