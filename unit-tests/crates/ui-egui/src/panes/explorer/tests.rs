use super::*;

#[test]
fn branches_are_found_by_word_or_title_and_the_pages_start_unfolded() {
    assert_eq!(Branch::from_name("masters"), Some(Branch::Masters));
    assert_eq!(Branch::from_name(" Line Ends "), Some(Branch::LineEnds));
    assert_eq!(Branch::from_name("nothing"), None);
    let state = ExplorerState::default();
    assert!(state.is_open(Branch::ForegroundPages) && !state.is_open(Branch::Styles));
    let mut words: Vec<&str> = Branch::ALL.iter().map(|b| b.word()).collect();
    words.sort_unstable();
    words.dedup();
    assert_eq!(words.len(), Branch::ALL.len());
}
