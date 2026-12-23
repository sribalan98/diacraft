use super::*;

#[test]
fn a_unique_id_in_braces_is_told_from_any_other_text() {
    assert!(is_braced_guid("{0F1E2D3C-4B5A-6978-8796-A5B4C3D2E1F0}"));
    for text in
        ["", "{}", "0F1E2D3C-4B5A-6978-8796-A5B4C3D2E1F0", "{0F1E2D3C4B5A-6978-8796-A5B4C3D2E1F0}", "{0F1E2D3C-4B5A-6978-8796-A5B4C3D2E1FG}", "{é}"]
    {
        assert!(!is_braced_guid(text), "{text}");
    }
    assert_eq!(guid_key("{0F1E-a}"), "0f1e-a");
}
