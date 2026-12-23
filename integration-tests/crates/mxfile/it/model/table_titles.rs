//! The title of a draw.io table: the label of a `shape=table` whose `startSize` keeps a bar for it above the rows.

use crate::model::mapping_vectors::shapes_model::{S, only, read_cells, vtx};

#[test]
fn the_title_of_a_table_stands_in_its_title_bar_as_a_swimlanes_does() {
    let block = |shape: &str| {
        let style = format!("shape={shape};startSize=30;whiteSpace=wrap;");
        let read = read_cells(&vtx("t", "1", &style, 40.0, 40.0, 180.0, 120.0).replace("value=\"\"", "value=\"Orders\""));
        let shape = only(&read);
        ["TxtPinX", "TxtPinY", "TxtWidth", "TxtHeight", "TxtLocPinX", "TxtLocPinY"].map(|cell| S(&shape).o(cell))
    };
    assert_eq!(block("table"), block("swimlane"), "the pin and the size of the text block");
}

#[test]
fn a_table_row_has_a_filled_box_with_no_line_and_the_lines_of_its_sides_that_are_on() {
    let row = |sides: &str| {
        let style = format!("shape=tableRow;{sides}fillColor=#ffffff;");
        only(&read_cells(&vtx("r", "1", &style, 40.0, 40.0, 180.0, 30.0)))
    };
    let bottom = row("top=0;left=0;right=0;bottom=1;");
    let geo = S(&bottom).geo();
    assert_eq!(geo.len(), 2, "the box, filled with no line, and the side that is on");
    assert!(geo[0].flag("NoLine") && !geo[0].flag("NoFill"), "the box is filled with no line");
    assert!(geo[1].flag("NoFill") && !geo[1].flag("NoLine"), "the side is a line with no fill");
    let side = geo[1].draw();
    assert_eq!(side.len(), 2, "one side: {side:?}");
    assert!(side.iter().all(|p| (p.1 - 1.0).abs() < 1e-9), "the bottom side alone: {side:?}");
    assert_eq!(S(&row("top=0;left=0;right=0;bottom=0;")).geo().len(), 1, "no side is on: the box alone");
    let all = row("");
    assert_eq!(S(&all).geo()[1].draw().len(), 8, "with none of the four keys, all four sides, each a MoveTo and a LineTo");
}

#[test]
fn a_table_row_is_no_stand_in_and_keeps_the_name_of_its_shape() {
    let read = read_cells(&vtx("r", "1", "shape=tableRow;top=0;left=0;right=0;bottom=1;", 40.0, 40.0, 180.0, 30.0));
    assert_eq!(read.report.warnings.get("drawio_shape_approximated"), None);
    assert_eq!(S(&only(&read)).user().get("drawio_shape").map(String::as_str), Some("tableRow"));
}
