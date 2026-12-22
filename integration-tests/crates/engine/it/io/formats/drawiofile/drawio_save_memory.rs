//! Save As draw.io of a large drawing (W-R12): the writer counts its file with the reader before it hands it out, under the reader's default budget, and the count holds no second
//! drawing beside the one that is open. The diagram is made by code.

use diacraft_engine::Session;
use diacraft_mxfile::{Limits, count};
use serde_json::json;

use crate::run;
use crate::support::native_common::Dir;

#[test]
fn a_drawing_of_30000_shapes_is_saved_as_drawio_under_the_default_budget() {
    let cells: String = (0..30_000_u32)
        .map(|i| {
            format!(
                "<mxCell id=\"v{i}\" value=\"\" style=\"fillColor=#DAE8FC;\" vertex=\"1\" parent=\"1\"><mxGeometry x=\"{}\" y=\"{}\" width=\"80\" height=\"40\" as=\"geometry\"/></mxCell>",
                i % 100 * 90,
                i / 100 * 50
            )
        })
        .collect();
    let dir = Dir::new();
    let path = dir.path("many.drawio");
    std::fs::write(
        &path,
        format!(
            "<mxfile><diagram id=\"p\" name=\"P\"><mxGraphModel pageWidth=\"850\" pageHeight=\"1100\"><root><mxCell id=\"0\"/><mxCell id=\"1\" parent=\"0\"/>{cells}</root></mxGraphModel></diagram></mxfile>"
        ),
    )
    .unwrap();
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": path }));
    let out = dir.path("again.drawio");
    run(&mut s, "file.save_as", json!({ "path": out }));

    let counted = count(&std::fs::read(&out).unwrap(), &Limits::default()).expect("the reader takes the file");
    let (kept, charged) = (counted.kept_bytes, counted.report.model_bytes);
    // The drawing is a large one for the reader, more than half of its budget of 1 GiB (about 600 MB), and the count of it keeps little of that.
    assert!(charged > 500 << 20, "{charged} bytes of model");
    assert!(kept < charged / 5, "{kept} kept of {charged}");
}
