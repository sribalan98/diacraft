use super::*;

#[test]
fn the_gallery_has_fourteen_basic_tiles_then_eighteen_designs_with_ids_and_names_that_differ() {
    assert_eq!(STYLES.len(), 14);
    assert_eq!(CalloutStyle::decorative().len(), 18);
    assert!(STYLES.iter().all(|s| s.collection() == "basic" && s.board_place().is_none()));
    assert!(CalloutStyle::decorative().iter().all(|s| s.collection() == "decorative" && s.board_place().is_some()));
    let mut ids: Vec<&str> = CalloutStyle::all().map(|s| s.id).collect();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), 32);
    let mut names: Vec<&str> = CalloutStyle::all().map(|s| s.name).collect();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), 32);
    for style in CalloutStyle::all() {
        assert_eq!(find_style(style.id).map(|s| s.id), Some(style.id));
    }
    assert!(find_style("nothing").is_none());
}

#[test]
fn every_look_draws_at_least_one_path_and_every_row_is_a_move_a_line_an_arc_or_an_ellipse() {
    for style in &STYLES {
        let Figure::Basic(look) = style.figure else { panic!("a basic tile") };
        let figure = paths(look);
        assert!(!figure.is_empty(), "{}", style.id);
        for path in figure {
            assert!(matches!(path.rows.first(), Some(G::Move(..) | G::Ellipse { .. })), "{}: a path begins with a move or is an ellipse", style.id);
        }
    }
}

#[test]
fn a_callout_has_the_tip_in_row_one_its_figure_in_geometry_and_its_role_in_user() {
    for style in CalloutStyle::all() {
        let (width, height) = style.size();
        let frame = CalloutFrame { pin: (3.0, 4.0), width, height, tip: (-0.3, -0.4), units: 1.0 };
        let shape = callout_shape(7, style, &frame, "Text");
        let names: Vec<&str> = shape.sheet.sections.iter().map(|s| s.name.as_str()).collect();
        assert!(names.contains(&"Scratch") && names.contains(&"User"), "{names:?}");
        // A basic tile has no connection point; a decorative design keeps its four.
        assert_eq!(names.contains(&"Connection"), style.collection() == "decorative", "{}: {names:?}", style.id);
        assert_eq!(shape.children.len(), style.members(), "{}", style.id);
        let drawn = if shape.children.is_empty() { vec![&shape] } else { shape.children.iter().map(|c| &**c).collect() };
        assert!(drawn.iter().all(|s| s.sheet.sections.iter().any(|s| s.name.as_str() == "Geometry")), "{}", style.id);
        // The members take the `ID`s after the callout's, each its own.
        let ids: Vec<u32> = shape.children.iter().map(|c| c.id).collect();
        assert_eq!(ids, (8..8 + u32::try_from(ids.len()).unwrap()).collect::<Vec<_>>(), "{}", style.id);
        // The words are on the callout, or on the member on top of a design that is a group.
        let holder = shape.children.iter().next_back().map_or(&shape, |c| &**c);
        assert_eq!(holder.text.as_ref().map(|t| t.parts.len()), Some(1), "{}", style.id);
        assert_eq!(shape.children.is_empty(), shape.text.is_some(), "{}", style.id);
    }
}

#[test]
fn a_design_of_one_paint_is_a_single_shape_and_one_of_more_is_a_group_of_members() {
    let single: Vec<&str> = CalloutStyle::decorative().iter().filter(|s| s.members() == 0).map(|s| s.id).collect();
    assert_eq!(single, ["tern_whisper", "pebble_reply", "quay_elbow", "shell_murmur"]);
    let several = CalloutStyle::decorative().iter().filter(|s| s.members() > 0);
    assert!(several.map(|s| s.members()).all(|n| (3..=5).contains(&n)), "a design holds a few paints and its words");
    assert!(STYLES.iter().all(|s| s.members() == 0), "a basic callout is one shape");
}

#[test]
fn a_design_with_nothing_that_reaches_the_end_is_the_four_the_recipes_give_none() {
    let without: Vec<&str> = CalloutStyle::all().filter(|s| !s.points()).map(|s| s.id).collect();
    assert_eq!(without, ["salt_bracket", "folded_husk", "pearl_slip", "crease_flag"]);
}
