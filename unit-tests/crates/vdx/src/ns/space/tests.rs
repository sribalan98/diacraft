use diacraft_sheetxml::ns;

use super::*;

#[test]
fn the_namespaces_of_every_edition_are_told_apart_and_any_other_is_foreign() {
    for uri in CORE {
        assert_eq!(Space::of(Some(uri)), Space::Core, "{uri}");
    }
    assert_eq!(Space::of(None), Space::Core, "a 2002 document may declare none");
    assert_eq!(Space::of(Some("")), Space::Core);
    for uri in EXTENSION {
        assert_eq!(Space::of(Some(uri)), Space::Extension, "{uri}");
        assert_eq!(Space::of(Some(&uri.replacen("http:", "https:", 1))), Space::Extension, "{uri} as the reference prints it");
    }
    assert_eq!(Space::of(Some(&CORE[0].replacen("http:", "https:", 1))), Space::Core);
    for uri in ["urn:example:other", "{11111111-2222-3333-4444-555555555555}", ns::UNBOUND, "http://schemas.microsoft.com/visio/2003/core/", "https:"]
    {
        assert_eq!(Space::of(Some(uri)), Space::Foreign, "{uri}");
    }
}
