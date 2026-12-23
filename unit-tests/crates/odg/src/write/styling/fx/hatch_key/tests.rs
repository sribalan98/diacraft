use super::super::*;

#[test]
fn the_element_of_a_hatch_names_its_lines_and_its_colour() {
    let two = HatchKey { pattern: 4, rgb: 0x202020 }.element("draw", "");
    assert_eq!(
        two,
        "<draw:hatch draw:name=\"DiaCraft_20_hatch_20_4_20_202020\" draw:display-name=\"DiaCraft hatch 4 202020\" draw:style=\"double\" draw:color=\"#202020\" draw:distance=\"0.058926in\" draw:rotation=\"45deg\"/>"
    );
    assert!(HatchKey { pattern: 15, rgb: 0 }.element("draw", "").contains("draw:rotation=\"135deg\""));
    assert_eq!(HatchKey { pattern: 9, rgb: 0 }.element("draw", ""), "");
}
