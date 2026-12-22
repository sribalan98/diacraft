//! Kani harness of a shape's links put through the `ID`s a document file restores to the style sheets (`map_links`).
//!
//! **Not proved here** (maps and sets, a trap of `docs/proofs.md`): `number`. The unit tests hold it.

/// `ext::docfile::styleids::map_links` (a shape's links put through the `ID`s a document file restores to the style sheets, each a place of the file) for **every** three
/// links and `ID`s of any length up to four: a link that is a place of the file is the `ID` of the style at that place, any other number stays as it is, and no link stays no link.
#[kani::proof]
#[kani::unwind(5)]
fn a_shapes_link_to_a_place_of_the_file_is_the_id_of_the_style_there_and_any_other_stays() {
    use super::map_links;
    let all: [u32; 4] = kani::any();
    let len: usize = kani::any();
    kani::assume(len <= 4);
    let ids = &all[..len];
    let links = diacraft_doc::Links { line: kani::any(), fill: kani::any(), text: kani::any() };
    let got = map_links(links, ids);
    let want = |link: Option<u32>| link.map(|p| if (p as usize) < len { all[p as usize] } else { p });
    assert!(got.line == want(links.line) && got.fill == want(links.fill) && got.text == want(links.text));
    kani::cover!((got.line != links.line) & (got.fill == links.fill) & links.fill.is_some(), "one link put through and one past the places");
}
