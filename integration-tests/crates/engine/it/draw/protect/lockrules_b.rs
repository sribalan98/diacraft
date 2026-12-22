//! A Cross-Functional
//! Flowchart asked by its frame alone, or whole as Select All names it, loses everything but what is locked, and a locked lane keeps what it holds when the frame alone is asked.
//!
//! The cases, each by `shape.delete` and by `edit.cut`, on DiaCraft's flowchart and on a file's (`a_flowchart_of_a_file`, whose list of lanes and
//! first phase name a lane's shapes too). After them, the cases that no row reads: each stays as built, one test each.

use std::collections::BTreeMap;

use diacraft_doc::{Cell as SheetCell, CellAddr, Owner, RowKey, SheetRef, Value as Cell};
use diacraft_engine::Session;
use serde_json::json;

use crate::draw::container::container::{boxed, members, ties};
use crate::draw::protect::protect::{
    BOTH, Chart, a_chart, a_flowchart_of_a_file, box_at, contain, drop_in, freeze, goes, keeps_the_frame_and_the_list, line, lock_delete,
    member_by_ties, named as is_named, names, one, put_ties, refused, says, shown, stays_whole, tie_in_a_file, trial,
};
use crate::draw::shapes::edit::{doc, drop_shape};
use crate::support::odg_build::Dir;
use crate::{blank_session, run};

/// The height of the middle of the lanes A, B and C of a file's flowchart (`swimlane_cells::sample`: A from 7 to 8 inches, B from 6 to 7, C from 5 to 6).
const FILE_LANE_MIDDLE: [f64; 3] = [7.5, 6.5, 5.5];

/// A flowchart, DiaCraft's own (the lanes A and B, two phases) or a file's (the lanes A, B and an empty C, two phases), by the same names.
struct Fix {
    s: Session,
    c: Chart,
    file: bool,
    /// The folder of a file's drawing, held while its session is.
    _dir: Option<Dir>,
}

impl Fix {
    fn ours() -> Fix {
        let (s, c) = a_chart(2);
        Fix { s, c, file: false, _dir: None }
    }

    fn of_a_file() -> Fix {
        let (s, dir, c) = a_flowchart_of_a_file(None);
        Fix { s, c, file: true, _dir: Some(dir) }
    }

    fn both() -> [Fix; 2] {
        [Fix::ours(), Fix::of_a_file()]
    }

    fn what(&self) -> &'static str {
        if self.file { "a file's flowchart" } else { "our flowchart" }
    }

    /// A rectangle in the lane `lane` (0 is A, 1 is B, 2 is a file's C), `across` of its length from the left. In a file's flowchart it is tied to the list of lanes, the lane and
    /// the first phase, as another program ties a shape dropped in a lane.
    fn put(&mut self, lane: usize, across: f64) -> u32 {
        let at = self.c.lanes[lane];
        if !self.file {
            return drop_in(&mut self.s, at, across);
        }
        let id = drop_shape(&mut self.s, "rectangle", 1.0 + 6.0 * across, FILE_LANE_MIDDLE[lane]);
        tie_in_a_file(&mut self.s, &self.c, id, at);
        id
    }

    /// A container made by `container.add` round a rectangle in the lane `lane`: → (the container, the rectangle). A file ties the container as a shape of the lane, and the
    /// rectangle to the container alone.
    fn container_in(&mut self, lane: usize) -> (u32, u32) {
        let r = self.put(lane, 0.4);
        let k = contain(&mut self.s, &[r]);
        let at = self.c.lanes[lane];
        if self.file {
            tie_in_a_file(&mut self.s, &self.c, k, at);
            put_ties(&mut self.s, k, &BTreeMap::from([(1, vec![r]), (4, vec![self.c.l, at, self.c.phases[0]])]));
            for part in self.c.all() {
                let mut of = crate::draw::container::swimlane::codes(doc(&self.s), part);
                if let Some(held) = of.get_mut(&1)
                    && held.contains(&r)
                {
                    held.retain(|m| *m != r);
                    put_ties(&mut self.s, part, &of);
                }
            }
            put_ties(&mut self.s, r, &BTreeMap::from([(4, vec![k])]));
        }
        assert!(members(&mut self.s, at).contains(&k) && members(&mut self.s, k) == [r], "{}: the fixture", self.what());
        (k, r)
    }

    /// A line drawn across the middle of the lane `lane`, a member of nothing yet.
    fn line_across(&mut self, lane: usize) -> u32 {
        let (x0, y0, x1, y1) = boxed(doc(&self.s), self.c.lanes[lane]);
        line(&mut self.s, (x0 + (x1 - x0) * 0.3, (y0 + y1) / 2.0), (x0 + (x1 - x0) * 0.6, (y0 + y1) / 2.0))
    }

    /// Every shape of the flowchart, and `more`: what Select All names on a page that holds nothing else.
    fn with(&self, more: &[u32]) -> Vec<u32> {
        self.c.all().into_iter().chain(more.iter().copied()).collect()
    }
}

/// The shapes of `all` that are not among `stay`, which are what goes.
fn rest(all: &[u32], stay: &[u32]) -> Vec<u32> {
    all.iter().copied().filter(|id| !stay.contains(id)).collect()
}

/// A delete and a cut of `named_ids` take everything of `everything` but `stay`, list `listed` and copy `copied` shapes; the note names each shape of `listed` and no part of the
/// flowchart that goes (D, L), and says "holds" of nothing.
fn only_stays(s: &mut Session, c: &Chart, named_ids: &[u32], everything: &[u32], stay: &[u32], listed: &[u32], copied: usize) {
    goes(s, named_ids, &rest(everything, stay), stay, listed, copied);
    let told: Vec<String> = listed.iter().map(|id| shown(s, *id)).collect();
    let gone = [shown(s, c.d), shown(s, c.l)];
    for cmd in BOTH {
        trial(s, cmd, named_ids, |_, answer| {
            let words = says(answer);
            assert!(told.iter().all(|name| is_named(&words, name)), "{cmd}: {words}");
            assert!(!gone.iter().any(|name| is_named(&words, name)) && !words.contains("holds"), "{cmd}: {words}");
        });
    }
}

/// Puts Lock Container on the shape `id` by a write of its ShapeSheet cell, as `container.lock` writes it. (A write, so that the test does not depend on whether the command may
/// be run on a flowchart's frame.)
fn lock_container(s: &mut Session, id: u32) {
    s.edit("test: Lock Container", |d| {
        let at = SheetRef::Shape(d.find_shape(Owner::Page(1), id).unwrap());
        let addr = CellAddr::in_row("User", None, RowKey::name("DiaCraftContainerLock"), "Value");
        d.counted_mut(&at).unwrap().set_cell(&addr, SheetCell::with_formula("1", Some(Cell::from_text("1")))).unwrap();
        Ok(())
    })
    .unwrap();
    let info = run(s, "container.info", json!({"ids": [id], "page": 1}));
    assert_eq!(info["containers"][0]["locked"], true, "the fixture: Lock Container is on: {info}");
}

/// A second flowchart of DiaCraft's own under the first, two lanes and one phase.
fn another_flowchart(s: &mut Session) -> Chart {
    let made = run(s, "swimlane.create", json!({"x": 1.0, "y": 3.0, "length": 5.0, "thickness": 1.0, "lanes": 2, "phases": 1}));
    Chart {
        d: one(&made, "frame"),
        l: one(&made, "lane_list"),
        lanes: crate::draw::container::swimlane::ids(&made["lanes"]),
        s: one(&made, "phase_list"),
        phases: crate::draw::container::swimlane::ids(&made["phases"]),
    }
}

// ----, Select All ----------------------------------------------------------------------------------------------------------------------

/// Case 1 (observed, F1229, F1230 and F1207): Select All with a locked rectangle in a free lane and no locked lane: the flowchart goes and the rectangle alone stays, tied to
/// nothing.
#[test]
fn select_all_leaves_only_a_locked_rectangle_in_a_free_lane() {
    for mut f in Fix::both() {
        let y = f.put(1, 0.4);
        lock_delete(&mut f.s, &[y]);
        let all = f.with(&[y]);
        let c = &f.c;
        only_stays(&mut f.s, c, &all, &all, &[y], &[y], all.len());
        trial(&mut f.s, "shape.delete", &all, |s, answer| assert_eq!(ties(doc(s), y), "", "{answer}"));
    }
}

/// Case 2 (observed, F1208): with a locked lane too, the lane and the rectangle stay.
#[test]
fn select_all_leaves_a_locked_lane_and_a_locked_rectangle_in_the_free_lane() {
    for mut f in Fix::both() {
        let (b, x) = (f.c.lanes[1], f.put(0, 0.4));
        lock_delete(&mut f.s, &[b, x]);
        let all = f.with(&[x]);
        let c = &f.c;
        only_stays(&mut f.s, c, &all, &all, &[b, x], &[b, x], all.len());
    }
}

/// Case 3 (observed, F1231): a free rectangle outside the flowchart, selected too, goes by its own rule beside it; a locked one outside stays for its own lock.
#[test]
fn select_all_takes_a_free_shape_outside_the_flowchart_and_leaves_the_locked_lane() {
    for mut f in Fix::both() {
        let b = f.c.lanes[1];
        let z = box_at(&mut f.s, 9.0, 2.0);
        assert_eq!(ties(doc(&f.s), z), "", "{}: the fixture: Z is outside", f.what());
        lock_delete(&mut f.s, &[b]);
        let all = f.with(&[z]);
        let c = &f.c;
        only_stays(&mut f.s, c, &all, &all, &[b], &[b], all.len());
        lock_delete(&mut f.s, &[z]);
        only_stays(&mut f.s, c, &all, &all, &[b, z], &[b, z], all.len());
    }
}

/// Case 4 (observed, F1210): a locked lane and a locked phase both stay.
#[test]
fn select_all_leaves_a_locked_lane_and_a_locked_phase() {
    for mut f in Fix::both() {
        let (b, s1) = (f.c.lanes[1], f.c.phases[0]);
        lock_delete(&mut f.s, &[b, s1]);
        let all = f.c.all();
        let c = &f.c;
        only_stays(&mut f.s, c, &all, &all, &[b, s1], &[b, s1], all.len());
    }
}

/// Case 5 (observed, F1233): two flowcharts on the page are each asked by themselves, and each leaves its locked lane.
#[test]
fn select_all_asks_each_of_two_flowcharts_by_itself() {
    for mut f in Fix::both() {
        let other = another_flowchart(&mut f.s);
        let (b, b2) = (f.c.lanes[1], other.lanes[1]);
        lock_delete(&mut f.s, &[b, b2]);
        let all = f.with(&other.all());
        let c = &f.c;
        only_stays(&mut f.s, c, &all, &all, &[b, b2], &[b, b2], all.len());
    }
}

/// Project rule from "each flowchart of the page is asked by itself": the two frames selected alone, each with a locked lane, are each asked alone.
#[test]
fn two_frames_selected_alone_are_each_asked_by_themselves() {
    for mut f in Fix::both() {
        let other = another_flowchart(&mut f.s);
        let (b, b2) = (f.c.lanes[1], other.lanes[1]);
        lock_delete(&mut f.s, &[b, b2]);
        let all = f.with(&other.all());
        let (c, named_ids) = (&f.c, [f.c.d, other.d]);
        only_stays(&mut f.s, c, &named_ids, &all, &[b, b2], &[b, b2], all.len());
    }
}

// ----, the frame alone ----------------------------------------------------------------------------------------------------------------

/// Cases 6 and 7 (observed, F1212 and F1213): every lane locked and a rectangle in one of them, free and then locked: the frame goes, and the lanes stay with the rectangle,
/// which the note does not name and the lane holds still.
#[test]
fn the_frame_goes_with_every_lane_locked_and_a_rectangle_in_one_of_them() {
    for locked_too in [false, true] {
        for mut f in Fix::both() {
            let y = f.put(1, 0.4);
            lock_delete(&mut f.s, &f.c.lanes.clone());
            if locked_too {
                lock_delete(&mut f.s, &[y]);
            }
            let (lanes, all, b, d) = (f.c.lanes.clone(), f.with(&[y]), f.c.lanes[1], f.c.d);
            let stay: Vec<u32> = lanes.iter().copied().chain([y]).collect();
            let c = &f.c;
            only_stays(&mut f.s, c, &[d], &all, &stay, &lanes, all.len());
            trial(&mut f.s, "shape.delete", &[d], |s, answer| assert!(names(s, b, y), "{answer}"));
        }
    }
}

/// Case 8 (observed, F1214): a locked lane and a locked rectangle in the free lane both stay.
#[test]
fn the_frame_goes_round_a_locked_lane_and_a_locked_rectangle_in_the_free_lane() {
    for mut f in Fix::both() {
        let (b, x) = (f.c.lanes[1], f.put(0, 0.4));
        lock_delete(&mut f.s, &[b, x]);
        let (all, d) = (f.with(&[x]), f.c.d);
        let c = &f.c;
        only_stays(&mut f.s, c, &[d], &all, &[b, x], &[b, x], all.len());
    }
}

/// Case 9 (observed, F1215): a locked rectangle in every lane, the lanes free: the rectangles stay, tied to nothing.
#[test]
fn the_frame_goes_round_a_locked_rectangle_in_every_lane() {
    for mut f in Fix::both() {
        let held: Vec<u32> = (0..f.c.lanes.len()).map(|lane| f.put(lane, 0.4)).collect();
        lock_delete(&mut f.s, &held);
        let (all, d) = (f.with(&held), f.c.d);
        let c = &f.c;
        only_stays(&mut f.s, c, &[d], &all, &held, &held, all.len());
        trial(&mut f.s, "shape.delete", &[d], |s, answer| assert!(held.iter().all(|r| ties(doc(s), *r).is_empty()), "{answer}"));
    }
}

/// Case 10 (observed, F1216 and F1217): a locked phase stays when it is the only one, and both stay when both are locked.
#[test]
fn the_frame_goes_round_every_locked_phase_even_the_only_one() {
    for mut f in Fix::both() {
        let phases = f.c.phases.clone();
        lock_delete(&mut f.s, &phases);
        let (all, d) = (f.c.all(), f.c.d);
        let c = &f.c;
        only_stays(&mut f.s, c, &[d], &all, &phases, &phases, all.len());
    }
    // A flowchart with one phase only: ours made with one, a file's with its second phase deleted.
    let mut s = blank_session();
    let made = run(&mut s, "swimlane.create", json!({"x": 1.0, "y": 8.0, "length": 6.0, "thickness": 1.5, "lanes": 2, "phases": 1}));
    let ours = Chart {
        d: one(&made, "frame"),
        l: one(&made, "lane_list"),
        lanes: crate::draw::container::swimlane::ids(&made["lanes"]),
        s: one(&made, "phase_list"),
        phases: crate::draw::container::swimlane::ids(&made["phases"]),
    };
    let mut file = Fix::of_a_file();
    run(&mut file.s, "shape.delete", json!({"ids": [file.c.phases[1]], "page": 1}));
    file.c.phases.truncate(1);
    for (mut s, c) in [(s, ours), (file.s, file.c)] {
        let s1 = c.phases[0];
        lock_delete(&mut s, &[s1]);
        let all = c.all();
        only_stays(&mut s, &c, &[c.d], &all, &[s1], &[s1], all.len());
    }
}

/// Case 11 (observed, F1238 and F1239): a locked lane that holds a free container round a rectangle, free and then locked, keeps all of it; the note names the lane alone.
#[test]
fn the_frame_goes_round_a_locked_lane_which_keeps_a_container_and_what_it_holds() {
    for locked_inside in [false, true] {
        for mut f in Fix::both() {
            let b = f.c.lanes[1];
            let (k, r) = f.container_in(1);
            lock_delete(&mut f.s, &[b]);
            if locked_inside {
                lock_delete(&mut f.s, &[r]);
            }
            let (all, d) = (f.with(&[k, r]), f.c.d);
            let c = &f.c;
            only_stays(&mut f.s, c, &[d], &all, &[b, k, r], &[b], all.len());
            trial(&mut f.s, "shape.delete", &[d], |s, answer| assert!(names(s, b, k) && names(s, k, r), "{answer}"));
        }
    }
}

/// Case 12 (observed, F1242): Lock Container on the frame changes nothing in what the frame's delete takes, with the frame alone and with Select All.
#[test]
fn lock_container_on_the_frame_changes_nothing_of_its_delete() {
    for mut f in Fix::both() {
        let (b, y) = (f.c.lanes[1], f.put(1, 0.4));
        lock_delete(&mut f.s, &[b]);
        lock_container(&mut f.s, f.c.d);
        let (all, d) = (f.with(&[y]), f.c.d);
        let c = &f.c;
        only_stays(&mut f.s, c, &[d], &all, &[b, y], &[b], all.len());
        only_stays(&mut f.s, c, &all, &all, &[b], &[b], all.len());
    }
}

// ----: the cases that no row reads, each as built -------------------------------------------------------------------------

/// Lock Container on the list of lanes: the frame alone stays whole; Select All asks each shape by its own rule, and keeps the frame, the list and the locked shape.
#[test]
fn as_built_lock_container_on_the_list_of_lanes() {
    let mut f = Fix::ours();
    let r = f.put(0, 0.4);
    lock_delete(&mut f.s, &[r]);
    run(&mut f.s, "container.lock", json!({"ids": [f.c.l], "locked": true}));
    stays_whole(&mut f.s, f.c.d, r);
    let all = f.with(&[r]);
    let stay = [f.c.d, f.c.l, r];
    keeps_the_frame_and_the_list(&mut f.s, &all, &rest(&all, &stay), &stay);
}

/// The frame or its list of lanes on a locked layer: the frame alone stays whole, and the shape on the layer is refused when it is named.
#[test]
fn as_built_the_frame_or_the_list_on_a_locked_layer() {
    let mut f = Fix::ours();
    let r = f.put(0, 0.4);
    lock_delete(&mut f.s, &[r]);
    freeze(&mut f.s, f.c.l);
    stays_whole(&mut f.s, f.c.d, r);
    let mut f = Fix::ours();
    let r = f.put(0, 0.4);
    lock_delete(&mut f.s, &[r]);
    freeze(&mut f.s, f.c.d);
    for cmd in BOTH {
        let words = refused(&mut f.s, cmd, json!({"ids": [f.c.d], "page": 1}));
        assert!(words.contains("which is locked"), "{cmd}: {words}");
    }
}

/// The list of phases with its own `LockDelete` (as built, the kind): the frame alone goes, and the list of phases stays with a locked lane, its phases going. Select All keeps
/// the frame and the list of lanes.
#[test]
fn as_built_the_list_of_phases_with_its_own_lock() {
    let mut f = Fix::ours();
    let (a, b, s_list) = (f.c.lanes[0], f.c.lanes[1], f.c.s);
    lock_delete(&mut f.s, &[s_list, b]);
    let all = f.c.all();
    let gone = [f.c.d, f.c.l, a, f.c.phases[0], f.c.phases[1]];
    goes(&mut f.s, &[f.c.d], &gone, &[s_list, b], &[s_list, b], all.len());
    let stay = [f.c.d, f.c.l, b, s_list];
    keeps_the_frame_and_the_list(&mut f.s, &all, &rest(&all, &stay), &stay);
}

/// A flowchart of one lane with a locked shape in it, the lane free and then locked: the frame stays whole; Select All keeps the frame, the list and what is locked.
#[test]
fn as_built_one_lane_with_a_locked_shape_in_it() {
    for lane_locked in [false, true] {
        let (mut s, c) = a_chart(1);
        let a = c.lanes[0];
        let r = drop_in(&mut s, a, 0.4);
        lock_delete(&mut s, &[r]);
        if lane_locked {
            lock_delete(&mut s, &[a]);
        }
        stays_whole(&mut s, c.d, if lane_locked { a } else { r });
        let all: Vec<u32> = c.all().into_iter().chain([r]).collect();
        let mut stay = vec![c.d, c.l, r];
        if lane_locked {
            stay.push(a);
        }
        keeps_the_frame_and_the_list(&mut s, &all, &rest(&all, &stay), &stay);
    }
}

/// A locked shape in a free lane that stands deeper than the lane, holds shapes of its own, or is a line: the frame alone stays
/// whole, and Select All keeps the frame, the list and that shape.
#[test]
fn as_built_a_locked_shape_deeper_than_a_free_lane_or_holding_shapes_or_a_line() {
    // A locked rectangle in a free container that stands in the free lane.
    let mut f = Fix::ours();
    let (k, r) = f.container_in(0);
    lock_delete(&mut f.s, &[r]);
    stays_whole(&mut f.s, f.c.d, r);
    let all = f.with(&[k, r]);
    let stay = [f.c.d, f.c.l, r];
    keeps_the_frame_and_the_list(&mut f.s, &all, &rest(&all, &stay), &stay);
    // A locked container in the free lane.
    let mut f = Fix::ours();
    let (k, r) = f.container_in(0);
    lock_delete(&mut f.s, &[k]);
    stays_whole(&mut f.s, f.c.d, k);
    let all = f.with(&[k, r]);
    let stay = [f.c.d, f.c.l, k];
    keeps_the_frame_and_the_list(&mut f.s, &all, &rest(&all, &stay), &stay);
    // A locked line that is a member of the free lane, as a file holds one.
    let mut f = Fix::ours();
    let wire = f.line_across(0);
    member_by_ties(&mut f.s, f.c.lanes[0], wire);
    lock_delete(&mut f.s, &[wire]);
    stays_whole(&mut f.s, f.c.d, wire);
    let all = f.with(&[wire]);
    let stay = [f.c.d, f.c.l, wire];
    keeps_the_frame_and_the_list(&mut f.s, &all, &rest(&all, &stay), &stay);
}

/// A group in a free lane with a locked member: not a locked shape of the flowchart: the group goes whole with its member, and the flowchart with it.
#[test]
fn as_built_a_group_with_a_locked_member_goes_whole_with_the_flowchart() {
    let mut f = Fix::ours();
    let (x, y) = (f.put(0, 0.3), f.put(0, 0.7));
    let g = crate::draw::protect::protect::group(&mut f.s, &[x, y]);
    member_by_ties(&mut f.s, f.c.lanes[0], g);
    lock_delete(&mut f.s, &[x]);
    let all = f.with(&[g]);
    goes(&mut f.s, &all, &all, &[], &[], all.len());
    goes(&mut f.s, &[f.c.d], &all, &[], &[], all.len());
}

/// A locked phase together with a locked shape in a free lane: the frame alone stays whole; Select All asks each list by its own rule.
#[test]
fn as_built_a_locked_phase_with_a_locked_shape_in_a_free_lane() {
    let mut f = Fix::ours();
    let (s1, r) = (f.c.phases[0], f.put(0, 0.4));
    lock_delete(&mut f.s, &[s1, r]);
    stays_whole(&mut f.s, f.c.d, r);
    let all = f.with(&[r]);
    let stay = [f.c.d, f.c.l, f.c.s, s1, r];
    keeps_the_frame_and_the_list(&mut f.s, &all, &rest(&all, &stay), &stay);
}

/// A line that a locked lane holds, in the lane itself and inside a container of the lane: the frame alone stays whole. Select All takes a free line with the rest
/// but keeps the frame, the list and the lane.
#[test]
fn as_built_a_line_that_a_locked_lane_holds() {
    for deeper in [false, true] {
        let mut f = Fix::ours();
        let b = f.c.lanes[1];
        let wire = f.line_across(1);
        let mut more = vec![wire];
        if deeper {
            let (k, r) = f.container_in(1);
            member_by_ties(&mut f.s, k, wire);
            more.extend([k, r]);
        } else {
            member_by_ties(&mut f.s, b, wire);
        }
        lock_delete(&mut f.s, &[b]);
        stays_whole(&mut f.s, f.c.d, b);
        let all = f.with(&more);
        let stay = [f.c.d, f.c.l, b];
        keeps_the_frame_and_the_list(&mut f.s, &all, &rest(&all, &stay), &stay);
    }
}

/// The frame alone with a locked lane and a locked phase together: as built, the frame goes and both stay when a lane is free.
#[test]
fn as_built_the_frame_alone_with_a_locked_lane_and_a_locked_phase() {
    let mut f = Fix::ours();
    let (b, s1, x) = (f.c.lanes[1], f.c.phases[0], f.put(0, 0.4));
    lock_delete(&mut f.s, &[b, s1]);
    let all = f.with(&[x]);
    goes(&mut f.s, &[f.c.d], &rest(&all, &[b, s1]), &[b, s1], &[b, s1], all.len());
}

/// Lock Container on the list of phases with a locked phase: no row reads it, and the frame alone stays whole, as built.
#[test]
fn as_built_lock_container_on_the_list_of_phases_with_a_locked_phase() {
    let mut f = Fix::ours();
    let s1 = f.c.phases[0];
    lock_delete(&mut f.s, &[s1]);
    run(&mut f.s, "container.lock", json!({"ids": [f.c.s], "locked": true}));
    stays_whole(&mut f.s, f.c.d, s1);
}

/// Select All with every lane locked, and with a container that a locked lane holds: as built, the frame and the list stay with the locked lanes.
#[test]
fn as_built_select_all_with_every_lane_locked_or_a_container_in_a_locked_lane() {
    let mut f = Fix::ours();
    let lanes = f.c.lanes.clone();
    lock_delete(&mut f.s, &lanes);
    let all = f.c.all();
    let stay: Vec<u32> = [f.c.d, f.c.l].into_iter().chain(lanes).collect();
    keeps_the_frame_and_the_list(&mut f.s, &all, &rest(&all, &stay), &stay);

    let mut f = Fix::ours();
    let b = f.c.lanes[1];
    let (k, r) = f.container_in(1);
    lock_delete(&mut f.s, &[b]);
    let all = f.with(&[k, r]);
    let stay = [f.c.d, f.c.l, b];
    keeps_the_frame_and_the_list(&mut f.s, &all, &rest(&all, &stay), &stay);
}

/// A locked shape that the frame holds outside every lane: as built, the frame alone goes round it and a locked lane, and Select All keeps the frame and
/// the list.
#[test]
fn as_built_a_locked_shape_that_the_frame_holds_outside_every_lane() {
    let mut f = Fix::ours();
    let b = f.c.lanes[1];
    let z = drop_shape(&mut f.s, "rectangle", 9.0, 2.0);
    member_by_ties(&mut f.s, f.c.d, z);
    lock_delete(&mut f.s, &[b, z]);
    let all = f.with(&[z]);
    goes(&mut f.s, &[f.c.d], &rest(&all, &[b, z]), &[b, z], &[z, b], all.len());
    let stay = [f.c.d, f.c.l, b, z];
    keeps_the_frame_and_the_list(&mut f.s, &all, &rest(&all, &stay), &stay);
}

/// A BPMN pool is not asked as one: Select All takes the free lane and keeps the pool, its list and the locked lane.
#[test]
fn as_built_select_all_of_a_pool() {
    let mut s = blank_session();
    let pool = one(&run(&mut s, "shape.drop", json!({"master": "bpmn.pool", "page": 1, "x": 4.0, "y": 5.0})), "id");
    let first = one(&crate::draw::container::swimlane::structure(&mut s)["lanes"][0], "id");
    let second = one(&run(&mut s, "swimlane.insert", json!({"lane": first, "where": "after"})), "id");
    lock_delete(&mut s, &[second]);
    let list = one(&crate::draw::container::swimlane::structure(&mut s), "lane_list");
    let all: Vec<u32> = doc(&s).pages.iter().find(|p| !p.background).unwrap().shapes.iter().map(|sh| sh.id).collect();
    let stay = [pool, list, second];
    keeps_the_frame_and_the_list(&mut s, &all, &rest(&all, &stay), &stay);
}
