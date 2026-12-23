use super::super::*;
use super::*;

/// What an outline edit writes, for the fingerprints of the outline: nothing, a custom shape's path alone (the output is known), or anything else (a modifier
/// with or without the path): only the first two can have their fingerprint made again.
#[test]
fn what_an_outline_edit_writes_is_told_from_a_path_alone() {
    let edit = |outline: bool, modifiers: Vec<(usize, f64)>| GeoEdit { sheet: std::sync::Arc::new(Sheet::default()), outline, modifiers };
    assert_eq!(OutlineWrite::of(None), OutlineWrite::No);
    assert_eq!(OutlineWrite::of(Some(&edit(true, Vec::new()))), OutlineWrite::Path);
    assert_eq!(OutlineWrite::of(Some(&edit(false, vec![(0, 1.0)]))), OutlineWrite::Other, "a modifier alone writes the modifiers, not a path");
    assert_eq!(OutlineWrite::of(Some(&edit(true, vec![(0, 1.0)]))), OutlineWrite::Other, "a path and a modifier");
    assert_eq!(OutlineWrite::of(Some(&edit(false, Vec::new()))), OutlineWrite::Other, "an edit that writes neither is none of the known ones");
}
