use super::*;

#[test]
fn a_blank_page_shows_nothing_to_fit_to() {
    let doc = Document::new_blank();
    assert_eq!(contents_box(&doc, 1, 1.0).unwrap(), None);
    assert_eq!(plan_fit(&doc, 1, None).unwrap(), None);
    assert!(contents_box(&doc, 99, 1.0).unwrap_err().bad_params);
    assert!(contents_box(&doc, 1, 0.0).is_err());
    assert!(contents_box(&doc, 1, f64::NAN).is_err());
}

#[test]
fn a_page_of_more_shapes_than_a_carry_takes_is_refused_and_left_as_it_was() {
    // Shapes of no size at the origin, more than a carry takes: their box is a point, so the page must carry them to the margins' corner, which it cannot.
    let mut doc = Document::new_blank();
    let k = u32::try_from(MAX_SHIFT_SHAPES).unwrap() + 1;
    if let Some(page) = crate::draw::page_mut(&mut doc, 1) {
        for i in 0..k {
            page.shapes.push(std::sync::Arc::new(diacraft_doc::Shape::new(i + 1)));
        }
    }
    for name in ["PageLeftMargin", "PageBottomMargin"] {
        doc.write_cell(&SheetRef::Page(1), &CellAddr::direct(name), CellEdit::Value(Value::from_text("0.25")), WriteOrigin::Drawing).unwrap();
    }
    let before = doc.clone();
    let e = fit_to_drawing(&mut doc, 1).unwrap_err();
    assert!(e.message.contains("too many"), "{e:?}");
    assert_eq!(doc, before);
}

/// The line a theme gives a shape is in the box Fit to Drawing measures: half its weight round the shape. The `LinePattern` of a Basic Flowchart
/// Process and of a connector, and the connector's `LineWeight`, hold the theme's marker, read as the picture reads it and not as 0 (no line, and no reach).
#[test]
fn the_line_a_theme_gives_a_shape_is_in_its_reach() {
    let mut s = crate::Session::new();
    s.execute("file.new", &serde_json::json!({"template": "basic_flowchart", "units": "us"})).unwrap();
    let page = s.document().unwrap().first_foreground_page().unwrap().id;
    let mut drop = |x: f64| {
        let made =
            s.execute("shape.drop", &serde_json::json!({"master": "Process", "stencil": "flowchart", "page": page, "x": x, "y": 3.0})).unwrap();
        u32::try_from(made["id"].as_u64().unwrap()).unwrap()
    };
    let (a, b) = (drop(2.0), drop(5.0));
    let made = s.execute("connector.add", &serde_json::json!({"page": page, "from": {"id": a}, "to": {"id": b}})).unwrap();
    let connector = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
    let doc = s.document().unwrap();
    let reader = Reader::new(doc);
    for id in [a, connector] {
        let at = doc.find_shape(Owner::Page(page), id).unwrap();
        let weight = match diacraft_render::read_cell(doc, &SheetRef::Shape(at.clone()), &CellAddr::direct("LineWeight")) {
            diacraft_render::CellValue::Num(n) => n,
            other => panic!("shape {id}'s weight is drawn as {other:?}"),
        };
        assert!(weight > 0.0, "shape {id} draws a line of {weight}");
        let reach = line_reach(&reader, doc, &at);
        assert!((reach - weight / 2.0).abs() < 1e-12, "shape {id}: a reach of {reach} for a line of {weight}");
    }
}

#[test]
fn a_refused_fit_tells_both_sizes_to_three_decimals() {
    let mut doc = Document::new_blank();
    if let Some(page) = crate::draw::page_mut(&mut doc, 1) {
        page.shapes.push(std::sync::Arc::new(diacraft_doc::Shape::new(10)));
    }
    let need = kurbo::Rect::new(0.0, 0.0, 12_168.670_000_001, 113.215);
    let e = plan_around(&doc, 1, Some(1.0), Some(need), Some(0.0)).unwrap_err();
    assert!(e.message.contains("the drawing would need a page of 12168.67 by 113.215 inches"), "{e:?}");
}
