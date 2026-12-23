//! Kani harness of the choice between a connector's saved bend and the route the drawing shows (`frame_shows::replace_stale_bend`).

// Model the decoded MoveTo and three LineTo rows. Only the endpoints enter the reader's decision.
#[kani::proof]
#[kani::unwind(9)]
fn reconcile_bend_selects_whole_routes() {
    let stale: bool = kani::any();
    let old_on_axis: bool = kani::any();
    let public_on_chord: bool = kani::any();
    let saved_valid: bool = kani::any();
    let public_valid: bool = kani::any();
    let near: bool = kani::any();
    let rounded = if near { 1.0 / 4096.0 } else { 0.0 };
    let x = if public_on_chord { 4.0 + rounded } else { 3.0 };
    let move_to = (0.0, 0.0);
    let old_end = (if stale { 5.0 } else { x + rounded }, if old_on_axis { 0.0 } else { 1.0 });
    let new_end = (x, 0.0);
    let manual_x = f64::from(kani::any::<u8>()) / 256.0;
    let saved_rows = [move_to, (manual_x, 1.0), (manual_x, 2.0), old_end];
    let public_rows = [move_to, (2.0, 3.0), (2.0, 4.0), new_end];
    let (mut saved, mut public) = (saved_rows, public_rows);
    let mut borrowed = false;
    let replaced = super::frame_shows::replace_stale_bend(4.0, saved_valid.then_some(old_end), public_valid.then_some(new_end), || {
        borrowed = true;
        (&mut saved, &mut public)
    });
    let replace = saved_valid && public_valid && stale && old_on_axis && public_on_chord;
    assert_eq!(replaced, replace);
    assert_eq!(borrowed, replace);
    assert_eq!(saved, if replace { public_rows } else { saved_rows });
    assert_eq!(public, if replace { saved_rows } else { public_rows });
    kani::cover!(replace, "a stale bend accepts the current route");
    // `&` and not `&&`: a short-circuit chain is compiled into one cover for each way out, and those with a constant false are never satisfied.
    kani::cover!(saved_valid & public_valid & !stale & old_on_axis & public_on_chord & !near, "a matching bend keeps its manual waypoint");
    kani::cover!(saved_valid & public_valid & stale & old_on_axis & !public_on_chord, "an off-chord public end cannot replace a stale bend");
}
