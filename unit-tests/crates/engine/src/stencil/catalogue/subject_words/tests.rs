use std::collections::BTreeSet;

use super::*;

/// The words no row holds but Basic Shapes' `shapes`: they name no subject, or only mark one of DiaCraft's titles.
const NEVER: [&str; 6] = ["shapes", "shape", "stencil", "diagram", "classic", "3d"];

/// The stencils with no subject words: every one of their shapes is found by its own name and search words alone.
const WITHOUT_WORDS: [&str; 1] = ["arrows"];

/// Every stencil DiaCraft ships, made in code or bundled as a file, has one line, and no line is another's. A stencil added without words fails here.
/// Arrow Shapes alone has no line: its shapes carry no subject words.
#[test]
fn every_stencil_diacraft_ships_has_one_line_and_no_line_is_another_stencils() {
    let shipped: Vec<&str> = crate::stencil::fixtures::registered()
        .iter()
        .map(|s| s.id)
        .chain(crate::stencil::bundled_rows::rows().iter().map(|row| row.id))
        .filter(|id| !WITHOUT_WORDS.contains(id))
        .collect();
    let listed: Vec<&str> = rows().map(|(id, _)| id).collect();
    let without: Vec<&&str> = shipped.iter().filter(|id| !listed.contains(id)).collect();
    assert!(without.is_empty(), "stencils with no subject words: {without:?}");
    let unknown: Vec<&&str> = listed.iter().filter(|id| !shipped.contains(id)).collect();
    assert!(unknown.is_empty(), "lines for stencils DiaCraft does not ship: {unknown:?}");
    let mut seen = BTreeSet::new();
    let twice: Vec<&&str> = listed.iter().filter(|id| !seen.insert(**id)).collect();
    assert!(twice.is_empty(), "stencils with two lines: {twice:?}");
    assert!(shipped.iter().all(|id| !of(id).is_empty()));
    for id in WITHOUT_WORDS {
        assert!(!listed.contains(&id), "a stencil without subject words has no line: {id}");
    }
}

/// And -3: a line holds one to ten words, each once and in lower case, in at most 100 bytes, and none of the words that name no subject.
#[test]
fn a_line_holds_one_to_ten_words_of_its_subject_in_lower_case() {
    let mut wrong = Vec::new();
    let mut count = 0_usize;
    for (id, words) in rows() {
        count += 1;
        let each: Vec<&str> = words.split(", ").collect();
        let different: BTreeSet<&str> = each.iter().copied().collect();
        if !(1..=10).contains(&each.len()) || different.len() != each.len() || words.len() > 100 {
            wrong.push(format!("{id}: {} words in {} bytes: {words}", each.len(), words.len()));
        }
        if words.to_lowercase() != words || each.iter().any(|w| w.is_empty() || w.contains(',') || w.contains(' ')) {
            wrong.push(format!("{id}: not lower case words with a comma and a space between them: {words:?}"));
        }
        // Basic Shapes alone may hold `shapes`: the reference's search finds its shapes by the word.
        let generic: Vec<&&str> = each.iter().filter(|w| NEVER.contains(w) && !(id == "basic" && **w == "shapes")).collect();
        if !generic.is_empty() {
            wrong.push(format!("{id}: holds {generic:?}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    assert!(count > 0, "the table has lines");
}

/// Basic Shapes holds `shapes`, which no other row may hold; the Electrical Engineering rows whose shapes were found without `electrical` do not hold it, and the rows
/// found with it keep it.
#[test]
fn basic_holds_shapes_and_the_electrical_rows_hold_what_was_read() {
    const WITHOUT_ELECTRICAL: [(&str, &str); 13] = [
        ("ee-fundamental-items", "circuit, wiring, schematic"),
        ("ee-fundamental-items-classic", "circuit, wiring, schematic"),
        ("ee-semiconductors", "semiconductors, semiconductor, electron, tubes, tube, circuit, wiring, schematic"),
        ("ee-semiconductors-classic", "semiconductors, semiconductor, electron, tubes, tube, circuit, wiring, schematic"),
        ("ee-switches-relays", "switches, switch, relays, relay, circuit, wiring, schematic"),
        ("ee-switches-relays-classic", "switches, switch, relays, relay, circuit, wiring, schematic"),
        ("ee-ic-components", "integrated, circuit, ic, component, components, wiring, schematic"),
        ("ee-analog-digital-logic", "analog, analogue, digital, logic, gate, circuit, wiring"),
        ("ee-maintenance-symbols", "maintenance, symbol, symbols, wiring"),
        ("ee-maps-charts", "radio, station, map, chart"),
        ("ee-rotating-mechanical", "rotating, equipment, mechanical, circuit, wiring, schematic"),
        ("ee-terminals-connectors", "terminals, terminal, connectors, connector, circuit, wiring, schematic"),
        ("ee-vhf-uhf-shf", "vhf, uhf, shf, radio, microwave, circuit"),
    ];
    assert_eq!(of("basic"), "basic, geometry, shapes");
    for (id, words) in WITHOUT_ELECTRICAL {
        assert_eq!(of(id), words, "{id}");
    }
    const WITH_ELECTRICAL: [&str; 7] = [
        "ee-transmission-paths",
        "ee-transmission-paths-classic",
        "ee-qualifying-symbols",
        "ee-qualifying-symbols-classic",
        "ee-composite-assemblies",
        "ee-telecom",
        "ee-transformers-windings",
    ];
    for id in WITH_ELECTRICAL {
        assert!(of(id).split(", ").any(|word| word == "electrical"), "{id}: {}", of(id));
    }
}

#[test]
fn a_stencil_the_table_does_not_have_has_no_words() {
    assert_eq!(of("plumbing"), "plumbing");
    for id in ["", "no-such-stencil", "Plumbing", "file-1", "# The subject words of the built-in stencils"] {
        assert_eq!(of(id), "", "{id:?}");
    }
}
