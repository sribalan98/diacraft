use super::*;
use diacraft_doc::Value;

/// **The fingerprint of a shadow item is of what the markup says, not of its spelling**: a length at the middle of a 0.01 mm step reads the same from inches, centimetres and millimetres,
/// a colour's letters have no case, and a shadow that is not said is a hidden one. An item rests only on its own part of the shadow.
#[test]
fn a_shadows_fingerprint_is_of_the_shadow_and_not_of_its_spelling() {
    let markup = |cells: &[(&str, &str)]| {
        let mut sheet = Sheet::default();
        for (name, text) in cells {
            sheet.cells.insert(diacraft_doc::CellName::new(name), Cell::constant(Value::from_text(text)));
        }
        sheet
    };
    let shown = [("ShdwPattern", "1"), ("ShdwForegnd", "#aa00bb"), ("ShapeShdwOffsetX", "0.125"), ("ShapeShdwOffsetY", "-0.125")];
    let respelt = markup(&[
        ("ShdwPattern", "1"),
        ("ShdwForegnd", "#AA00BB"),
        ("ShapeShdwOffsetX", &(0.3175 / 2.54).to_string()),
        ("ShapeShdwOffsetY", &(-3.175 / 25.4).to_string()),
    ]);
    for name in SHADOW_CELLS {
        assert_eq!(shadow_fp(name, &markup(&shown)), shadow_fp(name, &respelt), "{name}");
    }
    // A hidden shadow and no shadow are one thing; showing it changes the pattern's and the type's items, and not the colour's or an offset's.
    let hidden = markup(&[("ShdwPattern", "0")]);
    for name in SHADOW_CELLS {
        assert_eq!(shadow_fp(name, &hidden), shadow_fp(name, &Sheet::default()), "{name}");
    }
    let on = markup(&[("ShdwPattern", "1")]);
    for name in ["ShdwPattern", "ShapeShdwType"] {
        assert_ne!(shadow_fp(name, &hidden), shadow_fp(name, &on), "{name}");
    }
    for name in ["ShdwForegnd", "ShdwForegndTrans", "ShapeShdwOffsetX", "ShapeShdwOffsetY"] {
        assert_eq!(shadow_fp(name, &hidden), shadow_fp(name, &on), "{name}");
    }
    // Either offset moved is a change of both, and of a shown shadow's type.
    let moved = markup(&[("ShdwPattern", "1"), ("ShapeShdwOffsetX", "0.2")]);
    for name in ["ShapeShdwType", "ShapeShdwOffsetX", "ShapeShdwOffsetY"] {
        assert_ne!(shadow_fp(name, &on), shadow_fp(name, &moved), "{name}");
    }
}

/// The whole outline is made of its parts: a part rewritten alone gives the whole again from the new part and the others as they were (what a save that writes only
/// the path of a custom shape needs: it holds the fingerprints of the parts it left and the text it wrote), and each part is told from the others.
#[test]
fn the_whole_outline_is_made_again_from_a_part_rewritten_and_the_parts_left() {
    let before = outline_parts(&custom("M 0 0 L 1 1 Z N"));
    // The path rewritten: the whole is as if the outline had been made with the new path.
    let after = outline_parts(&custom("M 0 0 L 2 2 Z N"));
    assert_ne!(before.whole, after.whole);
    assert_eq!(before.rest, after.rest, "the rest is not the path");
    assert_eq!(before.modifiers, after.modifiers);
    assert_eq!(path_part("M 0 0 L 2 2 Z N"), after.path);
    assert_eq!(join_outline(OutlineKind::Custom, path_part("M 0 0 L 2 2 Z N"), before.modifiers, before.rest), after.whole);
    // Runs of white space in the path are one space, in the part as in the whole.
    assert_eq!(path_part("M 0   0\nL 2 2 Z N"), path_part("M 0 0 L 2 2 Z N"));
    // The modifiers, the view box, the type, the equations and the handles are each told from the path: each moves the whole and not the path.
    let mut with_modifiers = custom("M 0 0 L 1 1 Z N");
    with_modifiers.modifiers = Some("5400");
    let m = outline_parts(&with_modifiers);
    assert_eq!((m.path, m.rest), (before.path, before.rest));
    assert_ne!((m.modifiers, m.whole), (before.modifiers, before.whole));
    let mut with_view_box = custom("M 0 0 L 1 1 Z N");
    with_view_box.view_box = Some("0 0 10 10");
    let v = outline_parts(&with_view_box);
    assert_eq!((v.path, v.modifiers), (before.path, before.modifiers));
    assert_ne!((v.rest, v.whole), (before.rest, before.whole));
    let mut with_equation = custom("M 0 0 L 1 1 Z N");
    with_equation.equations = vec![("f0", "$0 +1")];
    assert_ne!(outline_parts(&with_equation).rest, before.rest);
    let mut with_handle = custom("M 0 0 L 1 1 Z N");
    with_handle.handles = vec![vec![("handle-position", "$0 top")]];
    assert_ne!(outline_parts(&with_handle).rest, before.rest);
    // The kind is part of the whole and not of the parts.
    let mut as_path = custom("M 0 0 L 1 1 Z N");
    as_path.kind = OutlineKind::Path;
    let p = outline_parts(&as_path);
    assert_eq!((p.path, p.modifiers, p.rest), (before.path, before.modifiers, before.rest));
    assert_ne!(p.whole, before.whole);
    assert_eq!(p.kind, OutlineKind::Path);
    // The parts joined in another order are another whole.
    assert_ne!(join_outline(OutlineKind::Custom, before.modifiers, before.path, before.rest), before.whole);
}

#[test]
fn a_name_is_its_draw_name_or_none() {
    assert_ne!(name_fp(Some("")), name_fp(None));
    assert_ne!(name_fp(Some("a")), name_fp(Some("b")));
    assert_eq!(name_fp(Some("Box A")), name_fp(Some("Box A")));
}

pub(super) fn custom<'a>(path: &'a str) -> Outline<'a> {
    let mut o = Outline::new(OutlineKind::Custom);
    o.path = Some(path);
    o.view_box = Some("0 0 21600 21600");
    o.shape_type = Some("non-primitive");
    o
}

/// An outline is hashed by its path and what defines it, with runs of white space as one space; any change of a part is another fingerprint, and the kind of
/// element is part of it. Equations are in order, handles by their sorted attributes.
#[test]
fn an_outline_changes_with_its_path_and_not_with_white_space() {
    let a = outline_fp(&custom("M 0 0 L 21600 0 L 21600 21600 Z N"));
    assert_eq!(a, outline_fp(&custom("M 0 0  L 21600 0\nL 21600 21600 Z N ")), "white space");
    assert_ne!(a, outline_fp(&custom("M 0 0 L 21600 0 L 21600 21601 Z N")));
    let mut o = custom("M 0 0 L 21600 0 L 21600 21600 Z N");
    o.view_box = Some("0 0 100 100");
    assert_ne!(a, outline_fp(&o), "the view box");
    let mut o = custom("M 0 0 L 21600 0 L 21600 21600 Z N");
    o.modifiers = Some("1 2");
    assert_ne!(a, outline_fp(&o), "the modifiers");
    o.modifiers = Some("1   2");
    let b = outline_fp(&o);
    o.modifiers = Some("1 2");
    assert_eq!(b, outline_fp(&o));
    let mut o = custom("M 0 0 L 21600 0 L 21600 21600 Z N");
    o.shape_type = Some("rectangle");
    assert_ne!(a, outline_fp(&o), "the type");
    let mut o = custom("M 0 0 L 21600 0 L 21600 21600 Z N");
    o.kind = OutlineKind::Path;
    assert_ne!(a, outline_fp(&o), "the kind of element");
    let mut o = custom("M 0 0 Z N");
    o.equations = vec![("f0", "$0 /2"), ("f1", "$1")];
    let eq = outline_fp(&o);
    o.equations = vec![("f1", "$1"), ("f0", "$0 /2")];
    assert_ne!(eq, outline_fp(&o), "equations are in order");
    o.equations = vec![("f0", "$0   /2"), ("f1", "$1")];
    assert_eq!(eq, outline_fp(&o), "white space in a formula");
    let mut o = custom("M 0 0 Z N");
    o.handles = vec![vec![("draw:handle-position", "$0 0"), ("draw:handle-range-x-minimum", "0")]];
    let h = outline_fp(&o);
    o.handles = vec![vec![("draw:handle-range-x-minimum", "0"), ("draw:handle-position", "$0 0")]];
    assert_eq!(h, outline_fp(&o), "the order of a handle's attributes");
    o.handles = vec![vec![("draw:handle-position", "$0 1"), ("draw:handle-range-x-minimum", "0")]];
    assert_ne!(h, outline_fp(&o), "a handle's value");
    o.handles.clear();
    assert_ne!(h, outline_fp(&o), "a handle gone");
}

pub(super) fn cell(value: Value) -> Cell {
    Cell::constant(value)
}

/// `FillGradientEnabled` of the constant 0 is the cell's default (the reader gives it a solid fill, the writer carries none): it says what no cell says; any other
/// value, a formula, and every other cell named 0 are told from none.
#[test]
fn a_gradient_switch_of_zero_is_no_cell() {
    let zero = cell(Value::from_number(0.0).unwrap());
    assert_eq!(cell_fp("FillGradientEnabled", Some(&zero)), cell_fp("FillGradientEnabled", None));
    assert_ne!(cell_fp("FillGradientEnabled", Some(&cell(Value::from_number(1.0).unwrap()))), cell_fp("FillGradientEnabled", None));
    assert_ne!(cell_fp("FillPattern", Some(&zero)), cell_fp("FillPattern", None), "another cell of 0 is a cell");
    let formula = Cell::with_formula("0", Value::from_number(0.0));
    assert_ne!(cell_fp("FillGradientEnabled", Some(&formula)), cell_fp("FillGradientEnabled", None), "a formula is not the default");
}

#[test]
fn a_marker_of_another_program_is_not_number_4s() {
    let four = cell(Value::from_number(4.0).unwrap());
    assert_ne!(other_marker_fp("EndArrow"), cell_fp("EndArrow", Some(&four)));
    assert_ne!(other_marker_fp("EndArrow"), other_marker_fp("BeginArrow"));
    assert_ne!(other_marker_fp("EndArrow"), cell_fp("EndArrow", None));
}

/// A run whose row holds the cells of `cells` (name, number), in a text of one marker and its characters.
fn run_fp(cells: &[(&str, f64)]) -> Fp {
    let mut row = diacraft_doc::Row { ix: Some(0), ..diacraft_doc::Row::default() };
    for (name, n) in cells {
        row.cells.insert(diacraft_doc::CellName::new(name), Cell::constant(Value::from_number(*n).unwrap()));
    }
    let mut section = diacraft_doc::Section::new("Character", None);
    section.rows.push(std::sync::Arc::new(row));
    let mut sheet = diacraft_doc::Sheet::default();
    sheet.sections.push(std::sync::Arc::new(section));
    let text = diacraft_doc::Text {
        parts: vec![diacraft_doc::TextPart::Cp(0), diacraft_doc::TextPart::Chars(std::sync::Arc::from("bold one"))],
        ..Default::default()
    };
    format_fp(&text, &sheet, &mut 0, &mut RowDigests::default())
}

/// **A mark that is off says what no cell says**: the case, a double underline, a line through, an overline and the position at 0 are the run as it is with none of them, so that a
/// program that writes such a property where DiaCraft did not (LibreOffice's `fo:text-transform="none"`), or leaves out one that its own default style says, changes no formatting. A mark that is on,
/// and the style bits at 0 (a bold turned off), still tell two runs apart.
#[test]
fn a_mark_that_is_off_is_the_run_with_no_cell_for_it() {
    let bold = run_fp(&[("Style", 1.0)]);
    for name in ["Case", "DblUnderline", "Strikethru", "DoubleStrikethrough", "Overline", "Pos"] {
        assert_eq!(run_fp(&[("Style", 1.0), (name, 0.0)]), bold, "{name} at 0");
        assert_ne!(run_fp(&[("Style", 1.0), (name, 1.0)]), bold, "{name} at 1");
    }
    assert_ne!(run_fp(&[("Style", 0.0)]), bold, "a bold turned off");
    assert_ne!(run_fp(&[("Style", 0.0)]), run_fp(&[]), "the style bits at 0 are a cell that says the run is not bold");
    assert_eq!(run_fp(&[("Case", 0.0)]), plain_format_fp(8), "a row that says only marks that are off is no formatting");
}

#[test]
fn the_cells_that_are_fingerprinted_are_the_discrete_style_cells() {
    for name in ["EndArrow", "BeginArrowSize", "FillForegnd", "LinePattern"] {
        assert!(is_fingerprinted_cell(name), "{name}");
    }
    for name in ["LineWeight", "PinX", "Width", "TopMargin", "FillForegndTrans", "Comment"] {
        assert!(!is_fingerprinted_cell(name), "{name}");
    }
}
