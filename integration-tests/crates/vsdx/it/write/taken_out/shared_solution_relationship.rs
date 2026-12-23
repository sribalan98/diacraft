//! A save into a file whose solutions index names one relationship in two rows: what taking one of the two solutions out does to the other.

use std::sync::Arc;

use diacraft_opc::{Limits, Package};
use diacraft_testkit::package::{CT_SOLUTION, CT_SOLUTIONS, DIR, NS_2012, NS_R, PageSpec, Pkg, VIS, VsdxBuilder};
use diacraft_vsdx::{OriginalBytes, WriteOptions, write_with};

use crate::read_ok;

/// A drawing with one set of shape data, whose `Solution` row names the same relationship as the row of another program.
fn two_solutions_on_one_part() -> Vec<u8> {
    let cells: String = ["Label", "Prompt", "Type", "Format", "Value", "SortKey", "Invisible", "Ask", "LangID", "Calendar"]
        .iter()
        .map(|name| format!("<{name} result=\"\"/>"))
        .collect();
    let part = format!(
        r#"<SolutionXML Name="CustomPropertySets"><Custom_Property_Sets Version="11.0"><Set_Defns><Set name="Asset"><CustProp rowname="Owner">{cells}</CustProp></Set></Set_Defns></Custom_Property_Sets></SolutionXML>"#
    );
    let rows: String =
        ["CustomPropertySets", "Other"].iter().map(|name| format!(r#"<Solution Name="{name}"><Rel r:id="rId1"/></Solution>"#)).collect();
    let index = format!(r#"<Solutions xmlns="{NS_2012}" xmlns:r="{NS_R}">{rows}</Solutions>"#);
    let index_name = format!("{DIR}/solutions/solutions.xml");
    let extra = Pkg::new()
        .part(&index_name, CT_SOLUTIONS, index)
        .rel(&format!("{DIR}/document.xml"), "rId90", &format!("{VIS}solutions"), "solutions/solutions.xml")
        .part(&format!("{DIR}/solutions/solution1.xml"), CT_SOLUTION, part)
        .rel(&index_name, "rId1", &format!("{VIS}solution"), "solution1.xml");
    VsdxBuilder::new().page(PageSpec::new(1, "P")).with(extra).build()
}

#[test]
fn a_solution_row_taken_out_leaves_the_part_to_the_row_that_names_the_same_relationship() {
    let original = two_solutions_on_one_part();
    let (doc, _) = read_ok(&original);
    assert!(!doc.shape_data_sets.sets.is_empty(), "the set is read");
    let mut edited = doc.clone();
    edited.shape_data_sets = Arc::default();
    let written = write_with(&edited, Some(&OriginalBytes { bytes: &original, baseline: Some(&doc) }), &WriteOptions::default()).unwrap();
    let package = Package::read(&written.bytes, &Limits::default()).unwrap();
    assert!(package.part("/visio/solutions/solution1.xml").is_some(), "the part the other row names is gone: {:?}", written.removed);
    let rels = package.rels("/visio/solutions/solutions.xml").unwrap();
    assert!(rels.get("rId1").is_some(), "the row of the other program leads nowhere: {rels:?}");
}
