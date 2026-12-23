//! A gradient of DiaCraft's own: the layout as `FillGradientDir` says it (0 linear, 1 to 7 radial, 8 to 12 rectangular), the angle as `draw:angle` says it (in tenths of a degree, 0 to 3599: counterclockwise from a start at the top, and 0 for a layout that has none), and its stops, from the one at position 0 on, in position order.

use crate::write::styling::fx::LOEXT_URI;
use crate::write::styling::fx::MOST_STOPS;
use crate::write::styling::fx::SEP;
use crate::write::styling::fx::Stop;
use crate::write::styling::fx::hex6;
use diacraft_sort::SharedSort as _;

/// The prefix of DiaCraft's own gradient names.
pub(crate) const GRADIENT_PREFIX: &str = diacraft_doc::OWN_GRADIENT_PREFIX;

/// A gradient of DiaCraft's own: the layout as `FillGradientDir` says it (0 linear, 1 to 7 radial, 8 to 12 rectangular), the angle as `draw:angle` says it (in tenths of a degree, 0 to
/// 3599: counterclockwise from a start at the top, and 0 for a layout that has none), and its stops, from the one at position 0 on, in position order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) struct GradientKey {
    pub dir: u8,
    pub angle: u16,
    pub n: u8,
    pub stops: [Stop; MOST_STOPS],
}

impl GradientKey {
    /// The layout's name in `draw:style`, and where its centre is (`draw:cx`, `draw:cy`, percentages, from the top left): the origins. `None` for a layout ODF has no form for
    /// (13, along the shape's path).
    pub(crate) fn layout(self) -> Option<(&'static str, Option<(u8, u8)>)> {
        Some(match self.dir {
            0 => ("linear", None),
            1 => ("radial", Some((100, 100))),
            2 => ("radial", Some((0, 100))),
            3 => ("radial", Some((50, 50))),
            4 => ("radial", Some((50, 100))),
            5 => ("radial", Some((50, 0))),
            6 => ("radial", Some((100, 0))),
            7 => ("radial", Some((0, 0))),
            8 => ("rectangular", Some((100, 100))),
            9 => ("rectangular", Some((0, 100))),
            // 10 and 13: the path gradient follows the shape's outline inward, which ODF has no form for; the rectangular one from the centre is the own fallback.
            10 | 13 => ("rectangular", Some((50, 50))),
            11 => ("rectangular", Some((100, 0))),
            12 => ("rectangular", Some((0, 0))),
            _ => return None,
        })
    }

    /// How much sooner than DiaCraft's own the file's gradient reaches its last colour, in a layout that has a centre (measured: LibreOffice 26.8.2.2 ends a radial or a rectangular gradient
    /// at **half** the distance from a corner to the far corner, where DiaCraft's reaches it at the far corner). On a square, from a corner it is 2, from the middle of an edge
    /// the root of 5/4 over the root of 1/2, and from the centre 1. The stops are put at that many times their places, so that the part of the gradient the file draws is DiaCraft's.
    pub(crate) fn lo_scale(self) -> f64 {
        lo_scale_of(self.dir)
    }

    /// The stops in use, in position order.
    fn used(&self) -> &[Stop] {
        self.stops.get(..usize::from(self.n)).unwrap_or(&[])
    }

    /// The name of the definition (`draw:name`): the prefix, the layout, the angle, and each stop as its colour, `p` and its place.
    pub(crate) fn name(&self) -> String {
        let mut name = format!("{GRADIENT_PREFIX}{}{SEP}{}", self.dir, self.angle);
        for s in self.used() {
            name.push_str(&format!("{SEP}{}p{}", hex6(s.rgb), s.pos));
        }
        name
    }

    /// The display name: spaces for the separators, which LibreOffice builds the name from again.
    pub(crate) fn display_name(&self) -> String {
        self.name().replace(SEP, " ")
    }

    /// The gradient a name spells: the canonical form only (the name made again from the key is the name given), within [`MOST_STOPS`], two stops at least, rising places.
    pub(crate) fn of_name(name: &str) -> Option<GradientKey> {
        let rest = name.strip_prefix(GRADIENT_PREFIX)?;
        let mut parts = rest.split(SEP);
        let (dir, angle) = (parts.next()?, parts.next()?);
        (dir.len() <= 2 && angle.len() <= 4).then_some(())?;
        let (dir, angle): (u8, u16) = (dir.parse().ok()?, angle.parse().ok()?);
        let mut stops = [Stop::default(); MOST_STOPS];
        let mut n = 0usize;
        for part in parts {
            let (colour, pos) = part.split_once('p')?;
            (pos.len() <= 4).then_some(())?;
            let slot = stops.get_mut(n)?;
            // The length first: a name of a file may be as long as the file, and a hex number of that many digits is read to its end.
            (colour.len() == 6).then_some(())?;
            *slot = Stop { rgb: u32::from_str_radix(colour, 16).ok()?, pos: pos.parse().ok()? };
            n += 1;
        }
        let key = GradientKey { dir, angle, n: u8::try_from(n).ok()?, stops };
        (n >= 2 && key.valid() && key.name() == name).then_some(key)
    }

    /// Whether the key is a gradient this module writes: a layout ODF has a form for, an angle in range (and none for a layout that has no angle), places that rise from 0 to 1000.
    pub(super) fn valid(&self) -> bool {
        let n = usize::from(self.n);
        self.layout().is_some()
            && (2..=MOST_STOPS).contains(&n)
            && self.angle < 3600
            && (self.dir == 0 || self.angle == 0)
            && self.dir <= 13
            && self.used().iter().all(|s| s.pos <= 1000 && s.rgb <= 0x00ff_ffff)
            && self.used().windows(2).all(|w| w[0].pos <= w[1].pos)
    }

    /// The colour DiaCraft's ramp has at the place `at` (thousandths of the way along): the stops' colours blended straight, the first before the first stop and the last after
    /// the last.
    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a blended channel is rounded and clamped to 0 to 255")]
    fn colour_at(&self, at: f64) -> u32 {
        let used = self.used();
        let (Some(first), Some(last)) = (used.first(), used.last()) else { return 0 };
        if at <= f64::from(first.pos) {
            return first.rgb;
        }
        for pair in used.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            if at <= f64::from(b.pos) {
                let span = f64::from(b.pos) - f64::from(a.pos);
                let share = if span > 0.0 { (at - f64::from(a.pos)) / span } else { 1.0 };
                let channel = |shift: u32| {
                    let (x, y) = (f64::from((a.rgb >> shift) & 255), f64::from((b.rgb >> shift) & 255));
                    ((x + (y - x) * share).round().clamp(0.0, 255.0)) as u32
                };
                return (channel(16) << 16) | (channel(8) << 8) | channel(0);
            }
        }
        last.rgb
    }

    /// The stops as the file's gradient has them, by the place along the file's own ramp (thousandths, rising): for a layout with no centre the stops themselves; for one with a centre
    /// each stop at [`GradientKey::lo_scale`] times its place, those past the end left out and the colour DiaCraft has where the file's ramp ends put there.
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "the scaled stop place is filtered at most 1000 and clamped to 0 to 1000"
    )]
    fn ramp(&self) -> Vec<(u32, u32)> {
        let used = self.used();
        let k = self.layout().and_then(|(_, centre)| centre).map_or(1.0, |_| self.lo_scale());
        if k == 1.0 {
            return used.iter().map(|s| (u32::from(s.pos), s.rgb)).collect();
        }
        let mut ramp: Vec<(u32, u32)> = used
            .iter()
            .filter(|s| f64::from(s.pos) * k <= 1000.0)
            .map(|s| ((f64::from(s.pos) * k).round().clamp(0.0, 1000.0) as u32, s.rgb))
            .collect();
        if ramp.last().is_none_or(|(at, _)| *at < 1000) {
            ramp.push((1000, self.colour_at(1000.0 / k)));
        }
        ramp
    }

    /// The element as it is written in `office:styles`, under the prefixes `draw` and `svg`: the two colours and the layout for a program that knows no more, and the stops where there are
    /// more than two or they are not at 0 and 1 (`loext:gradient-stop`, the form LibreOffice reads: offsets run from the start, and in a layout that has a centre from the outer edge in).
    pub(crate) fn element(&self, draw: &str, svg: &str, declare: &str) -> String {
        let Some((style, centre)) = self.layout() else { return String::new() };
        let ramp = self.ramp();
        let (Some(first), Some(last)) = (ramp.first().copied(), ramp.last().copied()) else { return String::new() };
        // A linear gradient runs from the first stop to the last; one with a centre has its start at the outer edge, which is the last stop, and its end at the centre.
        let (start, end) = if centre.is_none() { (first.1, last.1) } else { (last.1, first.1) };
        let mut open = format!(
            "<{draw}:gradient{declare} {draw}:name=\"{name}\" {draw}:display-name=\"{display}\" {draw}:style=\"{style}\"",
            name = self.name(),
            display = self.display_name(),
        );
        if let Some((cx, cy)) = centre {
            open.push_str(&format!(" {draw}:cx=\"{cx}%\" {draw}:cy=\"{cy}%\""));
        }
        open.push_str(&format!(
            " {draw}:start-color=\"#{}\" {draw}:end-color=\"#{}\" {draw}:start-intensity=\"100%\" {draw}:end-intensity=\"100%\" {draw}:angle=\"{}deg\" {draw}:border=\"0%\"",
            hex6(start),
            hex6(end),
            tenths_text(u32::from(self.angle)),
        ));
        if ramp.len() == 2 && first.0 == 0 && last.0 == 1000 {
            open.push_str("/>");
            return open;
        }
        // The stops in the order of their offsets: from the start, which is the last of the ramp for a layout with a centre.
        let mut offsets: Vec<(u32, u32)> = ramp.iter().map(|(at, rgb)| (if centre.is_none() { *at } else { 1000 - *at }, *rgb)).collect();
        offsets.shared_sort_by_key(|(offset, _)| *offset);
        // The declaration of the extension goes on the element, whatever the root binds.
        let mut text = open.replacen(&format!("<{draw}:gradient"), &format!("<{draw}:gradient xmlns:loext=\"{LOEXT_URI}\""), 1);
        text.push('>');
        for (offset, rgb) in offsets {
            text.push_str(&format!(
                "<loext:gradient-stop {svg}:offset=\"{}\" loext:color-type=\"rgb\" loext:color-value=\"#{}\"/>",
                thousandths_text(offset),
                hex6(rgb)
            ));
        }
        text.push_str(&format!("</{draw}:gradient>"));
        text
    }
}

/// [`GradientKey::lo_scale`] of the layout `dir` (`FillGradientDir`): 2 from a corner, the root of 5/4 over the root of 1/2 from the middle of an edge, and 1 from the centre and for the layouts
/// with no centre. The reader divides a file's places by the same number (`read/styling/gradient.rs`), so that a gradient it reads is the one this module would write.
pub(crate) fn lo_scale_of(dir: u8) -> f64 {
    match dir {
        1 | 2 | 6 | 7 | 8 | 9 | 11 | 12 => 2.0,
        4 | 5 => 1.581_138_83,
        _ => 1.0,
    }
}

/// A number of thousandths as the shortest decimal (`250` is `0.25`, `1000` is `1`).
fn thousandths_text(n: u32) -> String {
    let (int, frac) = (n / 1000, n % 1000);
    if frac == 0 {
        return int.to_string();
    }
    let mut text = format!("{int}.{frac:03}");
    while text.ends_with('0') {
        text.pop();
    }
    text
}

/// A number of tenths as the shortest decimal (`905` is `90.5`, `900` is `90`).
fn tenths_text(n: u32) -> String {
    let (int, frac) = (n / 10, n % 10);
    if frac == 0 { int.to_string() } else { format!("{int}.{frac}") }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/write/styling/fx/gradient_key/tests.rs"]
mod tests;
