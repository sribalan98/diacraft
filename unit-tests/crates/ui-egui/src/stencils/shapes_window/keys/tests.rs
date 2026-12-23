use super::*;

#[test]
fn each_part_has_a_word_and_a_stop_from_the_top() {
    let parts =
        [Part::Collapse, Part::Search, Part::More, Part::Title("basic".into()), Part::Tile("file-1\u{1}5".into()), Part::Results("plumbing".into())];
    let words: Vec<String> = parts.iter().map(Part::word).collect();
    assert_eq!(words, ["collapse", "search", "more", "title:basic", "tile:5", "moreResults:plumbing"]);
    assert_eq!(parts.iter().map(stop).collect::<Vec<_>>(), [0, 1, 2, 3, 4, 5]);
    assert_eq!(stop(&Part::Expand), stop(&Part::Collapse));
    assert!(Part::Search.filter().is_none(), "the box keeps egui's own");
    assert!(Part::Tile("a".into()).filter().is_some_and(|f| f.tab && f.escape && f.horizontal_arrows));
    assert!(Part::More.filter().is_some_and(|f| f.tab && !f.horizontal_arrows && !f.escape));
    assert!(Part::Results("a".into()).filter().is_some_and(|f| f.tab && !f.horizontal_arrows && !f.escape));
}
