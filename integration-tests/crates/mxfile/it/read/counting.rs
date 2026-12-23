//! The counting read ([`diacraft_mxfile::count`]), which the writer's read-back uses (W-R12): the charges and the refusals of [`diacraft_mxfile::read`], with the drawing let go as
//! it is counted. Every file is made by hand here.

use diacraft_mxfile::{Limits, count, read};

use crate::model::mapping_vectors::shapes_model::{model, vtx};

const PAGE: &str = "pageWidth=\"850\" pageHeight=\"1100\"";

/// `n` labelled rectangles on one page.
fn rectangles(n: u32) -> String {
    let cells: String = (0..n)
        .map(|i| {
            format!(
                "<mxCell id=\"v{i}\" value=\"Shape {i}\" style=\"fillColor=#DAE8FC;\" vertex=\"1\" parent=\"1\"><mxGeometry x=\"{}\" y=\"{}\" width=\"80\" height=\"40\" as=\"geometry\"/></mxCell>",
                i % 10 * 90,
                i / 10 * 50
            )
        })
        .collect();
    model(PAGE, &cells)
}

/// One page of `cells` named `id`, with the model's `settings`.
fn page(id: &str, settings: &str, cells: &str) -> String {
    format!(
        "<diagram id=\"{id}\" name=\"{id}\"><mxGraphModel {PAGE} {settings}><root><mxCell id=\"0\"/><mxCell id=\"1\" parent=\"0\"/>{cells}</root></mxGraphModel></diagram>"
    )
}

/// A file of what the read changes after a shape is made: a connector that a later label moves, a link to a later page, fields of the page's number and of the count of pages, a
/// page behind another, a page's colour, a picture in a group, a stencil and curved outlines.
fn everything() -> String {
    let wrapped = |id: &str, more: &str, label: &str, x: u32| {
        format!(
            "<object id=\"{id}\" label=\"{label}\" {more}><mxCell style=\"html=1;\" vertex=\"1\" parent=\"1\"><mxGeometry x=\"{x}\" y=\"100\" width=\"80\" height=\"40\" as=\"geometry\"/></mxCell></object>"
        )
    };
    let fields = |id: &str| wrapped(id, "placeholders=\"1\"", "page %pagenumber% of %pagecount%", 300);
    let edge = "<mxCell id=\"e\" value=\"moves\" edge=\"1\" parent=\"1\"><mxGeometry x=\"-1\" y=\"-900\" relative=\"1\" as=\"geometry\"><mxPoint x=\"10\" y=\"20\" as=\"sourcePoint\"/><mxPoint x=\"200\" y=\"20\" as=\"targetPoint\"/></mxGeometry></mxCell>";
    let group = "<mxCell id=\"g\" style=\"image=data:image/png,iVBORw0KGgo=;\" vertex=\"1\" parent=\"1\"><mxGeometry x=\"10\" y=\"300\" width=\"100\" height=\"100\" as=\"geometry\"/></mxCell>";
    let inside = vtx("m", "g", "", 5.0, 5.0, 20.0, 20.0);
    let stencil = "<mxCell id=\"s\" style=\"shape=stencil(PHNoYXBlIHc9IjEwIiBoPSIxMCI+PGZvcmVncm91bmQ+PHBhdGg+PG1vdmUgeD0iMCIgeT0iMCIvPjxjdXJ2ZSB4MT0iMSIgeTE9IjIiIHgyPSIzIiB5Mj0iNCIgeDM9IjUiIHkzPSI2Ii8+PC9wYXRoPjxzdHJva2UvPjwvZm9yZWdyb3VuZD48L3NoYXBlPg==);\" vertex=\"1\" parent=\"1\"><mxGeometry x=\"10\" y=\"500\" width=\"100\" height=\"100\" as=\"geometry\"/></mxCell>";
    let first = format!(
        "{}{}{}{edge}{group}{inside}{stencil}",
        wrapped("l", "link=\"data:page/id,c\"", "later", 100),
        wrapped("n", "link=\"data:page/id,nowhere\"", "no page", 200),
        fields("f")
    );
    format!(
        "<mxfile vars='{{\"owner\":\"Olivia\"}}'>{}{}{}</mxfile>",
        page("a", "background=\"#FF0000\"", &first),
        page("b", "backgroundImage=\"{&quot;src&quot;:&quot;data:page/id,c&quot;}\"", &fields("f")),
        page("c", "", &fields("f"))
    )
}

#[test]
fn a_counting_read_reports_what_the_read_reports() {
    for (what, xml) in [("rectangles", rectangles(50)), ("everything", everything())] {
        let read = read(xml.as_bytes(), &Limits::default()).unwrap_or_else(|e| panic!("{what}: {e:?}"));
        let counted = count(xml.as_bytes(), &Limits::default()).unwrap_or_else(|e| panic!("{what}: {e:?}"));
        assert_eq!(counted.report, read.report, "{what}");
    }
}

#[test]
fn a_counting_read_refuses_where_the_read_refuses() {
    for (what, xml) in [("rectangles", rectangles(50)), ("everything", everything())] {
        let report = read(xml.as_bytes(), &Limits::default()).unwrap_or_else(|e| panic!("{what}: {e:?}")).report;
        let memory = |bytes| Limits { max_model_bytes: bytes, ..Limits::default() };
        let work = |steps| Limits { max_read_work: steps, ..Limits::default() };
        let (bytes, steps) = (report.model_bytes, report.work.total());
        for limits in [memory(bytes), memory(bytes - 1), memory(bytes / 2), memory(0), work(steps), work(steps - 1), work(steps / 2), work(0)] {
            let of_the_read = read(xml.as_bytes(), &limits).map(|r| r.report).map_err(|e| (e.class, e.words));
            let of_the_count = count(xml.as_bytes(), &limits).map(|c| c.report).map_err(|e| (e.class, e.words));
            assert_eq!(of_the_count, of_the_read, "{what}: {} bytes, {} steps", limits.max_model_bytes, limits.max_read_work);
        }
    }
}

#[test]
fn a_counting_read_counts_the_points_added_to_a_connector_as_the_read_does() {
    // A connector gets rows after it is made, for the ends on it.
    let edge = |id: &str, source: &str, target: &str, y: u32| {
        format!(
            "<mxCell id=\"{id}\" edge=\"1\" parent=\"1\" source=\"{source}\" target=\"{target}\"><mxGeometry relative=\"1\" as=\"geometry\"><mxPoint x=\"0\" y=\"{y}\" as=\"sourcePoint\"/><mxPoint x=\"200\" y=\"{y}\" as=\"targetPoint\"/></mxGeometry></mxCell>"
        )
    };
    let xml = model(PAGE, &format!("{}{}{}", edge("a", "", "", 10), edge("b", "", "a", 90), edge("c", "b", "a", 190)));
    let read = read(xml.as_bytes(), &Limits::default()).expect("read");
    let counted = count(xml.as_bytes(), &Limits::default()).expect("counted");
    assert_eq!(counted.report, read.report);
    assert!(read.doc.pages.get(0).unwrap().shapes.iter().next().unwrap().sheet.sections.iter().any(|s| s.name.as_str() == "Connection"));
    for bytes in [read.report.model_bytes, read.report.model_bytes - 1] {
        let limits = Limits { max_model_bytes: bytes, ..Limits::default() };
        let of_the_read = diacraft_mxfile::read(xml.as_bytes(), &limits).map(|r| r.report).map_err(|e| (e.class, e.words));
        let of_the_count = count(xml.as_bytes(), &limits).map(|c| c.report).map_err(|e| (e.class, e.words));
        assert_eq!(of_the_count, of_the_read, "{bytes} bytes");
    }
}

#[test]
fn a_counting_read_lets_the_shapes_go_as_it_counts_them() {
    // The budget counts a rectangle's rows and cells; a read that only counts keeps none of them.
    let xml = rectangles(2_000);
    let counted = count(xml.as_bytes(), &Limits::default()).expect("counted");
    assert!(counted.kept_bytes.saturating_mul(5) < counted.report.model_bytes, "{} kept of {}", counted.kept_bytes, counted.report.model_bytes);
}
