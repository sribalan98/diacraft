use super::*;

#[test]
fn a_pane_is_found_by_its_word_or_its_title() {
    assert_eq!(Pane::from_name("size_position"), Some(Pane::SizePosition));
    assert_eq!(Pane::from_name(" Size & Position "), Some(Pane::SizePosition));
    assert_eq!(Pane::from_name("PAN & ZOOM"), Some(Pane::PanZoom));
    assert_eq!(Pane::from_name("nothing"), None);
    let mut words: Vec<&str> = Pane::ALL.iter().map(|p| p.word()).collect();
    words.sort_unstable();
    words.dedup();
    assert_eq!(words.len(), Pane::ALL.len());
}
