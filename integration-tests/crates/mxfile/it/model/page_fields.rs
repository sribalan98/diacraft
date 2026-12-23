//! `%page%` and `%pagenumber%` on a background page: what a person sees of them is on
//! the pages that use it.

use crate::model::mapping_vectors::shapes_model::{read_xml, vtx};
use crate::model::text_vectors::text;

#[test]
fn a_page_field_on_a_background_page_shows_the_page_that_uses_it() {
    let label = vtx("t", "1", "", 40.0, 40.0, 100.0, 40.0).replace("<mxCell id=\"t\" value=\"\"", "<mxCell");
    let label = format!("<UserObject id=\"t\" label=\"%page% %pagenumber%\" placeholders=\"1\">{label}</UserObject>");
    let page = |id: &str, settings: &str, cells: &str| {
        format!(
            "<diagram id=\"{id}\" name=\"{id}\"><mxGraphModel {settings}><root><mxCell id=\"0\"/><mxCell id=\"1\" parent=\"0\"/>{cells}</root></mxGraphModel></diagram>"
        )
    };
    let over = "backgroundImage=\"{&quot;src&quot;:&quot;data:page/id,Back&quot;}\"";
    let read = read_xml(&format!("<mxfile>{}{}</mxfile>", page("Back", "", &label), page("Front", over, "")));
    let back = read.doc.pages.iter().find(|page| page.background).expect("a background page");
    let shape = back.shapes.iter().next().expect("the label on the background page");
    assert_eq!(text(shape), "Front 1");
}
