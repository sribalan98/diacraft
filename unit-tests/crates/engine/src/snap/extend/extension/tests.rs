use super::*;
use crate::snap::settings::OPTIONS;

#[test]
fn every_option_of_the_extension_list_is_one_kind_and_no_kind_has_none() {
    let options: Vec<&str> = OPTIONS.iter().map(|o| o.name).filter(|n| n.starts_with("ext_")).collect();
    assert_eq!(Extension::ALL.map(Extension::option).to_vec(), options, "in the order of the list");
    for kind in Extension::ALL {
        let mut s = SnapSettings::none();
        (s.snap, s.snap_extensions) = (true, true);
        assert!(!offered(&s, false), "no kind is on");
        s.put(SnapSettings::index_of(kind.option()).unwrap(), true);
        assert!(offered(&s, false) && Extension::ALL.iter().filter(|k| k.on(&s)).eq([&kind]), "{kind:?} alone");
        assert!(
            !offered(&s, true)
                && !offered(&SnapSettings { snap: false, ..s }, false)
                && !offered(&SnapSettings { snap_extensions: false, ..s }, false)
        );
    }
}
