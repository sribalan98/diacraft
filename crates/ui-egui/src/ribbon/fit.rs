//! Fitting a tab's groups into the width of the window: groups give up size before any is clipped.
//!
//! A group has three sizes (a group's layout depends on the window's width): as designed
//! ([`Level::Full`]), with its controls reduced to small icon buttons ([`Level::Compact`]), and folded into one button that
//! opens the whole group ([`Level::Folded`]). [`plan`] picks a size for each group so that the row fits: groups shrink from
//! the right, first all to compact, then all to folded, stopping as soon as the row fits, and whatever room is then left is
//! given back from the left.
//!
//! The plan is the one the sibling craft apps' ribbons use (`docs/provenance.md`); the widths here are measured from the
//! layout each frame and are not remembered from earlier frames.

mod level;
mod widths;

pub use level::Level;
pub use widths::Widths;

/// The size of each group so that the groups fit in `avail` points, if they can.
pub fn plan(groups: &[Widths], avail: f32) -> Vec<Level> {
    let mut levels = vec![Level::Full; groups.len()];
    let mut total: f32 = groups.iter().map(|g| g.full).sum();
    for target in [Level::Compact, Level::Folded] {
        for i in (0..groups.len()).rev() {
            if total <= avail {
                break;
            }
            let (Some(g), Some(level)) = (groups.get(i), levels.get_mut(i)) else { continue };
            if *level >= target {
                continue;
            }
            total += g.at(target) - g.at(*level);
            *level = target;
        }
    }
    // Folding a wide group can leave room that the groups shrunk before it no longer need; and a group that gains nothing
    // by being smaller should not be: give back whatever still fits, from the left.
    for (g, level) in groups.iter().zip(levels.iter_mut()) {
        while let Some(larger) = level.larger() {
            let next = total + g.at(larger) - g.at(*level);
            if !next.is_finite() || next > avail {
                break;
            }
            total = next;
            *level = larger;
        }
    }
    levels
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/ribbon/fit/tests.rs"]
mod tests;
