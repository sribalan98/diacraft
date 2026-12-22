//! Why a picture was refused: a cap of it would pass.

use std::fmt;

use crate::limits::{self, MAX_INCHES};

/// Why a picture was refused: a cap of it would pass. [`Refusal::words`] are the spec's.
#[derive(Clone, Debug, PartialEq)]
pub enum Refusal {
    /// The file would pass this many bytes.
    Bytes(usize),
    Records,
    Points,
    Saves,
    Clips,
    ClipPoints,
    /// More clips in force at once than a Dual file holds ([`limits::MAX_DUAL_CLIPS`]).
    DualSaves,
    /// More points of the clips in force than a Dual file holds ([`limits::MAX_DUAL_CLIP_POINTS`]).
    DualClipPoints,
    /// The reader of the file would spend more than its caps on it (`limits::READER_POINTS`, `limits::READER_WORK`).
    Reader,
    PictureSide,
    PicturePixels,
    /// The area's width and height in inches.
    Area(f64, f64),
}

impl Refusal {
    /// The words.
    pub fn words(&self) -> String {
        match self {
            Refusal::Bytes(cap) => format!("the EMF picture would pass {cap} bytes"),
            Refusal::Records => format!("the EMF picture would hold more than {} records", grouped(u64::from(limits::MAX_RECORDS))),
            Refusal::Points => format!("the EMF picture would hold more than {} points", grouped(limits::MAX_POINTS)),
            Refusal::Saves => format!("the EMF picture would nest more than {} clips", limits::MAX_SAVES),
            Refusal::Clips => format!("the EMF picture would hold more than {} clips", grouped(limits::MAX_CLIPS)),
            Refusal::ClipPoints => format!("a clip of the EMF picture would hold more than {} points", grouped(limits::MAX_CLIP_POINTS)),
            Refusal::DualSaves => format!("the EMF picture would nest more than {} clips", limits::MAX_DUAL_CLIPS),
            Refusal::DualClipPoints => format!("a clip of the EMF picture would hold more than {} points", grouped(limits::MAX_DUAL_CLIP_POINTS)),
            Refusal::Reader => format!(
                "the EMF picture would take a reader more than {} points or {} units of work",
                grouped(limits::READER_POINTS),
                grouped(limits::READER_WORK)
            ),
            Refusal::PictureSide => "a picture in the copy is too large for an EMF".to_owned(),
            Refusal::PicturePixels => "the pictures in the copy are too large for an EMF".to_owned(),
            Refusal::Area(w, h) => format!("{} by {} inches are past the {MAX_INCHES} of an EMF picture", inches(*w), inches(*h)),
        }
    }
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.words())
    }
}

/// `n` with a comma between each three digits, as the spec writes its caps.
fn grouped(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// Inches with at most two decimals and no trailing zeros.
fn inches(v: f64) -> String {
    let s = format!("{v:.2}");
    let s = s.trim_end_matches('0').trim_end_matches('.');
    s.to_owned()
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/emf/src/refusal/tests.rs"]
mod tests;
