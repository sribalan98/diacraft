use super::*;

#[test]
fn the_gallery_has_fourteen_styles_with_distinct_ids_and_names() {
    assert_eq!(STYLES.len(), 14);
    let mut ids: Vec<&str> = STYLES.iter().map(|s| s.id).collect();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), 14, "ids differ");
    let mut names: Vec<&str> = STYLES.iter().map(|s| s.name).collect();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), 14, "names differ");
    assert!(find_style(DEFAULT_STYLE).is_some());
}

#[test]
fn every_style_is_sections_with_rows_in_the_forms_of_basic_shapes_and_no_flag_for_every_side() {
    // A flag on a section (`NoFill`, `NoLine`) and a coordinate that is not `0`, `Width`, `Width*k` or the same of `Height` are what an `.odg` saved in place cannot hold yet.
    for style in &STYLES {
        for side in Side::AROUND {
            let look = look(style, side, (4.0, 3.0), 0.3);
            assert!(!look.geometry.is_empty(), "{} {side:?} draws something", style.id);
            for section in &look.geometry {
                assert!(!section.rows.is_empty());
                for flag in ["NoFill", "NoLine", "NoShow"] {
                    let value =
                        section.cells.iter().find(|(n, _)| n.as_str() == flag).and_then(|(_, c)| c.value.as_ref()).map(|v| v.text().to_owned());
                    assert_eq!(value.as_deref(), Some("0"), "{} {flag}", style.id);
                }
                for row in &section.rows {
                    for (name, cell) in row.cells.iter() {
                        let form = cell.formula.text().unwrap_or("0");
                        let ok = form == "0"
                            || form == "Width"
                            || form == "Height"
                            || form.strip_prefix("Width*").or_else(|| form.strip_prefix("Height*")).is_some_and(|k| k.parse::<f64>().is_ok());
                        assert!(ok, "{} {side:?} {name}: {form}", style.id);
                    }
                }
            }
            assert!(!style.tint || matches!(style.frame, Frame::Plain | Frame::Heavy | Frame::Dashed), "a tint needs a ring to fill: {}", style.id);
        }
    }
}

#[test]
fn sides_go_round_clockwise_and_come_back() {
    let mut side = Side::Top;
    let mut seen = Vec::new();
    for _ in 0..4 {
        seen.push(side.word());
        side = side.next();
    }
    assert_eq!(seen, ["top", "right", "bottom", "left"]);
    assert_eq!(side, Side::Top);
    for s in Side::AROUND {
        assert_eq!(Side::from_word(s.word()), Some(s));
        assert_eq!(Side::from_number(f64::from(s.number())), s);
    }
    assert_eq!(Side::from_word("middle"), None);
    assert_eq!(Side::from_number(f64::NAN), Side::Top);
}

#[test]
fn a_container_has_its_role_its_settings_its_strip_and_four_connection_points() {
    let made = Made {
        id: 7,
        centre: (4.0, 3.0),
        size: (4.0, 2.0),
        style: find_style("strip").unwrap(),
        side: Side::Top,
        band: 0.3,
        margin: 0.25,
        resize: 1,
        heading: "Stage",
    };
    let shape = container_shape(&made);
    assert_eq!(shape.id, 7);
    let user = shape.sheet.sections.iter().find(|s| s.name.as_str() == "User").unwrap();
    let names: Vec<&str> = user.rows.iter().filter_map(|r| r.name.as_deref()).collect();
    assert_eq!(names, ["msvStructureType", STYLE_ROW, HEADING_ROW, MARGIN_ROW, RESIZE_ROW, LOCK_ROW]);
    let geometry = shape.sheet.sections.iter().filter(|s| s.name.as_str() == "Geometry").count();
    assert_eq!(geometry, 2, "the box and the divider");
    let connection = shape.sheet.sections.iter().find(|s| s.name.as_str() == "Connection").unwrap();
    assert_eq!(connection.rows.len(), 4);
}

#[test]
fn a_container_and_a_text_box_connect_at_the_middles_of_their_sides() {
    // Their own four ports, whatever the Rectangle master's are: the top, the left, the bottom and the right, each leaving its side.
    let want = [(0.5, 1.0, 0.0, 1.0), (0.0, 0.5, -1.0, 0.0), (0.5, 0.0, 0.0, -1.0), (1.0, 0.5, 1.0, 0.0)];
    for section in
        [crate::stencil::text_box::sides("container", "Container", 3.0, 2.0), crate::stencil::text_box::sides("text_box", "Text Box", 3.0, 2.0)]
    {
        let places: Vec<(f64, f64, f64, f64)> = section
            .rows
            .iter()
            .map(|row| {
                let number = |name: &str| row.cells.get(&CellName::new(name)).and_then(|c| c.value.as_ref()?.number()).unwrap();
                (number("X") / 3.0, number("Y") / 2.0, number("DirX"), number("DirY"))
            })
            .collect();
        assert_eq!(places, want);
    }
}
