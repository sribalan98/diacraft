//! The view of a page: how far it is zoomed and which point of it is in the middle of the drawing area.
//!
//! Page coordinates are inches with y up, as the drawing's page sheet has them; the screen has y down and counts points, and at 100% one
//! inch is [`POINTS_PER_INCH`] points (a CSS inch, the reference density display scaling is set against), whatever the display's scale
//! factor. The zoom is the reference application's: its range, what 100% is,
//! the steps of the wheel, the magnifier, the keys, the slider and its buttons and Fit
//! are rows there, and each constant and function below names its row. What is still open (the buttons' rule, Fit's margin)
//! is DiaCraft's own until observed. The zoom-about-a-point and fit arithmetic is the shape of the sibling craft apps' canvas views
//! (`docs/provenance.md`), rewritten for a page measured in inches.

use egui::{MouseWheelUnit, Pos2, Rect, Vec2, pos2};

/// Points to one inch at 100%.
pub const POINTS_PER_INCH: f64 = 96.0;

/// The smallest zoom, as a fraction (1%): the bottom of the wheel's, the keys', the magnifier's and the Zoom dialog's range.
pub const MIN_ZOOM: f64 = 0.01;

/// The lowest the top of the range ever is, as a fraction (1,000%): a page too large for `TOP_DEVICE_PX` still zooms this far.
pub(crate) const TOP_FLOOR: f64 = 10.0;

/// The device pixels the page's longest side measures at the top of the range (the measured tops put it at about 32,717).
pub(crate) const TOP_DEVICE_PX: f64 = 32_717.0;

/// The highest any top may be, as a fraction: a bound for hostile numbers. The engine's smallest page (a tenth of an inch) at 100% display
/// scaling has its top near 3,408 (340,800%), under it.
pub(crate) const MAX_TOP: f64 = 5_000.0;

/// The smallest and the largest zoom of the status bar's slider and its two buttons, as fractions (10% and 400%).
pub(crate) const BAR_MIN: f64 = 0.10;
pub(crate) const BAR_MAX: f64 = 4.0;

/// The presets Ctrl with the wheel, the magnifier and the zoom keys step to, as fractions, from the smallest to the largest ("The
/// presets", observed): 1% to 3,000%, with 66⅔%, 133⅓% and 166⅔% where the run read 67, 133 and 166.
pub const PRESETS: [f64; 24] = [
    0.01,
    0.03,
    0.05,
    0.07,
    0.10,
    0.25,
    0.50,
    2.0 / 3.0,
    0.75,
    1.0,
    4.0 / 3.0,
    5.0 / 3.0,
    2.0,
    3.0,
    4.0,
    6.0,
    8.0,
    10.0,
    12.5,
    15.0,
    17.5,
    20.0,
    25.0,
    30.0,
];

/// The points of wheel travel that make one notch, for a wheel that counts in points (a browser, a trackpad). A wheel that counts in lines
/// gives one line a notch.
pub(crate) const WHEEL_NOTCH_POINTS: f32 = 50.0;

/// The most steps one frame's wheel events make: the presets are fewer, so this only bounds the work of a hostile stream.
const MAX_WHEEL_STEPS: i32 = 32;

/// The sequences the status bar's plus (`up`) and minus buttons were seen to step through, in whole percentages, at 125% display scaling and at
/// 100%: each from 100% and from 117%, the measured start first. At 100% scaling plus from 100% did nothing in the
/// reference application, in a state DiaCraft does not copy, so that sequence is missing there.
const BUTTONS_125: [(bool, &[f64]); 4] = [
    (true, &[100.0, 113.0, 125.0, 138.0, 158.0, 175.0, 200.0, 225.0, 250.0, 275.0, 308.0, 350.0, 400.0]),
    (true, &[117.0, 129.0, 146.0, 167.0, 192.0, 217.0, 242.0, 267.0, 300.0, 333.0, 367.0, 400.0]),
    (false, &[100.0, 88.0, 77.0, 65.0, 52.0, 40.0, 28.0, 17.0, 10.0]),
    (false, &[117.0, 104.0, 100.0]),
];

const BUTTONS_100: [(bool, &[f64]); 3] = [
    (true, &[117.0, 130.0, 146.0, 161.0, 182.0, 208.0, 229.0, 260.0, 292.0, 323.0, 365.0, 400.0]),
    (false, &[100.0, 85.0, 71.0, 58.0, 47.0, 35.0, 24.0, 13.0, 10.0]),
    (false, &[117.0, 100.0]),
];

/// The display scale from which the 125% sequences apply: halfway, as the grid's thresholds take it.
const BUTTONS_125_FROM: f32 = 1.125;

/// How far the middle of the view may be from the page's origin, in inches: a hostile pan cannot send it to a
/// number the arithmetic would lose precision at.
const MAX_CENTER: f64 = 100_000.0;

/// Empty room left round a page by Fit, in points: DiaCraft's own until the reference application's margin is measured.
const FIT_MARGIN: f64 = 28.0;

/// What a page is zoomed to and where it is looked at.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View {
    /// 1.0 is 100%.
    pub zoom: f64,
    /// The page point (inches, y up) in the middle of the drawing area.
    pub center: (f64, f64),
    /// The view was made by Fit and has not been changed by hand since: a resize of the window fits it again.
    pub fitted: bool,
    /// The highest zoom of this page on this display (`top_zoom`), as the drawing area last worked it out: every zoom is held to it, and it is
    /// `TOP_FLOOR` until the area has drawn the page.
    pub top: f64,
}

impl View {
    /// Points to one inch at this zoom.
    pub fn scale(&self) -> f64 {
        self.zoom * POINTS_PER_INCH
    }

    /// The screen point of the page point `p` when the drawing area is `rect`.
    pub fn to_screen(&self, rect: Rect, p: (f64, f64)) -> Pos2 {
        let s = self.scale();
        let c = rect.center();
        pos2(c.x + ((p.0 - self.center.0) * s) as f32, c.y - ((p.1 - self.center.1) * s) as f32)
    }

    /// The page point under the screen point `s` when the drawing area is `rect`.
    pub fn to_page(&self, rect: Rect, s: Pos2) -> (f64, f64) {
        let k = self.scale();
        let c = rect.center();
        (self.center.0 + f64::from(s.x - c.x) / k, self.center.1 - f64::from(s.y - c.y) / k)
    }

    /// The part of the page the drawing area `rect` shows, in inches: lower left, then upper right.
    pub fn visible(&self, rect: Rect) -> ((f64, f64), (f64, f64)) {
        let (a, b) = (self.to_page(rect, rect.left_bottom()), self.to_page(rect, rect.right_top()));
        ((a.0.min(b.0), a.1.min(b.1)), (a.0.max(b.0), a.1.max(b.1)))
    }

    /// The screen rectangle of a page of `size` inches whose lower left corner is the page origin.
    pub fn page_rect(&self, rect: Rect, size: (f64, f64)) -> Rect {
        let a = self.to_screen(rect, (0.0, size.1));
        let b = self.to_screen(rect, (size.0, 0.0));
        Rect::from_min_max(a, b)
    }

    /// Sets the zoom (held to 1% and the view's top) keeping the page point under the screen point `anchor` where it is.
    pub(crate) fn zoom_about(&mut self, rect: Rect, anchor: Pos2, zoom: f64) {
        if !zoom.is_finite() || !(anchor.x.is_finite() && anchor.y.is_finite()) {
            return;
        }
        let before = self.to_page(rect, anchor);
        self.zoom = zoom.clamp(MIN_ZOOM, self.top_or_floor());
        let after = self.to_page(rect, anchor);
        self.set_center((self.center.0 + before.0 - after.0, self.center.1 + before.1 - after.1));
        self.fitted = false;
    }

    /// Puts the page point `p`, in inches, in the middle of the drawing area: where a followed link shows the shape it names. A point that is no number changes nothing.
    pub(crate) fn centre_on(&mut self, p: (f64, f64)) {
        if !(p.0.is_finite() && p.1.is_finite()) {
            return;
        }
        self.set_center(p);
        self.fitted = false;
    }

    /// Zooms so that the screen rectangle `r` fills as much of the drawing area `rect` as it can hold, with the page point at its middle in the
    /// middle of the area (the magnifier's drag), the zoom held to the range. A rectangle of no size or no number changes
    /// nothing; → whether the view changed.
    pub(crate) fn zoom_to_rect(&mut self, rect: Rect, r: Rect) -> bool {
        let sizes = [r.width(), r.height(), rect.width(), rect.height()];
        if !sizes.iter().all(|s| s.is_finite() && *s >= 1.0) || !(r.center().x.is_finite() && r.center().y.is_finite()) {
            return false;
        }
        let factor = (f64::from(rect.width()) / f64::from(r.width())).min(f64::from(rect.height()) / f64::from(r.height()));
        let middle = self.to_page(rect, r.center());
        let zoom = self.zoom * factor;
        if !zoom.is_finite() {
            return false;
        }
        self.zoom = zoom.clamp(MIN_ZOOM, self.top_or_floor());
        self.set_center(middle);
        self.fitted = false;
        true
    }

    /// Moves the content by `by` screen points (the page follows a drag by the same amount).
    pub(crate) fn pan_by(&mut self, by: Vec2) {
        if !(by.x.is_finite() && by.y.is_finite()) {
            return;
        }
        let s = self.scale();
        self.set_center((self.center.0 - f64::from(by.x) / s, self.center.1 + f64::from(by.y) / s));
        self.fitted = false;
    }

    /// The view's top, or the floor for one that is no number.
    fn top_or_floor(&self) -> f64 {
        if self.top.is_finite() { self.top.clamp(TOP_FLOOR, MAX_TOP) } else { TOP_FLOOR }
    }

    /// Takes the top of the range for a page of `size` inches on a display of `ppp` (`top_zoom`), and brings a zoom above it down to it,
    /// keeping the middle of the view (and a fitted view fitted). The drawing area calls it each frame, as the page or the display can change.
    pub(crate) fn set_top(&mut self, size: (f64, f64), ppp: f32) {
        self.top = top_zoom(size, ppp);
        if self.zoom.is_finite() {
            self.zoom = self.zoom.clamp(MIN_ZOOM, self.top);
        } else {
            self.zoom = 1.0;
        }
    }

    /// Puts the page point `c` in the middle of the drawing area, at the same zoom.
    pub(crate) fn center_on(&mut self, c: (f64, f64)) {
        self.set_center(c);
        self.fitted = false;
    }

    fn set_center(&mut self, c: (f64, f64)) {
        if c.0.is_finite() && c.1.is_finite() {
            self.center = (c.0.clamp(-MAX_CENTER, MAX_CENTER), c.1.clamp(-MAX_CENTER, MAX_CENTER));
        }
    }

    /// The view that shows the whole page of `size` inches in the drawing area `rect`, centred, leaving `FIT_MARGIN` round it. Its top is the floor
    /// until the drawing area sets it (`View::set_top`); a fit never needs more, as the page then fills the area, far fewer device pixels than
    /// `TOP_DEVICE_PX`.
    pub fn fit_page(rect: Rect, size: (f64, f64)) -> View {
        let (w, h) = (size.0.max(1e-6), size.1.max(1e-6));
        let zx = (f64::from(rect.width()) - 2.0 * FIT_MARGIN) / (w * POINTS_PER_INCH);
        let zy = (f64::from(rect.height()) - 2.0 * FIT_MARGIN) / (h * POINTS_PER_INCH);
        let zoom = zx.min(zy);
        View {
            zoom: if zoom.is_finite() { zoom.clamp(MIN_ZOOM, MAX_TOP) } else { 1.0 },
            center: (size.0 / 2.0, size.1 / 2.0),
            fitted: true,
            top: zoom.max(TOP_FLOOR),
        }
    }

    /// The view that makes the page as wide as the drawing area, at the top of the page.
    pub(crate) fn fit_width(rect: Rect, size: (f64, f64)) -> View {
        let zx = (f64::from(rect.width()) - 2.0 * FIT_MARGIN) / (size.0.max(1e-6) * POINTS_PER_INCH);
        let zoom = if zx.is_finite() { zx.clamp(MIN_ZOOM, MAX_TOP) } else { 1.0 };
        // The top of the page at the top of the area, with the margin above it.
        let visible_h = f64::from(rect.height()) / (zoom * POINTS_PER_INCH);
        let cy = size.1 + FIT_MARGIN / (zoom * POINTS_PER_INCH) - visible_h / 2.0;
        View { zoom, center: (size.0 / 2.0, cy), fitted: false, top: zoom.max(TOP_FLOOR) }
    }
}

impl Default for View {
    fn default() -> Self {
        View { zoom: 1.0, center: (0.0, 0.0), fitted: false, top: TOP_FLOOR }
    }
}

/// The top of the range for a page of `size` inches on a display of `ppp` device pixels to a point: the larger of `TOP_FLOOR` and the zoom
/// at which the page's longest side is `TOP_DEVICE_PX` device pixels (that the longest side counts is the specification's
/// reading). A side or a density that is no number, or not above 0, gives the floor, whatever the other side is.
pub(crate) fn top_zoom(size: (f64, f64), ppp: f32) -> f64 {
    let ppp = f64::from(ppp);
    if ![size.0, size.1, ppp].iter().all(|v| v.is_finite() && *v > 0.0) {
        return TOP_FLOOR;
    }
    let z = TOP_DEVICE_PX / (size.0.max(size.1) * POINTS_PER_INCH * ppp);
    if z.is_finite() && z > 0.0 { z.clamp(TOP_FLOOR, MAX_TOP) } else { TOP_FLOOR }
}

/// How far a zoom may be from a preset and count as it: a fit or a float's last digit is not a step of its own.
fn slack(zoom: f64) -> f64 {
    zoom.abs() * 1e-9
}

/// Where a step that would pass the top of the range lands: on the top, from below it; nowhere, from the top.
fn capped(zoom: f64, next: Option<f64>, top: f64) -> f64 {
    match next {
        Some(p) if p <= top + slack(top) => p,
        Some(_) if zoom < top - slack(top) => top,
        _ => zoom,
    }
}

/// One notch of Ctrl with the wheel, or a click of the magnifier, from `zoom` in (`up`) or out, with `top` the top of the range:
/// the next preset that way, so 117% goes to 133⅓% in and 100% out; a step past the top lands on it (2,000% to 2,478.56% on Letter
/// at 125% scaling) and one from the top or the bottom stays. A zoom that is no number is given back (the view ignores it).
pub(crate) fn preset_step(zoom: f64, up: bool, top: f64) -> f64 {
    if !zoom.is_finite() {
        return zoom;
    }
    if up {
        capped(zoom, PRESETS.iter().copied().find(|p| *p > zoom + slack(zoom)), top)
    } else {
        PRESETS.iter().rev().copied().find(|p| *p < zoom - slack(zoom)).unwrap_or(zoom)
    }
}

/// One press of Alt+F6 (`up`) or Alt+Shift+F6 from `zoom`, with `top` the top of the range (the rule is the specification's reading
/// of the sequences): the smallest preset at least 1.25 times the zoom, or the largest at most 0.8 times it; a step past the top lands on it,
/// and with no such preset the zoom stays (2,500% at 100% scaling on Letter, whose next would need 3,125%).
pub(crate) fn key_step(zoom: f64, up: bool, top: f64) -> f64 {
    if !zoom.is_finite() {
        return zoom;
    }
    if up {
        let at_least = zoom * 1.25;
        capped(zoom, PRESETS.iter().copied().find(|p| *p >= at_least - slack(at_least)), top)
    } else {
        let at_most = zoom * 0.8;
        PRESETS.iter().rev().copied().find(|p| *p <= at_most + slack(at_most)).unwrap_or(zoom)
    }
}

/// The steps a frame's wheel events make, positive in, and what is left of a notch to carry to the next frame. `rest` is what the frames before
/// left. **One event of a notch or more is one step**, as a wheel sends one event a notch and a browser can send three lines for one; smaller
/// events (a high-resolution wheel, a trackpad) add up to notches. A turn the other way drops what was left. Events that are no number are
/// skipped.
pub(crate) fn wheel_steps(events: impl IntoIterator<Item = (MouseWheelUnit, f32)>, rest: f32) -> (i32, f32) {
    let mut rest = if rest.is_finite() { rest } else { 0.0 };
    let mut steps = 0i32;
    for (unit, delta) in events {
        let notches = match unit {
            MouseWheelUnit::Line => delta,
            MouseWheelUnit::Point => delta / WHEEL_NOTCH_POINTS,
            MouseWheelUnit::Page if delta == 0.0 => 0.0,
            MouseWheelUnit::Page => delta.signum(),
        };
        if !notches.is_finite() || notches == 0.0 {
            continue;
        }
        if notches.abs() >= 1.0 {
            steps += notches.signum() as i32;
            rest = 0.0;
            continue;
        }
        rest = if rest.signum() == notches.signum() { rest + notches } else { notches };
        if rest.abs() >= 1.0 {
            steps += rest.signum() as i32;
            rest -= rest.signum();
        }
    }
    (steps.clamp(-MAX_WHEEL_STEPS, MAX_WHEEL_STEPS), rest)
}

/// The zoom at the place `f` along a zoom slider, from 0 at its left end to 1 at its right, as a fraction (observed): two straight
/// halves that meet at 100% in the middle, the left one from 10% and the right one to 400%, the zoom a whole percentage, rounded to the nearest.
/// The status bar's slider; the Pan & Zoom pane's takes the same (its own was not observed).
pub(crate) fn slider_zoom(f: f64) -> f64 {
    let f = if f.is_finite() { f.clamp(0.0, 1.0) } else { 0.0 };
    let percent = if f <= 0.5 { 10.0 + f * 2.0 * 90.0 } else { 100.0 + (f - 0.5) * 2.0 * 300.0 };
    percent.round() / 100.0
}

/// Where the zoom `zoom` is along a zoom slider, from 0 to 1: the inverse of `slider_zoom`, at an end for a zoom past the slider's range.
pub(crate) fn slider_place(zoom: f64) -> f64 {
    let percent = zoom * 100.0;
    let f = if percent <= 100.0 { (percent - 10.0) / 90.0 / 2.0 } else { 0.5 + (percent - 100.0) / 300.0 / 2.0 };
    if f.is_finite() { f.clamp(0.0, 1.0) } else { 0.0 }
}

/// One press of the status bar's plus (`up`) or minus from `zoom` on a display of `ppp`, as a fraction, within 10% to 400%. A zoom on
/// a recorded sequence goes to the next of that sequence, so the buttons give the run's sequences from 100% and from 117% exactly. **Any other
/// zoom is DiaCraft's provisional rule** (the reference's is unknown): the nearest zoom that way among the sequences' own, plus taking the
/// steps of the sequence from 100% (at 100% scaling, from 117%) and minus those from 100%. At an end the zoom stays; a zoom past an end steps
/// to it.
pub(crate) fn button_step(zoom: f64, up: bool, ppp: f32) -> f64 {
    if !zoom.is_finite() {
        return zoom;
    }
    let percent = zoom * 100.0;
    let table: &[(bool, &[f64])] = if ppp >= BUTTONS_125_FROM { &BUTTONS_125 } else { &BUTTONS_100 };
    let on = |v: f64| (v - percent).abs() < 0.05;
    let next = table
        .iter()
        .filter(|(way, _)| *way == up)
        .find_map(|(_, seq)| seq.iter().position(|v| on(*v)).and_then(|i| seq.get(i + 1)).copied())
        .or_else(|| {
            // The ladder of the provisional rule: the first sequence of this way and the first of the other, as one list.
            let values = table
                .iter()
                .filter(|(way, _)| *way == up)
                .take(1)
                .chain(table.iter().filter(|(way, _)| *way != up).take(1))
                .flat_map(|(_, s)| s.iter().copied());
            if up { values.filter(|v| *v > percent + 0.05).reduce(f64::min) } else { values.filter(|v| *v < percent - 0.05).reduce(f64::max) }
        });
    next.map_or(zoom, |v| (v / 100.0).clamp(BAR_MIN, BAR_MAX))
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/canvas/view/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../kani-tests/crates/ui-egui/src/canvas/view/kani_proofs.rs"]
mod kani_proofs;
