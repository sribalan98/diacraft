//! A shape of the file that changes group. The models are edited by hand as Add to Group and Remove from Group
//! leave them (the commands come): the shape goes into the group's frame or out of it, and the group is the box of its members again.

use std::sync::Arc;

use diacraft_doc::{CellName, Document, Shape, ShapeList, Text, TextPart};

use crate::support::drawing::{Drawing, cm};
use crate::write::plan::write_core::{Open, num_of, open, open_bytes, part, real, set_num};
use crate::write::shapes::write_groups::{cell, group, member};
use crate::write::shapes::write_new::{push_shape, rectangle};

/// The element of the shape named `name`, from its start tag to its end tag, in the page's markup (one level of the same tag at most).
#[track_caller]
fn element(content: &str, name: &str) -> String {
    let at = content.find(&format!("draw:name=\"{name}\"")).unwrap_or_else(|| panic!("no {name}: {content}"));
    let start = content[..at].rfind('<').unwrap();
    let rest = &content[start..];
    let tag: String = rest[1..].chars().take_while(|c| !c.is_whitespace() && *c != '>' && *c != '/').collect();
    let open_end = rest.find('>').unwrap();
    if rest[..open_end].ends_with('/') {
        return rest[..=open_end].to_owned();
    }
    let close = format!("</{tag}>");
    rest[..rest.find(&close).unwrap() + close.len()].to_owned()
}

fn rect(name: &str, (x, y): (f64, f64), extra: &str) -> String {
    format!(r#"<draw:rect draw:name="{name}"{extra} svg:x="{x}cm" svg:y="{y}cm" svg:width="2cm" svg:height="2cm"/>"#)
}

/// The names of the page's shapes, a group followed by its members in brackets.
fn tree(doc: &Document) -> String {
    fn level(list: &ShapeList) -> String {
        list.iter()
            .map(|s| {
                let name = s.name_u.as_deref().unwrap_or("-");
                if s.children.is_empty() { name.to_owned() } else { format!("{name}({})", level(&s.children)) }
            })
            .collect::<Vec<_>>()
            .join(" ")
    }
    level(&doc.pages.get(0).unwrap().shapes)
}

/// The corner of the group's frame in its parent's frame: the pin less the local pin.
fn corner(group: &Shape) -> (f64, f64) {
    (num_of(group, "PinX") - num_of(group, "LocPinX"), num_of(group, "PinY") - num_of(group, "LocPinY"))
}

fn shift(shape: &mut Shape, (dx, dy): (f64, f64)) {
    let (x, y) = (num_of(shape, "PinX"), num_of(shape, "PinY"));
    set_num(shape, "PinX", x + dx);
    set_num(shape, "PinY", y + dy);
}

/// Makes the frame of the group the box of its members again, the members staying where they are on the page.
fn refit(group: &mut Shape) {
    let boxes = group.children.iter().map(|m| {
        let (w, h) = (num_of(m, "Width"), num_of(m, "Height"));
        (num_of(m, "PinX") - w / 2.0, num_of(m, "PinY") - h / 2.0, num_of(m, "PinX") + w / 2.0, num_of(m, "PinY") + h / 2.0)
    });
    let (x0, y0, x1, y1) = boxes.fold((f64::MAX, f64::MAX, f64::MIN, f64::MIN), |a, b| (a.0.min(b.0), a.1.min(b.1), a.2.max(b.2), a.3.max(b.3)));
    let (cx, cy) = corner(group);
    group.edit_members(|list| {
        for at in 0..list.len() {
            if let Some(member) = list.get_mut(at) {
                shift(Arc::make_mut(member), (-x0, -y0));
            }
        }
    });
    let (w, h) = (x1 - x0, y1 - y0);
    set_num(group, "Width", w);
    set_num(group, "Height", h);
    set_num(group, "LocPinX", w / 2.0);
    set_num(group, "LocPinY", h / 2.0);
    set_num(group, "PinX", cx + x0 + w / 2.0);
    set_num(group, "PinY", cy + y0 + h / 2.0);
}

/// The top-level shape named `name` goes to the front of the group named `group`, as Add to Group leaves it.
fn add(doc: &mut Document, group: &str, name: &str) {
    let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
    let at = page.shapes.iter().position(|s| s.name_u.as_deref() == Some(name)).unwrap();
    let mut shape = page.remove_shape(at).unwrap();
    let g = page.shapes.iter().position(|s| s.name_u.as_deref() == Some(group)).unwrap();
    let group = Arc::make_mut(page.shapes.get_mut(g).unwrap());
    let (x, y) = corner(group);
    shift(Arc::make_mut(&mut shape), (-x, -y));
    group.push_member(shape);
    refit(group);
}

/// The member named `name` of the group named `group` goes to the page just above the group, as Remove from Group leaves it.
fn remove(doc: &mut Document, group: &str, name: &str) {
    let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
    let g = page.shapes.iter().position(|s| s.name_u.as_deref() == Some(group)).unwrap();
    let held = Arc::make_mut(page.shapes.get_mut(g).unwrap());
    let (x, y) = corner(held);
    let at = held.children.iter().position(|s| s.name_u.as_deref() == Some(name)).unwrap();
    let mut shape = held.remove_member(at).unwrap();
    shift(Arc::make_mut(&mut shape), (x, y));
    refit(held);
    page.insert_shape(g + 1, shape).unwrap();
}

#[track_caller]
fn saved(o: &Open, doc: &Document) -> (Open, String) {
    let written = real(doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("not saved: {e}"));
    assert!(written.edited);
    let content = part(&written.bytes, "content.xml");
    let again = open_bytes(written.bytes.clone());
    let unchanged = real(&again.doc, &again.bytes, &again.index).unwrap();
    assert!(!unchanged.edited && unchanged.bytes == written.bytes, "what was read is saved as no edit");
    (again, content)
}

fn places(doc: &Document) -> Vec<(String, f64, f64, f64, f64)> {
    let mut out = Vec::new();
    for s in &doc.pages.get(0).unwrap().shapes {
        if s.children.is_empty() {
            out.push((s.name_u.as_deref().unwrap_or("-").to_owned(), num_of(s, "PinX"), num_of(s, "PinY"), num_of(s, "Width"), num_of(s, "Height")));
        } else {
            let (x, y) = corner(s);
            for m in &s.children {
                out.push((
                    m.name_u.as_deref().unwrap_or("-").to_owned(),
                    x + num_of(m, "PinX"),
                    y + num_of(m, "PinY"),
                    num_of(m, "Width"),
                    num_of(m, "Height"),
                ));
            }
        }
    }
    out.sort_by(|a, b| a.0.cmp(&b.0));
    out
}

#[track_caller]
fn same_places(made: &Document, read: &Document) {
    let (a, b) = (places(made), places(read));
    assert_eq!(a.len(), b.len(), "{a:?} against {b:?}");
    for (x, y) in a.iter().zip(&b) {
        assert!(x.0 == y.0 && [x.1 - y.1, x.2 - y.2, x.3 - y.3, x.4 - y.4].iter().all(|d| d.abs() < 1e-6), "{x:?} against {y:?}");
    }
}

fn grouped_page() -> Drawing {
    let (m, n, o, z) = (rect("m", (1.0, 1.0), ""), rect("n", (4.0, 2.0), ""), rect("o", (7.0, 3.0), ""), rect("z", (12.0, 1.0), ""));
    Drawing::a4().page(&format!(r#"<draw:g draw:name="g">{m}{n}{o}</draw:g>{z}"#))
}

/// Members removed one at a time go right after the group, which is a group of one member at the end.
#[test]
fn a_member_removed_from_a_group_of_the_file_goes_right_after_it() {
    let o = open(&grouped_page());
    let content = part(&o.bytes, "content.xml");
    let (m, n, o_, z) = (element(&content, "m"), element(&content, "n"), element(&content, "o"), element(&content, "z"));
    let mut doc = o.doc.clone();
    remove(&mut doc, "g", "n");
    let (again, content) = saved(&o, &doc);
    assert!(content.contains(&format!("{m}{o_}</draw:g>{n}{z}")), "{content}");
    assert_eq!(tree(&again.doc), "g(m o) n z");
    same_places(&doc, &again.doc);
    let mut doc = again.doc.clone();
    remove(&mut doc, "g", "o");
    let (last, content) = saved(&again, &doc);
    assert!(content.contains(&format!("{m}</draw:g>{o_}{n}{z}")), "{content}");
    assert_eq!(tree(&last.doc), "g(m) o n z");
    same_places(&doc, &last.doc);
}

/// `draw:z-index` goes inside no group, and the top level is numbered by place again.
#[test]
fn a_regroup_numbers_the_top_level_again_and_no_member() {
    let z = |n: u32| format!(r#" draw:z-index="{n}""#);
    let (m, n) = (rect("m", (1.0, 5.0), ""), rect("n", (4.0, 5.0), ""));
    let page = format!(
        r#"{}<draw:g draw:name="g" draw:z-index="1">{m}{n}</draw:g>{}{}"#,
        rect("a", (1.0, 1.0), &z(0)),
        rect("b", (7.0, 5.0), &z(2)),
        rect("c", (10.0, 1.0), &z(3))
    );
    let o = open(&Drawing::a4().page(&page));
    let mut doc = o.doc.clone();
    add(&mut doc, "g", "b");
    let (again, content) = saved(&o, &doc);
    assert!(content.contains(&format!("{n}{}</draw:g>", rect("b", (7.0, 5.0), ""))), "b is after n with no z-index: {content}");
    assert!(element(&content, "c").contains(r#"draw:z-index="2""#), "{content}");
    assert!(element(&content, "a").contains(r#"draw:z-index="0""#), "{content}");
    assert_eq!(tree(&again.doc), "a g(m n b) c");
    same_places(&doc, &again.doc);
    let mut doc = again.doc.clone();
    remove(&mut doc, "g", "m");
    let (last, content) = saved(&again, &doc);
    let after_g = content.split("</draw:g>").nth(1).unwrap();
    assert!(after_g.starts_with(r#"<draw:rect draw:name="m" draw:z-index="2""#) || after_g.starts_with(r#"<draw:rect draw:name="m""#), "{content}");
    assert!(element(&content, "m").contains(r#"draw:z-index="2""#), "{content}");
    assert!(element(&content, "c").contains(r#"draw:z-index="3""#), "{content}");
    for name in ["n", "b"] {
        assert!(!element(&content, name).contains("draw:z-index"), "{content}");
    }
    assert_eq!(tree(&last.doc), "a g(n b) m c");
    same_places(&doc, &last.doc);
}

/// A new rectangle added to a group of the file is a new element inside it, after its last member.
#[test]
fn a_new_shape_added_to_a_group_of_the_file_is_written_inside_it() {
    let o = open(&grouped_page());
    let mut doc = o.doc.clone();
    let id = o.index.next_id(0).unwrap();
    let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
    let mut shape = rectangle(id, "New", (0.0, 0.0, 3.0, 2.0));
    let (x, y) = (cm(9.0), cm(20.0));
    set_num(&mut shape, "PinX", x);
    set_num(&mut shape, "PinY", y);
    let group = Arc::make_mut(page.shapes.get_mut(0).unwrap());
    let (cx, cy) = corner(group);
    shift(&mut shape, (-cx, -cy));
    group.push_member(Arc::new(shape));
    refit(group);
    let (again, content) = saved(&o, &doc);
    let g = content.split("</draw:g>").next().unwrap();
    assert!(g.find("draw:name=\"o\"").unwrap() < g.find("<draw:custom-shape").unwrap(), "after o: {content}");
    assert_eq!(tree(&again.doc), "g(m n o New) z");
    same_places(&doc, &again.doc);
}

/// A shape moves from one group of the file into another (Add to Group inside the group that holds both).
#[test]
fn a_shape_moves_from_one_group_of_the_file_into_another() {
    let (m, n, p, q) = (rect("m", (1.0, 1.0), ""), rect("n", (4.0, 1.0), ""), rect("p", (7.0, 7.0), ""), rect("q", (10.0, 7.0), ""));
    let o = open(&Drawing::a4().page(&format!(r#"<draw:g draw:name="g">{m}{n}</draw:g><draw:g draw:name="h">{p}{q}</draw:g>"#)));
    let mut doc = o.doc.clone();
    remove(&mut doc, "g", "n");
    add(&mut doc, "h", "n");
    let (again, content) = saved(&o, &doc);
    assert!(content.contains(&format!(r#"<draw:g draw:name="g">{m}</draw:g><draw:g draw:name="h">{p}{q}{n}</draw:g>"#)), "{content}");
    assert_eq!(tree(&again.doc), "g(m) h(p q n)");
    same_places(&doc, &again.doc);
}

/// A group made of members of two groups of the file and of a shape of the page: each element moves into the new `draw:g` from where it was.
#[test]
fn a_new_group_takes_elements_from_groups_and_from_the_page() {
    let (m, n, p, q, z) =
        (rect("m", (1.0, 1.0), ""), rect("n", (4.0, 1.0), ""), rect("p", (7.0, 7.0), ""), rect("q", (10.0, 7.0), ""), rect("z", (1.0, 12.0), ""));
    let o = open(&Drawing::a4().page(&format!(r#"<draw:g draw:name="g">{m}{n}</draw:g><draw:g draw:name="h">{p}{q}</draw:g>{z}"#)));
    let mut doc = o.doc.clone();
    remove(&mut doc, "g", "n");
    remove(&mut doc, "h", "p");
    // The new group of `n`, `p` and `z`, at the place of the topmost of them (the end).
    let id = o.index.next_id(0).unwrap();
    let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
    let mut members = Vec::new();
    for name in ["n", "p", "z"] {
        let at = page.shapes.iter().position(|s| s.name_u.as_deref() == Some(name)).unwrap();
        members.push(page.remove_shape(at).unwrap());
    }
    let mut made = group(id, (0.0, 0.0, 1.0, 1.0), Vec::new());
    made.children = ShapeList::from_vec(members);
    refit_new(&mut made);
    page.push_shape(Arc::new(made));
    let (again, content) = saved(&o, &doc);
    assert!(content.contains(&format!(r#"<draw:g>{n}{p}{z}</draw:g>"#)), "{content}");
    assert_eq!(tree(&again.doc), "g(m) h(q) -(n p z)");
    same_places(&doc, &again.doc);
}

/// The frame of a new group whose members' cells are the page's: the box, the members measured from its corner.
fn refit_new(group: &mut Shape) {
    // A group at the origin with no size is a frame whose corner is (0, 0); `refit` then moves the members and sizes it.
    for (name, value) in [("PinX", 0.0), ("PinY", 0.0), ("LocPinX", 0.0), ("LocPinY", 0.0), ("Width", 0.0), ("Height", 0.0)] {
        set_num(group, name, value);
    }
    refit(group);
}

/// A kept element the model does not hold, inside a group that is taken apart, moves out with the members.
#[test]
fn a_kept_element_of_a_group_taken_apart_moves_out_with_the_members() {
    let (m, n) = (rect("m", (1.0, 1.0), ""), rect("n", (7.0, 1.0), ""));
    let kept = r#"<draw:a xlink:href="https://example.org/"><draw:rect draw:name="linked" svg:x="4cm" svg:y="4cm" svg:width="1cm" svg:height="1cm"/></draw:a>"#;
    let o = open(&Drawing::a4().page(&format!(r#"<draw:g draw:name="g">{m}{kept}{n}</draw:g>"#)));
    let mut doc = o.doc.clone();
    let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
    let g = page.remove_shape(0).unwrap();
    let (x, y) = corner(&g);
    for member in &g.children {
        let mut member = Shape::clone(member);
        shift(&mut member, (x, y));
        page.push_shape(Arc::new(member));
    }
    let (again, content) = saved(&o, &doc);
    assert!(content.contains(&format!("{m}{kept}{n}")) && !content.contains("<draw:g"), "{content}");
    same_places(&doc, &again.doc);
}

/// A shape added to a group that holds a text face goes among the members, and the face stays last, or first when `DisplayMode` is 1; the face is written again on the new frame.
#[test]
fn a_shape_added_to_a_group_with_a_face_goes_before_a_face_that_is_last_and_after_one_that_is_first() {
    for behind in [false, true] {
        let mut o = open(&Drawing::a4().page(&rect("r3", (12.0, 3.0), "")));
        let first = o.index.next_id(0).unwrap();
        let members = vec![member(first, "r1", (4.0, 2.0), (2.0, 1.0)), member(first + 1, "r2", (4.0, 2.0), (6.5, 1.0))];
        let mut made = group(first + 2, (1.0, 1.0, 9.5, 3.0), members);
        // A group with words is given a name, as the engine names every group it makes: its data is found by it.
        made.name_u = Some(Arc::from("Group_9"));
        made.text = Some(Arc::new(Text { parts: vec![TextPart::Chars(Arc::from("T"))], ..Text::default() }));
        if behind {
            Arc::make_mut(&mut made.sheet).cells.insert(CellName::new("DisplayMode"), cell(None, 1.0));
        }
        push_shape(&mut o.doc, made);
        let doc = o.doc.clone();
        let (o, content) = saved(&o, &doc);
        assert!(content.contains("diacraft:face=\"text\""), "the group's words are in a face: {content}");
        let r3_was = element(&part(&o.bytes, "content.xml"), "r3");
        let mut doc = o.doc.clone();
        let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
        let at = page.shapes.iter().position(|s| s.name_u.as_deref() == Some("r3")).unwrap();
        let mut shape = page.remove_shape(at).unwrap();
        let g = page.shapes.iter().position(|s| !s.children.is_empty()).unwrap();
        let held = Arc::make_mut(page.shapes.get_mut(g).unwrap());
        let (x, y) = corner(held);
        shift(Arc::make_mut(&mut shape), (-x, -y));
        held.push_member(shape);
        refit(held);
        let (again, content) = saved(&o, &doc);
        let g = content.split("<draw:g").nth(1).unwrap().split("</draw:g>").next().unwrap();
        let at = |name: &str| g.find(&format!("draw:name=\"{name}\"")).unwrap_or_else(|| panic!("{name}: {content}"));
        // The face is the member with no name.
        let face = g
            .match_indices("<draw:custom-shape")
            .map(|(i, _)| i)
            .find(|i| !g[*i..].split('>').next().unwrap().contains("draw:name="))
            .unwrap_or_else(|| panic!("no face: {content}"));
        if behind {
            assert!(face < at("r1") && at("r1") < at("r2") && at("r2") < at("r3"), "the face, r1, r2, r3: {content}");
        } else {
            assert!(at("r1") < at("r2") && at("r2") < at("r3") && at("r3") < face, "r1, r2, r3, the face: {content}");
        }
        assert_eq!(element(&content, "r3"), r3_was, "r3 is byte for byte");
        let held = again.doc.pages.get(0).unwrap().shapes.get(0).unwrap();
        assert_eq!(held.children.len(), 3);
        assert!(held.text.as_ref().is_some_and(|t| t.parts.iter().any(|p| matches!(p, TextPart::Chars(c) if &**c == "T"))), "{:?}", held.text);
    }
}

/// A group of the file that leaves a group declaring a prefix is given that declaration in the same save, so that its members keep their meaning of it. A shape that moves into it in that save
/// and uses the prefix as bound outside both would take the group's new meaning: the save is refused, as one into a group that declared the prefix in the file is.
#[test]
fn a_shape_moved_into_a_group_that_is_given_a_namespace_declaration_by_the_same_save_is_refused() {
    let (n, k) = (rect("n", (1.0, 1.0), ""), rect("k", (6.0, 1.0), ""));
    let s = rect("s", (8.0, 8.0), r#" dc:note="1""#);
    let page = format!(r#"<draw:g draw:name="h" xmlns:dc="urn:inner"><draw:g draw:name="g">{n}</draw:g>{k}</draw:g>{s}"#);
    let o = open(&Drawing::a4().page(&page));
    // The control: leaving the group that declares the prefix gives it to the group `g`, and the save is written.
    let mut apart = o.doc.clone();
    remove(&mut apart, "h", "g");
    let (again, content) = saved(&o, &apart);
    assert_eq!(
        content.matches(r#"xmlns:dc="urn:inner""#).count(),
        2,
        "the group that stays and the group that left it both declare the prefix: {content}"
    );
    same_places(&apart, &again.doc);
    // Both in one save: `s` uses `dc` as the drawing's root binds it, and `g` now binds it to another namespace.
    let mut doc = o.doc.clone();
    remove(&mut doc, "h", "g");
    add(&mut doc, "g", "s");
    let refused = real(&doc, &o.bytes, &o.index).expect_err("a shape would take the meaning another namespace gives its prefix");
    assert!(refused.to_string().contains("declares XML namespaces of its own"), "{refused}");
}

/// The page with `n` groups of the file, each holding a member and an element the model does not hold, all taken apart: what the save counts.
fn work_of_taking_apart(n: usize) -> diacraft_odg::WriteWork {
    let group = |k: usize| {
        let m = rect(&format!("m{k}"), (1.0, 1.0), "");
        let kept = format!(
            r#"<draw:a xlink:href="https://example.org/"><draw:rect draw:name="l{k}" svg:x="4cm" svg:y="4cm" svg:width="1cm" svg:height="1cm"/></draw:a>"#
        );
        format!(r#"<draw:g draw:name="g{k}">{m}{kept}</draw:g>"#)
    };
    let page: String = (0..n).map(group).collect();
    let o = open(&Drawing::a4().page(&page));
    let mut doc = o.doc.clone();
    let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
    let mut flat: Vec<Arc<Shape>> = Vec::new();
    for g in &page.shapes {
        let (x, y) = corner(g);
        for member in &g.children {
            let mut member = Shape::clone(member);
            shift(&mut member, (x, y));
            flat.push(Arc::new(member));
        }
    }
    page.shapes = ShapeList::from_vec(flat);
    let mut work = diacraft_odg::WriteWork::default();
    diacraft_odg::write_counted(
        &doc,
        Some(&diacraft_odg::OriginalPackage { bytes: &o.bytes, index: &o.index }),
        &diacraft_odg::WriteOptions::default(),
        &mut work,
    )
    .unwrap_or_else(|e| panic!("{n} groups taken apart: {e}"));
    work
}

/// Taking apart four times the groups is at most about four times the work, each group's kept element going in front of the shape it went before (counted, never timed).
#[test]
fn taking_many_groups_apart_costs_work_in_proportion_to_their_number() {
    let (small, big) = (work_of_taking_apart(100), work_of_taking_apart(400));
    let (s, b) = (small.steps_used(), big.steps_used());
    assert!(s > 0, "the work was counted");
    assert!(b <= s.saturating_mul(4).saturating_add(4_000), "{s} steps for 100 groups and {b} for 400");
}
