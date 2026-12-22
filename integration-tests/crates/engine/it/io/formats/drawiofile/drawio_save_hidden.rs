//! A hidden shape and a hidden connector saved as a draw.io file: `visible="0"` hides the cell, and what it draws when it
//! is shown again is written as for the same cell shown: its outline, its fill, its line and its route. A group is hidden only with every member hidden, and `visible="0"` stands on the
//! outermost hidden shape alone.

use diacraft_doc::{CellAddr, Document, Owner, Resolver, ShapeType, SheetRef};

use crate::io::formats::drawiofile::drawio_save_shapes::{attr, boxed, cell, flag, letter, one_page, rect, reopen, save, style_of};

/// A file of one page holding `cells` on its layer.
fn page(cells: &str) -> String {
    format!(
        r#"<mxfile><diagram id="d1" name="One"><mxGraphModel><root><mxCell id="0"/><mxCell id="1" parent="0"/>{cells}</root></mxGraphModel></diagram></mxfile>"#
    )
}

/// A style without the key `key`.
fn without(style: &str, key: &str) -> String {
    style.split(';').filter(|piece| !piece.is_empty() && piece.split('=').next() != Some(key)).map(|piece| format!("{piece};")).collect()
}

/// The `Array` of waypoints of cell `id`, when it has one.
fn waypoints(xml: &str, id: &str) -> Option<String> {
    let element = cell(xml, id);
    let at = element.find("<Array")?;
    let end = element[at..].find("</Array>")? + at;
    Some(element[at..end].to_owned())
}

/// The number the cell `addr` of shape `id` on page 1 holds, as the model resolves it.
fn number(doc: &Document, id: u32, addr: &CellAddr) -> f64 {
    let Some(at) = doc.find_shape(Owner::Page(1), id) else { return 0.0 };
    let res = Resolver::new(doc);
    res.resolve(&SheetRef::Shape(at), addr)
        .and_then(|found| found.value.cell)
        .and_then(|cell| cell.value.as_ref())
        .and_then(|value| value.number())
        .unwrap_or(0.0)
}

/// Whether `HideText` is on for shape `id` of the first page.
fn hides_text(doc: &Document, id: u32) -> bool {
    number(doc, id, &CellAddr::direct("HideText")) != 0.0
}

/// The `NoShow` of every `Geometry` section of shape `id` of the first page.
fn no_shows(doc: &Document, id: u32) -> Vec<bool> {
    let Some(at) = doc.find_shape(Owner::Page(1), id) else { return Vec::new() };
    let res = Resolver::new(doc);
    let sheet = SheetRef::Shape(at);
    let Some(Ok(keys)) = res.effective_sections_within(&sheet, "Geometry", 1_024) else { return Vec::new() };
    keys.iter().map(|key| number(doc, id, &CellAddr::in_section("Geometry", key.ix, "NoShow")) != 0.0).collect()
}

/// The hidden state of shape `id` of the first page: `HideText` and every section's `NoShow`.
fn hidden_state(doc: &Document, id: u32) -> (bool, Vec<bool>) {
    (hides_text(doc, id), no_shows(doc, id))
}

/// The hidden states of shapes `ids` of the first page.
fn hidden_states(doc: &Document, ids: &[u32]) -> Vec<(bool, Vec<bool>)> {
    ids.iter().map(|id| hidden_state(doc, *id)).collect()
}

#[test]
fn a_hidden_shape_saved_as_drawio_keeps_its_outline_fill_and_line() {
    let shown = page(concat!(
        r#"<mxCell id="a" value="A" vertex="1" parent="1" style="ellipse;fillColor=#FF0000;strokeColor=#0000FF;">"#,
        r#"<mxGeometry x="10" y="10" width="100" height="40" as="geometry"/></mxCell>"#,
    ));
    let hidden = shown.replace(r#"vertex="1" parent="1""#, r#"vertex="1" parent="1" visible="0""#);
    let (shown_xml, _) = save(&reopen(&shown));
    let (hidden_xml, _) = save(&reopen(&hidden));
    assert!(cell(&hidden_xml, "s1").contains(r#"visible="0""#), "the shape is written hidden: {hidden_xml}");
    // The same style as the shape that shows, the hidden text's `noLabel` aside: an ellipse filled red with a blue line, not a text box with no fill and no line.
    assert_eq!(without(&style_of(&hidden_xml, "s1"), "noLabel"), style_of(&shown_xml, "s1"), "{hidden_xml}");
}

#[test]
fn a_hidden_connector_saved_as_drawio_keeps_its_route() {
    let shown = page(concat!(
        r#"<mxCell id="a" value="A" vertex="1" parent="1"><mxGeometry x="10" y="10" width="100" height="40" as="geometry"/></mxCell>"#,
        r#"<mxCell id="b" value="B" vertex="1" parent="1"><mxGeometry x="300" y="200" width="100" height="40" as="geometry"/></mxCell>"#,
        r#"<mxCell id="e" value="" edge="1" parent="1" source="a" target="b" style="edgeStyle=orthogonalEdgeStyle;exitX=1;exitY=0.5;entryX=0.5;entryY=0;">"#,
        r#"<mxGeometry relative="1" as="geometry"><Array as="points"><mxPoint x="200" y="100"/></Array></mxGeometry></mxCell>"#,
    ));
    let hidden = shown.replace(r#"edge="1" parent="1""#, r#"edge="1" parent="1" visible="0""#);
    let (shown_xml, _) = save(&reopen(&shown));
    let (hidden_xml, _) = save(&reopen(&hidden));
    assert!(cell(&hidden_xml, "s3").contains(r#"visible="0""#), "the connector is written hidden: {hidden_xml}");
    let route = waypoints(&shown_xml, "s3");
    assert!(route.is_some(), "the shown connector keeps its bends: {shown_xml}");
    assert_eq!(waypoints(&hidden_xml, "s3"), route, "the hidden connector keeps the same bends: {hidden_xml}");
}

/// A hidden rectangle with its text hidden too, as a hidden member is kept in the model.
fn hidden_rect(id: u32, x: f64, y: f64, label: &str) -> diacraft_testkit::build::ShapeBuilder {
    flag(rect(id, x, y, 1.0, 0.5).text(label).cell("HideText", "1"), 0, "NoShow")
}

#[test]
fn a_hidden_group_whose_members_are_all_hidden_marks_only_the_group_visible_zero() {
    let group =
        boxed(1, 4.0, 5.0, 3.0, 2.0).group().cell("HideText", "1").child(hidden_rect(2, 0.5, 0.5, "B1")).child(hidden_rect(3, 1.5, 0.5, "B2"));
    let (xml, _) = save(&one_page(letter().shape(group)));
    assert!(cell(&xml, "s1").contains(r#"visible="0""#), "the group is hidden: {xml}");
    for id in ["s2", "s3"] {
        assert!(!cell(&xml, id).contains(r#"visible="0""#), "the member {id} has no visible attribute of its own: {xml}");
        assert!(!style_of(&xml, id).contains("noLabel"), "the hidden member's label is written as shown: {xml}");
        assert!(style_of(&xml, id).contains("fillColor=#FFFFFF;") && style_of(&xml, id).contains("strokeColor=#000000;"), "{}", style_of(&xml, id));
    }
}

#[test]
fn a_group_with_hidden_text_and_shown_members_is_written_shown() {
    let group = boxed(1, 4.0, 5.0, 3.0, 2.0)
        .group()
        .cell("HideText", "1")
        .child(rect(2, 0.5, 0.5, 1.0, 0.5).text("A"))
        .child(rect(3, 1.5, 0.5, 1.0, 0.5).text("B"));
    let (xml, _) = save(&one_page(letter().shape(group)));
    assert!(!xml.contains(r#"visible="0""#), "neither the group nor its shown members is hidden: {xml}");
}

/// Three groups of two labelled rectangles: g2 hidden with members carrying no `visible`, and g3 shown with C2 hidden.
fn three_groups_file() -> String {
    let rect_cell = |id: &str, parent: &str, x: f64, y: f64, hidden: bool| {
        let visible = if hidden { r#" visible="0""# } else { "" };
        format!(
            r#"<mxCell id="{id}" value="{id}" style="rounded=0;fillColor=#FFFFFF;strokeColor=#000000;" vertex="1" parent="{parent}"{visible}><mxGeometry x="{x}" y="{y}" width="60" height="30" as="geometry"/></mxCell>"#
        )
    };
    let group_cell = |id: &str, y: f64, hidden: bool| {
        let visible = if hidden { r#" visible="0""# } else { "" };
        format!(
            r#"<mxCell id="{id}" value="" style="group;" vertex="1" parent="1"{visible}><mxGeometry x="20" y="{y}" width="200" height="100" as="geometry"/></mxCell>"#
        )
    };
    page(&format!(
        "{}{}{}{}{}{}{}{}{}",
        group_cell("g1", 20.0, false),
        rect_cell("A1", "g1", 10.0, 10.0, false),
        rect_cell("A2", "g1", 100.0, 10.0, false),
        group_cell("g2", 140.0, true),
        rect_cell("B1", "g2", 10.0, 10.0, false),
        rect_cell("B2", "g2", 100.0, 10.0, false),
        group_cell("g3", 260.0, false),
        rect_cell("C1", "g3", 10.0, 10.0, false),
        rect_cell("C2", "g3", 100.0, 10.0, true),
    ))
}

#[test]
fn hidden_groups_open_and_save_with_visible_only_on_the_outermost_hidden_cells() {
    let opened = reopen(&three_groups_file());
    // Shapes in drawing order: g1, A1, A2, g2, B1, B2, g3, C1, C2.
    let shown = [(2, "A1"), (3, "A2"), (8, "C1")];
    let hidden = [(5, "B1"), (6, "B2"), (9, "C2")];
    for (id, name) in shown {
        let (hide_text, no_show) = hidden_state(&opened, id);
        assert!(!hide_text, "{name} shows its text");
        assert!(!no_show.is_empty() && no_show.iter().all(|flag| !flag), "{name} shows every section: {no_show:?}");
    }
    for (id, name) in hidden {
        let (hide_text, no_show) = hidden_state(&opened, id);
        assert!(hide_text, "{name} hides its text");
        assert!(!no_show.is_empty() && no_show.iter().all(|flag| *flag), "{name} hides every section: {no_show:?}");
    }
    assert!(hides_text(&opened, 4), "g2 is hidden");
    assert!(!hides_text(&opened, 1) && !hides_text(&opened, 7), "g1 and g3 are shown");

    let (xml, _) = save(&opened);
    let visible: Vec<&str> =
        ["s1", "s2", "s3", "s4", "s5", "s6", "s7", "s8", "s9"].into_iter().filter(|id| cell(&xml, id).contains(r#"visible="0""#)).collect();
    assert_eq!(visible, ["s4", "s9"], "visible=\"0\" stands on g2 and C2 alone: {xml}");
    for (id, name) in [("s5", "B1"), ("s6", "B2"), ("s9", "C2")] {
        assert_eq!(attr(cell(&xml, id), "value").as_deref(), Some(name), "{xml}");
        let style = style_of(&xml, id);
        assert!(!style.contains("noLabel"), "{name} is written with its shown look: {style}");
    }
    assert_eq!(style_of(&xml, "s5"), style_of(&xml, "s2"), "B1 is written as A1 is: {xml}");
    assert_eq!(style_of(&xml, "s6"), style_of(&xml, "s2"), "B2 is written as A1 is: {xml}");
    assert_eq!(style_of(&xml, "s9"), style_of(&xml, "s2"), "C2 is written as A1 is: {xml}");

    let again = reopen(&xml);
    assert_eq!(
        hidden_states(&again, &[1, 2, 3, 4, 5, 6, 7, 8, 9]),
        hidden_states(&opened, &[1, 2, 3, 4, 5, 6, 7, 8, 9]),
        "the reopened file hides the same shapes"
    );
    assert!(again.pages.get(0).is_some_and(|page| page.shapes.len() == 3 && page.shapes.iter().all(|shape| shape.kind == ShapeType::Group)));
}

/// What a save of a group of `n` hidden members reads of the drawing: the shapes looked up by their paths.
fn finds_of_a_hidden_group(n: u32) -> u64 {
    let hidden = |id: u32, x: f64| flag(rect(id, x, 1.0, 0.1, 0.1), 0, "NoShow").cell("HideText", "1");
    let mut group = boxed(1, 4.0, 5.0, 6.0, 6.0).group().cell("HideText", "1");
    for i in 0..n {
        group = group.child(hidden(i + 2, f64::from(i) * 0.01));
    }
    let doc = one_page(letter().shape(group));
    diacraft_doc::work::reset();
    let (xml, _) = save(&doc);
    assert_eq!(xml.matches(r#"visible="0""#).count(), 1, "the group alone is hidden");
    diacraft_doc::work::list_reads()
}

/// Whether a group is hidden is asked once, not once for each of its members: the question walks all of them.
#[test]
fn a_save_of_a_hidden_group_reads_its_members_a_fixed_number_of_times() {
    let (few, many) = (finds_of_a_hidden_group(100), finds_of_a_hidden_group(400));
    assert!(many <= few * 6, "{few} reads for 100 members and {many} for 400");
}
