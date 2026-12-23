use super::*;

fn offer(label: &str, section: &str, variant: Option<&str>) -> (String, String, Option<String>) {
    (label.to_owned(), section.to_owned(), variant.map(str::to_owned))
}

#[test]
fn the_card_lists_every_section_some_sheet_takes_in_the_windows_order_with_geometry_in_three_kinds() {
    let items = items_of(SheetKind::Shape, &[]);
    let labels: Vec<&str> = items.iter().map(|i| i.label.as_str()).collect();
    assert_eq!(
        labels,
        [
            "User-defined Cells",
            "Shape Data",
            "Hyperlinks",
            "Connection Points",
            "Actions",
            "Controls",
            "Geometry",
            "Ellipse",
            "Infinite Line",
            "Scratch",
            "Text Transform",
            "Layer Membership",
            "Action Tag"
        ]
    );
    assert!(items.iter().all(|i| !i.ticked), "nothing is ticked at first");
}

#[test]
fn a_box_is_on_offer_when_sheet_sections_offers_it_has_when_the_sheet_could_take_it_and_elsewhere_when_it_could_not() {
    let offers = [offer("Scratch", "Scratch", None), offer("Ellipse", "Geometry", Some("Ellipse"))];
    let on_page = items_of(SheetKind::Page, &offers);
    let state = |label: &str| on_page.iter().find(|i| i.label == label).map(|i| (i.offer, i.section.clone(), i.variant.clone()));
    assert_eq!(state("Scratch"), Some((Offer::Offered, "Scratch".to_owned(), None)));
    assert_eq!(state("Ellipse"), Some((Offer::Offered, "Geometry".to_owned(), Some("Ellipse".to_owned()))), "a Geometry kind carries its variant");
    assert_eq!(state("Hyperlinks").map(|s| s.0), Some(Offer::Has), "a page takes Hyperlinks and this one has them");
    assert_eq!(state("Connection Points").map(|s| s.0), Some(Offer::Elsewhere), "only a shape takes Connection Points");
    assert_eq!(state("Geometry").map(|s| s.0), Some(Offer::Elsewhere), "and Geometry");
}

#[test]
fn the_offers_are_read_from_the_answer_and_a_malformed_entry_is_skipped() {
    let answer = json!({"can_add": [
        {"section": "Scratch", "label": "Scratch", "variant": null},
        {"section": "Geometry", "label": "Ellipse", "variant": "Ellipse"},
        {"section": "Prop"},
        "nonsense"
    ]});
    assert_eq!(offers_of(&answer), vec![offer("Scratch", "Scratch", None), offer("Ellipse", "Geometry", Some("Ellipse"))]);
    assert!(offers_of(&json!({})).is_empty());
    assert!(offers_of(&json!({"can_add": 3})).is_empty());
}
