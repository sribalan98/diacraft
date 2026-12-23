use super::*;

#[test]
fn a_fix_has_the_words_of_its_button() {
    let fix = |action: &str| FixView { action: action.to_owned(), command: String::new(), params: Value::Null };
    assert_eq!(fix("delete_connector").words(), "Delete Connector");
    assert_eq!(fix("select_both").words(), "Select Both");
    assert_eq!(fix("other").words(), "Fix");
}
