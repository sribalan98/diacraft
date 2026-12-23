use super::*;

const RED: &str =
    r##"<style:style style:name="gr2" style:family="graphic"><style:graphic-properties draw:fill="solid" draw:fill-color="#cc0000"/></style:style>"##;

/// Whether the two styles say the same.
#[track_caller]
fn alike(a: &str, b: &str) -> bool {
    let read = |text: &str| xml::parse(text.as_bytes()).unwrap_or_else(|e| panic!("{text}: {e}"));
    same(&read(a), &read(b))
}

#[test]
fn styles_that_differ_only_in_how_they_are_written_say_the_same() {
    assert!(alike(RED, RED));
    let turned = r##"<style:style style:family="graphic" style:name="gr2">
        <!-- red --><style:graphic-properties draw:fill-color='#cc0000' draw:fill="solid"></style:graphic-properties>
    </style:style>"##;
    assert!(alike(RED, turned), "the order of attributes, white space and comments say nothing");
    let empty = RED.replace("</style:style>", "<style:text-properties/></style:style>");
    assert!(alike(RED, &empty), "nor does an element with nothing in it");
}

#[test]
fn styles_that_differ_in_an_attribute_an_element_or_the_order_of_elements_say_something_else() {
    assert!(!alike(RED, &RED.replace("#cc0000", "#cc0001")), "a value");
    assert!(!alike(RED, &RED.replace(r#" draw:fill="solid""#, "")), "an attribute less");
    assert!(!alike(RED, &RED.replace("graphic-properties", "text-properties")), "an element of another name");
    assert!(!alike(RED, &RED.replace("</style:style>", r#"<style:text-properties fo:color="red"/></style:style>"#)), "an element more");
    let tabs = |first: &str, second: &str| {
        format!(
            r#"<style:style><style:tab-stops><style:tab-stop style:position="{first}"/><style:tab-stop style:position="{second}"/></style:tab-stops></style:style>"#
        )
    };
    assert!(alike(&tabs("1cm", "2cm"), &tabs("1cm", "2cm")));
    assert!(!alike(&tabs("1cm", "2cm"), &tabs("2cm", "1cm")), "the order of the tab stops");
    assert!(!alike("<a><b x=\"1\">red</b></a>", "<a><b x=\"1\">blue</b></a>"), "a text");
}
