use diacraft_doc::CellAddr;

use super::*;
use crate::draw::{Clipboard, PasteRoute, Placement, copy_shapes, drop_shape, paste_shapes};

/// The copy `ids` of page 1 of `source` is in another drawing.
fn carried(source: &Document, ids: &[u32]) -> Clipboard {
    let clip = copy_shapes(source, 1, ids).unwrap();
    Clipboard::from_fragment(&clip.to_fragment().unwrap(), &diacraft_native::fragment::limits()).unwrap()
}

/// A paste of shapes on many layers makes the layers the page lacks in one edit and reads the page's table a few times, whatever the number of layers: a table
/// read once for each layer is the square of the layers.
#[test]
fn a_paste_reads_the_pages_layer_table_a_fixed_number_of_times() {
    const LAYERS: u32 = 120;
    let mut source = Document::new_blank();
    let master = crate::stencil::find_master("rectangle").unwrap();
    let mut ids = Vec::new();
    for n in 0..LAYERS {
        let settings = layers::Settings { name: Some(format!("L{n}")), ..layers::Settings::default() };
        let ix = layers::add_layer(&mut source, 1, &settings).unwrap();
        let id = drop_shape(&mut source, 1, master, 1.0, 1.0).unwrap().id;
        layers::assign_layers(&mut source, 1, &[id], &[ix], layers::Mode::Replace, true).unwrap();
        ids.push(id);
    }
    let clip = carried(&source, &ids);
    let mut dest = Document::new_blank();
    let before = crate::tally::draw::tables_read();
    let pasted = paste_shapes(&mut dest, 1, &clip, Placement::Offset(0.0, 0.0), 0, PasteRoute::Paste).unwrap();
    let reads = crate::tally::draw::tables_read() - before;
    assert!(reads <= 4, "{reads} reads for {LAYERS} layers");
    assert_eq!(layers::read_layers(&dest, 1).unwrap().len(), LAYERS as usize);
    let last = dest.page(1).unwrap().shapes.get(pasted.ids.len() - 1).unwrap().sheet.lookup(&CellAddr::direct("LayerMember"));
    assert!(matches!(last, diacraft_doc::Lookup::Found(c) if c.value.as_ref().is_some_and(|v| v.text() == (LAYERS - 1).to_string())));
}

/// Pictures of one length are told apart by a hash of their bytes, not compared each with each.
#[test]
fn many_pictures_of_one_length_are_not_compared_each_with_each() {
    const PICTURES: u32 = 300;
    let drawing = |shade: u8| {
        let mut doc = Document::new_blank();
        for n in 0..PICTURES {
            let mut bytes = vec![shade; 2_000];
            bytes[..4].copy_from_slice(&n.to_le_bytes());
            let media = Arc::new(Media { part: Arc::from(format!("media/p{n}.bin")), content_type: Arc::from("image/png"), bytes: Arc::from(bytes) });
            let shape = crate::stencil::picture_shape(n + 1, (1.0, 1.0), (1.0, 1.0), "Bitmap", media);
            let page = crate::draw::page_mut(&mut doc, 1).unwrap();
            page.push_shape(Arc::new(shape));
        }
        doc
    };
    let source = drawing(1);
    let clip = carried(&source, &(1..=PICTURES).collect::<Vec<_>>());
    let mut dest = drawing(2);
    crate::tally::draw::reset();
    paste_shapes(&mut dest, 1, &clip, Placement::Offset(0.0, 0.0), 0, PasteRoute::Paste).unwrap();
    let compared = crate::tally::draw::pictures_compared();
    assert!(compared <= PICTURES as usize, "{compared} comparisons of {PICTURES} pictures with {PICTURES}");
    assert_eq!(pictures::distinct(&dest).unwrap().len(), 2 * PICTURES as usize);
}
