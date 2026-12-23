use super::*;

const DIA: &str = diacraft_doc::DIACRAFT_URN;

fn bindings(pairs: &[(&str, &str)]) -> Bindings {
    pairs.iter().map(|(p, u)| ((*p).to_owned(), (*u).to_owned())).collect()
}

fn standard() -> Bindings {
    bindings(&[
        ("style", "urn:oasis:names:tc:opendocument:xmlns:style:1.0"),
        ("fo", "urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0"),
        ("text", "urn:oasis:names:tc:opendocument:xmlns:text:1.0"),
        ("draw", "urn:oasis:names:tc:opendocument:xmlns:drawing:1.0"),
    ])
}

fn style(holder: &str, attrs: &[(&str, &str)]) -> El {
    El {
        name: "style:style".to_owned(),
        attrs: vec![("style:name".to_owned(), "P9".to_owned())],
        children: vec![Node::El(El {
            name: holder.to_owned(),
            attrs: attrs.iter().map(|(k, v)| ((*k).to_owned(), (*v).to_owned())).collect(),
            children: Vec::new(),
        })],
    }
}

fn attrs_of(style: &El) -> Vec<(String, String)> {
    style.children.iter().find_map(|c| if let Node::El(e) = c { Some(e.attrs.clone()) } else { None }).unwrap_or_default()
}

fn pair(k: &str, v: &str) -> (String, String) {
    (k.to_owned(), v.to_owned())
}

/// `text:enable-numbering` moves to its carrier in the place it stood, and the prefix is declared on the element.
#[test]
fn enable_numbering_moves_to_its_carrier_in_its_place_and_the_prefix_is_declared() {
    let mut s = style("style:paragraph-properties", &[("fo:text-align", "center"), ("text:enable-numbering", "false"), ("fo:margin-left", "1cm")]);
    let mut work = WriteWork::default();
    assert_eq!(in_1_4_form(&mut s, &standard(), &mut work).unwrap(), 0);
    assert_eq!(
        attrs_of(&s),
        [
            pair("xmlns:diacraft", DIA),
            pair("fo:text-align", "center"),
            pair("diacraft:older-enable-numbering", "false"),
            pair("fo:margin-left", "1cm")
        ]
    );
    assert!(work.forms_1_4);
    // Where the prefix is DiaCraft's already, no declaration is made; where it is another namespace's and an attribute of the element needs it so, no carrier is written and the attribute is counted.
    let mut s = style("style:paragraph-properties", &[("text:enable-numbering", "true")]);
    let mut bound = standard();
    bound.insert("diacraft".to_owned(), DIA.to_owned());
    assert_eq!(in_1_4_form(&mut s, &bound, &mut WriteWork::default()).unwrap(), 0);
    assert_eq!(attrs_of(&s), [pair("diacraft:older-enable-numbering", "true")]);
    let mut s = style("style:paragraph-properties", &[("text:enable-numbering", "true"), ("diacraft:other", "1")]);
    let mut other = standard();
    other.insert("diacraft".to_owned(), "urn:example:other".to_owned());
    let mut work = WriteWork::default();
    assert_eq!(in_1_4_form(&mut s, &other, &mut work).unwrap(), 1, "the carrier cannot be written: the prefix means another namespace");
    assert_eq!(attrs_of(&s), [pair("diacraft:other", "1")]);
    assert!(!work.forms_1_4, "nothing was carried");
}

/// An attribute no version of the schema has a place for and that has no carrier is left out and counted; one of `fo`, `style`, a foreign namespace or none is let be.
#[test]
fn an_attribute_with_no_place_and_no_carrier_is_left_out_and_the_others_are_let_be() {
    let mut s = style(
        "style:paragraph-properties",
        &[
            ("draw:fill-color", "#ff0000"),
            ("fo:text-align", "center"),
            ("style:writing-mode", "lr-tb"),
            ("ex:note", "x"),
            ("plain", "y"),
            ("text:number-lines", "true"),
        ],
    );
    let mut outer = standard();
    outer.insert("ex".to_owned(), "urn:example:ex".to_owned());
    let mut work = WriteWork::default();
    assert_eq!(in_1_4_form(&mut s, &outer, &mut work).unwrap(), 1);
    assert_eq!(
        attrs_of(&s),
        [
            pair("fo:text-align", "center"),
            pair("style:writing-mode", "lr-tb"),
            pair("ex:note", "x"),
            pair("plain", "y"),
            pair("text:number-lines", "true")
        ]
    );
    assert!(!work.forms_1_4, "nothing was written in another form");
}

/// A weight 1.4 lists no value for is the nearest, its value at the end of the element in a carrier; a value 1.4 takes, an element that holds none and other elements are let be.
#[test]
fn a_weight_is_written_as_the_nearest_value_and_carried_and_a_valid_one_is_let_be() {
    let mut s = style(
        "style:text-properties",
        &[("fo:font-weight", "250"), ("fo:font-style", "italic"), ("style:font-weight-complex", "heavy"), ("fo:color", "#fff")],
    );
    let mut work = WriteWork::default();
    assert_eq!(in_1_4_form(&mut s, &standard(), &mut work).unwrap(), 0);
    assert_eq!(
        attrs_of(&s),
        [
            pair("xmlns:diacraft", DIA),
            pair("fo:font-weight", "200"),
            pair("fo:font-style", "italic"),
            pair("style:font-weight-complex", "normal"),
            pair("fo:color", "#fff"),
            pair("diacraft:older-font-weight", "250"),
            pair("diacraft:older-font-weight-complex", "heavy"),
        ]
    );
    assert!(work.forms_1_4);
    // The same attributes on paragraph properties are none of the group's.
    let mut s = style("style:paragraph-properties", &[("fo:font-weight", "250")]);
    assert_eq!(in_1_4_form(&mut s, &standard(), &mut WriteWork::default()).unwrap(), 0);
    assert_eq!(attrs_of(&s), [pair("fo:font-weight", "250")]);
    // Nothing to change: the style is not rebuilt, and the save is not marked.
    let mut s = style("style:text-properties", &[("fo:font-weight", "bold"), ("fo:font-variant", "small-caps")]);
    let mut work = WriteWork::default();
    assert_eq!(in_1_4_form(&mut s, &standard(), &mut work).unwrap(), 0);
    assert_eq!(attrs_of(&s), [pair("fo:font-weight", "bold"), pair("fo:font-variant", "small-caps")]);
    assert!(!work.forms_1_4);
}

/// A model of a hostile file may hold the carrier's name already: it is never written twice, and what cannot be written is counted.
#[test]
fn a_carrier_is_never_written_twice() {
    let mut s = style("style:text-properties", &[("fo:font-weight", "250"), ("diacraft:older-font-weight", "x")]);
    let mut bound = standard();
    bound.insert("diacraft".to_owned(), DIA.to_owned());
    assert_eq!(in_1_4_form(&mut s, &bound, &mut WriteWork::default()).unwrap(), 1);
    assert_eq!(attrs_of(&s), [pair("fo:font-weight", "200"), pair("diacraft:older-font-weight", "x")]);
    let mut s = style("style:paragraph-properties", &[("text:enable-numbering", "false"), ("diacraft:older-enable-numbering", "true")]);
    assert_eq!(in_1_4_form(&mut s, &bound, &mut WriteWork::default()).unwrap(), 1);
    assert_eq!(attrs_of(&s), [pair("diacraft:older-enable-numbering", "true")]);
}

/// The walk is charged: one step for each child of the style and one for each attribute of a properties element.
#[test]
fn the_walk_is_charged_a_step_for_each_child_and_each_attribute() {
    let mut s = style("style:text-properties", &[("fo:color", "#fff"), ("fo:font-size", "9pt")]);
    let mut work = WriteWork::default();
    in_1_4_form(&mut s, &standard(), &mut work).unwrap();
    assert_eq!(work.steps_used(), 1 + 2);
    let mut tight = WriteWork { step_cap: 2, ..WriteWork::default() };
    assert!(matches!(in_1_4_form(&mut s, &standard(), &mut tight), Err(WriteError::Limit { .. })));
}
