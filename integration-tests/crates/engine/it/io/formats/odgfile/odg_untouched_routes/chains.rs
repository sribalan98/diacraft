use super::*;

/// One edit, undo, redo or page resize, or "save", chosen from the chain's table.
pub(super) fn random_step(s: &mut Session, rng: &mut Rng) -> String {
    let moves_t = [(-0.7905, -0.6382), (0.7905, 0.6382), (2.0, 0.0), (-0.3, 0.2), (0.0, -1.0)];
    let moves_u = [(-0.2, 0.0), (0.2, 0.0), (0.0, -0.1), (0.3, 0.1)];
    let moves_s = [(0.3, 0.1), (-0.2, 0.0)];
    let sizes_t = [(1.8993, 0.4932), (1.0, 0.3), (2.5, 0.6)];
    let paths = [(2, 2.3), (1, 3.0), (2, 1.5), (1, 2.0)];
    let id = |s: &Session, name: &str| id_of(s.document().unwrap(), 0, name);
    // The edits that give K2 a hop and take it away weigh more than the rest: the composed session, a move of U, undo. **Step 11 is the page's
    // size** (a page that grows, one that shrinks, one that is wider or narrower): the corners the index keeps for a route a save kept are in the page as that save
    // left it, and a save that changes the page's height changes the frame they are in.
    let table = [0, 0, 0, 1, 1, 2, 3, 3, 4, 5, 6, 6, 6, 7, 8, 9, 10, 11, 11];
    match table[rng.next(table.len())] {
        11 => {
            let (width, height) = (page_cell(s, "PageWidth"), page_cell(s, "PageHeight"));
            // The shapes sit in the top 4.7 inches of the page: a shorter page is kept above 7.
            let (w, h) = match rng.next(4) {
                0 => (width, height + [0.5, 2.0][rng.next(2)]),
                1 => (width, (height - [0.5, 1.5][rng.next(2)]).max(7.0)),
                2 => (width, [14.0, 9.0][rng.next(2)]),
                _ => ([6.0, 8.27, 9.5][rng.next(3)], height),
            };
            // (A size the page has is no step, and a refusal leaves the page as it was: the chain goes on.)
            let _ = s.execute("page.size", &json!({ "width": w, "height": h }));
            format!("page.size {w} {h}")
        }
        10 => {
            let t = id(s, "T");
            let _ = s.execute("shape.move", &json!({ "ids": [t], "dx": -0.7905, "dy": -0.6382 }));
            "move T the composed session's way".to_owned()
        }
        0 => {
            let (dx, dy) = moves_t[rng.next(moves_t.len())];
            let t = id(s, "T");
            let _ = s.execute("shape.move", &json!({ "ids": [t], "dx": dx, "dy": dy }));
            format!("move T {dx} {dy}")
        }
        1 => {
            let (dx, dy) = moves_u[rng.next(moves_u.len())];
            let u = id(s, "U");
            let _ = s.execute("shape.move", &json!({ "ids": [u], "dx": dx, "dy": dy }));
            format!("move U {dx} {dy}")
        }
        2 => {
            let (dx, dy) = moves_s[rng.next(moves_s.len())];
            let sh = id(s, "S");
            let _ = s.execute("shape.move", &json!({ "ids": [sh], "dx": dx, "dy": dy }));
            format!("move S {dx} {dy}")
        }
        3 => {
            let (w, h) = sizes_t[rng.next(sizes_t.len())];
            let t = id(s, "T");
            let _ = s.execute("shape.size", &json!({ "ids": [t], "width": w, "height": h }));
            format!("size T {w} {h}")
        }
        4 => {
            let (leg, to) = paths[rng.next(paths.len())];
            let k2 = id(s, "K2");
            let _ = s.execute("connector.edit_path", &json!({ "id": k2, "leg": leg, "to": to }));
            format!("edit path {leg} {to}")
        }
        5 => {
            let k2 = id(s, "K2");
            let _ = s.execute("connector.reset", &json!({ "ids": [k2] }));
            "reset K2".to_owned()
        }
        6 => {
            let _ = s.execute("edit.undo", &json!({}));
            "undo".to_owned()
        }
        7 => {
            let _ = s.execute("edit.redo", &json!({}));
            "redo".to_owned()
        }
        _ => "save".to_owned(),
    }
}
