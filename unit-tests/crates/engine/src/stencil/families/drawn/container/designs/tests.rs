use super::*;

/// The most members a design makes: the caps of a page and the budgets count them.
const MAX_DESIGN_MEMBERS: usize = 16;

#[test]
fn the_table_holds_fifteen_designs_with_distinct_ids_and_names_in_board_order() {
    let mut ids: Vec<&str> = DESIGNS.iter().map(|d| d.id).collect();
    let mut names: Vec<&str> = DESIGNS.iter().map(|d| d.name).collect();
    ids.sort_unstable();
    ids.dedup();
    names.sort_unstable();
    names.dedup();
    assert_eq!((ids.len(), names.len()), (15, 15));
    let places: Vec<(&str, u8, u8)> = DESIGNS.iter().map(|d| (d.board, d.row, d.column)).collect();
    let mut sorted = places.clone();
    sorted.sort_unstable();
    assert_eq!(places, sorted, "board order");
    for d in &DESIGNS {
        assert!(find(d.id).is_some_and(|f| f.name == d.name));
        assert!(d.band.0 > 0.0 && d.band.0 < 0.5, "{}", d.id);
    }
}

#[test]
fn every_design_has_the_same_parts_for_every_side_and_size_and_the_title_last() {
    for d in &DESIGNS {
        let names = part_names(d);
        assert_eq!(names.last(), Some(&TITLE_PART), "{}", d.id);
        assert!(names.len() <= MAX_DESIGN_MEMBERS, "{}", d.id);
        let mut unique = names.clone();
        unique.sort_unstable();
        unique.dedup();
        assert_eq!(unique.len(), names.len(), "{}: each part once", d.id);
        for side in Side::AROUND {
            for size in [(0.2, 0.1), (3.0, 2.0), (30.0, 1.0)] {
                let ids: Vec<u32> = (2..2 + u32::try_from(names.len()).unwrap()).collect();
                let made = members(&Parts { design: d, group: 1, side, size, scale: 1.0, ids: &ids });
                assert_eq!(made.len(), names.len(), "{}", d.id);
                for shape in &made {
                    for s in shape.sheet.sections.iter().filter(|s| s.name.as_str() == "Geometry") {
                        for r in &s.rows {
                            for (name, cell) in r.cells.iter() {
                                let value = cell.value.as_ref().and_then(Value::number);
                                assert!(value.is_some_and(f64::is_finite), "{} {side:?} {size:?} {name}: {:?}", d.id, cell.formula.text());
                            }
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn the_formulas_of_every_design_parse() {
    for d in &DESIGNS {
        for side in Side::AROUND {
            let ids: Vec<u32> = (2..12).collect();
            for shape in members(&Parts { design: d, group: 1, side, size: (3.0, 2.0), scale: 1.0, ids: &ids }) {
                let cells = shape.sheet.cells.values();
                let rows = shape.sheet.sections.iter().flat_map(|s| s.rows.iter()).flat_map(|r| r.cells.values());
                for cell in cells.chain(rows) {
                    let Some(text) = cell.formula.text() else { continue };
                    if let Err(e) = diacraft_formula::parse(text).ast {
                        panic!("{} {side:?}: `{text}`: {e:?}", d.id);
                    }
                }
            }
        }
    }
}
