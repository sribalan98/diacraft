use super::*;

#[test]
fn ctrl_r3_the_ten_behaviours_and_an_unknown_one() {
    let table = [
        (0, Keeps::Proportion, false, false),
        (1, Keeps::Proportion, true, false),
        (2, Keeps::Low, false, false),
        (3, Keeps::Middle, false, false),
        (4, Keeps::High, false, false),
        (5, Keeps::Proportion, false, true),
        (6, Keeps::Proportion, true, true),
        (7, Keeps::Low, false, true),
        (8, Keeps::Middle, false, true),
        (9, Keeps::High, false, true),
        // 11 is kept and read as 0.
        (11, Keeps::Proportion, false, false),
    ];
    for (code, keeps, held, hidden) in table {
        let b = Behavior::of_code(code);
        assert_eq!((b.keeps, b.held, b.hidden), (keeps, held, hidden), "{code}");
        assert_eq!(Behavior::of_number(f64::from(code)), b);
    }
    for odd in [f64::NAN, -1.0, 2.5, 1.0e9, f64::INFINITY] {
        let b = Behavior::of_number(odd);
        assert_eq!((b.code, b.keeps, b.held, b.hidden), (None, Keeps::Proportion, false, false), "{odd}");
    }
}

#[test]
fn a_placed_formula_keeps_its_behaviour_and_every_digit() {
    assert_eq!(placed_formula(Keeps::Proportion, "Width", 2.0, 0.5).as_deref(), Some("Width*0.25"));
    assert_eq!(placed_formula(Keeps::Proportion, "Height", 0.0, 0.5), None, "a share of nothing is a length");
    assert_eq!(placed_formula(Keeps::Low, "Width", 2.0, 0.5), None);
    assert_eq!(placed_formula(Keeps::Middle, "Width", 2.0, 1.5).as_deref(), Some("Width*0.5+0.5 in"));
    assert_eq!(placed_formula(Keeps::Middle, "Width", 2.0, 0.5).as_deref(), Some("Width*0.5-0.5 in"));
    assert_eq!(placed_formula(Keeps::High, "Width", 2.0, 1.5).as_deref(), Some("Width-0.5 in"));
    assert_eq!(placed_formula(Keeps::High, "Width", 2.0, 2.5).as_deref(), Some("Width+0.5 in"));
    assert_eq!(placed_formula(Keeps::Proportion, "Width", 3.0, 1.0).as_deref(), Some(format!("Width*{}", 1.0 / 3.0)).as_deref());
    assert_eq!(placed_formula(Keeps::Middle, "Width", 2.0, f64::NAN), None);
    assert_eq!(digits(-0.0), "0");
}

#[test]
fn a_width_under_the_same_place_threshold_is_still_a_share() {
    let formula = placed_formula(Keeps::Proportion, "Width", 5.0e-10, 2.5e-10).expect("a width that is not zero is still a share");
    assert!(formula.starts_with("Width*"), "{formula}");
}

#[test]
fn a_plan_past_the_write_cap_is_refused_not_cut() {
    let one = serde_json::json!({ "page": 1, "cell": "Width", "formula": "1" });
    let mut items = vec![one; crate::draw::sheet::MAX_WRITES];
    items.push(serde_json::json!({ "page": 1, "cell": "Width", "formula": "1" }));
    let answer = serde_json::json!({ "writes": items });
    let refused = match writes_of(&answer) {
        Ok(writes) => panic!("a plan past the cap was cut to {} writes", writes.len()),
        Err(problem) => problem,
    };
    assert!(refused.message.contains("4096"), "{}", refused.message);
}

#[test]
fn a_held_axis_stays_and_a_free_one_follows() {
    let handle = ControlHandle {
        index: 0,
        row: RowKey::name("Length"),
        local: (1.0, 0.0),
        at: (0.0, 0.0),
        x: Behavior::of_code(2),
        y: Behavior::of_code(1),
        visible: true,
        can_glue: true,
        tip: String::new(),
    };
    assert_eq!(constrained(&handle, (1.5, 0.7)), (1.5, 0.0));
    assert_eq!(handle.label(), "Length");
    let ix = ControlHandle { row: RowKey::Ix(0), ..handle };
    assert_eq!(ix.label(), "Row_1");
}
