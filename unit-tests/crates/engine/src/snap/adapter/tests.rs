//! The order the kinds of target win in: `rank_of`, and the priorities and reaches the kind table gives each kind. A strength is a reach and never a rank.

use super::*;

/// A kind of the table, the place in the rank it stands in and the strength that is its reach.
type Row = (cs::Kind, u8, fn(&Strength) -> u16);

/// The strengths of the tests: the starting ones with some moved.
fn moved(change: impl FnOnce(&mut Strength)) -> Strength {
    let mut strength = Strength::default();
    change(&mut strength);
    strength
}

/// A kind table's rules for a query that asks for every kind, at the strengths `strength`.
fn table_of(strength: Strength) -> cs::KindTable {
    let on = Kinds { connection_points: true, handles: true, vertices: true, outline: true, crossings: true };
    Rules {
        strength,
        kinds: on,
        lines_up: true,
        spacing: true,
        size: true,
        angle: true,
        step: true,
        guides: true,
        guide_points: false,
        margins: true,
        grid: true,
        ruler: true,
    }
    .table()
}

/// Every kind of the table.
fn kinds() -> [Row; 14] {
    [
        (cs::Kind::Point(0), PRIORITY_CONNECTION_POINT, |s| s.points),
        (cs::Kind::Vertex, PRIORITY_VERTEX, |s| s.points),
        (cs::Kind::Corner, PRIORITY_HANDLE, |s| s.points),
        (cs::Kind::SideMiddle, PRIORITY_HANDLE, |s| s.points),
        (cs::Kind::Intersection, PRIORITY_INTERSECTION, |s| s.geometry),
        (cs::Kind::Guide, PRIORITY_GUIDE, |s| s.guides),
        (cs::Kind::Nearest, PRIORITY_OUTLINE, |s| s.geometry),
        (cs::Kind::Edge, PRIORITY_ALIGNMENT, |s| s.extensions),
        (cs::Kind::Centre, PRIORITY_ALIGNMENT, |s| s.extensions),
        (cs::Kind::Layout, PRIORITY_ALIGNMENT, |s| s.extensions),
        (cs::Kind::Spacing, PRIORITY_ALIGNMENT, |s| s.extensions),
        (cs::Kind::Size, PRIORITY_ALIGNMENT, |s| s.extensions),
        (cs::Kind::Grid, PRIORITY_GRID, |s| s.grid),
        (cs::Kind::Ruler, PRIORITY_RULER, |s| s.ruler),
    ]
}

#[test]
fn the_kinds_of_one_place_have_one_rank_and_an_extension_line_ranks_as_an_alignment_line() {
    assert_eq!(rank_of(Target::Extension), rank_of(Target::Alignment));
    assert_eq!(rank_of(Target::PageMargin), rank_of(Target::Alignment));
    assert_eq!(rank_of(Target::Spacing), rank_of(Target::Size));
    assert_eq!(rank_of(Target::ExtensionPoint), rank_of(Target::Vertex));
    assert_eq!(rank_of(Target::Alignment), PRIORITY_ALIGNMENT);
}

#[test]
fn the_kind_table_gives_each_kind_the_number_of_its_place_whatever_the_strengths_are() {
    let strengths = [
        Strength::default(),
        moved(|s| (s.guides, s.points) = (40, 3)),
        moved(|s| s.extensions = 0),
        moved(|s| (s.grid, s.ruler, s.geometry) = (999, 999, 16)),
        moved(|s| (s.guides, s.points, s.geometry, s.extensions, s.grid, s.ruler) = (0, 0, 0, 0, 0, 0)),
    ];
    for strength in strengths {
        let table = table_of(strength);
        for (kind, place, _) in kinds() {
            assert_eq!(table.rule(kind).priority, place, "{kind:?} at {strength:?}");
        }
    }
    // A turn's kinds keep their places too: no page gives a turn a strength.
    let table = table_of(moved(|s| s.extensions = 40));
    assert_eq!((table.rule(cs::Kind::Angle).priority, table.rule(cs::Kind::AngleStep).priority), (PRIORITY_ALIGNMENT, PRIORITY_GRID));
}

#[test]
fn the_kind_table_gives_each_kind_its_own_strength_as_its_reach_and_nothing_else() {
    let strength = Strength { ruler: 1, grid: 2, guides: 3, points: 4, geometry: 5, extensions: 6 };
    let table = table_of(strength);
    for (kind, _, of) in kinds() {
        let want = f64::from(of(&strength));
        assert!(matches!(table.rule(kind).reach, cs::Reach::Screen(px) if (px - want).abs() < 1e-9), "{kind:?}: {:?}", table.rule(kind).reach);
    }
}
