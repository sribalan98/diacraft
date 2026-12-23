use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;

use super::*;

#[test]
fn a_title_says_its_key_once() {
    assert_eq!(titled("Paste", Some("Ctrl+V")), "Paste (Ctrl+V)");
    assert_eq!(titled("Paste (Ctrl+V)", Some("Ctrl+V")), "Paste (Ctrl+V)");
    assert_eq!(titled("Open (recent)", Some("Ctrl+O")), "Open (recent) (Ctrl+O)");
    assert_eq!(titled("Bold", None), "Bold");
}

#[test]
fn a_reason_starts_with_a_capital() {
    assert_eq!(capitalised("nothing is selected"), "Nothing is selected");
    assert_eq!(capitalised(""), "");
}

#[test]
fn a_none_row_of_the_map_ends_the_search_and_a_place_with_no_row_goes_on() {
    let map = diacraft_help::embedded().map();
    let (place, id) = map
        .rows()
        .iter()
        .find_map(|r| match &r.target {
            MapTarget::Topic { id, .. } => Some((r.place.clone(), id.clone())),
            MapTarget::None { .. } => None,
        })
        .expect("the map has a topic");
    let unknown = Place::Ribbon("NoSuchControl".to_owned());
    assert_eq!(topic_of(&[unknown.clone(), place]).map(|(topic, _)| topic), Some(id));
    assert_eq!(topic_of(&[unknown]), None);
}

/// A window of one button whose supertip has the place that gives `link`, with the pointer rested on it until the tip is up.
fn tip_over_a_button(link: Option<Link>) -> Harness<'static> {
    let tip = Supertip { title: "Tip title".to_owned(), description: Some("What the tool does".to_owned()), notes: Vec::new() };
    let fonts = |ctx: &egui::Context| ctx.set_fonts(crate::fonts::font_definitions());
    let mut harness = Harness::builder().with_context_setup(fonts).build_ui(move |ui| {
        let resp = ui.button("Tool");
        supertip(&resp, Spot::Pointer, false, &tip, || link.clone());
    });
    harness.get_by_label("Tool").hover();
    harness.run_steps(8);
    harness
}

#[test]
fn a_tip_whose_place_has_no_topic_has_no_link() {
    let without = tip_over_a_button(None);
    assert!(without.query_by_label("What the tool does").is_some(), "the tip is up");
    assert!(without.query_by_label("Learn more").is_none(), "a place with no topic gives no link");
    let with = tip_over_a_button(Some(("any-topic".to_owned(), None)));
    assert!(with.query_by_label("Learn more").is_some(), "a place with a topic gives the link");
}
