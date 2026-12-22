//! **The one difference every Save As makes**, edited or not: the time of the save (`docs/commands/file.md`),
//! which is `modified` of `docProps/core.xml` in a VSDX package and `dc:date` of `meta.xml` in an OpenDocument one. A round trip is made of Save As,
//! so its line tells that difference by name as expected and does not count it; every other difference counts. `compare --content` of two files
//! leaves out the same difference and no other: a second Save As of a file never has the content of the first but for its time, and the smoke test of
//! a download compares two. It is oriented as the trip is: the second file is the one a Save As wrote, so a time that the second file lacks is
//! counted.
//!
//! A difference is the time of the save only when it is that element or its text, and the file that was written holds a time there: a time taken out, or an attribute of the
//! element changed, is counted.

use diacraft_container::canon::{ContentDiff, Difference, Found};
use diacraft_container::xml::{self, El, Node};
use serde_json::{Value, json};

use super::native::{Format, part_word};

/// What the lines call the difference.
const WHAT: &str = "save_time";

/// Splits `diff`, the content check of a file and the one a Save As wrote of it, `written`: what is left to count, and the time of the save.
pub(super) fn split(format: Format, diff: ContentDiff, written: &[u8]) -> (ContentDiff, Vec<Difference>) {
    let fields = written_fields(format, written);
    let (expected, shown): (Vec<_>, Vec<_>) = diff.shown.into_iter().partition(|d| is_the_time(format, d, fields.as_deref()));
    let count = diff.count.saturating_sub(expected.len() as u64);
    (ContentDiff { shown, count }, expected)
}

/// The expected differences as a line tells them: by name, and by part, path and kind as every difference is told.
pub(super) fn told(format: Format, expected: &[Difference]) -> Value {
    expected.iter().map(|d| json!({ "what": WHAT, "part": part_word(format, &d.part), "path": d.path, "found": d.found.word() })).collect()
}

/// Whether `difference` is the time of the save. `fields` are the names of the properties of the written file, `None` when it holds no time of a save.
fn is_the_time(format: Format, difference: &Difference, fields: Option<&[String]>) -> bool {
    let Some(fields) = fields else { return false };
    match format {
        Format::Vsdx => difference.part == "/docProps/core.xml" && element_or_text(difference, "/coreProperties[0]/modified["),
        // A package that had no `meta.xml` gains one: the time is all it says only when it holds the writer's name and the time and nothing else. A flat drawing compared with the
        // package written of it is told as one document, and one with no `office:meta` differs in the whole element.
        Format::Odg => {
            let only_the_time = || fields.iter().all(|f| f == "generator" || f == "date");
            match difference.part.as_str() {
                "meta.xml" => {
                    element_or_text(difference, "/document-meta[0]/meta[0]/date[") || (difference.found == Found::ExtraPart && only_the_time())
                }
                "office:document" => {
                    element_or_text(difference, "/document[0]/meta[0]/date[")
                        || (difference.path == "/document[0]/meta[0]" && difference.found == Found::Element && only_the_time())
                }
                _ => false,
            }
        }
    }
}

/// Whether the difference is the element `start` opens (`…/name[`) put in, or its text changed.
fn element_or_text(difference: &Difference, start: &str) -> bool {
    let Some((index, tail)) = difference.path.strip_prefix(start).and_then(|rest| rest.split_once(']')) else { return false };
    !index.is_empty()
        && index.bytes().all(|b| b.is_ascii_digit())
        && match difference.found {
            Found::Element => tail.is_empty(),
            Found::Text => tail == "/#text[0]",
            _ => false,
        }
}

/// The names of the properties `written` states, when one of them is its time of save with a text: `None` when it holds none, or cannot be read.
fn written_fields(format: Format, written: &[u8]) -> Option<Vec<String>> {
    let (part, time) = match format {
        Format::Vsdx => {
            (diacraft_opc::Package::read(written, &diacraft_opc::Limits::default()).ok()?.part("/docProps/core.xml")?.to_vec(), "modified")
        }
        Format::Odg => (diacraft_odg::package::Package::read(written, &diacraft_odg::Limits::default()).ok()?.part("meta.xml")?.to_vec(), "date"),
    };
    let root = xml::parse(&part).ok()?;
    let holder = match format {
        Format::Vsdx => &root,
        Format::Odg => elements(&root).find(|e| e.local() == "meta")?,
    };
    let timed = |e: &El| e.local() == time && e.children.iter().any(|n| matches!(n, Node::Text(t) if !t.trim().is_empty()));
    elements(holder).any(timed).then(|| elements(holder).map(|e| e.local().to_owned()).collect())
}

fn elements(el: &El) -> impl Iterator<Item = &El> {
    el.children.iter().filter_map(|n| match n {
        Node::El(e) => Some(e),
        _ => None,
    })
}

#[cfg(test)]
#[path = "../../../../unit-tests/apps/diacraft-cli/src/roundtrip/save_time/tests.rs"]
mod tests;
