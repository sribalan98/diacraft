//! `cargo fuzz run vsdx_roundtrip`: read, then splice-save unedited, then read again.
//!
//! The package is a recipe ([`inputs::input`]) or, for a first byte that is 3 modulo 8, a plan of `vsdx_carry` ([`Plan`]) on the rest; a package that
//! is refused is left. A package that reads is saved in up to four ways, each a function that says what it holds: unedited into the file
//! ([`unedited`]), from the model alone ([`from_the_model`]), into the file with DiaCraft's data changed ([`data_changed`]), and after a sheet edit
//! ([`sheet_edited`]). A first byte that is 5 modulo 8 writes a model a program made instead ([`written_model`]). A refusal is in words and is never
//! the writer's own check failing.
#![no_main]

use std::sync::Arc;

use diacraft_doc::Document;
use diacraft_vsdx::{Limits, OriginalBytes, ReadReport, WriteError, WriteOptions, read, write_with};
use diacraft_vsdx_fuzz::plan::{ModelPlan, Plan};
use diacraft_vsdx_fuzz::{checks, inputs};
use libfuzzer_sys::fuzz_target;

const NOW: i64 = 1_700_000_000;

/// A refusal of the writer is in words, and is not a package that the writer made and could not read.
fn refusal_in_words(e: &WriteError) {
    assert!(checks::in_words(&e.to_string()), "a refusal that is not in words: {e:?}");
    assert!(!matches!(e, WriteError::SelfCheck(_) | WriteError::Mismatch(_)), "a save of a model that read: {e:?}");
}

/// Where two models differ, as the text of each around the first difference of their debug forms (for the message of a failed comparison).
fn first_difference(was: &Document, now: &Document) -> String {
    let (a, b) = (format!("{was:?}"), format!("{now:?}"));
    let at = a.bytes().zip(b.bytes()).position(|(x, y)| x != y).unwrap_or(0);
    let around = |text: &str| text.get(at.saturating_sub(160)..(at + 200).min(text.len())).unwrap_or_default().to_owned();
    format!("at {at}: the first read {:?}, the second {:?}", around(&a), around(&b))
}

/// Kind 1: a save into the file with no edit (`write_with` with the original bytes and the model as the baseline). It is a package that reads, **the
/// second read equals the first**, and the save wrote nothing but the name of the writer in the extended properties: no part is rewritten, added or
/// taken out (a part no edit touched is the original's, byte for byte), so **it never writes a part the first read refused**. The second read equals
/// the first but for what [`checks::after_a_save`] takes out.
fn unedited(bytes: &[u8], doc: &Document, report: &ReadReport) {
    let options = WriteOptions { now: Some(NOW), ..WriteOptions::default() };
    let original = OriginalBytes { bytes, baseline: Some(doc) };
    match write_with(doc, Some(&original), &options) {
        Ok(saved) => {
            // The save names itself as the writer in `docProps/app.xml` (`Application`), whether or not an edit was made: that part may be written, and no other.
            let stamp = |parts: &[String]| parts.iter().all(|p| p.eq_ignore_ascii_case("/docProps/app.xml"));
            assert!(
                stamp(&saved.rewritten) && stamp(&saved.added) && saved.removed.is_empty(),
                "an unedited save wrote: rewritten {:?}, added {:?}, removed {:?}",
                saved.rewritten,
                saved.added,
                saved.removed
            );
            let (again, second) = read(&saved.bytes, &Limits::default()).expect("a package the writer made reads");
            let (now, was) = (checks::after_a_save(&again), checks::after_a_save(doc));
            assert!(now == was, "the second read is not the first: {}", first_difference(&was, &now));
            assert_eq!(second.carry, report.carry, "the carrier judged the saved package otherwise");
            checks::same_parts_but(bytes, &saved.bytes, &[]);
            assert!(saved.warnings.iter().all(|w| checks::in_words(w)), "{:?}", saved.warnings);
        }
        Err(e) => refusal_in_words(&e),
    }
}

/// Kind 2: a save from the model alone, which a `.diacraft` file saved as a package gets. It is a package that reads, of the same bytes when written
/// twice, whose parts of the other format are the first read's (the same names, roles and bytes: a part the first read refused does not come back,
/// and one it kept is not lost), and that the judge refuses nothing of ([`checks::nothing_refused_in`]). **The parts and the judge's words are held
/// to the first read only when it took the solution part for DiaCraft's** (`carry.items` is more than none): a part it left unread for what its
/// relationships are (another relationship naming a part of DiaCraft's, a row that is not of the type, two rows of one `Id`) is written as the
/// package had it, and the model writer keeps the first of two rows of one `Id`, so the next read may take the part and read its items, which are the
/// file's own and are judged as any: not a part the first read refused, and none written that the package did not hold.
fn from_the_model(doc: &Document, report: &ReadReport) {
    let model = WriteOptions { now: Some(NOW), content_unchanged: true, ..WriteOptions::default() };
    match write_with(doc, None, &model) {
        Ok(saved) => {
            let (back, second) = read(&saved.bytes, &Limits::default()).expect("a package the model writer made reads");
            if report.carry.items > 0 {
                assert_eq!(checks::other_parts(&back), checks::other_parts(doc), "the parts of the other format are not the first read's");
                checks::nothing_refused_in(&second);
            }
            checks::carried_parts_are_sound(&saved.bytes, &back, &second);
            let again = write_with(doc, None, &model).expect("a model that was written is written again");
            assert!(again.bytes == saved.bytes, "one model, two writes, two packages");
        }
        Err(e) => refusal_in_words(&e),
    }
}

/// Kind 3: a save into the file of a model whose DiaCraft data changed: the document's own data is the edit, so the solution part is written again,
/// and the save never takes out a part that is not DiaCraft's ([`checks::kept_what_is_not_diacraft_s`]).
fn data_changed(bytes: &[u8], doc: &Document) {
    let options = WriteOptions { now: Some(NOW), ..WriteOptions::default() };
    let original = OriginalBytes { bytes, baseline: Some(doc) };
    let mut edited = doc.clone();
    edited.ext.make_mut().odf.mimetype = Some(Arc::from("application/x-fuzz"));
    match write_with(&edited, Some(&original), &options) {
        Ok(saved) => {
            let (back, second) = read(&saved.bytes, &Limits::default()).expect("a package the writer made reads");
            checks::kept_what_is_not_diacraft_s(bytes, &saved.bytes);
            checks::carried_parts_are_sound(&saved.bytes, &back, &second);
            assert!(saved.warnings.iter().all(|w| checks::in_words(w)), "{:?}", saved.warnings);
        }
        Err(e) => refusal_in_words(&e),
    }
}

/// Kind 4, for a first byte that is 5 modulo 8: a model that a program made (not a read), written as a package: the carrier's writer on parts a
/// drawing may hold that no package could (a name that reaches outside, one that differs only by case, a control character, a name at the cap and
/// past it), a macro project written as a type that allows none, a role the name does not say. The write is a package that reads, with the parts that
/// ride (a macro project not among them when the type allows none, a part whose name another has by case not twice), none of the carrier's words of
/// refusal in its read, and every part sound; or it is a refusal in words (a name no package can hold, a macro project the caller did not choose to
/// leave out).
fn written_model(plan: &ModelPlan) {
    let doc = plan.model();
    match write_with(&doc, None, &plan.options()) {
        Ok(saved) => {
            let (back, report) = read(&saved.bytes, &Limits::default()).expect("a package the model writer made reads");
            checks::nothing_refused_in(&report);
            checks::carried_parts_are_sound(&saved.bytes, &back, &report);
            assert_eq!(report.variant.map(|v| v.macro_enabled), Some(plan.allows_macros()), "the type of the package is the one asked for");
            assert_eq!(!saved.macros_dropped.is_empty(), !plan.allows_macros(), "the macro project is left out of a type that allows none, and said");
            if plan.has_frames() {
                // An object frame an `.odg` made may be written as an embedding: the parts that came back are parts that ride, and a part that did not is an embedding.
                checks::objects_lose_nothing(&doc, &back, plan.allows_macros());
            } else {
                assert_eq!(
                    checks::parts_read(&back),
                    checks::parts_that_ride(&doc, plan.allows_macros()),
                    "the parts that came back are not the parts that ride"
                );
            }
        }
        Err(e) => refusal_in_words(&e),
    }
}

/// Kind 5: a sheet edit, saved, and a second one saved after it. The last four bytes of the input say the edit.
fn sheet_edited(bytes: &[u8], doc: &Document, data: &[u8]) {
    let says = data.get(data.len().saturating_sub(4)..).unwrap_or_default();
    if let Err(why) = diacraft_vsdx_fuzz::edits::save_after_edit(bytes, doc, says) {
        panic!("{why}");
    }
}

fuzz_target!(|data: &[u8]| {
    if data.first().is_some_and(|first| first % 8 == 5) {
        return written_model(&ModelPlan::of(data.get(1..).unwrap_or_default()));
    }
    let bytes = match data.first() {
        Some(first) if first % 8 == 3 => match Plan::of(data.get(1..).unwrap_or_default()).package() {
            Some(bytes) => bytes,
            None => return,
        },
        _ => match inputs::input(data) {
            Some(input) => input.bytes,
            None => return,
        },
    };
    let Ok((doc, report)) = read(&bytes, &Limits::default()) else { return };
    // A save costs as much as ten reads, so an input takes kind 2 or kind 3 or both, by its length modulo 3: each is made on two inputs in three.
    // Kind 5 is made on two inputs in four (two saves).
    unedited(&bytes, &doc, &report);
    if data.len() % 3 != 1 {
        from_the_model(&doc, &report);
    }
    if !data.len().is_multiple_of(3) {
        data_changed(&bytes, &doc);
    }
    if data.len() % 4 >= 2 {
        sheet_edited(&bytes, &doc, data);
    }
});
