use super::*;

#[test]
fn the_words_are_the_shapes_where_the_data_on_the_frame_says_so_and_nowhere_else() {
    let pairs = |pairs: &[(&str, &str)]| -> Vec<(String, String)> { pairs.iter().map(|(k, v)| ((*k).to_owned(), (*v).to_owned())).collect() };
    assert!(are_the_shapes(&pairs(&[("id", "1"), ("words", "image")])));
    assert!(!are_the_shapes(&pairs(&[("id", "1")])));
    assert!(!are_the_shapes(&pairs(&[("words", "1")])), "a word a later version may write");
    assert!(!are_the_shapes(&pairs(&[("name", "image")])));
    assert!(!are_the_shapes(&[]));
}
