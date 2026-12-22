use super::super::{parse, runs_report};
use super::*;

/// A bundled stencil is listed as built in and its masters are a file's: each is dropped by the stencil's id, and its outline is read from a session that opened it by
/// its id. A master that stands for a group a rule builds is drawn from its own figure, as a report master is.
#[test]
fn a_bundled_stencil_is_dropped_by_its_id_and_a_built_master_is_not_run_for_its_tile() {
    let mut session = Session::new();
    session.execute("stencil.open", &json!({"id": "residential-electrical-clipart"})).unwrap();
    let stencils = parse(&session.execute("stencil.list", &json!({})).unwrap());
    let held = stencils.iter().find(|s| s.id == "residential-electrical-clipart").unwrap();
    assert!(held.builtin && !held.folders.is_empty(), "it stands in its folder of More Shapes");
    assert!(!held.masters.is_empty() && held.masters.iter().all(|m| m.stencil.as_deref() == Some("residential-electrical-clipart")));
    // Both outlines are read from one session, which stays as it was between them.
    let mut scratch = Scratch::open_bundled("residential-electrical-clipart", &session).unwrap();
    for master in &held.masters {
        assert!(scratch.figure(master).is_some(), "{}", master.name);
    }
    assert_eq!(scratch.session.document().unwrap().pages.iter().next().unwrap().shapes.len(), 0);
    assert!(Scratch::open_bundled("no-such", &session).is_none());

    let built = parse(
        &json!({"stencils": [{"id": "g", "name": "G", "builtin": true, "masters": [{"id": "rectangle", "name": "Key", "built": "planting-key"}]}]}),
    );
    assert!(runs_report(&built[0].masters[0]), "its drop places no shape of its own");
}
