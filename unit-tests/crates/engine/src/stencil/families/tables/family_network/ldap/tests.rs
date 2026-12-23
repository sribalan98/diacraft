//! LDAP Objects: an entry's rows in the order its spec reads them, and the object class each stands for.

use diacraft_doc::Owner;

use super::super::tests::{drawing, drop_at, page};
use crate::stencil::family_network::ldap::object_class;

/// The names and the texts of the `User` rows of shape `id`, in the order its master holds them.
fn user_rows(s: &crate::Session, id: u32) -> Vec<(String, String)> {
    let doc = s.document().unwrap();
    let page = doc.pages.iter().next().unwrap().id;
    let shape = doc.shape(&doc.find_shape(Owner::Page(page), id).unwrap()).unwrap();
    let master = doc.master(shape.master.unwrap()).unwrap();
    let top = master.shapes.iter().next().unwrap();
    let section = top.sheet.sections.iter().find(|s| s.name.as_str() == "User").unwrap();
    section
        .rows
        .iter()
        .map(|r| {
            let value = r
                .cells
                .iter()
                .find(|(n, _)| n.as_str() == "Value")
                .and_then(|(_, c)| c.value.as_ref().map(|v| v.text().to_owned()))
                .unwrap_or_default();
            (r.name.as_deref().unwrap_or("").to_owned(), value)
        })
        .collect()
}

#[test]
fn ld_r8_an_entry_holds_its_rows_in_the_order_its_spec_reads_them_and_shows_its_class_name() {
    let mut s = drawing("metric");
    let id = drop_at(&mut s, "ldap", "ldap.person", 4.0, 4.0);
    let rows = user_rows(&s, id);
    let names: Vec<&str> = rows.iter().map(|(n, _)| n.as_str()).collect();
    // M12's twenty rows, in its order, then DiaCraft's ObjectClass.
    let want = [
        "DirType",
        "DirBehavior",
        "Name",
        "ClassGUID",
        "ModelGUID",
        "DocumentGUID",
        "ClassName",
        "ParentGUID",
        "AL_PrefLayout",
        "AL_WantAutoLayout",
        "AL_ChildLayoutStyle",
        "AL_Justification",
        "AL_JustOffset",
        "AL_cyBtwnSubs",
        "AL_cyBelowParent",
        "AL_cxBtwnSubs",
        "AL_cxBtwnAssts",
        "AL_PropJustOffset",
        "Error",
        "LineError",
        "ObjectClass",
    ];
    assert_eq!(names, want);
    let text = |name: &str| rows.iter().find(|(n, _)| n == name).map(|(_, v)| v.clone()).unwrap();
    assert_eq!(text("ClassName"), "Person");
    assert_eq!(text("ObjectClass"), "person");
    let page = page(&s);
    let shown = crate::draw::shown_text_view(s.document().unwrap(), page, id).unwrap();
    assert_eq!(shown.chars, "Person", "the class name is the text");
}

#[test]
fn ld_r9_each_entry_stands_for_its_standard_object_class() {
    for (master, class) in [
        ("country-region", "country"),
        ("organizational-unit", "organizationalUnit"),
        ("inetorg-person", "inetOrgPerson"),
        ("group-of-unique-names", "groupOfUniqueNames"),
        ("crl-distribution-point", "cRLDistributionPoint"),
        ("dsa", "dSA"),
        ("application-entity", "applicationEntity"),
        ("unknown", ""),
        ("generic-object", ""),
    ] {
        assert_eq!(object_class(master), class, "{master}");
    }
    let mut s = drawing("metric");
    let id = drop_at(&mut s, "ldap", "ldap.group-of-names", 4.0, 4.0);
    let rows = user_rows(&s, id);
    assert!(rows.iter().any(|(n, v)| n == "ObjectClass" && v == "groupOfNames"), "{rows:?}");
}
