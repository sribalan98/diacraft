//! The twelve labelled cells of embellishments-03, in reading order. Coordinates are design units, y up.

use super::Ink::{Black, Mist, Paper, Rust, Teal};
use super::{Flag, Frame, OwnedPath, Recipe, WHOLE, filled, four, member, painted, path, recipe, stroked};

// Two circular segments meet at each tip. Their different sags give the ribbon its taper.
pub(super) const NACRE_CLASP: Recipe = {
    const F: Frame = Frame::new(100.0, 20.0);
    recipe(
        19,
        "embellishments.nacre-clasp",
        (F, F.divider()),
        &four(F, (0.0, 10.0), (50.0, 0.0), (50.0, 20.0), (100.0, 10.0)),
        "ornament embellishment decoration divider almond clasp ribbon disk",
        &[
            member("Ribbons", WHOLE, || {
                [1.0, -1.0]
                    .into_iter()
                    .map(|sign| {
                        let left = (23.0, 10.0);
                        let right = (77.0, 10.0);
                        path(
                            true,
                            Flag::On,
                            vec![
                                F.start(left),
                                F.arc((50.0, 10.0 + sign * 10.0), right, (1.0, 1.0)),
                                F.arc((50.0, 10.0 + sign * 7.0), left, (1.0, 1.0)),
                            ],
                        )
                    })
                    .collect()
            }),
            member("Disk", WHOLE, || vec![F.disk((50.0, 10.0), 4.5)]),
            member("Stems", WHOLE, || vec![F.stroke(&[(0.0, 10.0), (23.0, 10.0)]), F.stroke(&[(77.0, 10.0), (100.0, 10.0)])]),
        ],
        &[filled(Teal), filled(Rust), stroked(Black, 1.5)],
    )
};

pub(super) const LEDGE_ARCADE: Recipe = {
    const F: Frame = Frame::new(78.0, 21.0);
    recipe(
        20,
        "embellishments.ledge-arcade",
        (F, F.divider()),
        &four(F, (0.0, 10.5), (0.0, 0.0), (39.0, 21.0), (78.0, 10.5)),
        "ornament embellishment decoration divider arch arcade semicircle",
        &[
            member("Lintel", WHOLE, || vec![F.rect(0.0, 0.0, 78.0, 21.0)]),
            member("Openings", WHOLE, || {
                let mut paths: Vec<_> = [13.0, 39.0, 65.0]
                    .into_iter()
                    .map(|x| path(true, Flag::On, vec![F.start((x - 8.0, 0.0)), F.arc((x, 8.0), (x + 8.0, 0.0), (8.0, 8.0)), F.line((x - 8.0, 0.0))]))
                    .collect();
                paths.push(F.stroke(&[(0.0, 21.0), (78.0, 21.0)]));
                paths
            }),
        ],
        &[filled(Teal), painted(Paper, Black, 1.5)],
    )
};

pub(super) const SCREE_CASCADE: Recipe = {
    const F: Frame = Frame::new(41.0, 41.0);
    recipe(
        21,
        "embellishments.scree-cascade",
        (F, F.compact()),
        &four(F, (0.0, 34.0), (39.0, 0.0), (7.0, 41.0), (41.0, 2.0)),
        "ornament embellishment decoration square steps cascade",
        &[
            member("Blocks", WHOLE, || vec![F.rect(0.0, 27.0, 14.0, 14.0), F.rect(16.0, 15.0, 10.0, 10.0), F.rect(28.0, 6.0, 7.0, 7.0)]),
            member("Last block", WHOLE, || vec![F.rect(37.0, 0.0, 4.0, 4.0)]),
        ],
        &[filled(Teal), filled(Rust)],
    )
};

pub(super) const FOLIO_WICK: Recipe = {
    const F: Frame = Frame::new(24.0, 44.0);
    recipe(
        22,
        "embellishments.folio-wick",
        (F, F.compact()),
        &four(F, (0.0, 15.8567), (12.0, 0.0), (12.0, 44.0), (24.0, 15.8567)),
        "ornament embellishment decoration flame drop wick stem",
        &[member("Wick", WHOLE, || {
            vec![drop_outline(F, 0.0, 8.0, 24.0, 36.0, false), drop_outline(F, 5.5, 12.0, 13.0, 21.0, true), F.stroke(&[(12.0, 0.0), (12.0, 8.0)])]
        })],
        &[painted(Teal, Black, 1.5)],
    )
};

pub(super) const SHALE_HOURGLASS: Recipe = {
    const F: Frame = Frame::new(32.0, 32.0);
    recipe(
        23,
        "embellishments.shale-hourglass",
        (F, F.compact()),
        &four(F, (0.0, 0.0), (16.0, 0.0), (16.0, 32.0), (32.0, 32.0)),
        "ornament embellishment decoration triangles hourglass",
        &[
            member("Upper triangle", WHOLE, || vec![F.solid(&[(4.0, 30.0), (28.0, 30.0), (16.0, 16.0)])]),
            member("Lower triangle and rules", WHOLE, || {
                vec![F.solid(&[(4.0, 2.0), (28.0, 2.0), (16.0, 16.0)]), F.stroke(&[(0.0, 0.0), (32.0, 0.0)]), F.stroke(&[(0.0, 32.0), (32.0, 32.0)])]
            }),
        ],
        &[filled(Teal), painted(Rust, Black, 1.5)],
    )
};

pub(super) const RUSH_WEAVE: Recipe = {
    const F: Frame = Frame::new(31.0, 31.0);
    recipe(
        24,
        "embellishments.rush-weave",
        (F, F.compact()),
        &four(F, (0.0, 15.5), (15.5, 0.0), (15.5, 31.0), (31.0, 15.5)),
        "ornament embellishment decoration tile grid square weave",
        &[
            member("Paper", WHOLE, || vec![F.rect(0.0, 0.0, 31.0, 31.0)]),
            member("Corners", WHOLE, || {
                vec![F.rect(0.0, 0.0, 9.0, 9.0), F.rect(22.0, 0.0, 9.0, 9.0), F.rect(0.0, 22.0, 9.0, 9.0), F.rect(22.0, 22.0, 9.0, 9.0)]
            }),
            member("Edges", WHOLE, || {
                vec![F.rect(11.0, 0.0, 9.0, 9.0), F.rect(11.0, 22.0, 9.0, 9.0), F.rect(0.0, 11.0, 9.0, 9.0), F.rect(22.0, 11.0, 9.0, 9.0)]
            }),
            member("Centre", WHOLE, || vec![F.rect(11.0, 11.0, 9.0, 9.0)]),
        ],
        &[filled(Paper), filled(Mist), filled(Teal), filled(Rust)],
    )
};

pub(super) const COVE_TRANSIT: Recipe = {
    const F: Frame = Frame::new(48.0, 17.0);
    recipe(
        25,
        "embellishments.cove-transit",
        (F, F.compact()),
        &four(F, (0.0, 6.0), (24.0, 0.0), (24.0, 17.0), (48.0, 6.0)),
        "ornament embellishment decoration crescent bowl disk",
        &[
            member("Crescent", WHOLE, || {
                vec![path(
                    true,
                    Flag::On,
                    vec![F.start((7.0, 9.0)), F.arc((24.0, 0.0), (41.0, 9.0), (17.0, 9.0)), F.arc((24.0, 5.0), (7.0, 9.0), (17.0, 9.0))],
                )]
            }),
            member("Disk and ticks", WHOLE, || {
                vec![F.disk((24.0, 13.5), 3.5), F.stroke(&[(0.0, 6.0), (5.0, 6.0)]), F.stroke(&[(43.0, 6.0), (48.0, 6.0)])]
            }),
        ],
        &[filled(Teal), painted(Rust, Black, 1.5)],
    )
};

pub(super) const POLDER_LADDER: Recipe = {
    const F: Frame = Frame::new(80.0, 10.0);
    recipe(
        26,
        "embellishments.polder-ladder",
        (F, F.divider()),
        &four(F, (0.0, 10.0), (46.0, 0.0), (34.0, 10.0), (80.0, 0.0)),
        "ornament embellishment decoration divider ladder rail strut",
        &[
            member("Rules", WHOLE, || vec![F.stroke(&[(0.0, 10.0), (68.0, 10.0)]), F.stroke(&[(12.0, 0.0), (80.0, 0.0)])]),
            member("Struts", WHOLE, || [27.0, 40.0, 53.0].into_iter().map(|x| F.stroke(&[(x, 0.0), (x, 10.0)])).collect()),
        ],
        &[stroked(Black, 2.0), stroked(Teal, 2.0)],
    )
};

pub(super) const FLINT_SUTURE: Recipe = {
    const F: Frame = Frame::new(39.0, 20.0);
    recipe(
        27,
        "embellishments.flint-suture",
        (F, F.compact()),
        &four(F, (0.0, 10.0), (16.0, 0.0), (23.0, 20.0), (39.0, 10.0)),
        "ornament embellishment decoration triangles stitches suture",
        &[
            member("Gutter and stitches", WHOLE, || {
                let mut marks = vec![F.rect(16.0, 0.0, 7.0, 20.0)];
                marks.extend([5.0, 10.0, 15.0].into_iter().map(|y| F.stroke(&[(16.0, y), (23.0, y)])));
                marks
            }),
            member("Triangles", WHOLE, || {
                vec![F.solid(&[(0.0, 10.0), (16.0, 20.0), (16.0, 0.0)]), F.solid(&[(23.0, 0.0), (23.0, 20.0), (39.0, 10.0)])]
            }),
        ],
        &[painted(Paper, Black, 1.5), filled(Teal)],
    )
};

pub(super) const QUILL_COMMA: Recipe = {
    const F: Frame = Frame::new(21.0, 37.0);
    recipe(
        28,
        "embellishments.quill-comma",
        (F, F.compact()),
        &four(F, (0.0, 25.3361), (7.069366, 0.0), (12.4399, 37.0), (21.0, 26.8557)),
        "ornament embellishment decoration comma punctuation dot curve",
        &[
            member("Wedge", WHOLE, || {
                vec![path(
                    true,
                    Flag::On,
                    vec![
                        F.start((7.069366, 7.0)),
                        F.cubic((33.472476, 23.601118), (16.750507, 48.065925), (2.668848, 31.464806)),
                        F.cubic((-8.772499, 14.863688), (21.151025, 27.969834), (7.069366, 7.0)),
                    ],
                )]
            }),
            member("Dot", WHOLE, || vec![F.disk((7.069366, 2.0), 2.0)]),
        ],
        &[filled(Teal), filled(Black)],
    )
};

pub(super) const PEBBLE_SILL: Recipe = {
    const F: Frame = Frame::new(42.0, 19.0);
    recipe(
        29,
        "embellishments.pebble-sill",
        (F, F.compact()),
        &four(F, (0.0, 2.0), (21.0, 0.0), (21.0, 19.0), (42.0, 2.0)),
        "ornament embellishment decoration plinth base stones disks",
        &[
            member("Plinth", WHOLE, || {
                vec![F.rect(0.0, 0.0, 42.0, 4.0), F.rect(6.0, 4.0, 30.0, 3.0), F.rect(6.0, 7.0, 8.0, 2.0), F.rect(28.0, 7.0, 8.0, 2.0)]
            }),
            member("Pebbles", WHOLE, || vec![F.disk((10.0, 12.5), 3.5), F.disk((32.0, 12.5), 3.5)]),
            member("Centre", WHOLE, || vec![F.disk((21.0, 13.0), 6.0)]),
        ],
        &[filled(Black), filled(Mist), filled(Teal)],
    )
};

pub(super) const REED_SHUTTLE: Recipe = {
    const F: Frame = Frame::new(68.0, 28.0);
    recipe(
        30,
        "embellishments.reed-shuttle",
        (F, F.divider()),
        &four(F, (0.0, 4.0), (34.0, 0.0), (34.0, 28.0), (68.0, 24.0)),
        "ornament embellishment decoration divider rhombi diamonds shuttle",
        &[
            member("Reeds", WHOLE, || vec![F.diamond(34.0, 4.0, 68.0, 8.0), F.diamond(34.0, 24.0, 68.0, 8.0)]),
            member("Shuttle", WHOLE, || vec![F.diamond(34.0, 14.0, 26.0, 12.0)]),
        ],
        &[filled(Teal), filled(Rust)],
    )
};

// Each drop rises to a cusp above a rounded bowl. All four handles of its two cubics scale with the selection.
fn drop_outline(f: Frame, x: f64, y: f64, w: f64, h: f64, fill: bool) -> OwnedPath {
    let top = (x + w / 2.0, y + h);
    let bottom = (x + w / 2.0, y);
    path(
        fill,
        if fill { Flag::On } else { Flag::Off },
        vec![
            f.start(top),
            f.cubic((x + w * 0.34, y + h * 0.69), (x - w * 0.540281, y), bottom),
            f.cubic((x + w * 1.540281, y), (x + w * 0.66, y + h * 0.69), top),
        ],
    )
}
