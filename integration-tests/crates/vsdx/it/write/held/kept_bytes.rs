//! The writer holds a part to the caps of its read-back while it makes the part, and **the caps change nothing in what it writes of a small
//! drawing**: a drawing that keeps unknown XML on a shape, a sheet, a page, a master and a style is written to the pinned bytes.
use std::sync::Arc;

use diacraft_doc::{Document, Master, Page, Passthrough, Placed, RawAttrs, RawElement, RawNode, Shape, ShapeList, Style};

/// The FNV-1a of the bytes the writer writes of `drawing()`. What the bytes hold beside the unknown XML:
///
/// - The root style of a new drawing holds `DropOnPageScale` 1, and states the text cells: the whole `Paragraph` row, the rest of the text block and
///   the cells of the first run (`root_style.rs`). No pin here is of the drawing with those cells out of its root: **the model writer adds to the
///   root of a drawing that came from no file the cells a reader would take as another value** (`write::root`), so such a drawing is written with
///   some of them put back. The model's stamp and the `.diacraft` bytes, which no writer of a package touches, hold the encoder without them
///   (`sheetxml`'s `content_stamp_of_the_blank_drawing_is_pinned` and `native`'s `determinism`).
/// - The page of a new drawing holds `PageScale` and `DrawingScale` in fractional inches (`IN_F`). With the two in `IN`
///   (`diacraft_testkit::fixtures::with_decimal_inch_scale`) the drawing is written to the bytes of [`BEFORE_USFRACTIONAL`]: the parts differ in
///   those two `U` attributes alone.
/// - A place's cells are written in the order gives, not by name. The model's content stamp does not see the order.
const EXPECTED: u64 = 0xb242_c50c_1234_c0c1;

/// The same of the drawing whose page holds its two scale cells in decimal inches (`IN`).
const BEFORE_USFRACTIONAL: u64 = 0x1003_27fa_6ddb_0bfb;

fn kept(tag: &str, children: usize) -> Passthrough {
    let leaf = |i: usize| {
        RawNode::Element(RawElement {
            name: Arc::from("x:c"),
            attrs: RawAttrs::from_pairs([("a", "1"), ("b", format!("{tag}{i}").as_str())]),
            children: Vec::new(),
        })
    };
    let tree = RawNode::Element(RawElement {
        name: Arc::from("x:k"),
        attrs: RawAttrs::from_pairs([("xmlns:x", "urn:kept"), ("tag", tag)]),
        children: (0..children).map(leaf).chain(std::iter::once(RawNode::Text(Arc::from("kept text")))).collect(),
    });
    Passthrough::from_nodes(vec![Placed { after: 0, node: tree }, Placed { after: 1, node: RawNode::Comment(Arc::from(" kept ")) }])
}

/// FNV-1a, 64 bits.
fn fnv(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ u64::from(*b)).wrapping_mul(0x0100_0000_01b3))
}

fn drawing() -> Document {
    let mut doc = Document::new_blank();
    let mut page = Page::new(1, "P");
    page.passthrough = kept("page", 3);
    let mut shapes = Vec::new();
    for id in 1..=4u32 {
        let mut shape = Shape::new(id);
        shape.passthrough = kept(&format!("shape{id}"), 2);
        let sheet = Arc::make_mut(&mut shape.sheet);
        sheet.passthrough = kept(&format!("sheet{id}"), 1);
        shapes.push(Arc::new(shape));
    }
    page.shapes = ShapeList::from_vec(shapes);
    doc.pages.push(Arc::new(page));
    doc.masters.push(Arc::new(Master { id: 1, passthrough: kept("master", 2), ..Master::default() }));
    doc.styles.push(Arc::new(Style { id: 7, passthrough: kept("style", 2), ..Style::default() }));
    doc
}

#[test]
fn a_small_drawing_that_keeps_unknown_xml_is_written_to_the_bytes_the_writer_without_the_caps_wrote() {
    // The pins are of a page with no print margins.
    let drawing = || diacraft_testkit::fixtures::without_page_margins(drawing());
    let bytes = diacraft_vsdx::write(&drawing(), None).expect("a small drawing is written");
    let (a, b) = (fnv(&bytes), fnv(&diacraft_vsdx::write(&drawing(), None).expect("again")));
    assert_eq!(a, b, "a write is deterministic");
    println!("HASH {a:016x} of {} bytes", bytes.len());
    // The same drawing with a page's scale cells in decimal inches is written to the bytes of its own pin.
    let decimal = diacraft_vsdx::write(&diacraft_testkit::fixtures::with_decimal_inch_scale(drawing()), None).expect("a small drawing is written");
    println!("DECIMAL {:016x} of {} bytes", fnv(&decimal), decimal.len());
    assert_eq!(a, EXPECTED, "the bytes are not what the writer of this build makes of this drawing");
    assert_eq!(fnv(&decimal), BEFORE_USFRACTIONAL, "only the units of the page's two scale cells moved");
}
