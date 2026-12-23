//! A connector of the file glued to a group the writer writes anew keeps its glue. The Planting Key is such a group when it shows other parts.

use super::*;

/// What is done to the drawing.
type Act = Box<dyn Fn(&mut Session)>;

/// The `ID`s of the members of the shape `id` of the first page.
fn members_of(s: &Session, id: u32) -> Vec<u32> {
    let doc = s.document().unwrap();
    let page = doc.pages.get(0).unwrap();
    let at = doc.find_shape(Owner::Page(page.id), id).unwrap();
    doc.shape(&at).unwrap().children.iter().map(|c| c.id).collect()
}

/// Whether a connector of the first page is glued to the shape `id`.
fn glued_to(s: &Session, id: u32) -> bool {
    s.document().unwrap().pages.get(0).unwrap().connects.iter().any(|c| c.to_sheet == id)
}

/// A connector from a rectangle to the Planting Key, a variety added (which makes every member of the key again), Save, and the file read again: the connector is still glued to the key,
/// in the session that saved the `.odg` and after a reopen, and the key still takes the connector's end along when it is moved.
#[test]
fn a_connector_glued_to_the_planting_key_stays_glued_when_the_key_is_made_again() {
    let mut faults = Vec::new();
    for reopen in [true, false] {
        let what = if reopen { "after a reopen" } else { "in the session that saved it" };
        let Garden { mut s, key, .. } = garden();
        let page = page_id(&s, 0);
        let from = id_in(&run(&mut s, "shape.drop", json!({ "master": "rectangle", "page": page, "x": 9.0, "y": 2.0 })));
        run(&mut s, "connector.add", json!({ "from": { "id": from }, "to": { "id": key }, "page": page }));
        let dir = Dir::new();
        let path = dir.path("garden.odg");
        run(&mut s, "file.save_as", json!({ "path": path }));
        let mut again = if reopen { opened(&path) } else { s };
        let key = one(&again, "planting-key");
        assert!(glued_to(&again, key), "{what}: glued before");
        let before = members_of(&again, key);
        drop_crop(&mut again, "Beet", (7.5, 2.0));
        let key = one(&again, "planting-key");
        assert!(members_of(&again, key).iter().all(|m| !before.contains(m)), "{what}: every member of the key is new");
        run(&mut again, "file.save", json!({}));
        let mut last = opened(&path);
        let read_key = one(&last, "planting-key");
        assert!(
            glued_to(&last, read_key),
            "{what}: the connector is still glued to the key: {:?}",
            last.document().unwrap().pages.get(0).unwrap().connects
        );
        assert_eq!((glued(&last, 0), ends(&last, 0)), (glued(&again, 0), ends(&again, 0)), "{what}: the connector's ends");
        // The glue works: the key moved takes the connector's end along, as in the session.
        move_by(&mut again, 0, key, (-0.5, 0.5));
        move_by(&mut last, 0, read_key, (-0.5, 0.5));
        // A connector read from the `.odg` is placed by the rule of that file and one DiaCraft made in the session by the rule of a glued end, so in the session that saved it the end on
        // the key is at its own place (108.0000 in x, where the file read again has 110.4000): the begin and the height of the end are the same.
        let (read, kept) = (ends(&last, 0), ends(&again, 0));
        if reopen {
            assert_eq!(read, kept, "{what}: the connector's ends after the key moved");
        } else {
            let same = |e: &[[String; 4]]| e.iter().map(|r| [r[0].clone(), r[1].clone(), r[3].clone()]).collect::<Vec<_>>();
            assert_eq!(same(&read), same(&kept), "{what}: the connector's ends after the key moved");
        }
        // A key that a connector is glued to does not keep a frame that is not the box of its members: the file read again of the drawing as it was made has the centred pin,
        // so every cell is compared only where the session was already read from a file.
        if reopen {
            compare(&mut faults, again.document().unwrap(), last.document().unwrap(), what);
        }
    }
    assert_no_faults(&faults);
}

/// The name of the first page, as a hyperlink's sub-address says it.
fn page_name(s: &Session) -> String {
    s.document().unwrap().pages.get(0).unwrap().name.to_string()
}

/// What names the Planting Key besides a connector, each by its `ID`: a comment on it, a container that holds it, a layer it is on, a formula of another shape and a hyperlink of another
/// shape. One line for each, so that a difference names itself.
fn what_names_the_key(s: &mut Session) -> Vec<String> {
    let key = one(s, "planting-key");
    let page = page_id(s, 0);
    let comments = run(s, "comment.list", json!({ "page": page }));
    let on_key = comments["comments"].as_array().unwrap().iter().filter(|c| c["shape"].as_u64() == Some(u64::from(key))).count();
    let held = run(s, "container.info", json!({ "ids": [key], "page": page }))["held_by"].as_array().unwrap().len();
    let layer = cell_of(s.document().unwrap(), 0, key, &CellAddr::direct("LayerMember")).unwrap_or_default();
    let doc = s.document().unwrap();
    let rect = doc
        .pages
        .get(0)
        .unwrap()
        .shapes
        .iter()
        .find(|x| x.sheet.cell("Width").and_then(|c| c.formula.text()).is_some_and(|f| f.starts_with("Sheet.")))
        .map(|x| x.id);
    let formula = rect.and_then(|id| {
        let at = doc.find_shape(Owner::Page(page), id)?;
        doc.shape(&at)?.sheet.cell("Width")?.formula.text().map(str::to_owned)
    });
    let link = rect.map(|id| s.execute("hyperlink.follow", &json!({ "id": id, "page": page })).ok().and_then(|v| v["target_shape"].as_u64()));
    vec![
        format!("comments on the key: {on_key}"),
        format!("containers holding the key: {held}"),
        format!("layer of the key: {layer}"),
        format!("formula names the key: {}", formula.is_some_and(|f| f.contains(&format!("Sheet.{key}!Width")))),
        format!("hyperlink goes to the key: {}", link == Some(Some(u64::from(key)))),
    ]
}

/// A comment, a container, a layer, a formula and a hyperlink that name the Planting Key still name it once a variety has made it again, Save was done and the file read again.
#[test]
fn what_else_names_the_planting_key_follows_it_when_the_key_is_made_again() {
    let mut faults = Vec::new();
    for reopen in [true, false] {
        let what = if reopen { "after a reopen" } else { "in the session that saved it" };
        let Garden { mut s, key, .. } = garden();
        let page = page_id(&s, 0);
        run(&mut s, "comment.add", json!({ "id": key, "text": "Check the dates", "page": page }));
        run(&mut s, "layer.add", json!({ "name": "Notes" }));
        run(&mut s, "layer.assign", json!({ "ids": [key], "layers": ["Notes"], "page": page }));
        let rect = id_in(&run(&mut s, "shape.drop", json!({ "master": "rectangle", "page": page, "x": 9.0, "y": 2.0 })));
        run(&mut s, "sheet.set_cell", json!({ "id": rect, "page": page, "cell": "Width", "formula": format!("Sheet.{key}!Width*0.5") }));
        let sub = format!("{}/Sheet.{key}", page_name(&s));
        run(&mut s, "hyperlink.set", json!({ "id": rect, "page": page, "links": [{ "sub_address": sub }] }));
        run(&mut s, "container.add", json!({ "ids": [key], "heading": "Key" }));
        let made = what_names_the_key(&mut s);
        let dir = Dir::new();
        let path = dir.path("garden.odg");
        run(&mut s, "file.save_as", json!({ "path": path }));
        // What a save of the drawing as it was leaves different from the session (an `Angle` of 0 of a container made in this session), before the key is made again.
        let mut baseline = Vec::new();
        if !reopen {
            compare(&mut baseline, s.document().unwrap(), opened(&path).document().unwrap(), what);
        }
        let mut again = if reopen { opened(&path) } else { s };
        let before = what_names_the_key(&mut again);
        if before != made {
            faults.push(format!("{what}: already after the reopen: {before:?} where the session had {made:?}"));
        }
        drop_crop(&mut again, "Beet", (7.5, 2.0));
        let changed = what_names_the_key(&mut again);
        if changed != made {
            faults.push(format!("{what}: after the key was made again the references say {changed:?}, where the session before said {made:?}"));
        }
        run(&mut again, "file.save", json!({}));
        let mut last = opened(&path);
        let read = what_names_the_key(&mut last);
        if read != changed {
            faults.push(format!("{what}: the file read again says {read:?}, the session {changed:?}"));
        }
        let mut after = Vec::new();
        compare(&mut after, again.document().unwrap(), last.document().unwrap(), what);
        faults.extend(after.into_iter().filter(|fault| !baseline.contains(fault)));
    }
    assert_no_faults(&faults);
}

/// Each connect of the first page: the end, the shape it is glued to by its place among the page's top-level shapes, and the part.
fn glue_of(s: &Session) -> Vec<(Option<String>, Option<usize>, Option<u32>)> {
    let page = s.document().unwrap().pages.get(0).unwrap();
    let mut out: Vec<_> = page
        .connects
        .iter()
        .map(|c| (c.from_cell.as_deref().map(str::to_owned), page.shapes.iter().position(|x| x.id == c.to_sheet), c.to_part))
        .collect();
    out.sort();
    out
}

/// A connector of the file glued to connection points of two positions, which draw figures of their own, then a change of family and then Change Shape, each saved and read again: both
/// ends stay glued to the same points, in the session that saved the `.odg` and after a reopen.
#[test]
fn a_connector_glued_to_positions_keeps_its_glue_through_a_family_change_and_change_shape() {
    for reopen in [true, false] {
        let mut s = pinned();
        run(&mut s, "file.new", json!({}));
        two_positions(&mut s);
        let ids: Vec<u32> = s.document().unwrap().pages.get(0).unwrap().shapes.iter().map(|x| x.id).collect();
        run(&mut s, "connector.add", json!({ "from": { "id": ids[0] }, "to": { "id": ids[1] } }));
        let dir = Dir::new();
        let path = dir.path("chart.odg");
        run(&mut s, "file.save_as", json!({ "path": path }));
        let mut again = if reopen { opened(&path) } else { s };
        let what = if reopen { "after a reopen" } else { "in the session that saved it" };
        assert_eq!(glue_of(&again).len(), 2, "{what}: both ends are glued");
        let glued_before = glue_of(&again);
        let first = again.document().unwrap().pages.get(0).unwrap().shapes.get(0).unwrap().id;
        let acts: [(&str, Act); 2] = [
            (
                "a family change",
                Box::new(|s: &mut Session| {
                    run(s, "orgchart.change_family", json!({ "family": "shaded", "layout": false }));
                }),
            ),
            (
                "Change Shape",
                Box::new(move |s: &mut Session| {
                    let page = page_id(s, 0);
                    run(s, "shape.change", json!({ "ids": [first], "master": "manager", "page": page }));
                }),
            ),
        ];
        for (act_name, act) in acts {
            let what = format!("{act_name} {what}");
            act(&mut again);
            run(&mut again, "file.save", json!({}));
            let read = opened(&path);
            assert_eq!(glue_of(&read), glue_of(&again), "{what}");
            assert_eq!(glue_of(&read), glued_before, "{what}: the same points as before");
            assert_eq!(ends(&read, 0), ends(&again, 0), "{what}: the connector's ends");
        }
    }
}
