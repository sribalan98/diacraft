use super::*;
use diacraft_doc::Owner;

#[test]
fn the_lines_of_a_text_are_read_no_further_than_the_characters_that_are_measured() {
    // A master's text is walked for every position of a page.
    let parts = vec![
        TextPart::Cp(0),
        TextPart::Chars("a".repeat(MAX_FITTED_CHARS + 1).into()),
        TextPart::Chars("\nmore".into()),
        TextPart::Cp(7),
        TextPart::Chars("b".into()),
    ];
    let read = dropped_lines(Some(&Text { parts, ..Text::default() }), |_| None);
    assert_eq!(read.keys().copied().collect::<Vec<_>>(), [0], "{read:?}");
}

/// 7: the user rows a change takes off a member, and the sizes written on its words once they are fitted, are cells the change writes.
#[test]
fn the_budget_of_a_positions_members_counts_the_rows_removed_and_the_sizes_fitted_later() {
    let at = ShapeRef { owner: Owner::Page(1), path: vec![0, 0] };
    let plan = Plan {
        puts: vec![(user_addr("a"), constant(1.0)), (user_addr("b"), constant(1.0))],
        removes: vec![user_addr("c")],
        user_removes: ["d", "e", "f"].map(str::to_owned).into_iter().collect(),
        ..Plan::default()
    };
    let rows = vec![in_row("Character", 0, "Size"), in_row("Character", 1, "Size")];
    let members = MemberPlans {
        plans: vec![(at.clone(), 2, plan)],
        // Two rows and the row that remembers the size, on the one member whose words are fitted; none on the member with no row to size.
        fitted: Some(Fitted { id: 1, parts: vec![(at.clone(), rows), (at, Vec::new())], own_sizes: true, chars: 0 }),
    };
    assert_eq!(members.cells_written(), 2 + 1 + 3 + 3);
}

/// A chart of the most positions a style takes, of the card with the most members (Compact's), can take the style away again: the cells charged for one position's members are no
/// more than the average the total allows.
#[test]
fn a_compact_positions_default_is_within_the_members_budget_of_each_position() {
    let mut s = crate::Session::new();
    s.execute("file.new", &serde_json::json!({})).unwrap();
    let dropped = s.execute("shape.drop", &serde_json::json!({"master": "orgchart-compact.executive", "page": 1, "x": 4.0, "y": 5.0})).unwrap();
    let id = u32::try_from(dropped["id"].as_u64().unwrap()).unwrap();
    s.execute("orgchart.change_style", &serde_json::json!({"style": "tide-ledger"})).unwrap();
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(1), id).unwrap();
    let parts = org_group::parts(doc, &at);
    let members = plan_members(doc, &Resolver::new(doc), (id, &at), &parts, None, true).unwrap();
    let cells = members.cells_written();
    assert!(cells <= MAX_MEMBER_CELLS / MAX_STYLED, "{cells} cells for the members of one position");
}

#[test]
fn the_name_and_the_title_are_found_by_the_formulas_of_their_fields_not_by_their_rows() {
    // A family's text with the title first (Tab's), in row 0, and the name below it, in row 1.
    let parts = vec![
        TextPart::Cp(0),
        TextPart::Fld { ix: 4, text: "Title".into() },
        TextPart::Chars("\n".into()),
        TextPart::Cp(1),
        TextPart::Fld { ix: 3, text: "Name".into() },
    ];
    let text = Text { parts, ..Text::default() };
    let role = |ix: u32| match ix {
        3 => Some(Role::Name),
        4 => Some(Role::Title),
        _ => None,
    };
    let read = dropped_lines(Some(&text), role);
    assert_eq!((read.get(&0), read.get(&1)), (Some(&Role::Title), Some(&Role::Name)), "{read:?}");
    assert_eq!(field_rows(Some(&text), role), HashSet::from([0, 1]));
    // With no fields, the lines say it: the first line is the name's.
    let read = dropped_lines(Some(&text), |_| None);
    assert_eq!((read.get(&0), read.get(&1)), (Some(&Role::Name), Some(&Role::Title)), "{read:?}");
    // The sizes are the master's: its row, else its line's row, else its row 0; with no master size at all, the 8 pt both lines of a position drop with.
    let drops = Drops { rows: HashMap::from([(0, 9.0 / 72.0)]), name: None, title: Some(9.0 / 72.0) };
    assert_eq!((drops.size(0, Role::Name), drops.size(3, Role::Title), drops.size(4, Role::Name)), (9.0 / 72.0, 9.0 / 72.0, 9.0 / 72.0));
    assert_eq!((Drops::default().size(0, Role::Name), Drops::default().size(1, Role::Title)), (8.0 / 72.0, 8.0 / 72.0));
}

#[test]
fn the_member_budget_is_one_for_each_position_under_one_for_the_change() {
    assert_eq!((MAX_POSITION_CELLS, MAX_MEMBER_CELLS), (4_096, 320_000));
    assert!(member_budget(7, MAX_POSITION_CELLS, MAX_MEMBER_CELLS).is_ok());
    let one = member_budget(7, MAX_POSITION_CELLS + 1, MAX_POSITION_CELLS + 1).unwrap_err().message;
    assert!(one.contains("4096") && one.contains("position 7"), "{one}");
    let all = member_budget(9, 50, MAX_MEMBER_CELLS + 1).unwrap_err().message;
    assert!(all.contains("320000") && all.contains("position 9"), "{all}");
}

#[test]
fn a_fields_role_is_read_from_its_formula() {
    for (formula, want) in [
        ("Prop.Name", Some(Role::Name)),
        ("=prop.name", Some(Role::Name)),
        (" Prop.Title.Value ", Some(Role::Title)),
        ("Sheet.12!Prop.Name", Some(Role::Name)),
        ("=Sheet.5!prop.title.value", Some(Role::Title)),
        ("Sheet.5!Prop.Department", None),
        ("Prop.Department", None),
        ("Prop.Names", None),
        ("", None),
        ("é.Value", None),
    ] {
        assert_eq!(org_group::field_role(formula), want, "{formula:?}");
    }
}
