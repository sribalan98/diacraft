use super::super::super::tiles::*;
use super::*;

/// A tile named longer than a name may be is not taken: its name is not copied for as long as the save runs.
#[test]
fn a_tile_whose_name_is_past_the_cap_is_not_taken() {
    let png: Arc<[u8]> = Arc::from(&b"\x89PNG"[..]);
    let at = "n".repeat(diacraft_doc::MAX_NAME_BYTES);
    let past = format!("{at}n");
    let tile = |name: &str| PatternTile { name: name.to_owned(), png: Arc::clone(&png), repeat: TileRepeat::Repeat, width: 0.5, height: 0.5 };
    let _held = in_force(&[tile(&at), tile(&past)]);
    assert!(find(&at).is_some(), "at the cap");
    assert!(find(&past).is_none(), "past it: the fill is carried, as past the count of tiles");
}

#[test]
fn tiles_are_found_by_name_while_in_force_and_gone_after() {
    let png: Arc<[u8]> = Arc::from(&b"\x89PNG"[..]);
    let tile = PatternTile { name: "Gx1".to_owned(), png: Arc::clone(&png), repeat: TileRepeat::Centre, width: 0.5, height: 0.25 };
    {
        let _held = in_force(&[tile.clone(), PatternTile { width: f64::NAN, name: "Bad".to_owned(), ..tile.clone() }]);
        let found = find("Gx1").unwrap();
        assert_eq!((found.width, found.height, found.repeat), (500, 250, TileRepeat::Centre));
        assert_eq!(picture(found.hash).as_deref(), Some(&*png));
        assert!(find("Bad").is_none(), "a tile with no size is not taken");
        assert!(picture_name(found.hash).starts_with("Pictures/DiaCraft_tile_"));
    }
    assert!(find("Gx1").is_none());
}

/// The engine gives each fill pattern master's tile under two names, its `NameU` and its `UniqueID` (`pattern_tiles` in the engine's `.odg` save), for at most 256 masters, the
/// cap it says the writer takes. The cap counts pictures, not names: every one of 200 masters keeps its tile under both names.
#[test]
fn a_master_given_under_two_names_counts_once_toward_the_most_tiles() {
    let masters = 200usize;
    let mut given = Vec::new();
    for m in 0..masters {
        let png: Arc<[u8]> = Arc::from(format!("\u{89}PNG {m}").into_bytes());
        for name in [format!("Pattern {m}"), format!("{{U-{m}}}")] {
            given.push(PatternTile { name, png: Arc::clone(&png), repeat: TileRepeat::Repeat, width: 0.5, height: 0.5 });
        }
    }
    let _held = in_force(&given);
    let lost: Vec<usize> = (0..masters).filter(|m| find(&format!("Pattern {m}")).is_none() || find(&format!("{{U-{m}}}")).is_none()).collect();
    assert!(lost.is_empty(), "{} of {masters} masters have no tile, the first {:?}", lost.len(), lost.first());
}
