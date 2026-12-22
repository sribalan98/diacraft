//! The fuzz target `garden_panel_follow` of `crates/engine/fuzz` run here: the law of its library (`fuzz/src/follow.rs`, included below) held to the four hostile kinds of
//! drawing it names (`KINDS`), to cut and flipped copies of them and to random inputs, each in bounded time. The seed files the fuzzer starts from are written by the
//! ignored test at the end.
#![deny(clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_precision_loss)]

#[path = "../../../../../crates/engine/fuzz/src/follow.rs"]
mod law;

use std::path::PathBuf;

use diacraft_engine::doc::{CellAddr, Document, Owner, Resolver, RowKey, ShapeRef, SheetRef};
use diacraft_engine::draw::garden;
use diacraft_engine::memory::Budget;
use diacraft_engine::{Session, memfs};
use law::{HEADER, KINDS, Ran, Step};
use proptest::prelude::*;
use serde_json::json;

const PLAN: [u8; HEADER - 1] = [0; HEADER - 1];

/// The law over `input`, which ends soon whatever it holds, on a budget of its own (the tests of this binary run in one process, and a read of one would be charged to the others).
fn bounded(input: &[u8]) -> Option<Ran> {
    bounded_on(&Budget::private(), input)
}

/// [`bounded`] on `budget`.
fn bounded_on(budget: &Budget, input: &[u8]) -> Option<Ran> {
    law::on_budget(budget, || law::run(input))
}

/// The seed of the kind and the extension, made on a budget of its own.
fn seeded(kind: usize, extension: &str) -> law::Seed {
    law::on_budget(&Budget::private(), || law::seed(kind, extension))
}

/// A session that holds the drawing `bytes`, opened from memory.
fn open(bytes: &[u8]) -> Session {
    memfs::use_on_this_thread(true);
    let path = PathBuf::from("/garden-panel-fuzzed/drawing");
    memfs::put(&path, bytes.to_vec(), memfs::Keep::Once).unwrap();
    let mut s = Session::isolated();
    s.execute("file.open", &json!({ "path": path.to_str().unwrap() })).unwrap();
    memfs::use_on_this_thread(false);
    s
}

/// The text of the value cell at `addr` of each top-level shape of the page at `at` that holds `User.DiaCraftPart` = `word`.
fn cells_of(doc: &Document, at: usize, word: &str, addr: &CellAddr) -> Vec<String> {
    let page = doc.pages.get(at).unwrap();
    let resolver = Resolver::new(doc);
    let part = CellAddr::in_row("User", None, RowKey::name("DiaCraftPart"), "Value");
    let mut out = Vec::new();
    for index in 0..page.shapes.len() {
        let sheet = SheetRef::Shape(ShapeRef::top(Owner::Page(page.id), u32::try_from(index).unwrap()));
        let text =
            |addr: &CellAddr| resolver.resolve(&sheet, addr).and_then(|f| f.value.cell).and_then(|c| c.value.as_ref().map(|v| v.text().to_owned()));
        if text(&part).as_deref() == Some(word) {
            out.push(text(addr).unwrap_or_default());
        }
    }
    out
}

/// The formula of the cell at `addr` of each such shape.
fn formulas_of(doc: &Document, at: usize, word: &str, addr: &CellAddr) -> Vec<String> {
    let page = doc.pages.get(at).unwrap();
    let resolver = Resolver::new(doc);
    let part = CellAddr::in_row("User", None, RowKey::name("DiaCraftPart"), "Value");
    let mut out = Vec::new();
    for index in 0..page.shapes.len() {
        let sheet = SheetRef::Shape(ShapeRef::top(Owner::Page(page.id), u32::try_from(index).unwrap()));
        let found = resolver.resolve(&sheet, &part);
        if found.and_then(|f| f.value.cell).and_then(|c| c.value.as_ref().map(|v| v.text().to_owned())).as_deref() != Some(word) {
            continue;
        }
        let formula = resolver.resolve(&sheet, addr).and_then(|f| f.formula.cell).and_then(|c| c.formula.text().map(str::to_owned));
        out.push(formula.unwrap_or_default());
    }
    out
}

fn prop(row: &str) -> CellAddr {
    CellAddr::in_row("Property", None, RowKey::name(row), "Value")
}

/// **Each of the four kinds opens and every one of the five commands is done**, for each format the seed is saved as: a target whose seeds stop at the read, or whose commands are refused,
/// tests nothing.
#[test]
fn every_seed_opens_and_every_command_is_done() {
    for (kind, name) in KINDS.iter().enumerate() {
        for &extension in law::formats(kind) {
            let seed = seeded(kind, extension);
            for (plan, reaches) in [(PLAN, "the first that fits"), (seed.panel, "the panel"), (seed.garden, "the garden")] {
                let ran = bounded(&law::input(0, plan, &seed.drawing)).unwrap_or_else(|| panic!("{name} {extension}: not looked at"));
                let done = Ran {
                    opened: Step::Done,
                    moved: Step::Done,
                    set: Step::Done,
                    duplicated: Step::Done,
                    deleted: Step::Done,
                    inspected: Step::Done,
                };
                assert_eq!(ran, done, "{name} as {extension}, {reaches}");
            }
        }
    }
}

/// **The seeds hold what the design names**, so that the fuzzer starts from the hostile drawing and not from a plain one.
#[test]
fn each_seed_holds_its_kind() {
    // Page 1 is the panel, page 2 the garden.
    let doc = |kind: usize| open(&seeded(kind, "diacraft").drawing).document().unwrap().clone();

    let names = doc(0);
    for (at, word, row) in [(1, "plant", "Variety"), (0, "breaker-1", "Circuit"), (0, "symbol-1", "Circuit")] {
        let formulas = formulas_of(&names, at, word, &prop(row));
        assert!(formulas.iter().any(|f| f.contains("Sheet.") && f.ends_with(&format!("Prop.{row}"))), "a {word} that names itself: {formulas:?}");
    }

    let long = doc(1);
    for (at, word, row) in [(1, "plant", "Variety"), (0, "breaker-1", "Circuit")] {
        let longest = cells_of(&long, at, word, &prop(row)).iter().map(String::len).max().unwrap_or(0);
        assert_eq!(longest, 1_000_000, "a {word}'s {row}");
    }

    let widths = doc(2);
    let plants = formulas_of(&widths, 1, "plant", &CellAddr::direct("Width"));
    assert!(plants.iter().any(|f| f == "Width*2"), "a circular width: {plants:?}");
    assert!(plants.iter().any(|f| f.starts_with("Sheet.") && f.ends_with("!Width")), "a width of another plant's: {plants:?}");
    let beds = formulas_of(&widths, 1, "bed", &CellAddr::direct("Width"));
    assert!(beds.iter().any(|f| f.contains("Sheet.999999!")), "a width of a shape that is not there: {beds:?}");
    let breakers = formulas_of(&widths, 0, "breaker-1", &CellAddr::direct("Width"));
    assert!(breakers.iter().any(|f| f.contains("Pages[")), "a width of another page's: {breakers:?}");

    let disagree = doc(3);
    let varieties = garden::varieties_of(&disagree, disagree.pages.get(1).unwrap().id);
    let beet =
        varieties.list.iter().find(|v| v.name.eq_ignore_ascii_case("beet")).unwrap_or_else(|| panic!("a variety of beets: {:?}", varieties.list));
    assert_eq!(beet.plants, 4, "{beet:?}");
    for row in ["Spacing", "Sown", "GermMin", "GermMax"] {
        let names = cells_of(&disagree, 1, "plant", &prop("Variety"));
        let values = cells_of(&disagree, 1, "plant", &prop(row));
        let mut held: Vec<&str> = names.iter().zip(&values).filter(|(n, _)| n.trim().eq_ignore_ascii_case("beet")).map(|(_, v)| v.as_str()).collect();
        held.sort_unstable();
        held.dedup();
        assert_eq!(held.len(), 4, "{row} of the four beets differs everywhere: {values:?}");
    }
}

/// The target holds the process's memory down while it runs (`law::room`): the four kinds are still edited within what that leaves, here on a budget of the test's own (`law::room_on`).
/// **Ignored**: it holds 1.25 GiB and reads beside it, which a machine that runs many tests at once does not always have. Run with `--run-ignored`.
#[test]
#[ignore = "holds the process's memory down as the fuzz target does"]
fn every_seed_is_edited_in_the_room_the_target_leaves() {
    let budget = Budget::private();
    let _room = law::room_on(&budget);
    for (kind, name) in KINDS.iter().enumerate() {
        for &extension in law::formats(kind) {
            let seed = seeded(kind, extension);
            for plan in [seed.panel, seed.garden] {
                let ran = bounded_on(&budget, &law::input(0, plan, &seed.drawing)).unwrap();
                assert_eq!(
                    (&ran.opened, &ran.moved, &ran.set, &ran.duplicated, &ran.deleted, &ran.inspected),
                    (&Step::Done, &Step::Done, &Step::Done, &Step::Done, &Step::Done, &Step::Done),
                    "{name} as {extension}"
                );
            }
        }
    }
}

/// A cut or flipped seed ends in words or in the commands, soon, and never in a panic.
#[test]
fn cut_and_flipped_seeds_hold_the_law() {
    for kind in 0..KINDS.len() {
        for &extension in law::formats(kind) {
            let seed = seeded(kind, extension);
            for cut in [0, 1, 4, seed.drawing.len() / 3, seed.drawing.len() - 1] {
                bounded(&law::input(0, seed.panel, &seed.drawing[..cut]));
            }
            for at in (0..seed.drawing.len()).step_by(seed.drawing.len() / 12 + 1) {
                let mut bytes = seed.drawing.clone();
                bytes[at] ^= 0x55;
                bounded(&law::input(0, seed.garden, &bytes));
            }
        }
    }
    for short in [0, 1, HEADER - 1] {
        assert_eq!(bounded(&vec![0; short]), None);
    }
    assert_eq!(bounded(&vec![0; law::MAX_INPUT + 1]), None);
}

/// The recipe inputs: a part of a seed's package replaced or spliced, with fragments of its own words, so that what the readers' checksums would stop reaches the rules.
#[test]
#[expect(clippy::cast_possible_truncation, reason = "the law's kinds and snippets number fewer than 256")]
fn recipe_inputs_hold_the_law() {
    law::prepare();
    let mut edits = 0;
    for mode in 1..=KINDS.len() as u8 {
        for entry in 0..12u8 {
            // The seed as it is (no payload), cut in the middle, and with every fragment spliced at a third.
            for rest in
                [vec![entry, 0, 0, 0, 0], vec![entry, 0, 128, 200, 0], [vec![entry, 85, 85, 0, 0], (0..law::SNIPPETS.len() as u8).collect()].concat()]
            {
                for plan in [PLAN, [1, 3, 2, 1, 9, 2, 3]] {
                    if let Some(ran) = bounded(&law::input(mode, plan, &rest)) {
                        edits += [&ran.moved, &ran.set, &ran.duplicated, &ran.deleted].into_iter().filter(|s| matches!(**s, Step::Done)).count();
                    }
                }
            }
        }
    }
    assert!(edits > 40, "{edits} edits done: the recipe reaches the rules");
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 200, ..ProptestConfig::default() })]

    #[test]
    fn random_bytes_hold_the_law(input in proptest::collection::vec(any::<u8>(), 0..4_096)) {
        bounded(&input);
    }

    #[test]
    fn random_recipes_hold_the_law(
        mode in 1u8..=4,
        plan in proptest::array::uniform7(any::<u8>()),
        entry in any::<u8>(),
        at in any::<u16>(),
        cut in 0u16..64,
        payload in proptest::collection::vec(any::<u8>(), 0..64),
    ) {
        let mut rest = vec![entry];
        rest.extend_from_slice(&at.to_le_bytes());
        rest.extend_from_slice(&cut.to_le_bytes());
        rest.extend_from_slice(&payload);
        bounded(&law::input(mode, plan, &rest));
    }
}

/// Writes the seed files of the cargo-fuzz target `garden_panel_follow` into the folder `GARDEN_PANEL_SEEDS` names: each kind in each format with the plan that fits first, the plan for the
/// panel and the plan for the garden, and the recipe seeds. `GARDEN_PANEL_SEEDS=<dir> cargo nextest run -p diacraft-engine --run-ignored all -E 'test(write_the_seed_files)'`.
#[test]
#[ignore = "writes the seed corpus of the fuzz target into the folder named by GARDEN_PANEL_SEEDS"]
fn write_the_seed_files_of_garden_panel_follow() {
    let folder = PathBuf::from(std::env::var_os("GARDEN_PANEL_SEEDS").expect("GARDEN_PANEL_SEEDS names a folder"));
    std::fs::create_dir_all(&folder).unwrap();
    for (kind, name) in KINDS.iter().enumerate() {
        for &extension in law::formats(kind) {
            let seed = seeded(kind, extension);
            for (plan, reaches) in [(PLAN, "first"), (seed.panel, "panel"), (seed.garden, "garden")] {
                std::fs::write(folder.join(format!("{name}-{extension}-{reaches}")), law::input(0, plan, &seed.drawing)).unwrap();
            }
        }
        let mode = u8::try_from(kind + 1).unwrap();
        std::fs::write(folder.join(format!("{name}-recipe")), law::input(mode, PLAN, &[0, 0, 0, 0, 0])).unwrap();
    }
}
