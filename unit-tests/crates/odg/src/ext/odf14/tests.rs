use super::*;

const TABLE: &str = include_str!("tests.tsv");

fn rows(case: &str, count: usize) -> Vec<diacraft_testkit_base::tsv::Row> {
    let rows: Vec<_> = diacraft_testkit_base::tsv::rows(TABLE).into_iter().filter(|row| row.get("case") == case).collect();
    assert_eq!(rows.len(), count, "{case}");
    rows
}

#[test]
fn an_attribute_of_the_standards_namespaces_is_refused_on_a_properties_element_unless_the_schemas_of_1_2_and_1_4_give_it_there() {
    const DRAW: &str = "urn:oasis:names:tc:opendocument:xmlns:drawing:1.0";
    // The five the schemas give: the two of a paragraph's properties, `relative-tab-stop-position` (1.4's), and the two of a text's.
    for row in rows("properties", 5) {
        let (holder, local) = (row.get("holder"), row.get("local"));
        assert!(!refused_on_properties(holder, TEXT_URI, local), "{holder} {local}");
    }
    // Another element's, the same name on the other element, a name of 1.0, and the standard's other namespaces (a graphic's own, the W3C's) are refused.
    assert!(refused_on_properties("paragraph-properties", TEXT_URI, "display"));
    assert!(refused_on_properties("text-properties", TEXT_URI, "number-lines"));
    assert!(refused_on_properties("paragraph-properties", TEXT_URI, "enable-numbering"));
    assert!(refused_on_properties("text-properties", DRAW, "fill-color"));
    assert!(refused_on_properties("text-properties", "http://www.w3.org/2000/svg", "stroke-width"));
    assert!(refused_on_properties("text-properties", "http://www.w3.org/1999/xlink", "href"));
    // A producer's namespace, no namespace, a URI that only looks like the standard's, and the empty one are foreign markup, and no case of this.
    for uri in [
        "urn:org:documentfoundation:names:experimental:office:xmlns:loext:1.0",
        "http://openoffice.org/2009/office",
        "",
        "urn:example:text",
        "urn:oasis:names:tc:opendocument",
    ] {
        assert!(!refused_on_properties("paragraph-properties", uri, "enable-numbering"), "{uri:?}");
    }
}

#[test]
fn the_carrier_of_an_attribute_and_the_attribute_a_carrier_stands_for_are_each_the_other_s() {
    assert_eq!(carrier_on_properties("paragraph-properties", TEXT_URI, "enable-numbering"), Some("older-enable-numbering"));
    assert_eq!(carried_on_properties("paragraph-properties", "older-enable-numbering"), Some(("text:enable-numbering", TEXT_URI)));
    // Only on the element it is carried for, and in the namespace it is the attribute of.
    assert_eq!(carrier_on_properties("text-properties", TEXT_URI, "enable-numbering"), None);
    assert_eq!(carrier_on_properties("paragraph-properties", "urn:example:text", "enable-numbering"), None);
    assert_eq!(carrier_on_properties("paragraph-properties", TEXT_URI, "other"), None);
    assert_eq!(carried_on_properties("text-properties", "older-enable-numbering"), None);
    assert_eq!(carried_on_properties("paragraph-properties", "older-other"), None);
    // Every carried attribute is one that is refused, and the name that is read back is the one the carrier was made for.
    for (holder, uri, local, carrier, qname) in CARRIED_ON_PROPERTIES {
        assert!(refused_on_properties(holder, uri, local), "{holder} {local}");
        assert_eq!(carrier_on_properties(holder, uri, local), Some(carrier));
        assert_eq!(carried_on_properties(holder, carrier), Some((qname, uri)));
        assert_eq!(qname.split_once(':').map(|(_, l)| l), Some(local));
    }
}

/// **A weight 1.4 has no value for is the nearest it lists, on the side of 600 it is on** (100 to 500 are not bold, 600 to 900 are), a tie to the lighter weight; a value it lists is none.
#[test]
fn a_weight_is_the_nearest_the_schema_lists_on_the_side_of_600_it_is_on() {
    let w = |v: &str| form_14(Listed::Weight, v);
    for taken in ["normal", "bold", "100", "200", "300", "400", "500", "600", "700", "800", "900"] {
        assert_eq!(w(taken), None, "{taken}");
    }
    for row in rows("nearest", 23) {
        let (value, nearest) = (row.get("value"), row.get("nearest"));
        assert_eq!(w(value), Some(nearest), "{value:?}");
    }
}

#[test]
fn a_slant_and_a_variant_are_the_word_they_differ_from_by_case_or_else_normal() {
    let (s, v) = (|x: &str| form_14(Listed::Slant, x), |x: &str| form_14(Listed::Variant, x));
    assert_eq!((s("normal"), s("italic"), s("oblique")), (None, None, None));
    assert_eq!((v("normal"), v("small-caps")), (None, None));
    assert_eq!((s("Italic"), s(" OBLIQUE"), s("slanted"), s("")), (Some("italic"), Some("oblique"), Some("normal"), Some("normal")));
    assert_eq!((v("SMALL-CAPS"), v("small caps"), v("")), (Some("small-caps"), Some("normal"), Some("normal")));
}

/// Every value the function gives is one the schema lists (so a second pass changes nothing), and a carrier is still the value's only while the attribute beside it is what the writer wrote.
#[test]
fn what_form_14_gives_is_listed_and_a_carrier_is_used_only_while_it_stands_for_the_attribute() {
    for kind in [Listed::Weight, Listed::Slant, Listed::Variant] {
        for value in ["250", "x", "", "Bold", "1e3", "-1", "599.99", "italic ", "SMALL-CAPS"] {
            if let Some(form) = form_14(kind, value) {
                assert_eq!(form_14(kind, form), None, "{kind:?} {value:?} gives {form:?}, which 1.4 takes");
            }
        }
    }
    assert_eq!(carried_still(Listed::Weight, "250", "200"), Some("250"));
    assert_eq!(carried_still(Listed::Weight, "250", "bold"), None, "another program changed the weight");
    assert_eq!(carried_still(Listed::Weight, "250", "250"), None, "the writer never writes the value it carries");
    assert_eq!(carried_still(Listed::Weight, "bold", "bold"), None, "a value 1.4 takes has no carrier");
    assert_eq!(carried_still(Listed::Slant, "slanted", "normal"), Some("slanted"));
}

#[test]
fn the_five_attributes_of_the_group_are_listed_with_their_own_carriers() {
    for (space, local, kind, carrier) in LISTED {
        assert_eq!(listed(space, local), Some((kind, carrier)));
        assert!(is_value_carrier(carrier));
        assert_eq!(carrier, format!("older-{local}"));
        // The same name in the other vocabulary is another attribute.
        let other = if space == Space::Fo { Space::Style } else { Space::Fo };
        assert_eq!(listed(other, local), None, "{local}");
    }
    assert_eq!(listed(Space::Fo, "font-size"), None);
    assert!(!is_value_carrier("older-enable-numbering") && !is_value_carrier("font-weight"));
    assert_eq!(
        (space_of(FO_URI), space_of(FO_URI_W3C), space_of(STYLE_URI), space_of(TEXT_URI)),
        (Some(Space::Fo), Some(Space::Fo), Some(Space::Style), None)
    );
}
