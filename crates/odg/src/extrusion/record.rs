//! **The record of an extrusion made from inherited values**: the fingerprint of each part over the attributes written, and the bevel heights that are in the depth.

use crate::ext::fingerprint::Fp;
use crate::extrusion::MOST;
use crate::extrusion::Name;
use crate::extrusion::PARTS;
use crate::extrusion::Part;
use crate::extrusion::decimal;
use crate::extrusion::fingerprint;
use crate::extrusion::plain_number;

/// The most bytes a record's text may hold: six fingerprints and one number.
pub(crate) const MOST_RECORD_BYTES: usize = 160;

/// **The record of an extrusion made from inherited values**: the fingerprint of each part over the attributes written, and the bevel heights that are in the depth. Its text is `1`, the
/// six fingerprints in the order of [`PARTS`] and the heights in points.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Record {
    parts: [Fp; 6],
    /// In inches.
    pub heights: f64,
}

impl Record {
    /// The record of an element whose attributes are as `value` gives them, made from a sheet whose bevel heights are `heights` inches.
    pub(crate) fn of(value: impl Fn(Name) -> Option<String>, heights: f64) -> Record {
        Record { parts: PARTS.map(|part| fingerprint(part.names(), &value)), heights }
    }

    pub(crate) fn text(&self) -> String {
        format!("1 {} {}", self.parts.map(Fp::text).join(" "), decimal((self.heights * 72.0).clamp(0.0, MOST), 4))
    }

    /// The record `text` holds; `None` for one that is not this build's.
    pub(crate) fn parse(text: &str) -> Option<Record> {
        if text.len() > MOST_RECORD_BYTES {
            return None;
        }
        let mut words = text.split_ascii_whitespace();
        if words.next()? != "1" {
            return None;
        }
        let mut parts = [Fp::parse("0000000000000000")?; 6];
        for part in &mut parts {
            *part = Fp::parse(words.next()?)?;
        }
        let heights = plain_number(words.next()?)?.clamp(0.0, MOST) / 72.0;
        words.next().is_none().then_some(Record { parts, heights })
    }

    /// Whether the part's attributes, as `value` gives them, are the ones the record was made over.
    pub(crate) fn matches(&self, part: Part, value: impl Fn(Name) -> Option<String>) -> bool {
        self.parts.get(part.at()) == Some(&fingerprint(part.names(), value))
    }
}
