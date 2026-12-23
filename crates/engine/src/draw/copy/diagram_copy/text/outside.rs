//! The places outside its box that a block can be at, and the keys that say so.

/// The four places, as steps of the box across and up, with the keys of each.
const PLACES: [((f64, f64), Keys); 4] = [
    ((0.0, -1.0), ("verticalLabelPosition", "bottom", "top")),
    ((0.0, 1.0), ("verticalLabelPosition", "top", "bottom")),
    ((-1.0, 0.0), ("labelPosition", "left", "right")),
    ((1.0, 0.0), ("labelPosition", "right", "left")),
];

/// What a block outside its box is written with.
pub(super) struct Outside {
    /// The keys of its place.
    pub(super) keys: Keys,
    /// The block is longer than the box: a label as wide as its text, which does not wrap.
    pub(super) unwrapped: bool,
    /// The alignment such a block's place gives it: where it begins, ends or has its middle.
    pub(super) aligned: Option<&'static str>,
}

/// `verticalLabelPosition` or `labelPosition`, its value and the alignment it sets.
type Keys = (&'static str, &'static str, &'static str);

/// The place outside a box of `w` by `h` that the block from (`x0`, `y0`) to (`x1`, `y1`), measured from the box's middle with y up, is at: as high as the box and as long as it, or
/// longer. A block turned a quarter is measured along the box's height, and a longer one is read only where its text runs from bottom to top (`upward`).
pub(super) fn outside((w, h): (f64, f64), [x0, y0, x1, y1]: [f64; 4], (quarter, upward): (bool, bool), tol: f64) -> Option<Outside> {
    let near = |a: f64, b: f64| (a - b).abs() <= tol;
    // Along the line of the text, and across it.
    let (along, across, len, depth) = if quarter { ((y0, y1), (x0, x1), h, w) } else { ((x0, x1), (y0, y1), w, h) };
    let long = along.1 - along.0 - len;
    if !near(across.1 - across.0, depth) || long < -tol || quarter && !upward && long > tol {
        return None;
    }
    let unwrapped = long > tol;
    let (middle, sunk) = ((along.0 + along.1) / 2.0, (across.0 + across.1) / 2.0);
    // Where a longer block is tried for, in this order: its middle, its begin and its end, each at the place a block of the box's length would have it.
    let ends: &[(f64, f64, Option<&'static str>)] = if unwrapped {
        &[(middle, 0.0, Some("center")), (along.0, -0.5, Some("left")), (along.1, 0.5, Some("right"))]
    } else {
        &[(middle, 0.0, None)]
    };
    ends.iter().find_map(|&(at, side, aligned)| {
        let found = PLACES.into_iter().find(|&((x, y), _)| {
            let (step, over) = if quarter { (y, x) } else { (x, y) };
            near(at, len * (step + side)) && near(sunk, depth * over)
        })?;
        Some(Outside { keys: found.1, unwrapped, aligned })
    })
}
