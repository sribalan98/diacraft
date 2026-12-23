//! Kani proofs of this crate sit in child modules beside the functions they prove, each with its own module note: `bytes` (the reader of hostile
//! bytes), `limits` (a picture's budget), `plus` (an EMF+ object's cursor, a string's positions and a raw bitmap's layout), `bmp` (a packed bitmap's
//! file header), `dib` (a device-independent bitmap's sizes and pixels), `emf` (a header's frame; `merge_pairs` is out of reach), `gdi` (the object
//! table and the saved states) and `wmf` (a record's points and rectangles).
//!
//! This file holds the model of the text harnesses: where each character of a list of UTF-16 code units starts.

/// The most code units and positions (or advances) the text harnesses draw.
pub(crate) const MOST_UNITS: usize = 4;

/// Where each character of `units` starts, as the standard library's decoder reads them (two surrogates in order are one character of two
/// units, a lone surrogate is one of its own), with whether it is such a pair; then one place for each place past the end of `units`. Only
/// the places below `places` are kept. Returns the places, the pair marks and how many there are.
pub(crate) fn char_starts(units: &[u16], places: usize) -> ([usize; MOST_UNITS], [bool; MOST_UNITS], usize) {
    let mut starts = [0; MOST_UNITS];
    let mut pairs = [false; MOST_UNITS];
    let mut count = 0;
    let mut at = 0;
    for c in char::decode_utf16(units.iter().copied()) {
        let width = c.map_or(1, char::len_utf16);
        if at < places {
            starts[count] = at;
            pairs[count] = width == 2;
            count += 1;
        }
        at += width;
    }
    while at < places {
        starts[count] = at;
        count += 1;
        at += 1;
    }
    (starts, pairs, count)
}
