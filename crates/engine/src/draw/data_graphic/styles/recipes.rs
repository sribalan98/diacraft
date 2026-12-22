//! The sixteen recipes of DiaCraft's data graphics, each drawn in the logical units of its field (`docs/design/decorative-sets/0.2.6/MANIFEST.md`, "Data graphic styles";
//! `data-graphic-implementation.md` says which symbol draws which board cell). A unit is 1/96 inch on paper. Positions run from the left and from the top of the field; a stroke
//! width is in the same units. The recipe controls where a board picture differs: the pictures are specimens, not the source of a length that the recipe states.

use std::f64::consts::PI;

use crate::draw::data_graphic::build::{Part, Share, share_ref};
use crate::draw::data_graphic::{Design, Follows};
use crate::draw::decor::Ink;

/// A keyline: the outline of an element.
const KEYLINE: f64 = 2.0;
/// A secondary stroke: a mark, a baseline or a thin frame.
const SECONDARY: f64 = 1.5;

/// A field of a linear sample.
const LINEAR: (f64, f64) = (120.0, 32.0);
/// The linear field upright, for the thermometer.
const UPRIGHT: (f64, f64) = (32.0, 120.0);
/// A field of a radial sample.
const RADIAL: (f64, f64) = (48.0, 48.0);

/// Every design in board order: `data-01` fills three rows of three (the last cell empty), then `data-02`.
pub(in crate::draw::data_graphic) static DESIGNS: [Design; 16] = [
    Design {
        id: "estuary-gauge",
        name: "Estuary Gauge",
        board: 1,
        row: 1,
        column: 1,
        size: LINEAR,
        follows: Some(Follows::Number),
        sample: 0.65,
        inks: &[Ink::Paper, Ink::Teal, Ink::Mist, Ink::Black, Ink::Rust, Ink::Ochre],
        draw: estuary_gauge,
    },
    Design {
        id: "reef-beads",
        name: "Reef Beads",
        board: 1,
        row: 1,
        column: 2,
        size: LINEAR,
        follows: None,
        sample: 0.0,
        inks: &[Ink::Paper, Ink::Teal, Ink::Black, Ink::Rust, Ink::Mist, Ink::Ochre],
        draw: reef_beads,
    },
    Design {
        id: "ink-reservoir",
        name: "Ink Reservoir",
        board: 1,
        row: 1,
        column: 3,
        size: UPRIGHT,
        follows: Some(Follows::Number),
        sample: 0.60,
        inks: &[Ink::Paper, Ink::Rust, Ink::Teal, Ink::Black, Ink::Ochre],
        draw: ink_reservoir,
    },
    Design {
        id: "lantern-states",
        name: "Lantern States",
        board: 1,
        row: 2,
        column: 1,
        size: LINEAR,
        follows: None,
        sample: 0.0,
        inks: &[Ink::Paper, Ink::Rust, Ink::Ochre, Ink::Teal, Ink::Black, Ink::Mist],
        draw: lantern_states,
    },
    Design {
        id: "salt-horizon",
        name: "Salt Horizon",
        board: 1,
        row: 2,
        column: 2,
        size: LINEAR,
        follows: None,
        sample: 0.0,
        inks: &[Ink::Paper, Ink::Teal, Ink::Mist],
        draw: salt_horizon,
    },
    Design {
        id: "shingle-stack",
        name: "Shingle Stack",
        board: 1,
        row: 2,
        column: 3,
        size: RADIAL,
        follows: None,
        sample: 0.0,
        inks: &[Ink::Paper, Ink::Teal, Ink::Mist, Ink::Black, Ink::Rust, Ink::Ochre],
        draw: shingle_stack,
    },
    Design {
        id: "tidal-orbit",
        name: "Tidal Orbit",
        board: 1,
        row: 3,
        column: 1,
        size: RADIAL,
        follows: Some(Follows::Number),
        sample: 0.72,
        inks: &[Ink::Paper, Ink::Teal, Ink::Mist],
        draw: tidal_orbit,
    },
    Design {
        id: "quill-tally",
        name: "Quill Tally",
        board: 1,
        row: 3,
        column: 2,
        size: LINEAR,
        follows: None,
        sample: 0.0,
        inks: &[Ink::Paper, Ink::Teal, Ink::Mist],
        draw: quill_tally,
    },
    Design {
        id: "harbor-dial",
        name: "Harbor Dial",
        board: 2,
        row: 1,
        column: 1,
        size: RADIAL,
        follows: Some(Follows::Number),
        sample: 0.68,
        inks: &[Ink::Paper, Ink::Mist, Ink::Black, Ink::Rust],
        draw: harbor_dial,
    },
    Design {
        id: "sedge-flags",
        name: "Sedge Flags",
        board: 2,
        row: 1,
        column: 2,
        size: LINEAR,
        follows: None,
        sample: 0.0,
        inks: &[Ink::Paper, Ink::Teal, Ink::Mist, Ink::Black, Ink::Rust],
        draw: sedge_flags,
    },
    Design {
        id: "pearl-steps",
        name: "Pearl Steps",
        board: 2,
        row: 1,
        column: 3,
        size: LINEAR,
        follows: None,
        sample: 0.0,
        inks: &[Ink::Paper, Ink::Teal, Ink::Black, Ink::Rust, Ink::Mist],
        draw: pearl_steps,
    },
    Design {
        id: "kelp-spark",
        name: "Kelp Spark",
        board: 2,
        row: 2,
        column: 1,
        size: LINEAR,
        follows: None,
        sample: 0.0,
        inks: &[Ink::Paper, Ink::Teal, Ink::Mist, Ink::Rust],
        draw: kelp_spark,
    },
    Design {
        id: "sail-tag",
        name: "Sail Tag",
        board: 2,
        row: 2,
        column: 2,
        size: LINEAR,
        follows: Some(Follows::Text),
        sample: 0.0,
        inks: &[Ink::Paper, Ink::Teal, Ink::Mist],
        draw: sail_tag,
    },
    Design {
        id: "cove-signal",
        name: "Cove Signal",
        board: 2,
        row: 2,
        column: 3,
        size: LINEAR,
        follows: None,
        sample: 0.0,
        inks: &[Ink::Paper, Ink::Rust, Ink::Teal, Ink::Black, Ink::Mist],
        draw: cove_signal,
    },
    Design {
        id: "mica-meter",
        name: "Mica Meter",
        board: 2,
        row: 3,
        column: 1,
        size: LINEAR,
        follows: None,
        sample: 0.0,
        inks: &[Ink::Paper, Ink::Teal, Ink::Mist],
        draw: mica_meter,
    },
    Design {
        id: "current-split",
        name: "Current Split",
        board: 2,
        row: 3,
        column: 2,
        size: LINEAR,
        follows: None,
        sample: 0.0,
        inks: &[Ink::Paper, Ink::Teal, Ink::Mist, Ink::Rust, Ink::Black, Ink::Ochre],
        draw: current_split,
    },
];

/// A mist track, a teal bar over the share of it, the ink keyline over both and a black notch at 80 percent of the track.
fn estuary_gauge(share: &Share) -> Vec<Part> {
    let track = (0.0, 10.0, 120.0, 12.0);
    let bar = Part::new("bar", track).fill(Ink::Teal).bar_from_left(share);
    vec![
        Part::new("track", track).fill(Ink::Mist).rectangle(),
        bar,
        Part::new("keyline", track).stroke(Ink::Black, KEYLINE).rectangle(),
        // The notch stays at 80 percent of the track whatever the field says.
        Part::new("notch", (95.0, 10.0, 2.0, 12.0)).stroke(Ink::Black, SECONDARY).line((1.0, 0.0), (1.0, 12.0)),
    ]
}

/// Seven circles, the first four teal.
fn reef_beads(_: &Share) -> Vec<Part> {
    (0..7_u8)
        .map(|k| {
            let ink = if k < 4 { Ink::Teal } else { Ink::Paper };
            Part::new(format!("bead-{}", k + 1), (1.5 + 17.0 * f64::from(k), 8.5, 15.0, 15.0)).fill(ink).stroke(Ink::Black, KEYLINE).circle()
        })
        .collect()
}

/// The glass of the thermometer, in the units of a box `(1, 1)` to `(31, 119)`: the tube with its round end over a bulb.
fn glass(part: Part) -> Part {
    // The bulb: its middle (15, 103) and radius 15 in the box. The tube: half as wide as 8, its round end centred at height 8.
    let (cx, cy, r, half) = (15.0_f64, 103.0_f64, 15.0_f64, 8.0_f64);
    let junction = cy - (r * r - half * half).sqrt();
    part.start((cx - half, junction))
        .to((cx - half, half))
        .arc((cx + half, half), (cx, 0.0))
        .to((cx + half, junction))
        .arc((cx - half, junction), (cx, cy + r))
}

/// A slim 2 px thermometer: a paper glass, a teal level over the bulb to the share of the column, a rust bulb and the ink outline.
fn ink_reservoir(share: &Share) -> Vec<Part> {
    let tube = (1.0, 1.0, 30.0, 118.0);
    // The column: the width of the tube's inside, from the top of the bulb (89 from the top of the field) to the middle of the round end (9).
    let column = (9.5, 9.0, 13.0, 80.0);
    vec![
        glass(Part::new("glass", tube).fill(Ink::Paper)),
        // The level starts a little under the top of the bulb, which is drawn over it.
        Part::new("level", column).fill(Ink::Teal).bar_from_foot(share, 4.0 / 80.0),
        Part::new("bulb", (1.0, 89.0, 30.0, 30.0)).fill(Ink::Rust).circle(),
        glass(Part::new("outline", tube).stroke(Ink::Black, KEYLINE)),
    ]
}

/// A capsule holding three lamps, rust, ochre and teal, each with a mark of its own.
fn lantern_states(_: &Share) -> Vec<Part> {
    let (left, top, width, height) = (16.5, 1.0, 87.0, 30.0);
    let r = height * 0.5;
    let capsule = Part::new("capsule", (left, top, width, height))
        .fill(Ink::Paper)
        .stroke(Ink::Black, KEYLINE)
        .start((r, 0.0))
        .to((width - r, 0.0))
        .arc((width - r, height), (width, r))
        .to((r, height))
        .arc((r, 0.0), (0.0, r));
    let mut parts = vec![capsule];
    let centres = [34.6, 60.0, 85.4];
    for (k, (ink, x)) in [Ink::Rust, Ink::Ochre, Ink::Teal].into_iter().zip(centres).enumerate() {
        parts.push(Part::new(format!("lamp-{}", k + 1), (x - 10.0, 6.0, 20.0, 20.0)).fill(ink).stroke(Ink::Black, KEYLINE).circle());
    }
    // A plus, a square and a triangle.
    parts.push(
        Part::new("mark-1", (centres[0] - 5.0, 11.0, 10.0, 10.0))
            .stroke(Ink::Black, SECONDARY)
            .line((5.0, 0.0), (5.0, 10.0))
            .line((0.0, 5.0), (10.0, 5.0)),
    );
    parts.push(Part::new("mark-2", (centres[1] - 4.0, 12.0, 8.0, 8.0)).stroke(Ink::Black, SECONDARY).closed(&[
        (0.0, 0.0),
        (8.0, 0.0),
        (8.0, 8.0),
        (0.0, 8.0),
    ]));
    parts.push(Part::new("mark-3", (centres[2] - 5.0, 11.0, 10.0, 8.6)).stroke(Ink::Black, SECONDARY).closed(&[(0.0, 8.6), (5.0, 0.0), (10.0, 8.6)]));
    parts
}

/// Three bars of 75, 50 and 30 percent from one left baseline, no axes.
fn salt_horizon(_: &Share) -> Vec<Part> {
    [0.75, 0.50, 0.30]
        .into_iter()
        .zip([0.0, 12.0, 24.0])
        .enumerate()
        .map(|(k, (length, top))| Part::new(format!("bar-{}", k + 1), (0.0, top, LINEAR.0 * length, 8.0)).fill(Ink::Teal).rectangle())
        .collect()
}

/// Two columns of five small rectangles, numbered from the bottom: the six lowest teal, the four above mist.
fn shingle_stack(_: &Share) -> Vec<Part> {
    (0..10_u8)
        .map(|k| {
            let (row_from_foot, column) = (k / 2, k % 2);
            let ink = if k < 6 { Ink::Teal } else { Ink::Mist };
            let top = 40.2 - 9.8 * f64::from(row_from_foot);
            let left = 3.0 + 23.0 * f64::from(column);
            // The blocks are small, so their outlines are the thinner stroke: a keyline would close most of each.
            Part::new(format!("block-{}", k + 1), (left, top, 19.0, 6.8)).fill(ink).stroke(Ink::Black, SECONDARY).rectangle()
        })
        .collect()
}

/// A mist ring a tenth of its diameter thick, and over it a teal arc from the top clockwise over the share of it.
fn tidal_orbit(share: &Share) -> Vec<Part> {
    // Radii 24 and 19.2 in a field of 48: a band of 4.8.
    let (r, inner, c) = (24.0_f64, 19.2_f64, 24.0_f64);
    let track = Part::new("track", (0.0, 0.0, 48.0, 48.0))
        .fill(Ink::Mist)
        .start((c, c - r))
        .arc((c, c + r), (c + r, c))
        .arc((c, c - r), (c - r, c))
        .to((c, c - inner))
        .arc((c, c + inner), (c - inner, c))
        .arc((c, c - inner), (c + inner, c))
        .to((c, c - r));
    let arc = Part::new("arc", (0.0, 0.0, 48.0, 48.0)).fill(Ink::Teal).ring_arc(share, 0.5, inner / 48.0);
    vec![track, arc]
}

/// Four upright strokes and one slash across them, a group of five.
fn quill_tally(_: &Share) -> Vec<Part> {
    // The slash runs from the lower left to the upper right of a box 46.9 by 21.2, centred in the field; the strokes stand 9.2, 18.7, 28.2 and 37.9 along it.
    let left = (LINEAR.0 - 46.9) * 0.5;
    let mut parts: Vec<Part> = [9.2, 18.7, 28.2, 37.9]
        .into_iter()
        .enumerate()
        .map(|(k, x)| {
            Part::new(format!("stroke-{}", k + 1), (left + x - 2.0, 0.0, 4.0, 32.0)).stroke(Ink::Teal, 4.0).flat().line((2.0, 32.0), (2.0, 0.0))
        })
        .collect();
    parts.push(Part::new("slash", (left, 5.8, 46.9, 21.2)).stroke(Ink::Teal, 4.0).flat().line((0.0, 21.2), (46.9, 0.0)));
    parts
}

/// A mist half ring, a 4 px ink needle from a rust pivot on its baseline, at the angle of the share: all the way left at the minimum, all the way right at the maximum.
fn harbor_dial(share: &Share) -> Vec<Part> {
    // The pivot is at (24, 34): the half ring (outer radius 24, inner 18) and the pivot disc then stand in the middle of the field.
    let (cx, cy, r, inner, needle, pivot) = (24.0_f64, 34.0_f64, 24.0_f64, 18.0_f64, 21.4_f64, 2.6_f64);
    let band = Part::new("band", (0.0, cy - r, 48.0, r))
        .fill(Ink::Mist)
        .start((cx - r, r))
        .arc((cx + r, r), (cx, 0.0))
        .to((cx + inner, r))
        .arc((cx - inner, r), (cx, r - inner))
        .to((cx - r, r));
    let at = (cx / 48.0, 1.0 - cy / 48.0);
    let angle = format!("PI()*(1-{})", share_ref(share));
    let turn = PI * (1.0 - share.value);
    let reach = needle / 48.0;
    let needle = Part::new("needle", (0.0, 0.0, 48.0, 48.0)).stroke(Ink::Black, 4.0).flat().segment(
        at,
        (
            (format!("{}+{reach}*COS({angle})", at.0), at.0 + reach * turn.cos()),
            (format!("{}+{reach}*SIN({angle})", at.1), at.1 + reach * turn.sin()),
        ),
    );
    vec![band, needle, Part::new("pivot", (cx - pivot, cy - pivot, 2.0 * pivot, 2.0 * pivot)).fill(Ink::Rust).circle()]
}

/// Three pennants on poles of rising height on one ground line, the first two teal and the last mist.
fn sedge_flags(_: &Share) -> Vec<Part> {
    let left = (LINEAR.0 - 58.0) * 0.5;
    let flags = [(0.0, 14.75, 11.1, 8.45, Ink::Teal), (21.75, 22.5, 11.7, 9.2, Ink::Teal), (43.9, 32.0, 13.7, 11.15, Ink::Mist)];
    let mut parts = Vec::with_capacity(6);
    for (k, (x, height, _, _, _)) in flags.into_iter().enumerate() {
        let pole = Part::new(format!("pole-{}", k + 1), (left + x - 1.0, 32.0 - height, 2.0, height))
            .stroke(Ink::Black, KEYLINE)
            .flat()
            .line((1.0, height), (1.0, 0.0));
        parts.push(pole);
    }
    for (k, (x, height, width, drop, ink)) in flags.into_iter().enumerate() {
        let flag = Part::new(format!("flag-{}", k + 1), (left + x + 0.5, 32.0 - height, width, drop)).fill(ink).closed(&[
            (0.0, 0.0),
            (width, drop * 0.5),
            (0.0, drop),
        ]);
        parts.push(flag);
    }
    parts
}

/// Five circles from 6 to 22 across standing on a thin baseline.
fn pearl_steps(_: &Share) -> Vec<Part> {
    let base = 27.0;
    let mut parts = vec![Part::new("baseline", (9.0, base - 1.0, 102.0, 2.0)).stroke(Ink::Black, SECONDARY).flat().line((0.0, 1.0), (102.0, 1.0))];
    let mut left = 13.0;
    for (k, across) in [6.0, 10.0, 14.0, 18.0, 22.0].into_iter().enumerate() {
        parts.push(Part::new(format!("pearl-{}", k + 1), (left, base - across, across, across)).fill(Ink::Teal).circle());
        left += across + 6.0;
    }
    parts
}

/// A jagged line through five points, 3 px, with a small rust dot at its end.
fn kelp_spark(_: &Share) -> Vec<Part> {
    let spark = Part::new("spark", (4.0, 4.0, 108.0, 24.0)).stroke(Ink::Teal, 3.0).flat().open(&[
        (0.0, 24.0),
        (26.0, 9.6),
        (52.3, 21.05),
        (79.1, 0.0),
        (108.0, 15.1),
    ]);
    vec![spark, Part::new("end", (109.0, 16.1, 6.0, 6.0)).fill(Ink::Rust).circle()]
}

/// A teal pentagonal tag pointed at the right, with two short paper strokes that mark where text goes, or the text of the field it follows in their place.
fn sail_tag(share: &Share) -> Vec<Part> {
    let tip = 32.0 * 0.444;
    let body = LINEAR.0 - tip;
    let tag = Part::new("tag", (0.0, 0.0, 120.0, 32.0)).fill(Ink::Teal).closed(&[(0.0, 0.0), (body, 0.0), (120.0, 16.0), (body, 32.0), (0.0, 32.0)]);
    if share.words {
        return vec![tag.words(body / LINEAR.0)];
    }
    let mut parts = vec![tag];
    for (k, top) in [10.2, 19.8].into_iter().enumerate() {
        parts.push(Part::new(format!("stroke-{}", k + 1), (15.5, top, 72.2, 2.0)).stroke(Ink::Paper, SECONDARY).flat().line((0.0, 1.0), (72.2, 1.0)));
    }
    parts
}

/// A teal triangle up, an ink flat bar and a rust triangle down.
fn cove_signal(_: &Share) -> Vec<Part> {
    vec![
        Part::new("up", (1.8, 2.5, 30.0, 24.9)).fill(Ink::Teal).closed(&[(0.0, 24.9), (15.0, 0.0), (30.0, 24.9)]),
        Part::new("flat", (43.8, 13.0, 32.1, 5.1)).fill(Ink::Black).rectangle(),
        Part::new("down", (87.6, 4.3, 30.6, 25.2)).fill(Ink::Rust).closed(&[(0.0, 0.0), (30.6, 0.0), (15.3, 25.2)]),
    ]
}

/// Five equal diamonds, three filled teal and two hollow with a 2 px teal edge.
fn mica_meter(_: &Share) -> Vec<Part> {
    (0..5_u8)
        .map(|k| {
            let half = 10.9;
            let cx = 11.9 + 24.0 * f64::from(k);
            let part = Part::new(format!("diamond-{}", k + 1), (cx - half, 16.0 - half, 2.0 * half, 2.0 * half));
            let part = if k < 3 { part.fill(Ink::Teal) } else { part.stroke(Ink::Teal, KEYLINE) };
            part.closed(&[(half, 0.0), (2.0 * half, half), (half, 2.0 * half), (0.0, half)])
        })
        .collect()
}

/// A bar of segments of 50, 30 and 20 percent, teal, mist and rust, in a thin ink frame.
fn current_split(_: &Share) -> Vec<Part> {
    let (top, height) = (6.0, 20.0);
    let mut parts = Vec::with_capacity(4);
    let mut left = 0.0;
    for (k, (share, ink)) in [(0.50, Ink::Teal), (0.30, Ink::Mist), (0.20, Ink::Rust)].into_iter().enumerate() {
        let width = LINEAR.0 * share;
        parts.push(Part::new(format!("segment-{}", k + 1), (left, top, width, height)).fill(ink).rectangle());
        left += width;
    }
    parts.push(Part::new("frame", (0.0, top, LINEAR.0, height)).stroke(Ink::Black, SECONDARY).rectangle());
    parts
}
