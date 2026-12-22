//! `cargo fuzz run vsdx_carry`: a valid package whose DiaCraft solution part, carried items, blob relationships and blob parts come from the fuzzer, read with the carrier.
//!
//! The bytes are a [`Plan`], read with `arbitrary`'s `Unstructured` and made on the seed that carries the data of the other format in every place it
//! rides. A read gives a document or a refusal, and never panics. A refusal and the warnings are in words, and none names an entry of the other
//! format (each hard entry name of the plan holds [`TOKEN`]). The judge's work stays under its budget, nothing outside `/diacraft/` is taken as a
//! blob, no macro part reaches a type that allows none (a stencil, a template or a drawing of a type without macros), and the names are ones an
//! `.odg` entry may have: the functions of `checks` that the target calls say each. A held part's bytes are the package's exactly, and a read of the
//! same package twice gives the same document.
#![no_main]

use diacraft_vsdx::{Limits, read_partial, work};
use diacraft_vsdx_fuzz::checks;
use diacraft_vsdx_fuzz::plan::{OUTSIDE, Plan, TOKEN};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let plan = Plan::of(data);
    let Some(bytes) = plan.package() else { return };
    let limits = Limits { max_carry_steps: plan.steps, ..Limits::default() };
    work::reset();
    let (result, report) = read_partial(&bytes, &limits);
    checks::warnings_in_words(&report);
    assert!(report.warnings.iter().all(|w| !w.contains(TOKEN)), "a warning names an entry of the other format: {:?}", report.warnings);
    checks::judge_stays_in_budget(plan.steps, &report);
    match result {
        Ok(doc) => {
            doc.check_limits().expect("a document that read passes the model's own caps");
            checks::held_is_the_packages(&bytes, &doc, &report);
            checks::carried_parts_are_sound(&bytes, &doc, &report);
            checks::nothing_of_outside_is_carried(OUTSIDE, &doc);
            if data.len().is_multiple_of(4) {
                let (again, second) = read_partial(&bytes, &limits);
                assert!(again.as_ref().is_ok_and(|d| *d == doc) && second == report, "reading twice gave two documents");
            }
        }
        Err(e) => {
            checks::refusal_in_words(&e);
            assert!(!e.to_string().contains(TOKEN), "a refusal names an entry of the other format: {e}");
        }
    }
});
