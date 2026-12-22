//! The series of a master's identity: the four hexadecimal digits of the GUID, so 0 to 65,535. These tests hold the identities of a sample of masters to
//! their bytes, hold the masters of a high series to identities of their own, and hold every shipped identity to one master.

use std::collections::BTreeMap;
use std::sync::LazyLock;

use diacraft_doc::{Document, RawAttrs};
use diacraft_sheetxml::model::stamp_of_bytes;

use super::*;

const TABLE: &str = include_str!("series_tests.tsv");

/// Of each shipped stencil: the highest ordinal the pin counts, how many masters the stencil has up to it, and the stamp of their lines
/// `ordinal id guid us-guid metric-guid`, in the order of the ordinals. A master added with a higher ordinal is no part of the stamp; a master
/// renumbered, renamed by its id or given another GUID is.
static PINS: LazyLock<Vec<(&'static str, u16, usize, &'static str)>> = LazyLock::new(|| {
    rows("pins", 17)
        .iter()
        .map(|row| {
            (leak(row.get("stencil")), u16::try_from(row.i64("top")).unwrap(), usize::try_from(row.i64("count")).unwrap(), leak(row.get("stamp")))
        })
        .collect()
});

/// The masters that moved to another stencil and keep their identity: `(id, the stencil whose series they hold)`. They are counted where their series is.
static MOVED: LazyLock<Vec<(&'static str, &'static str)>> =
    LazyLock::new(|| rows("moved", 3).iter().map(|row| (leak(row.get("master")), leak(row.get("number")))).collect());

/// The masters the pin names by an ordinal they do not write now, with the ordinal each had (UML Class's classifiers, which are lists;  Up Ribbon, the generic Ribbon renamed: S-R10; Pentagon, the 6-Point Star, Heart and the Cross, drawn anew: S-R8 and S-R10;  and the nineteen of BPMN Shapes).
/// The stamp reads them as the pinned build wrote them, from the ordinal each had
/// here: no master keeps that identity.
static REBUILT: LazyLock<Vec<(&'static str, u16)>> =
    LazyLock::new(|| rows("rebuilt", 27).iter().map(|row| (leak(row.get("master")), u16::try_from(row.i64("number")).unwrap())).collect());

/// The masters that have a size for each unit system (the network masters the Network and Peripherals and Computers and Monitors specs size). Their two unit identities are not in the stamp, which reads them as the base identity three times.
const GAINED_UNIT_SIZES: [&str; 8] = [
    "process",
    "network.ethernet",
    "network.ring-network",
    "network.router",
    "network.switch",
    "network.firewall",
    "network.wireless-access-point",
    "computers.laptop",
];

/// The masters of Basic and Decorative Shapes (and of the Organization Chart Shapes) that hold a US and a metric variant (`/`, M5), beside their base identity: their pinned line says that
/// identity for both units, and the test asks for their variants besides.
const GIVEN_VARIANTS: [&str; 19] = [
    "rectangle",
    "square",
    "ellipse",
    "circle",
    "triangle",
    "right_triangle",
    "diamond",
    "hexagon",
    "octagon",
    "parallelogram",
    "trapezoid",
    "decorative.star-5",
    "decorative.lightning-bolt",
    // The six organization chart positions have the US and the metric size records, beside the base identity a drawing holds.
    "orgchart.executive",
    "orgchart.manager",
    "orgchart.position",
    "orgchart.assistant",
    "orgchart.consultant",
    "orgchart.vacancy",
];

// ---- every shipped identity is one master's ----------------------------------------------------------------------------------------------------

/// The series of the `UniqueID` a copy is given when its own is taken in a drawing (`bring::unique_id_for`).
const COPY_SERIES: u16 = 3;
/// The series of the hidden line-end masters.
const LINE_END_SERIES: u16 = 22;

fn rows(case: &str, count: usize) -> Vec<diacraft_testkit_base::tsv::Row> {
    let rows: Vec<_> = diacraft_testkit_base::tsv::rows(TABLE).into_iter().filter(|row| row.get("case") == case).collect();
    assert_eq!(rows.len(), count, "{case}");
    rows
}

fn leak(text: &str) -> &'static str {
    Box::leak(text.to_owned().into_boxed_str())
}

// ---- the text of an identity -----------------------------------------------------------------------------------------------------------------

#[test]
fn a_copy_whose_identity_is_taken_gets_a_unique_id_of_its_own() {
    let rectangle = find_master("rectangle").unwrap();
    let mut other = build_master_in(rectangle, 1, Units::Us);
    let mut raw = RawAttrs::new();
    raw.push("BaseID", "{11111111-2222-4333-8444-555555555555}");
    other.raw = raw;
    let mut doc = Document::new_blank();
    doc.add_master(other).unwrap();
    let added = ensure_master(&mut doc, rectangle).unwrap();
    // A copy whose `UniqueID` the drawing holds gets a GUID of its own, told apart in the first three groups
    // (`bring::unique_id_for`), and keeps the rectangle's `BaseID`.
    let (held, copy) = (doc.masters.get(0).unwrap().unique_id.clone().unwrap(), doc.master(added).unwrap());
    let copied = copy.unique_id.clone().unwrap();
    assert_ne!(crate::stencil::unique::prefix_key(&copied), crate::stencil::unique::prefix_key(&held));
    assert_eq!(copy.raw.get("BaseID"), Some(rectangle.guid_for(Units::Us).as_str()));
}

#[test]
fn no_master_of_a_shipped_stencil_changed_identity() {
    assert_eq!(PINS.len(), 17);
    assert_eq!(MOVED.len(), 3);
    assert_eq!(REBUILT.len(), 27);
    for (id, top, count, want) in PINS.iter().copied() {
        assert!(builtin_stencil(id).is_some(), "no stencil {id}");
        let home = |held: &'static str, m: &MasterSpec| MOVED.iter().find(|(moved, _)| *moved == m.id).map_or(held, |(_, series)| series);
        let was = |m: &MasterSpec| REBUILT.iter().find(|(rebuilt, _)| *rebuilt == m.id).map_or(m.identity.1, |(_, at)| *at);
        let mut lines: Vec<(u16, String)> = stencils()
            .iter()
            .flat_map(|s| s.masters().iter().filter(move |m| home(s.id, m) == id))
            .filter(|m| was(m) <= top)
            .map(|m| {
                // A master renewed, or one given other drop sizes, writes an ordinal of its own and keeps none of the pinned build's: the stamp reads the ordinal that
                // build wrote. The identity it writes is held by the table test of `catalogue_tests::renewed` and by the list's own (`meta/renewed.rs`).
                if m.written_identity() != m.identity {
                    let (series, at) = (m.identity.0, was(m));
                    let was_written = format!("{{D1AC{series:04X}-0000-4000-8000-{at:012X}}}");
                    return (at, format!("{at} {} {was_written} {was_written} {was_written}\n", m.id));
                }
                if REBUILT.iter().any(|(rebuilt, _)| *rebuilt == m.id) {
                    let old = format!("{{D1AC{:04X}-0000-4000-8000-{:012X}}}", m.identity.0, was(m));
                    return (was(m), format!("{} {} {old} {old} {old}\n", was(m), m.id));
                }
                let given = GIVEN_VARIANTS.contains(&m.id);
                assert!(!given || m.has_unit_sizes(), "{}: its variants", m.id);
                let of = |units| if given || GAINED_UNIT_SIZES.contains(&m.id) { m.guid() } else { m.guid_for(units) };
                (m.identity.1, format!("{} {} {} {} {}\n", m.identity.1, m.id, m.guid(), of(Units::Us), of(Units::Metric)))
            })
            .collect();
        lines.sort();
        assert_eq!(lines.len(), count, "{id}: the masters up to ordinal {top}");
        let text: String = lines.into_iter().map(|l| l.1).collect();
        assert_eq!(stamp_of_bytes(text.as_bytes()).text(), want, "{id}: an identity changed");
    }
}

// ---- a series past the first 256 ---------------------------------------------------------------------------------------------------------------

/// A descriptor with this identity, drawn as an ellipse: what the tests of the identity read.
fn descriptor(series: u16, at: u16) -> MasterSpec {
    MasterSpec {
        id: "t.series",
        name: "Series",
        width: 1.0,
        height: 1.0,
        identity: (series, at),
        outline: Outline::Ellipse,
        points: &[],
        more: &More::NONE,
    }
}

#[test]
fn the_series_is_four_hexadecimal_digits_to_both_ends_of_its_range() {
    for (series, at, want) in [
        (0, 1, "{D1AC0000-0000-4000-8000-000000000001}"),
        (255, 1, "{D1AC00FF-0000-4000-8000-000000000001}"),
        (256, 1, "{D1AC0100-0000-4000-8000-000000000001}"),
        (u16::MAX, 1, "{D1ACFFFF-0000-4000-8000-000000000001}"),
        (u16::MAX, u16::MAX, "{D1ACFFFF-0000-4000-8000-00000000FFFF}"),
    ] {
        assert_eq!(descriptor(series, at).guid(), want, "series {series}, ordinal {at}");
    }
}

#[test]
fn a_series_is_compared_whole_and_never_by_its_low_byte() {
    // Each has the low byte of a series that means something: 2 (the Decision), 8 (the Organization Chart Shapes), 40 (the Embellishments).
    let decision = meta::catalog_of(&descriptor(2, 2)).expect("control");
    assert!(meta::catalog_of(&descriptor(0x0102, 2)).is_none_or(|other| !std::ptr::eq(other, decision)), "series 258 is not the Decision's");
    // A position is told by its series and by its id, `orgchart.<kind>`.
    let named = |series| MasterSpec { id: "orgchart.executive", ..descriptor(series, 1) };
    assert!(orgchart::is_position(&named(8)), "control");
    let position_like = named(0x0108);
    assert!(!orgchart::is_position(&position_like));
    assert!(hooks::dressing(&position_like).is_none());
    let mut painted = diacraft_doc::Shape::new(1);
    embellishments::paint(&descriptor(40, 1), &mut painted);
    assert_ne!(painted, diacraft_doc::Shape::new(1), "control");
    let mut untouched = diacraft_doc::Shape::new(1);
    embellishments::paint(&descriptor(0x0128, 1), &mut untouched);
    assert_eq!(untouched, diacraft_doc::Shape::new(1));
}

#[test]
fn a_built_master_carries_the_whole_series_in_its_base_id() {
    for (series, want) in [
        (255, "{D1AC00FF-0000-4000-8000-000000000007}"),
        (256, "{D1AC0100-0000-4000-8000-000000000007}"),
        (u16::MAX, "{D1ACFFFF-0000-4000-8000-000000000007}"),
    ] {
        for units in [Units::Us, Units::Metric] {
            let master = build_master_in(&descriptor(series, 7), 1, units);
            // The `UniqueID` is a GUID of its own (`unique.rs`), and the series is the `BaseID`'s.
            assert_ne!(master.unique_id.as_deref(), Some(want), "series {series}");
            assert_eq!(master.raw.get("BaseID"), Some(want), "series {series}");
        }
    }
}

#[test]
fn a_drawing_holds_series_255_256_and_65535_with_one_ordinal_as_three_masters_and_finds_each_again() {
    let specs = [descriptor(255, 1), descriptor(256, 1), descriptor(u16::MAX, 1)];
    let mut doc = Document::new_blank();
    let first: Vec<u32> = specs.iter().map(|s| ensure_master(&mut doc, s).unwrap()).collect();
    let mut distinct = first.clone();
    distinct.sort_unstable();
    distinct.dedup();
    assert_eq!((distinct.len(), doc.masters.len()), (3, 3), "{first:?}");
    let again: Vec<u32> = specs.iter().map(|s| ensure_master(&mut doc, s).unwrap()).collect();
    assert_eq!((again, doc.masters.len()), (first, 3), "Finds each by its identity, and adds none");
}

/// What is wrong with the identities of `listed` (the masters of stencils) and `ends` (the hidden line ends): an identity a drawing may hold two of them by (compares in any case),
/// a master of a stencil in the series of the copies or of the line ends, and a line end outside its series. Which other series a master takes is no matter.
fn identity_problems<'a>(listed: impl IntoIterator<Item = &'a MasterSpec>, ends: impl IntoIterator<Item = &'a MasterSpec>) -> Vec<String> {
    let listed = listed.into_iter().map(|m| (m, !matches!(m.identity.0, COPY_SERIES | LINE_END_SERIES)));
    let ends = ends.into_iter().map(|m| (m, m.identity.0 == LINE_END_SERIES));
    let mut owners: BTreeMap<String, &str> = BTreeMap::new();
    let mut problems = Vec::new();
    for (master, in_its_namespace) in listed.chain(ends) {
        if !in_its_namespace {
            problems.push(format!("{}: series {} is not its to take", master.id, master.identity.0));
        }
        for identity in master.identities() {
            if let Some(owner) = owners.insert(identity.to_ascii_uppercase(), master.id) {
                problems.push(format!("{}: {identity} is also {owner}'s", master.id));
            }
        }
    }
    problems
}

#[test]
fn every_identity_a_shipped_or_hidden_master_may_be_held_by_is_its_own() {
    assert_eq!(identity_problems(all_masters(), line_ends::MASTERS.iter()), Vec::<String>::new());
}

#[test]
fn the_identity_guard_names_a_shared_identity_and_a_taken_namespace_and_no_series_for_being_high() {
    assert_eq!(identity_problems(&[descriptor(256, 1), descriptor(256, 1)], []).len(), 1, "one identity, two masters");
    assert_eq!(identity_problems(&[descriptor(COPY_SERIES, 1)], []).len(), 1, "the copies' series");
    assert_eq!(identity_problems(&[descriptor(LINE_END_SERIES, 2)], []).len(), 1, "the line ends' series");
    assert_eq!(identity_problems([], &[descriptor(23, 1)]).len(), 1, "a line end outside its series");
    let ordinary = [descriptor(255, 1), descriptor(256, 1), descriptor(u16::MAX, 1)];
    assert_eq!(identity_problems(&ordinary, []), Vec::<String>::new(), "series as any other");
}

// ---- the opt-in high-series fixtures (test support) ------------------------------------------------------------------------------------------

#[test]
fn the_high_series_fixtures_are_the_whole_catalogue_while_installed_and_leave_the_shipped_one_as_it_was() {
    // The identity of Rectangle's US size.
    let rectangle = "{D1AC0001-0001-4000-8000-000000000039}";
    let shipped = all_masters().count();
    let shipped_is_read = move || {
        assert_eq!(all_masters().count(), shipped);
        assert_eq!(find_master("rectangle").map(|m| m.id), Some("rectangle"));
        assert_eq!(stencil_of_guid(rectangle), Some("basic"));
        assert!(synthetic::HIGH_FAMILIES.iter().all(|family| builtin_stencil(family).is_none()), "no fixture family");
    };
    shipped_is_read();
    {
        let _installed = synthetic::install_high_series();
        // The fixtures and no shipped master beside them: whatever series a stencil takes, it meets none of theirs.
        assert!(stencils().iter().map(|s| s.id).eq(synthetic::HIGH_FAMILIES));
        assert_eq!(all_masters().count(), synthetic::HIGH_SERIES.len() * usize::from(synthetic::HIGH_ORDINALS));
        assert!(find_master("rectangle").is_none() && stencil_of_guid(rectangle).is_none());
        for (series, family) in synthetic::HIGH_SERIES.into_iter().zip(synthetic::HIGH_FAMILIES) {
            let stencil = builtin_stencil(family).unwrap_or_else(|| panic!("no stencil {family}"));
            assert!(!stencil.default_open, "{family}: closed, so that a test opens what it names");
            for (at, master) in stencil.masters().iter().enumerate() {
                assert_eq!(master.identity, (series, u16::try_from(at + 1).unwrap()), "{}", master.id);
                assert_eq!(find_master(master.id).map(|m| m.id), Some(master.id));
                assert_eq!(find_master(master.name).map(|m| m.id), Some(master.id));
                assert_eq!(stencil_of_guid(&master.guid()), Some(family));
                assert_eq!(stencil_of_guid(&master.guid().to_ascii_lowercase()), Some(family));
            }
        }
        std::thread::spawn(shipped_is_read).join().unwrap();
    }
    shipped_is_read();
}
