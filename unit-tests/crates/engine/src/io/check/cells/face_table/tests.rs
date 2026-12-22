use super::*;

use super::super::tests::tabled;

#[test]
fn a_face_table_finds_the_first_face_of_an_id_and_else_the_face_at_that_place() {
    let doc = tabled();
    let table = FaceTable::of(&doc);
    assert_eq!(table.face_of("5").as_deref(), Some("arial"), "the first face of ID 5");
    assert_eq!(table.face_of("2").as_deref(), Some("mono"), "no face has ID 2: the face at place 2");
    assert_eq!(table.face_of("0").as_deref(), Some("arial"), "no face has ID 0: the face at place 0");
    assert_eq!(table.face_of("3"), None, "no face has ID 3 and no place 3 is there");
    assert_eq!(table.face_of("Arial"), None, "a name is no number");
    assert_eq!(table.face_of("1.5"), None);
    assert_eq!(table.face_of("-1"), None);
}
