//! The law of the `model_open` target, which the engine's tests include (`integration-tests/crates/engine/it/io/formats/bpmnfile/bpmn_fuzzed.rs`): the first bytes of a file called as a BPMN model is, which say how much of it may be
//! read, and the same bytes opened as a model. No file is read.

use diacraft_engine::bpmnfile;
use diacraft_engine::import::{file_limit, probe_length};

const NAME: &str = "model.bpmn";

/// The law over `input`: a first byte says how large the file claims to be, in MiB, and whether the rest is the whole file or what stands in a process.
pub fn model_open(input: &[u8]) {
    let Some((first, rest)) = input.split_first() else { return };
    probe(u64::from(*first) << 20, rest);
    if first.is_multiple_of(2) {
        open(rest);
    } else {
        let before = br#"<definitions xmlns="http://www.omg.org/spec/BPMN/20100524/MODEL"><process id="p">"#;
        open(&[before, rest, b"</process></definitions>"].concat());
    }
}

/// However the file starts, it may hold at least what its reader takes, and the look at it is short.
fn probe(size: u64, start: &[u8]) {
    let Some(most) = file_limit(NAME, b"") else { panic!("a model's name tells its reader") };
    let length = probe_length(NAME, size);
    assert!(length <= 64 * 1024 && (length == 0) == (size <= most));
    let head = start.get(..length).unwrap_or(start);
    assert!(file_limit(NAME, head).is_none_or(|limit| limit >= most));
}

/// The file is refused in words, or is a drawing whose every connector is glued to shapes it holds.
fn open(bytes: &[u8]) {
    match bpmnfile::read_unattended(bytes, NAME) {
        Ok(Some((doc, imported))) => {
            assert!(doc.validate().is_ok(), "a drawing that breaks the model");
            for page in doc.pages.iter() {
                let ids: std::collections::HashSet<u32> = page.shapes.iter().map(|shape| shape.id).collect();
                assert_eq!(ids.len(), page.shapes.len(), "two shapes of one id");
                assert!(
                    page.connects.iter().all(|glue| ids.contains(&glue.from_sheet) && ids.contains(&glue.to_sheet)),
                    "glue to a shape that is not there"
                );
            }
            assert!(diacraft_engine::import::what_changed(&imported).iter().all(|said| !said.is_empty()));
        }
        Ok(None) => assert!(bytes.starts_with(b"PK"), "a model's name and no package"),
        Err(words) => assert!(!words.is_empty() && words.chars().count() <= 500, "{words}"),
    }
}
