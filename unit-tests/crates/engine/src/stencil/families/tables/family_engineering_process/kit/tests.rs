use super::*;

/// Reads the whole figure, saying the first fault: the family's tests hold every master's figure to it.
pub(in crate::stencil) fn strict(text: &str) -> Result<Vec<Path>, String> {
    let parts = expanded(text, 1.0);
    if parts.len() > MAX_PATHS || text.split(';').filter(|p| !p.trim().is_empty()).count() > MAX_PATHS {
        return Err(format!("{} paths", parts.len()));
    }
    let read: Result<Vec<Path>, String> = parts.iter().map(|p| read(p).map_err(|why| format!("{p:?}: {why}"))).collect();
    read.map(merged)
}

#[test]
fn the_words_make_paths_and_a_fault_ends_only_its_path() {
    let ok = strict("R 0 0 1 1; ~C .5 .5 .25; M 0 .5 L 1 .5; {User.A=1}G 0 0 1 0 .5 1; M 0 0 A 1 0 .5 .5 Z; O .5 .5 .5 .25; E .5 .5 .5").unwrap();
    // The ring and the line share one stroked section; the filled paths keep theirs.
    assert_eq!(ok.len(), 6);
    assert!(ok[0].fill && ok[0].stroke);
    assert!(!ok[1].fill, "~ strokes only, and an open path is not filled");
    assert_eq!(ok[2].hidden.as_deref(), Some("User.A=1"));
    assert!(ok[3].fill, "Z closes");
    // A solid disc and a solid triangle are four stroked paths each, under their condition.
    let solid = strict("D .5 .5 .1; {User.B=1}S 0 0 1 0 .5 1").unwrap();
    assert_eq!(solid.len(), 2, "the runs of each condition share a section");
    assert!(solid.iter().all(|p| !p.fill));
    assert_eq!(cells_read("{User.A=1}M 0 0 L 1 1; {OR(User.B_2=0,User.A=2)}R 0 0 1 1"), ["A", "B_2"]);
    assert_eq!(solid[1].hidden.as_deref(), Some("User.B=1"));
    assert_eq!(solid[1].segs.iter().filter(|s| matches!(s, Seg::Move(..))).count(), 4, "four nested triangles");
    for bad in ["Q 1 2", "M 0", "R 0 0 1", "G 0 0 1", "{x M 0 0", "L 1 1", "R 0 0 1 1 L 2 2", "M nan 0"] {
        assert!(strict(bad).is_err(), "{bad}");
    }
    // The lenient reader keeps the good paths and drops the bad one.
    assert_eq!(paths("R 0 0 1 1; Q; M 0 0 L 1 1", 1.0).len(), 2);
    assert!(paths(&"M 0 0 L 1 1;".repeat(100), 1.0).len() <= MAX_PATHS);
    // The stroked runs under one condition share a section; a filled path and a filled circle keep their own.
    let shared = paths("R 0 0 1 1; M 0 0 L 1 1; ~C .5 .5 .2; D .5 .5 .1; {User.A=1}M 0 1 L 1 0; C .5 .5 .1", 2.0);
    assert_eq!(shared.len(), 4, "{shared:?}");
}

/// `^R` gives a figure its box and draws nothing; the lines beside it are drawn all the same.
#[test]
fn a_line_beside_an_invisible_box_is_still_drawn() {
    for figure in ["^R 0 0 1 1; M 0 0 L 1 0", "^R 0 0 1 1; M .2 .75 A .8 .75 .5 .92", "M .15 .5 L .85 .5; ^R 0 0 1 1"] {
        let made = paths(figure, 1.0);
        let runs = made.iter().filter(|p| p.stroke).flat_map(|p| &p.segs).filter(|s| matches!(s, Seg::Move(..))).count();
        assert_eq!(runs, 1, "{figure}: one run is stroked, the line and not the box: {made:?}");
    }
}
