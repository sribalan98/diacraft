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
