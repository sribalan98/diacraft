use diacraft_metafile::{Font, HAlign, Placement, TextItem as Given, VAlign};
use diacraft_svg::shapes::{Item, TextItem};

use super::super::Map;
use super::*;

/// "Hi" in a face of the bundled set, an em of 10 units, at (20, 30).
fn run(placement: Placement) -> Given {
    Given {
        text: "Hi".to_owned(),
        font: Font { family: Arc::from("DejaVu Sans"), bold: false, italic: false, underline: false, strike_out: false, symbol: false },
        color: [0, 0, 0, 255],
        size: 10.0,
        cell: false,
        basis: [1.0, 0.0, 0.0, -1.0],
        placement,
        v_align: VAlign::Baseline,
        background: None,
    }
}

fn flow(h_align: HAlign) -> Placement {
    Placement::Flow { origin: [20.0, 30.0], h_align }
}

fn map(x: f64, y: f64) -> Map {
    Map { x, y, lengths: x.min(y), scale: 1.0 }
}

fn label(t: &Given, map: &Map) -> (TextItem, Vec<String>) {
    let mut notes = Notes::default();
    let set = Setter::default().set(t, &mut notes).expect("a run");
    let items = set.items(map, &mut notes);
    let Some(Item::Text(label)) = items.into_iter().next_back() else { panic!("a label") };
    (*label, notes.lines().collect())
}

#[test]
fn the_side_of_the_reference_is_the_side_the_label_is_held_to() {
    for (align, anchor) in [(HAlign::Left, Anchor::Start), (HAlign::Center, Anchor::Middle), (HAlign::Right, Anchor::End)] {
        let (label, notes) = label(&run(flow(align)), &map(2.0, 2.0));
        assert_eq!((label.anchor, label.origin), (anchor, Point::new(40.0, 60.0)));
        assert!((label.lines[0].runs[0].size - 20.0).abs() < 1.0e-9);
        assert!(notes.is_empty(), "{notes:?}");
    }
}

#[test]
fn a_cell_height_is_the_ascent_and_descent_of_the_face_together() {
    let em = label(&run(flow(HAlign::Left)), &map(1.0, 1.0)).0.lines[0].runs[0].size;
    let cell = label(&Given { cell: true, ..run(flow(HAlign::Left)) }, &map(1.0, 1.0)).0.lines[0].runs[0].size;
    let face = FontDb::bundled().resolve("DejaVu Sans", FontStyle { bold: false, italic: false }).face;
    assert!((cell * (face.ascent_share() + face.descent_share()) - em).abs() < 1.0e-9, "{cell} of {em}");
    // Text hung from its top has its baseline an ascent lower.
    let hung = label(&Given { v_align: VAlign::Top, ..run(flow(HAlign::Left)) }, &map(1.0, 1.0)).0.origin;
    assert!((hung.y - 30.0 - 10.0 * face.ascent_share()).abs() < 1.0e-9);
}

#[test]
fn stretched_text_keeps_its_size_and_is_counted() {
    let (wide, notes) = label(&run(flow(HAlign::Left)), &map(4.0, 1.0));
    assert!((wide.lines[0].runs[0].size - 10.0).abs() < 1.0e-9, "the em's height at the smaller way");
    assert_eq!(notes, ["stretched text is drawn upright (1)"]);
    let (_, notes) = label(&run(flow(HAlign::Left)), &map(1.0, 1.02));
    assert!(notes.is_empty(), "a hundredth or two is the rounding of the frame: {notes:?}");
}

#[test]
fn letters_where_the_font_puts_them_are_not_counted() {
    let advance = {
        let set = Setter::default().set(&run(flow(HAlign::Left)), &mut Notes::default()).unwrap();
        starts(&set.laid, 2)[1].unwrap().0 * 10.0
    };
    let at = |x: f64| Placement::Origins(vec![[20.0, 30.0], [20.0 + x, 30.0]]);
    assert!(label(&run(at(advance + 0.9)), &map(1.0, 1.0)).1.is_empty());
    assert_eq!(label(&run(at(advance + 1.1)), &map(1.0, 1.0)).1, ["letters keep the font's own spacing (1)"]);
    let raised = Placement::Origins(vec![[20.0, 30.0], [20.0 + advance, 28.5]]);
    assert_eq!(label(&run(raised), &map(1.0, 1.0)).1, ["letters keep the font's own spacing (1)"]);
}

#[test]
fn what_a_file_cannot_hold_is_left_out_of_the_letters() {
    let mut notes = Notes::default();
    let t = Given { text: "a\u{0}\n\u{FFFE}\u{2028}b".to_owned(), ..run(flow(HAlign::Left)) };
    assert_eq!(Setter::default().set(&t, &mut notes).unwrap().text, "ab");
    let blank = Given { text: " \u{0}\t".to_owned(), ..run(flow(HAlign::Left)) };
    assert!(Setter::default().set(&blank, &mut notes).is_none());
    let symbol = Given { font: Font { symbol: true, ..run(flow(HAlign::Left)).font }, ..run(flow(HAlign::Left)) };
    assert!(Setter::default().set(&symbol, &mut notes).is_none());
    assert_eq!(notes.lines().collect::<Vec<_>>(), ["text with no letters to give was left out (1)"]);
}

#[test]
fn the_ink_of_a_run_is_inside_its_line() {
    let mut setter = Setter::default();
    let set = setter.set(&run(flow(HAlign::Left)), &mut Notes::default()).unwrap();
    let (ink, line) = (setter.region(&set).path.bounding_box(), set.room());
    assert!(ink.y0 > line.y0 && ink.y1 < line.y1 && ink.width() > 0.0, "{ink:?} in {line:?}");
}
