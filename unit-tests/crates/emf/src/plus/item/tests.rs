use super::*;

#[test]
fn object_flags_hold_the_type_and_the_id() {
    assert_eq!(object_flags(kind::PATH, 0), 0x0300);
    assert_eq!(object_flags(kind::PEN, 1), 0x0201);
    assert_eq!(object_flags(kind::PATH, 2), 0x0302);
    assert_eq!(object_flags(0xFF, 0xFF), 0x7FFF, "the type is seven bits");
}
