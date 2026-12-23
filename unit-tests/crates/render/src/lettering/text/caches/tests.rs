//! What the caches count a layout for, and the parts they are cut into.

use diacraft_doc::RowKey;
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};

use super::*;

/// The layout of `letters` letters on one line.
fn laid(renderer: &mut crate::Renderer, letters: usize) -> Arc<Laid> {
    let shape = ShapeBuilder::new(1).cell("Width", "1000").text(&"a".repeat(letters)).row_cell("Character", None, RowKey::Ix(0), "Size", "0.01");
    let doc = DocBuilder::new().page(1, PageBuilder::new().shape(shape)).build();
    renderer.shape_text(&doc, 1, 1).expect("the text is laid out").laid
}

/// A label takes some hundreds of bytes and a letter some tens, which is what the numbers beside `MAX_LAYOUT_BYTES` are worked out from.
#[test]
fn a_layout_counts_for_the_glyphs_it_holds() {
    let mut renderer = crate::Renderer::new();
    let (ten, many) = (laid_bytes(&laid(&mut renderer, 10)), laid_bytes(&laid(&mut renderer, 10_010)));
    let glyph = size_of::<diacraft_text::PlacedGlyph>();
    assert!(many - ten >= 10_000 * glyph, "ten thousand letters more: {ten} and {many} bytes");
    assert!(many <= 3 * 10_010 * glyph, "a list has at most twice the room it needs: {many} bytes");
    assert!((10 * glyph..=4_096).contains(&ten), "a label of ten letters: {ten} bytes");
}

#[test]
fn the_caches_of_the_shares_keep_together_what_one_cache_does() {
    for parts in [1, 2, 12, 31] {
        let each = part_of(MAX_LAYOUT_BYTES, parts);
        assert!(each * parts <= MAX_LAYOUT_BYTES && each * parts > MAX_LAYOUT_BYTES - parts, "{parts} parts of {each} bytes");
    }
    assert_eq!(part_of(MAX_LAYOUT_BYTES, 0), MAX_LAYOUT_BYTES);
    // However many shares there are, each keeps the letters and the labels it draws.
    assert_eq!(part_of(MAX_LAYOUT_BYTES, 1_000_000), MIN_SHARE_BYTES);
}
