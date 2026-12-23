//! Unit tests of the layout settings: the codes of `PlaceStyle`, the choice of a style by name.

use std::collections::BTreeSet;

use diacraft_layout::{Align, Direction, Side, Style};

use super::{alignment_name, choose, direction_name, kind_name, place_code, style_of_code};

/// The chart of three positions for the commands of the connector, relayout and org chart groups, whose second link is on a locked layer: `head` and its reports `report` (linked by
/// `linked`) and `other` (linked by `held`, on the locked layer).
struct Locked {
    head: u64,
    report: u64,
    other: u64,
    linked: u64,
    held: u64,
}

#[test]
fn every_place_style_code_is_the_style_it_stands_for_and_back() {
    // The table: 1 top to bottom, 2 left to right, 3 radial, 4 bottom to top, 5 right to left, 6 circular, 7 to 14 compact trees, 16 to 27 hierarchies. Catches a table that
    // is off by one, and two styles with one code.
    let mut seen = std::collections::HashSet::new();
    for code in (1..=14).chain(16..=27) {
        let style = style_of_code(code);
        assert_eq!(place_code(style), code, "{code}: {style:?}");
        assert!(seen.insert(code));
    }
    assert_eq!(style_of_code(1), Style::Flowchart(Direction::TopToBottom));
    assert_eq!(style_of_code(2), Style::Flowchart(Direction::LeftToRight));
    assert_eq!(style_of_code(4), Style::Flowchart(Direction::BottomToTop));
    assert_eq!(style_of_code(5), Style::Flowchart(Direction::RightToLeft));
    assert_eq!(style_of_code(3), Style::Radial);
    assert_eq!(style_of_code(6), Style::Circular);
    assert_eq!(style_of_code(7), Style::CompactTree { run: Side::Down, level: Side::Right });
    assert_eq!(style_of_code(14), Style::CompactTree { run: Side::Down, level: Side::Left });
    assert_eq!(style_of_code(16), Style::Hierarchy(Direction::TopToBottom, Align::Start));
    assert_eq!(style_of_code(18), Style::Hierarchy(Direction::TopToBottom, Align::End));
    assert_eq!(style_of_code(19), Style::Hierarchy(Direction::BottomToTop, Align::Start));
    assert_eq!(style_of_code(24), Style::Hierarchy(Direction::LeftToRight, Align::End));
    assert_eq!(style_of_code(27), Style::Hierarchy(Direction::RightToLeft, Align::End));
}

#[test]
fn a_code_that_is_no_style_is_a_flowchart_down_the_page() {
    // 0 is the page's default, 15 is the parent's (a shape's cell), and nothing is past 27.
    for code in [0, 15, 28, 100, 255] {
        assert_eq!(style_of_code(code), Style::Flowchart(Direction::TopToBottom), "{code}");
    }
}

#[test]
fn a_style_is_chosen_by_name_and_the_page_fills_in_what_the_call_leaves_out() {
    let page = Style::Hierarchy(Direction::LeftToRight, Align::End);
    // Nothing given: the page's own. Only a direction: the page's kind and alignment. Another kind: that kind's first choices, not the page's direction.
    assert_eq!(choose(None, None, None, page), Ok(page));
    assert_eq!(choose(None, Some("top_to_bottom"), None, page), Ok(Style::Hierarchy(Direction::TopToBottom, Align::End)));
    assert_eq!(choose(Some("flowchart"), None, None, page), Ok(Style::Flowchart(Direction::TopToBottom)));
    assert_eq!(choose(Some("hierarchy"), None, Some("middle"), page), Ok(Style::Hierarchy(Direction::LeftToRight, Align::Center)));
    assert_eq!(choose(Some("compact_tree"), None, None, page), Ok(Style::CompactTree { run: Side::Down, level: Side::Right }));
    assert_eq!(choose(Some("compact_tree"), Some("up_left"), None, page), Ok(Style::CompactTree { run: Side::Up, level: Side::Left }));
    assert_eq!(choose(Some("radial"), None, None, page), Ok(Style::Radial));
    assert_eq!(choose(Some("circular"), None, None, page), Ok(Style::Circular));
}

#[test]
fn a_name_that_is_not_a_choice_and_a_choice_a_kind_has_none_of_are_refused_in_words() {
    let page = Style::Radial;
    for (kind, direction, alignment, words) in [
        (Some("tree"), None, None, "`style` \"tree\" is not one of"),
        (Some("flowchart"), Some("sideways"), None, "`direction` \"sideways\""),
        (Some("compact_tree"), Some("top_to_bottom"), None, "`direction` of a compact tree"),
        (Some("radial"), Some("top_to_bottom"), None, "a radial layout has none"),
        (Some("flowchart"), None, Some("start"), "`alignment` is for a hierarchy"),
        (Some("hierarchy"), None, Some("sideways"), "`alignment` \"sideways\""),
    ] {
        let err = choose(kind, direction, alignment, page).unwrap_err();
        assert!(err.contains(words), "{kind:?} {direction:?} {alignment:?}: {err}");
    }
}

#[test]
fn the_names_a_command_answers_with_are_the_names_it_takes() {
    for code in (1..=14).chain(16..=27) {
        let style = style_of_code(code);
        let direction = direction_name(style);
        assert_eq!(choose(Some(kind_name(style)), direction.as_deref(), alignment_name(style), Style::Radial), Ok(style), "{code}");
    }
}

/// A new drawing with the commands `steps` run on it.
fn session_with(steps: &[(&str, serde_json::Value)]) -> crate::Session {
    let mut s = crate::Session::new();
    for (command, params) in std::iter::once(&("file.new", serde_json::json!({}))).chain(steps) {
        s.execute(command, params).unwrap_or_else(|e| panic!("{command} {params}: {e}"));
    }
    s
}

/// The kinds of the rows that shape `id` of page 1 draws, one list for each of its sections.
fn drawn_rows(s: &crate::Session, id: u32) -> Vec<Vec<String>> {
    let reader = crate::draw::read::Reader::new(s.document().unwrap());
    let sheet = diacraft_doc::SheetRef::Shape(reader.find(1, id).unwrap());
    (0..8)
        .filter_map(|ix| reader.resolver().effective_rows(&sheet, &diacraft_doc::SectionKey::new("Geometry", Some(ix))))
        .map(|rows| rows.iter().map(|row| row.row_type.as_deref().unwrap_or_default().to_owned()).collect())
        .collect()
}

/// A callout of a stencil and a line drawn by hand are no connectors. A command on the page lays no route over them, glued or not.
#[test]
fn a_page_command_leaves_the_drawing_of_a_glued_line_that_is_no_connector() {
    use serde_json::json;
    let callout = ("shape.drop", json!({"stencil": "annotations", "master": "annotations.oval-callout", "page": 1, "x": 4, "y": 8}));
    let by_hand = ("shape.draw", json!({"page": 1, "tool": "freeform", "points": [[3, 7], [4, 8], [5, 7], [6, 8]]}));
    let mut lost = Vec::new();
    for (what, line) in [("callout", callout), ("line drawn by hand", by_hand)] {
        for (command, params) in [
            ("page.relayout", json!({})),
            ("page.set_routing", json!({"style": "straight"})),
            ("shape.rotate_diagram", json!({"how": "rotate_right"})),
        ] {
            let mut s = session_with(&[
                ("shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[1, 1], [2, 2]]})),
                ("shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[5, 4], [6, 5]]})),
                ("connector.add", json!({"from": {"id": 1}, "to": {"id": 2}})),
                line.clone(),
                ("connector.reconnect", json!({"id": 4, "end": "begin", "target": {"id": 1, "point": 2}})),
                ("connector.reconnect", json!({"id": 4, "end": "end", "target": {"id": 2, "point": 3}})),
            ]);
            let before = drawn_rows(&s, 4);
            assert!(before.iter().flatten().any(|kind| !matches!(kind.as_str(), "MoveTo" | "LineTo")), "the {what} draws a curve: {before:?}");
            s.execute(command, &params).unwrap();
            let after = drawn_rows(&s, 4);
            if after != before {
                lost.push(format!("{command} on the {what}: {before:?} became {after:?}"));
            }
        }
    }
    assert!(lost.is_empty(), "{lost:#?}");
}

/// The built-in figures of one dimension that keep a reroute off them: `ShapeRouteStyle` 16 and no route of DiaCraft's.
fn fixed_figures() -> Vec<&'static crate::stencil::MasterSpec> {
    let blank = diacraft_doc::Document::new_blank();
    let keeps_off = |spec: &&'static crate::stencil::MasterSpec| {
        let mut doc = blank.clone();
        let Ok(made) = crate::draw::drop_shape(&mut doc, 1, spec, 4.0, 5.0) else { return false };
        let reader = crate::draw::read::Reader::new(&doc);
        reader.find(1, made.id).is_some_and(|at| {
            let sheet = diacraft_doc::SheetRef::Shape(at);
            reader.is_one_d(&sheet) && !reader.is_routed(&sheet) && (reader.number(&sheet, "ShapeRouteStyle") - 16.0).abs() < 0.5
        })
    };
    crate::stencil::all_masters().filter(keeps_off).collect()
}

/// The names of the cells shape `id` of page 1 holds of its own.
fn own_cells(doc: &diacraft_doc::Document, id: u32) -> BTreeSet<String> {
    let at = crate::draw::read::Reader::new(doc).find(1, id).unwrap();
    doc.shape(&at).unwrap().sheet.cells.keys().map(|name| name.as_str().to_owned()).collect()
}

/// What shape `id` of page 1 says in the cells `names` and draws: each of them and each cell of the rows it draws, as the formula where it has one, else the value.
fn holds(doc: &diacraft_doc::Document, id: u32, names: &BTreeSet<String>) -> Vec<String> {
    let reader = crate::draw::read::Reader::new(doc);
    let at = reader.find(1, id).unwrap();
    let said = |cell: Option<&diacraft_doc::Cell>| {
        cell.map(|cell| match cell.formula.text() {
            Some(formula) => formula.to_owned(),
            None => cell.value.as_ref().map(|value| value.text().to_string()).unwrap_or_default(),
        })
    };
    let sheet = diacraft_doc::SheetRef::Shape(at.clone());
    let resolver = reader.resolver();
    let mut out: Vec<String> = names
        .iter()
        .map(|name| {
            let found = resolver.resolve(&sheet, &diacraft_doc::CellAddr::direct(name.as_str()));
            format!("{name} {:?}", said(found.and_then(|found| found.formula.cell)))
        })
        .collect();
    for ix in 0..8 {
        for row in resolver.effective_rows(&sheet, &diacraft_doc::SectionKey::new("Geometry", Some(ix))).unwrap_or_default() {
            let cells: Vec<String> = row.cells.iter().map(|(name, found)| format!("{} {:?}", name.as_str(), said(found.formula.cell))).collect();
            out.push(format!("Geometry {ix} {:?} {:?} {cells:?}", row.key, row.row_type));
        }
    }
    out
}

/// Every built-in figure that keeps a reroute off it, glued at both ends, is left as it is by a command on the page.
#[test]
fn a_page_command_leaves_every_glued_figure_that_is_not_routed_as_it_is() {
    use serde_json::json;
    let (mut checked, mut lost) = (0, Vec::new());
    for spec in fixed_figures() {
        let mut s = session_with(&[
            ("shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[1, 1], [2, 2]]})),
            ("shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[5, 4], [6, 5]]})),
            ("connector.add", json!({"from": {"id": 1}, "to": {"id": 2}})),
        ]);
        // A figure that stands only on another shape (an expanded timeline zooms into a timeline) is not dropped on this page.
        let Ok(made) = s.execute("shape.drop", &json!({"master": spec.id, "page": 1, "x": 4, "y": 8})) else { continue };
        let id = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
        let glued = [("begin", 1, 2), ("end", 2, 3)]
            .into_iter()
            .all(|(end, to, point)| s.execute("connector.reconnect", &json!({"id": id, "end": end, "target": {"id": to, "point": point}})).is_ok());
        if !glued {
            continue;
        }
        checked += 1;
        let was = s.document().unwrap().clone();
        for (command, params) in [
            ("page.relayout", json!({})),
            ("shape.rotate_diagram", json!({"how": "rotate_right"})),
            ("page.set_routing", json!({"style": "straight"})),
        ] {
            s.execute(command, &params).unwrap_or_else(|e| panic!("{command} with {}: {e}", spec.id));
            // A cell that became the shape's own counts by what the shape said there before: a value worked out again under the master's formula is no change.
            let now = s.document().unwrap();
            let names = own_cells(&was, id).union(&own_cells(now, id)).cloned().collect();
            let (before, after) = (holds(&was, id, &names), holds(now, id, &names));
            if after != before {
                let changed: Vec<&String> = after.iter().filter(|line| !before.contains(line)).collect();
                lost.push(format!("{command} on {}: {changed:?}", spec.id));
                break;
            }
        }
    }
    assert!(checked > 0, "no built-in figure was glued");
    assert!(lost.is_empty(), "{} of {checked}: {lost:#?}", lost.len());
}

/// The words shape `id` of page 1 shows: its own, or else its master's.
fn words_shown(doc: &diacraft_doc::Document, id: u32) -> String {
    let reader = crate::draw::read::Reader::new(doc);
    let at = reader.find(1, id).unwrap();
    let text = doc.shape(&at).unwrap().text.clone().or_else(|| {
        let step = reader.resolver().master_step(&at).ok().flatten()?;
        doc.shape(&step.shape)?.text.clone()
    });
    text.iter()
        .flat_map(|text| text.parts.iter())
        .filter_map(|part| match part {
            diacraft_doc::TextPart::Chars(chars) => Some(chars.to_string()),
            _ => None,
        })
        .collect()
}

/// M12: the two result lines are connectors, so a layout routes them. Each keeps its two glued shapes, its words and a path from its begin to its end.
#[test]
fn a_layout_that_routes_a_result_line_keeps_its_glue_its_words_and_its_two_ends() {
    use serde_json::json;
    for (master, words) in [("tqm.result", "Yes"), ("tqm.no-result", "No")] {
        let mut s = session_with(&[
            ("shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[1, 1], [2, 2]]})),
            ("shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[5, 4], [6, 5]]})),
            ("connector.add", json!({"from": {"id": 1}, "to": {"id": 2}})),
        ]);
        let made = s.execute("shape.drop", &json!({"master": master, "page": 1, "x": 4, "y": 8})).unwrap();
        let id = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
        for (end, to, point) in [("begin", 1, 2), ("end", 2, 3)] {
            let target = json!({"id": id, "end": end, "target": {"id": to, "point": point}});
            s.execute("connector.reconnect", &target).unwrap_or_else(|e| panic!("{master} {end}: {e}"));
        }
        s.execute("page.relayout", &json!({})).unwrap_or_else(|e| panic!("page.relayout with {master}: {e}"));
        let doc = s.document().unwrap();
        let mut glue: Vec<_> =
            doc.page(1).unwrap().connects.iter().filter(|c| c.from_sheet == id).map(|c| (c.from_cell.as_deref(), c.to_sheet)).collect();
        glue.sort();
        assert_eq!(glue, [(Some("BeginX"), 1), (Some("EndX"), 2)], "{master}: the shapes it is glued to");
        assert_eq!(words_shown(doc, id), words, "{master}: its words");
        let reader = crate::draw::read::Reader::new(doc);
        let sheet = diacraft_doc::SheetRef::Shape(reader.find(1, id).unwrap());
        let section = diacraft_doc::SectionKey::new("Geometry", Some(0));
        let rows = reader.resolver().effective_rows(&sheet, &section).unwrap();
        let (path, _) = crate::draw::hand::drawn_path(&reader, &sheet, &rows, &reader.pose(&sheet)).unwrap().unwrap();
        for (point, cells) in [(path.first(), ["BeginX", "BeginY"]), (path.last(), ["EndX", "EndY"])] {
            let (point, end) = (*point.unwrap(), cells.map(|cell| reader.number(&sheet, cell)));
            assert!((point.0 - end[0]).hypot(point.1 - end[1]) < 1.0e-6, "{master}: its path ends at {point:?}, not at {cells:?} {end:?}");
        }
    }
}

/// Nothing routes a connector on a locked layer: a command that names no shape writes none on one.
#[test]
fn a_layout_writes_nothing_on_a_connector_of_a_locked_layer() {
    use serde_json::json;
    for (command, params) in [
        ("page.relayout", json!({"style": "flowchart", "direction": "top_to_bottom"})),
        (
            "page.relayout",
            json!({"ids": [1, 2], "style": "flowchart", "direction": "top_to_bottom", "apply_routing": true, "connector_style": "straight"}),
        ),
        ("shape.rotate_diagram", json!({"how": "rotate_right"})),
    ] {
        let mut s = session_with(&[
            ("shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[1, 8], [2, 8.5]]})),
            ("shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[4, 6], [5, 6.5]]})),
            ("connector.add", json!({"from": {"id": 1, "point": 3}, "to": {"id": 2, "point": 1}})),
            ("connector.edit_path", json!({"id": 3, "leg": 1, "to": 2.5})),
            ("layer.add", json!({"name": "L"})),
            ("layer.assign", json!({"ids": [3], "layers": ["L"]})),
            ("layer.set", json!({"layer": "L", "lock": true})),
        ]);
        let held = |s: &crate::Session| {
            let doc = s.document().unwrap();
            let glue: Vec<_> = doc.page(1).unwrap().connects.iter().map(|c| (c.from_cell.clone(), c.to_sheet, c.to_part)).collect();
            let reader = crate::draw::read::Reader::new(doc);
            let sheet = diacraft_doc::SheetRef::Shape(reader.find(1, 3).unwrap());
            (glue, ["ConFixedCode", "ShapeRouteStyle", "ConLineRouteExt"].map(|name| reader.number(&sheet, name).to_string()))
        };
        let before = held(&s);
        s.execute(command, &params).unwrap();
        assert_eq!(held(&s), before, "{command} {params}: the glue and the route cells of the connector");
    }
}

/// A member whose middle is outside the box of its container leaves it, or the box grows to hold it. A layout of members side by side goes past the box.
#[test]
fn a_layout_leaves_every_member_of_a_container_inside_its_box() {
    use serde_json::json;
    let mut s = session_with(&[
        ("shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[1, 7], [2, 7.75]]})),
        ("shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[1, 5.5], [2, 6.25]]})),
        ("shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[1, 4], [2, 4.75]]})),
        ("container.add", json!({"ids": [1, 2, 3]})),
        ("connector.add", json!({"from": {"id": 1}, "to": {"id": 2}})),
        ("connector.add", json!({"from": {"id": 2}, "to": {"id": 3}})),
        ("page.relayout", json!({"ids": [1, 2, 3], "style": "flowchart", "direction": "left_to_right"})),
    ]);
    let told = s.execute("container.info", &json!({"ids": [4]})).unwrap();
    let reader = crate::draw::read::Reader::new(s.document().unwrap());
    let place = |id: u32| {
        let sheet = diacraft_doc::SheetRef::Shape(reader.find(1, id).unwrap());
        ["PinX", "PinY", "Width", "Height"].map(|cell| reader.number(&sheet, cell))
    };
    let [x, y, w, h] = place(4);
    let outside: Vec<u64> = told["containers"][0]["members"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(serde_json::Value::as_u64)
        .filter(|&id| {
            let [mx, my, ..] = place(u32::try_from(id).unwrap());
            (mx - x).abs() > w / 2.0 || (my - y).abs() > h / 2.0
        })
        .collect();
    assert_eq!(outside, [0_u64; 0], "members whose middle is outside the box of their container");
}

/// Three rectangles under one another, joined in a chain (1, 2, 3 and connectors 5 and 6) and in a container (4).
fn chain_in_a_container() -> crate::Session {
    use serde_json::json;
    session_with(&[
        ("shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[1, 7], [2, 7.75]]})),
        ("shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[1, 5.5], [2, 6.25]]})),
        ("shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[1, 4], [2, 4.75]]})),
        ("container.add", json!({"ids": [1, 2, 3]})),
        ("connector.add", json!({"from": {"id": 1}, "to": {"id": 2}})),
        ("connector.add", json!({"from": {"id": 2}, "to": {"id": 3}})),
    ])
}

/// The members of container 4 whose middle is outside its box.
fn members_outside(s: &mut crate::Session) -> Vec<u32> {
    let told = s.execute("container.info", &serde_json::json!({"ids": [4]})).unwrap();
    let reader = crate::draw::read::Reader::new(s.document().unwrap());
    let place = |id: u32| {
        let sheet = diacraft_doc::SheetRef::Shape(reader.find(1, id).unwrap());
        ["PinX", "PinY", "Width", "Height"].map(|cell| reader.number(&sheet, cell))
    };
    let [x, y, w, h] = place(4);
    told["containers"][0]["members"]
        .as_array()
        .unwrap()
        .iter()
        .map(|id| u32::try_from(id.as_u64().unwrap()).unwrap())
        .filter(|&id| {
            let [mx, my, ..] = place(id);
            (mx - x).abs() > w / 2.0 || (my - y).abs() > h / 2.0
        })
        .collect()
}

/// Auto Space and Auto Align & Space move members by name as Re-Layout Page does.
#[test]
fn a_spacing_leaves_every_member_of_a_container_inside_its_box() {
    for command in ["shape.autospace", "shape.autoalign_space"] {
        let mut s = chain_in_a_container();
        let told = s.execute(command, &serde_json::json!({"ids": [1, 2, 3], "horizontal": 3, "vertical": 3})).unwrap();
        assert!(told["moved"].as_u64().unwrap() > 0, "{command} moved nothing");
        assert_eq!(members_outside(&mut s), Vec::<u32>::new(), "{command}");
    }
}

/// A locked container keeps its members: a layout that would take one out is refused, as `shape.move` refuses it.
#[test]
fn a_layout_that_would_take_a_member_out_of_a_locked_container_is_refused() {
    let mut s = chain_in_a_container();
    s.execute("container.lock", &serde_json::json!({"ids": [4], "locked": true})).unwrap();
    let before = s.document().unwrap().clone();
    let refused = s.execute("page.relayout", &serde_json::json!({"ids": [1, 2, 3], "style": "flowchart", "direction": "left_to_right"}));
    let words = refused.map(|told| told.to_string()).unwrap_err().to_string();
    assert!(words.contains("locked container 4"), "{words}");
    assert_eq!(*s.document().unwrap(), before, "nothing changed");
}

fn locked_chart() -> (crate::Session, Locked) {
    use serde_json::json;
    let mut s = session_with(&[]);
    let mut run = |command: &str, params: serde_json::Value| s.execute(command, &params).unwrap_or_else(|e| panic!("{command} {params}: {e}"));
    let mut made = |master: &str, x: f64, y: f64| run("shape.drop", json!({"master": master, "page": 1, "x": x, "y": y}))["id"].as_u64().unwrap();
    let head = made("orgchart.executive", 4.0, 8.0);
    let report = made("orgchart.position", 2.0, 6.0);
    let other = made("orgchart.position", 6.0, 6.0);
    let mut link = |id: u64| run("orgchart.link", json!({"id": id, "manager": head}))["connector"].as_u64().unwrap();
    let linked = link(report);
    let held = link(other);
    run("layer.add", json!({"name": "L"}));
    run("layer.assign", json!({"ids": [held], "layers": ["L"]}));
    run("layer.set", json!({"layer": "L", "lock": true}));
    (s, Locked { head, report, other, linked, held })
}

fn commands_of(chart: &Locked, table: &str, style: &str) -> Vec<(&'static str, serde_json::Value)> {
    use serde_json::json;
    let Locked { head, report, other, linked, held } = *chart;
    vec![
        ("connector.add", json!({"from": {"id": head}, "to": {"id": report}})),
        ("connector.autoconnect", json!({"from": head, "direction": "right"})),
        ("connector.edit_path", json!({"id": held, "leg": 1, "to": 6.9})),
        ("connector.line_jumps", json!({"show": true})),
        ("connector.line_jumps", json!({"code": 3, "style": 2})),
        ("connector.neighbour", json!({"from": head, "direction": "down"})),
        ("connector.path", json!({"id": held})),
        ("connector.reconnect", json!({"id": held, "end": "end", "target": {"id": report}})),
        ("connector.reroute", json!({"ids": [held], "mode": "freely"})),
        ("connector.reroute", json!({"ids": [held, linked], "mode": "never"})),
        ("connector.reset", json!({"ids": [held]})),
        ("connector.reverse_ends", json!({"id": held})),
        ("connector.reverse_ends", json!({"ids": [held, linked]})),
        ("connector.style", json!({"style": "straight", "ids": [held]})),
        ("connector.style", json!({"style": "curved", "ids": [linked, held]})),
        ("connector.style", json!({"style": "curved"})),
        ("page.layout", json!({})),
        ("page.routing", json!({})),
        ("page.set_routing", json!({"style": "straight"})),
        ("page.spacing", json!({"horizontal": 1.0, "vertical": 1.0})),
        ("page.relayout", json!({})),
        ("page.relayout", json!({"ids": [head, other], "apply_routing": true, "connector_style": "straight"})),
        ("shape.autoalign", json!({})),
        ("shape.autoalign_space", json!({})),
        ("shape.autospace", json!({})),
        ("shape.move_off_page_breaks", json!({})),
        ("shape.rotate_diagram", json!({"how": "rotate_right"})),
        ("shape.rotate_diagram", json!({"how": "flip_horizontal"})),
        ("orgchart.arrange", json!({"id": head, "arrangement": "vertical_right"})),
        ("orgchart.change_family", json!({"family": "round"})),
        ("orgchart.change_style", json!({"style": style})),
        ("orgchart.import", json!({"path": table, "mapping": {"identifier": 0, "reports_to": 1, "name": 0}})),
        ("orgchart.info", json!({})),
        ("orgchart.layout", json!({"layout": "left_to_right"})),
        ("orgchart.link", json!({"id": other, "manager": report})),
        ("orgchart.picture_delete", json!({"id": other})),
        ("orgchart.picture_hide", json!({"id": other})),
        ("orgchart.picture_set", json!({"id": other, "path": table})),
        ("orgchart.relayout", json!({"spacing": 1.0})),
        ("orgchart.styles", json!({})),
    ]
}

/// The glue and the sheet of connector `id`: its own cells (a cell with a formula by the formula) and its geometry.
fn kept(s: &crate::Session, id: u64) -> Vec<String> {
    let id = u32::try_from(id).unwrap();
    let doc = s.document().unwrap();
    let mut out = holds(doc, id, &own_cells(doc, id));
    let connects = &doc.page(1).unwrap().connects;
    out.extend(connects.iter().filter(|c| c.from_sheet == id).map(|c| format!("glue {:?} to {} {:?}", c.from_cell, c.to_sheet, c.to_cell)));
    out
}

/// A command is refused and changes nothing, or leaves the connector on the locked layer as it was.
#[test]
fn every_command_of_connectors_layouts_and_org_charts_leaves_a_connector_on_a_locked_layer_as_it_was() {
    let table = std::env::temp_dir().join(format!("diacraft-locked-chart-{}.csv", std::process::id()));
    std::fs::write(&table, "Name,Reports To\nAda,\n").unwrap();
    let style = {
        let (mut s, _) = locked_chart();
        s.execute("orgchart.styles", &serde_json::json!({})).unwrap()["styles"][0]["id"].as_str().unwrap().to_owned()
    };
    let (mut wrong, mut ran) = (Vec::new(), 0);
    let count = commands_of(&locked_chart().1, "", &style).len();
    for n in 0..count {
        let (mut s, chart) = locked_chart();
        let (command, params) = commands_of(&chart, table.to_str().unwrap(), &style).swap_remove(n);
        let (document, connector) = (s.document().unwrap().clone(), kept(&s, chart.held));
        match s.execute(command, &params) {
            Ok(_) => {
                ran += 1;
                let now = kept(&s, chart.held);
                if now != connector {
                    let changed: Vec<&String> = now.iter().filter(|line| !connector.contains(line)).collect();
                    wrong.push(format!("{command} {params} wrote {changed:?}"));
                }
            }
            Err(e) if *s.document().unwrap() != document => wrong.push(format!("{command} {params} changed the drawing and then failed: {e}")),
            Err(_) => {}
        }
    }
    std::fs::remove_file(&table).unwrap();
    assert!(ran > count / 2, "only {ran} of {count} commands ran");
    assert!(wrong.is_empty(), "{wrong:#?}");
}
