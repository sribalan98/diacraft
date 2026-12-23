//! The index of the built-in catalogue: it answers what a walk answers, a catalogue past its cap is walked, and what it holds is bounded.

use super::{Catalogue, MAX_INDEXED_MASTERS, is_simple, simple};
use crate::stencil::family::{Alias, Family};
use crate::stencil::synthetic;
use crate::stencil::{MasterSpec, StencilSpec, line_ends, stencils, work};

impl Catalogue {
    /// A catalogue of these stencils that knows nothing but what they hold: no family.
    fn new(stencils: &'static [StencilSpec]) -> Catalogue {
        Catalogue::capped(stencils, MAX_INDEXED_MASTERS)
    }

    /// [`Catalogue::new`] whose index holds at most `cap` masters.
    fn capped(stencils: &'static [StencilSpec], cap: usize) -> Catalogue {
        Catalogue::of(stencils, &[], cap)
    }
}

/// The spellings a person or a program may give an id or a name by.
fn spellings(text: &str) -> Vec<String> {
    vec![
        text.to_owned(),
        text.to_ascii_uppercase(),
        format!("  {text}\t"),
        text.replace(' ', "-"),
        text.replace(' ', "_"),
        text.replace('-', " "),
        format!("{text}x"),
        text.get(1..).unwrap_or("").to_owned(),
    ]
}

/// Every key the catalogue can be asked: each spelling of each id and name, and some that are none.
fn keys() -> Vec<String> {
    let mut keys: Vec<String> =
        stencils().iter().flat_map(|s| s.masters()).chain(line_ends::MASTERS.iter()).flat_map(|m| [m.id, m.name]).flat_map(spellings).collect();
    keys.extend(["", " ", "-", "_", "zzz", "Ünï", "process\u{a0}", "predefined process"].map(str::to_owned));
    keys
}

fn same(a: Option<&'static MasterSpec>, b: Option<&'static MasterSpec>) -> bool {
    match (a, b) {
        (Some(a), Some(b)) => std::ptr::eq(a, b),
        (None, None) => true,
        _ => false,
    }
}

#[test]
fn a_key_compares_without_a_string_as_it_does_as_one() {
    for text in ["", " ", "A b-c_D", "  Predefined Process\t", "É é-Ü", "a  b", "-x-", "x\u{a0}"] {
        for other in ["", "a_b_c_d", "predefined_process", "é_é_Ü", "É_é_Ü", "a__b", "_x_", "x"] {
            assert_eq!(is_simple(text, other), simple(text) == other, "{text:?} {other:?}");
        }
        assert!(is_simple(text, &simple(text)), "{text:?}");
    }
}

#[test]
fn the_index_answers_as_a_walk_of_the_catalogue_for_every_id_and_name_in_every_spelling() {
    let _installed = synthetic::install();
    let walked = Catalogue::capped(stencils(), 0);
    let indexed = Catalogue::new(stencils());
    assert!(walked.index().is_none(), "a catalogue past its cap is walked");
    assert!(indexed.index().is_some());
    let mut found = 0_usize;
    // A walk costs the catalogue for each key, so the synthetic masters are sampled and every shipped one is asked.
    for (at, key) in keys().into_iter().enumerate() {
        if key.contains("ynthetic") && at % 29 != 0 {
            continue;
        }
        let wanted = simple(&key);
        let (by_walk, by_index) = (walked.find(&wanted), indexed.find(&wanted));
        assert!(same(by_walk, by_index), "{key:?}: {:?} by walk, {:?} by index", by_walk.map(|m| m.id), by_index.map(|m| m.id));
        let (by_walk, by_index) = (walked.find_exact(&key), indexed.find_exact(&key));
        assert!(same(by_walk, by_index), "{key:?} exact");
        found += usize::from(by_index.is_some());
    }
    assert!(found > 100, "{found}");
}

#[test]
fn a_catalogue_at_the_cap_is_indexed_and_one_past_it_is_walked() {
    let count = stencils().iter().map(|s| s.masters().len()).sum::<usize>() + line_ends::MASTERS.len();
    assert!(Catalogue::capped(stencils(), count).index().is_some(), "{count} masters under a cap of {count}");
    let past = Catalogue::capped(stencils(), count - 1);
    assert!(past.index().is_none(), "{count} masters under a cap of {}", count - 1);
    assert_eq!(past.find("process").map(|m| m.id), Some("process"));
    assert_eq!(past.find_exact("line-end.filled-diamond").map(|m| m.id), Some("line-end.filled-diamond"));
    assert!(count < MAX_INDEXED_MASTERS);
}

#[test]
fn a_walked_catalogue_tries_each_alias_whose_key_matches_until_one_resolves() {
    static ALIASES: [Alias; 2] = [Alias::id("old-name", "no.such.master"), Alias::id("old-name", "process")];
    static FAMILY: Family = Family { aliases: &ALIASES, ..Family::EMPTY };
    static FAMILIES: [&Family; 1] = [&FAMILY];
    let walked = Catalogue::of(stencils(), &FAMILIES, 0);
    assert!(walked.index().is_none(), "the catalogue is walked");
    assert_eq!(walked.find(&simple("old-name")).map(|m| m.id), Some("process"), "the first alias names no master, the second does");
    let indexed = Catalogue::of(stencils(), &FAMILIES, MAX_INDEXED_MASTERS);
    assert!(indexed.index().is_some(), "and the index answers the same");
    assert_eq!(indexed.find(&simple("old-name")).map(|m| m.id), Some("process"));
}

#[test]
fn the_index_is_made_once_and_holds_few_bytes_a_master() {
    let _installed = synthetic::install();
    let masters = stencils().iter().map(|s| s.masters().len()).sum::<usize>() + line_ends::MASTERS.len();
    work::reset();
    for _ in 0..3 {
        assert!(crate::stencil::find_master("rectangle").is_some());
    }
    assert_eq!(work::counts().indexed, masters as u64, "each descriptor read once");
    let bytes = work::index_bytes().unwrap();
    println!("TIMING index of {masters} masters: {bytes} bytes, {} a master", bytes / masters);
    // The tables double their room when a count passes seven eighths of a power of two, so a count just past one holds twice the bytes a master: the bound allows that step.
    assert!(bytes <= masters * 320, "{bytes} bytes for {masters} masters");
}

#[test]
fn the_catalogue_a_thread_reads_has_an_index_of_its_own() {
    let before = crate::stencil::find_master(synthetic::NEEDLE_ID).map(|m| m.id);
    assert_eq!(before, None, "the shipped catalogue has no synthetic master");
    {
        let _installed = synthetic::install();
        assert_eq!(crate::stencil::find_master(synthetic::NEEDLE_ID).map(|m| m.id), Some(synthetic::NEEDLE_ID));
    }
    assert_eq!(crate::stencil::find_master(synthetic::NEEDLE_ID).map(|m| m.id), None, "nor after");
}
