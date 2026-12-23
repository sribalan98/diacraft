use super::*;

#[test]
fn a_section_is_found_by_its_name_in_any_case() {
    assert_eq!(FillLineSection::from_name(" line "), Some(FillLineSection::Line));
    assert_eq!(FillLineSection::from_name("FILL"), Some(FillLineSection::Fill));
    assert_eq!(FillLineSection::from_name("Shadow"), None);
}
