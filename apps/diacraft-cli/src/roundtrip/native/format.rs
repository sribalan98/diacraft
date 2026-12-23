//! The two foreign formats a file can visit from, and the two the content check has lists for.

use std::path::Path;

use diacraft_container::canon::ContentDiff;
use diacraft_engine::file::{package_file_cap, read_file};
use diacraft_opc::CONTENT_TYPES_ITEM;
use diacraft_vsdx::{Limits, part_label};
use serde_json::json;

use crate::args::CompareArgs;
use crate::{Failure, write_line};

use super::{content_of_a_trip, format_of, line, sha256_hex};

/// The two foreign formats a file can visit from, and the two the content check has lists for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::roundtrip) enum Format {
    /// A VSDX package (any of the six types), and what is not another format: a file that is nothing is refused by the reader, in its own words.
    Vsdx,
    /// An OpenDocument drawing: a package or a flat file.
    Odg,
}

impl Format {
    pub(super) fn word(self) -> &'static str {
        match self {
            Format::Vsdx => "vsdx",
            Format::Odg => "odg",
        }
    }
}

/// A part's name for a line that a person who must not see the file reads: the format's package structure by its name, and any other part by its role.
pub(in crate::roundtrip) fn part_word(format: Format, name: &str) -> String {
    match format {
        Format::Vsdx if name == CONTENT_TYPES_ITEM => name.to_owned(),
        Format::Vsdx => part_label("a part", name).to_string(),
        Format::Odg => diacraft_odg::part_label(name).to_owned(),
    }
}

/// The content check on two files of `format`, as the format's crate makes it: the diff, or the class of the refusal.
pub(super) fn check(format: Format, a: &[u8], b: &[u8]) -> Result<ContentDiff, &'static str> {
    match format {
        Format::Vsdx => diacraft_vsdx::compare_content(a, b, &Limits::default()).map_err(|e| e.class()),
        Format::Odg => diacraft_odg::compare_content(a, b, &diacraft_odg::Limits::default()).map_err(|e| e.class()),
    }
}

/// `compare --content FIRST SECOND`: the content check on two files of one format.
pub fn compare_content(args: &CompareArgs) -> Result<(), Failure> {
    let cap = package_file_cap(&Limits::default());
    let from_disk = |path: &str| read_file(Path::new(path), cap).map_err(|e| Failure::Message(format!("cannot read the file: {e}")));
    let (first, second) = (from_disk(&args.first)?, from_disk(&args.second)?);
    let (a, b) = (format_of(Path::new(&args.first), &first), format_of(Path::new(&args.second), &second));
    let format = match (a, b) {
        (Some(a), Some(b)) if a == b => a,
        (Some(a), Some(b)) => {
            return Err(Failure::Message(format!(
                "the two files are of different formats ({} and {}): the content check compares two files of one format",
                a.word(),
                b.word()
            )));
        }
        _ => {
            return Err(Failure::Message(
                "a .diacraft file has no content check of its own: compare the files it came from, or the files a trip through .diacraft wrote"
                    .to_owned(),
            ));
        }
    };
    let first_sha256 = sha256_hex(&first);
    let second_sha256 = sha256_hex(&second);
    let report = json!({
        "format": format.word(),
        "first": { "sha256": first_sha256, "bytes": first.len() },
        "second": { "sha256": second_sha256, "bytes": second.len() },
        "content": content_of_a_trip(format, &first, &second),
    });
    write_line(&line(&report)?)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/apps/diacraft-cli/src/roundtrip/native/format/tests.rs"]
mod tests;
