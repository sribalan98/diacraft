//! The isometric angles of a drawing: the list of degrees the option Isometric angle lines draws its extension lines at.
//!
//! At most ten numbers of degrees, apart by commas in the dialog's box and one `SnapAngle` each in a file. An angle is counterclockwise from level, from -360 to 360, and is
//! held to a millionth of a degree, so that the settings of a drawing compare and copy as whole numbers do.

mod not_angles;

pub use not_angles::NotAngles;

use std::sync::Arc;

/// The most angles a drawing lists.
pub const MAX_ANGLES: usize = 10;

/// The largest angle, either way round.
const ANGLE_LIMIT: f64 = 360.0;

/// How many steps a degree has.
const STEPS: f64 = 1.0e6;

/// The isometric angles, in the order they were given.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Angles {
    /// Millionths of a degree; the places past the first empty one are empty.
    held: [Option<i32>; MAX_ANGLES],
}

impl Angles {
    /// The angles `degrees` lists.
    pub fn new(degrees: &[f64]) -> Result<Angles, NotAngles> {
        if degrees.len() > MAX_ANGLES {
            return Err(NotAngles::TooMany(degrees.len()));
        }
        let mut angles = Angles::default();
        for (i, (slot, angle)) in angles.held.iter_mut().zip(degrees).enumerate() {
            *slot = Some(steps_of(*angle).ok_or_else(|| NotAngles::NotOne { place: i + 1, given: crate::error::shown(&angle.to_string()) })?);
        }
        Ok(angles)
    }

    /// The angles a text lists, apart by commas, as the dialog's box takes them: a text of blanks lists none.
    pub fn parse(text: &str) -> Result<Angles, NotAngles> {
        if text.trim().is_empty() {
            return Ok(Angles::default());
        }
        let entries = text.split(',').count();
        if entries > MAX_ANGLES {
            return Err(NotAngles::TooMany(entries));
        }
        let mut degrees = Vec::with_capacity(entries);
        for (i, entry) in text.split(',').map(str::trim).enumerate() {
            match entry.parse::<f64>().ok().filter(|d| steps_of(*d).is_some()) {
                Some(angle) => degrees.push(angle),
                None => return Err(NotAngles::NotOne { place: i + 1, given: crate::error::shown(entry) }),
            }
        }
        Angles::new(&degrees)
    }

    /// The angles of a file's list (the text of each `SnapAngle`): the first ten that are numbers within the limit. An entry that is none is not read, as an option whose word
    /// is text is not.
    pub(super) fn of_words(words: &[Arc<str>]) -> Angles {
        let mut angles = Angles::default();
        let read = words.iter().filter_map(|w| w.trim().parse::<f64>().ok().and_then(steps_of));
        for (slot, steps) in angles.held.iter_mut().zip(read) {
            *slot = Some(steps);
        }
        angles
    }

    /// The angles in degrees, in order.
    pub fn degrees(&self) -> impl Iterator<Item = f64> + '_ {
        self.held.iter().map_while(|steps| steps.map(|s| f64::from(s) / STEPS))
    }

    /// The directions of the lines the angles give, in degrees from 0 to under 180, in order: two angles that are half a turn apart are one line.
    #[expect(clippy::cast_possible_truncation, reason = "half a turn is 180 * STEPS = 180 million, inside i32")]
    pub fn lines(&self) -> Vec<f64> {
        let half = (180.0 * STEPS) as i32;
        let mut lines: Vec<i32> = Vec::with_capacity(MAX_ANGLES);
        for line in self.held.iter().flatten().map(|steps| steps.rem_euclid(half)) {
            if !lines.contains(&line) {
                lines.push(line);
            }
        }
        lines.into_iter().map(|steps| f64::from(steps) / STEPS).collect()
    }

    /// The angles as a file lists them.
    pub fn words(&self) -> Vec<Arc<str>> {
        self.degrees().map(|d| Arc::from(d.to_string())).collect()
    }

    /// The angles as the dialog's box shows them: "30, 60, 90".
    pub fn text(&self) -> String {
        self.degrees().map(|d| d.to_string()).collect::<Vec<_>>().join(", ")
    }

    /// Whether the list holds no angle.
    pub fn is_empty(&self) -> bool {
        self.held.first().is_none_or(Option::is_none)
    }
}

/// The steps of an angle of `degrees`; `None` for one that is no number within the limit.
#[expect(clippy::cast_possible_truncation, reason = "ANGLE_LIMIT * STEPS is 3.6e8, inside i32")]
fn steps_of(degrees: f64) -> Option<i32> {
    // Within the limit the product is at most 3.6E8, which an `i32` holds.
    (degrees.abs() <= ANGLE_LIMIT).then(|| (degrees * STEPS).round() as i32)
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/engine/src/snap/angles/tests.rs"]
mod tests;
