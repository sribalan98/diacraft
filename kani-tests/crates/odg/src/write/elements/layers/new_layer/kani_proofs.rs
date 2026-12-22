//! Kani harness of the `draw:display` word a new layer is written with and read back by (`NewLayer::display`).

/// `write::layers::NewLayer::display` (the `draw:display` a layer the save adds is written with) for **every** two flags of the layer, `Visible` and `Print`: no word (the
/// default, `always`) exactly when it is seen and prints, and a word otherwise; and **the reader takes what is written back to the same two flags** (`read::layers::display_flags`,
/// the default read as `always`), a round trip. The splice's new flags of a declared layer (`reflag_layers`) test the word a file has by the same rule.
#[kani::proof]
#[kani::unwind(9)]
fn a_layers_display_is_written_as_the_word_the_reader_takes_back_to_its_flags() {
    use super::NewLayer;
    use crate::read::document::layers::display_flags;
    let (visible, print, protected): (bool, bool, bool) = (kani::any(), kani::any(), kani::any());
    let layer = NewLayer { name: String::new(), visible, print, protected };
    let word = layer.display();
    assert!(word.is_none() == (visible & print));
    assert!(display_flags(word.unwrap_or("always")) == (visible, print));
    assert!(display_flags("none") == (false, false));
    kani::cover!(word == Some("printer"), "a layer that prints and is not seen");
}
