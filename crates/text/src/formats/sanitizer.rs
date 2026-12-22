//! Tracks whether any number had to be replaced.

use crate::limits::MAX_LENGTH;

/// Tracks whether any number had to be replaced.
#[derive(Debug, Default)]
pub(crate) struct Sanitizer {
    pub bad: bool,
}

impl Sanitizer {
    /// A length in inches: finite and no more than [`MAX_LENGTH`] either way, else `default`.
    pub fn len(&mut self, v: f64, default: f64) -> f64 {
        if v.is_finite() && v.abs() <= MAX_LENGTH {
            v
        } else {
            self.bad = true;
            default
        }
    }

    /// A share or a scale: finite and no more than a million either way, else `default`.
    pub fn share(&mut self, v: f64, default: f64) -> f64 {
        if v.is_finite() && v.abs() <= 1.0e6 {
            v
        } else {
            self.bad = true;
            default
        }
    }
}
