use super::*;

/// The formula of a pin, none for a number.
fn formula_of(w: &Written) -> Option<&str> {
    (!w.0.is_empty()).then_some(w.0.as_str())
}

#[test]
fn the_pins_of_an_own_place_refer_only_to_the_cells_its_place_needs_and_are_read_back_from_them() {
    let (gap, wide, own) = (Gap { length: 0.0625, per_inch: 1.0 }, (2.0, 0.5), (1.0, 0.25));
    for (h, v) in Horizontal::ALL.into_iter().zip(Vertical::ALL) {
        let (across, up) = (own_across("Sheet.4!Width", wide, h, 0.0, &gap), own_up("Sheet.4!Height", own, v, 0.0, &gap));
        assert_eq!(refers_of(&across.0, 4, Axis::Across), across_refers(h), "{h:?}: {}", across.0);
        assert_eq!(refers_of(&up.0, 4, Axis::Up), up_refers(v), "{v:?}: {}", up.0);
        assert_eq!(read_across(formula_of(&across), across.1, 4, 2.0, 0.001), Some(h), "{h:?}: {}", across.0);
        assert_eq!(read_up(formula_of(&up), up.1, 4, 1.0, 0.001), Some(v), "{v:?}: {}", up.0);
        assert!(ours_across(formula_of(&across), across.1, 4, h, 0.0) && ours_up(formula_of(&up), up.1, 4, v, 0.0), "{h:?} {v:?}");
    }
    // The values: the room stands between the shape and an item outside it, and Left Edge and Bottom Edge are numbers.
    assert_eq!(own_across("S", wide, Horizontal::FarLeft, 0.0, &gap).1, -0.25 - 0.0625);
    assert_eq!(own_across("S", wide, Horizontal::FarRight, 0.0, &gap).1, 2.0 + 0.25 + 0.0625);
    assert_eq!(own_up("S", own, Vertical::Above, 0.0, &gap).1, 1.0 + 0.125 + 0.0625);
    assert_eq!(own_across("S", wide, Horizontal::LeftEdge, 0.25, &gap), (String::new(), 0.25));
    assert_eq!(own_up("S", own, Vertical::BottomEdge, 0.0, &gap), (String::new(), 0.0));
    // A place of a number that is not 0 is none of the edges.
    assert_eq!(read_across(None, 0.5, 4, 2.0, 0.001), None);
    assert!(!ours_across(None, 0.5, 4, Horizontal::LeftEdge, 0.1181) && ours_across(None, -0.1181, 4, Horizontal::LeftEdge, 0.1181));
}

#[test]
fn a_pin_is_told_ours_from_a_pin_a_person_wrote_by_the_cells_it_refers_to() {
    assert!(in_diacraft_form_across(&squeezed("Sheet.4!Width*1+Width*0.5+ThePage!User.msvDGCalloutGap"), 4));
    assert!(!in_diacraft_form_across(&squeezed("Sheet.4!Width*1.5"), 4));
    assert!(in_diacraft_form_up(&squeezed("Sheet.4!Height*0.5+(Height)*0.5-(0)-Height*0.5"), 4));
    // The reference's form of Far Right, with a gap scaled to the drawing, and one over another shape's width.
    assert_eq!(refers_of("Sheet.4!Width+Width*0.5+ThePage!User.msvDGCalloutGap*2", 4, Axis::Across), across_refers(Horizontal::FarRight));
    assert_eq!(refers_of("Sheet.9!Width", 4, Axis::Across), BTreeSet::from([Refers::Other]));
    assert!(!ours_across(Some("Sheet.4!Width*1.5"), 3.0, 4, Horizontal::FarRight, 0.0), "a person's formula over the shape alone is not Far Right's");
}
