use super::*;

fn page_with(cells: &[(&str, &str)]) -> Document {
    let mut doc = Document::new_blank();
    for (name, value) in cells {
        doc.write_cell(&SheetRef::Page(1), &CellAddr::direct(name), CellEdit::Value(Value::from_text(value)), diacraft_doc::WriteOrigin::Automation)
            .unwrap();
    }
    doc
}

fn auto(doc: &Document) -> bool {
    auto_size_on(&Reader::new(doc), &SheetRef::Page(1))
}

#[test]
fn auto_size_reads_the_cells_as_the_specification_says() {
    // 1 grows, 2 does not, 0 defers to DrawingSizeType, which grows only at 0.
    assert!(auto(&page_with(&[("DrawingResizeType", "1")])));
    assert!(!auto(&page_with(&[("DrawingResizeType", "2")])));
    assert!(auto(&page_with(&[("DrawingResizeType", "0"), ("DrawingSizeType", "0")])));
    assert!(auto(&page_with(&[("DrawingResizeType", "0")])), "a size type that is absent is 0");
    assert!(!auto(&page_with(&[("DrawingResizeType", "0"), ("DrawingSizeType", "3")])));
    assert!(!auto(&page_with(&[("DrawingResizeType", "7")])), "a number the specification does not list is off");
    assert!(!auto(&page_with(&[])), "A page with no DrawingResizeType has it off");
    assert!(!auto(&page_with(&[("DrawingSizeType", "0")])));
}

#[test]
fn a_new_page_is_letter_landscape_on_letter_paper_held_the_way_the_page_is() {
    let doc = Document::new_blank();
    let s = read_setup(&doc, 1).unwrap();
    assert_eq!((s.width, s.height, s.orientation), (11.0, 8.5, Orientation::Landscape));
    assert_eq!(s.size.map(|p| p.id), Some("letter"));
    assert!(s.paper.assumed && s.paper.kind.is_none() && !s.paper.orientation_set, "{:?}", s.paper);
    assert_eq!((s.paper.width, s.paper.height, s.paper.orientation), (11.0, 8.5, Orientation::Landscape));
    assert_eq!(s.sheets, (1, 1));
    assert!(!s.auto_size);
    assert_eq!(s.scale.preset.map(|p| p.id), Some("none"));
}

#[test]
fn a_page_of_a4_in_millimetres_on_a4_paper_is_one_sheet() {
    // A file's A4 page (8.268 by 11.693) with a root-style PaperKind 9 and no orientation of its own.
    let doc = page_with(&[("PageWidth", "8.268"), ("PageHeight", "11.693"), ("PaperKind", "9")]);
    let s = read_setup(&doc, 1).unwrap();
    assert_eq!((s.orientation, s.size.map(|p| p.id), s.paper.kind), (Orientation::Portrait, Some("a4"), Some(9)));
    assert!(!s.paper.assumed);
    assert_eq!(s.sheets, (1, 1), "a page that is the paper rounded to a thousandth is one sheet");
}

#[test]
fn sheets_are_counted_whole() {
    // A new drawing's page holds quarter inch margins, on Letter held sideways: one sheet to 11 inches and a rounding past it, then one more each 10.5.
    let across = |w: &str| read_setup(&page_with(&[("PageWidth", w), ("PageHeight", "0.5")]), 1).unwrap().sheets;
    assert_eq!(["11", "11.0005", "11.01", "33", "0.5"].map(across), [(1, 1), (1, 1), (2, 1), (4, 1), (1, 1)]);
}

#[test]
fn an_unknown_paper_is_letter_and_says_so() {
    let doc = page_with(&[("PaperKind", "32767"), ("PrintPageOrientation", "1")]);
    let s = read_setup(&doc, 1).unwrap();
    assert!(s.paper.assumed);
    assert_eq!((s.paper.kind, s.paper.width, s.paper.height, s.paper.orientation), (Some(32767), 8.5, 11.0, Orientation::Portrait));
}

#[test]
fn a_page_without_a_size_is_an_error_to_read_and_nothing_to_set() {
    let doc = page_with(&[("PageWidth", "0")]);
    assert!(read_setup(&doc, 1).is_err());
    let mut doc = doc;
    let before = doc.clone();
    assert!(set_size(&mut doc, 1, SizeChoice::Custom { width: 5.0, height: 5.0 }).is_err());
    assert_eq!(doc, before);
    assert!(read_setup(&doc, 99).unwrap_err().bad_params);
}

#[test]
fn the_units_a_custom_scale_may_use() {
    for ok in ["in", "FT", "yd", "mi", "mm", "cm", "m", "km"] {
        assert!(length_unit(ok).is_some(), "{ok}");
    }
    for bad in ["", "pt", "deg", "IN_F", "px", "furlong", "ft in"] {
        assert!(length_unit(bad).is_none(), "{bad}");
    }
}

/// A new origin carries the contents the opposite way at the page's scale; one out of reach, or a carry past the drawing's reach or of no number, is refused.
#[test]
fn a_new_origin_carries_the_contents_the_other_way_or_is_refused() {
    assert_eq!(origin_carry((-1.0, 1.0), 2.0), Ok((2.0, -2.0)));
    assert_eq!(origin_carry((MAX_PAGE_INCHES, -MAX_PAGE_INCHES), 1.0), Ok((-MAX_PAGE_INCHES, MAX_PAGE_INCHES)));
    for origin in [(f64::NAN, 0.0), (0.0, f64::INFINITY), (MAX_PAGE_INCHES * 1.001, 0.0), (0.0, -1.0e300)] {
        assert_eq!(origin_carry(origin, 1.0), Err(OriginRefused::OutOfReach), "{origin:?}");
    }
    assert_eq!(origin_carry((MAX_PAGE_INCHES, 0.0), MAX_COORD), Err(OriginRefused::TooFar));
    // The page's scale is never anything but a positive number (`read::scale_ratio`); a carry that is no number is refused all the same.
    for k in [f64::NAN, f64::INFINITY] {
        assert_eq!(origin_carry((0.0, 1.0), k), Err(OriginRefused::TooFar), "{k}");
    }
}
