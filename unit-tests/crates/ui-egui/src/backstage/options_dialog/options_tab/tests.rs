use super::*;

use crate::backstage::options_dialog::SECTIONS;

#[test]
fn the_list_is_the_one_the_specification_gives_and_the_built_sections_work() {
    assert_eq!(SECTIONS.len(), 10);
    assert!(SECTIONS.contains(&WORKING));
    for tab in OptionsTab::ALL {
        assert!(SECTIONS.contains(&tab.name()), "{} is in the list", tab.name());
    }
    #[cfg(not(target_arch = "wasm32"))]
    assert_eq!(OptionsTab::from_name("save"), Some(OptionsTab::Save));
    assert_eq!(OptionsTab::from_name(" customize ribbon "), Some(OptionsTab::CustomizeRibbon));
    assert_eq!(OptionsTab::from_name("advanced"), Some(OptionsTab::Advanced));
    assert_eq!(OptionsTab::from_name("General"), Some(OptionsTab::General));
    assert_eq!(OptionsTab::from_name("Proofing"), Some(OptionsTab::Proofing));
    assert_eq!(OptionsTab::from_name("Accessibility"), None);
}
