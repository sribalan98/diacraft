use super::super::*;
use super::*;

/// `n` sections named `S0` to `S{n-1}`, each with a row of one cell valued `value`.
fn sections_of(n: usize, value: f64) -> Vec<std::sync::Arc<diacraft_doc::Section>> {
    (0..n)
        .map(|k| {
            let mut s = diacraft_doc::Section::new(&format!("S{k}"), None);
            let mut row = diacraft_doc::Row { name: Some(std::sync::Arc::from("r")), ..diacraft_doc::Row::default() };
            row.cells.insert(diacraft_doc::CellName::new("Value"), diacraft_doc::Cell::constant(diacraft_doc::Value::from_number(value).unwrap()));
            s.rows.push(std::sync::Arc::new(row));
            std::sync::Arc::new(s)
        })
        .collect()
}

/// The comparison of two lists of sections is told apart by their keys with an index, and every turn of every loop is charged (a search
/// of the other list for each section was a pass over it, and the count held the turns of the outer loop alone). Sections that are the same list cost three
/// turns each, one for each pass, whatever their number; four times the sections is four times the steps.
#[test]
fn the_sections_of_two_lists_are_told_apart_by_an_index_and_every_turn_is_charged() {
    for n in [100usize, 400] {
        let a = sections_of(n, 1.0);
        let same: Vec<_> = a.iter().map(|s| std::sync::Arc::new((**s).clone())).collect();
        let mut steps = 0u64;
        let mut delta = Tier2Delta::default();
        section_delta_into(&a, &same[..], Followed::default(), &mut delta, &mut steps);
        assert!(delta.sections.is_empty() && delta.removed_sections.is_empty(), "{n}: equal lists differ");
        // Each section is indexed once, looked up once, and looked at once by the pass for what is gone; a section that is the same is compared whole at
        // a cost of its own (`section_same`), which is charged by that function.
        assert!(steps >= 3 * n as u64, "{n} sections charged {steps} steps");
        assert!(steps <= 3 * n as u64 + 40 * n as u64, "{n} sections charged {steps} steps: more than three passes and the comparisons");
    }
    // Lists that have none of the keys of each other compare no section whole: the three passes over them are the whole count, to the step.
    for n in [100usize, 400] {
        let a = sections_of(n, 1.0);
        let b: Vec<_> = sections_of(n, 1.0)
            .iter()
            .enumerate()
            .map(|(k, s)| {
                let mut s = (**s).clone();
                s.name = diacraft_doc::SectionName::new(&format!("T{k}"));
                std::sync::Arc::new(s)
            })
            .collect();
        let (mut steps, mut delta) = (0u64, Tier2Delta::default());
        section_delta_into(&a, &b, Followed::default(), &mut delta, &mut steps);
        assert_eq!((delta.sections.len(), delta.removed_sections.len()), (n, n));
        assert_eq!(steps, 3 * n as u64, "{n} sections that share no key");
    }
    // A list that has none of the keys of the other: all of one carried, all of the other gone, in order.
    let (a, b) = (sections_of(3, 1.0), sections_of(5, 2.0));
    let b: Vec<_> = b
        .iter()
        .enumerate()
        .map(|(k, s)| {
            let mut s = (**s).clone();
            s.name = diacraft_doc::SectionName::new(&format!("T{k}"));
            std::sync::Arc::new(s)
        })
        .collect();
    let mut delta = Tier2Delta::default();
    section_delta_into(&a, &b, Followed::default(), &mut delta, &mut 0);
    let carried: Vec<&str> = delta.sections.iter().map(|s| s.name.as_str()).collect();
    let gone: Vec<&str> = delta.removed_sections.iter().map(|k| k.name.as_str()).collect();
    assert_eq!(carried, ["T0", "T1", "T2", "T3", "T4"]);
    assert_eq!(gone, ["S0", "S1", "S2"]);
    // The same keys with other values: each carried, and none gone.
    let (a, b) = (sections_of(4, 1.0), sections_of(4, 9.0));
    let mut delta = Tier2Delta::default();
    section_delta_into(&a, &b, Followed::default(), &mut delta, &mut 0);
    assert_eq!(delta.sections.len(), 4);
    assert!(delta.removed_sections.is_empty());
    // A key that is twice in the baseline is found at its first place, as a search for it finds it.
    let mut twice = sections_of(1, 1.0);
    twice.push(std::sync::Arc::new((*sections_of(1, 5.0)[0]).clone()));
    let one = sections_of(1, 5.0);
    let mut delta = Tier2Delta::default();
    section_delta_into(&twice, &one, Followed::default(), &mut delta, &mut 0);
    assert_eq!(delta.sections.len(), 1, "the first of the key is the one compared, and it is not the same");
}
