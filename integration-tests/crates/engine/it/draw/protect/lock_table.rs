//! The table of the locks and `GUARD` (`shapes.md`): every command of the registry that edits a shape it names runs on
//! a shape of each kind that holds one lock, or one `GUARD` in a cell of its frame. What the lock or the `GUARD` holds is the same after the command, but where a rule of the
//! docs allows the change ([`ALLOWED`]). A shape that a command deletes or replaces holds nothing, except under `LockDelete`.

use std::collections::BTreeSet;

use diacraft_doc::{CellAddr, Document, Owner, Resolver, RowKey, SectionKey, SheetRef};
use diacraft_engine::draw::shape_corners;
use diacraft_engine::{Session, command_specs, param_keys};
use serde_json::{Value as Json, json};

use crate::cmd::command_sweep::declared_default_size;
use crate::draw::pen::draw_tools::on_page;
use crate::draw::protect::protect::{line, lock};
use crate::draw::shapes::edit::{doc, drop_shape, id_of};
use crate::{blank_session, run};

/// The kinds of shape a row runs on. The first two are drawn: a line of one segment (one-dimensional) and an open path.
const KINDS: [&str; 6] = ["line", "path", "rectangle", "master", "pentagon", "connector"];

/// The Protection cells a command of the table may run into.
const LOCKS: [&str; 11] = [
    "LockWidth",
    "LockHeight",
    "LockAspect",
    "LockMoveX",
    "LockMoveY",
    "LockRotate",
    "LockBegin",
    "LockEnd",
    "LockVtxEdit",
    "LockCalcWH",
    "LockDelete",
];

/// The cells of the frame that a `GUARD` is put in, one at a time, where the shape has them.
const GUARDED: [&str; 16] = [
    "PinX",
    "PinY",
    "Width",
    "Height",
    "LocPinX",
    "LocPinY",
    "Angle",
    "FlipX",
    "FlipY",
    "BeginX",
    "BeginY",
    "EndX",
    "EndY",
    "Geometry1.X1",
    "Geometry1.X2",
    "Geometry1.Y2",
];

const ROWS: &[Row] = &[
    row("move", "shape.move", |_, i| json!({"ids": [i.s, i.o], "dx": 0.5, "dy": 0.25, "page": 1})),
    row("move_by", "shape.move_by", |_, i| json!({"ids": [i.s, i.o], "dx": 0.5, "dy": 0.25, "page": 1})),
    row("resize", "shape.resize", |s, i| {
        let (x, y, w, h) = stretched(s, &[i.s, i.o]);
        json!({"ids": [i.s, i.o], "x": x, "y": y, "width": w, "height": h, "page": 1})
    }),
    row("resize one", "shape.resize", |s, i| {
        let (x, y, w, h) = stretched(s, &[i.s]);
        json!({"id": i.s, "x": x, "y": y, "width": w, "height": h, "page": 1})
    }),
    row("size", "shape.size", |_, i| json!({"ids": [i.s], "width": 1.7, "height": 0.9, "page": 1})),
    row("place", "shape.place", |_, i| json!({"ids": [i.s], "x": 4.0, "y": 4.0, "page": 1})),
    row("pin", "shape.pin", |_, i| json!({"ids": [i.s], "at": "top-left", "page": 1})),
    row("set_end", "shape.set_end", |_, i| json!({"id": i.s, "end": "end", "x": 6.0, "y": 2.0, "page": 1})),
    row("set_length", "shape.set_length", |_, i| json!({"id": i.s, "length": 3.5, "page": 1})),
    row("rotate", "shape.rotate", |_, i| json!({"ids": [i.s], "by": 90, "page": 1})),
    row("rotate about", "shape.rotate", |_, i| json!({"ids": [i.s, i.o], "by": 90, "about": {"x": 4.0, "y": 4.0}, "page": 1})),
    row("flip", "shape.flip", |_, i| json!({"ids": [i.s], "axis": "horizontal", "page": 1})),
    row("flip vertical", "shape.flip", |_, i| json!({"ids": [i.s, i.o], "axis": "vertical", "page": 1})),
    row("align", "shape.align", |_, i| json!({"ids": [i.o, i.s], "how": "bottom", "page": 1})),
    row("distribute across", "shape.distribute", |_, i| json!({"ids": [i.o, i.s, i.o2], "how": "space_across", "page": 1})),
    row("distribute down", "shape.distribute", |_, i| json!({"ids": [i.o, i.s, i.o2], "how": "space_down", "page": 1})),
    row("rotate_diagram", "shape.rotate_diagram", |s, i| {
        joined(s, i.s, i.o);
        json!({"how": "rotate_right", "ids": [i.s], "page": 1})
    }),
    row("move_off_page_breaks", "shape.move_off_page_breaks", |_, i| json!({"ids": [i.s]})),
    row("autospace", "shape.autospace", |s, i| {
        joined(s, i.o, i.s);
        json!({"ids": [i.s, i.o], "page": 1})
    }),
    row("autoalign", "shape.autoalign", |s, i| {
        joined(s, i.o, i.s);
        json!({"ids": [i.s], "page": 1})
    }),
    row("autoalign_space", "shape.autoalign_space", |s, i| {
        joined(s, i.o, i.s);
        json!({"ids": [i.s], "page": 1})
    }),
    row("close", "shape.close", |_, i| json!({"id": i.s, "page": 1})),
    row("draw continue end", "shape.draw", |s, i| {
        let at = last_point(s, i.s);
        pen(i, [at, (at.0, at.1 + 1.0)])
    }),
    row("draw continue start", "shape.draw", |s, i| {
        let at = point(s, i.s, 0);
        pen(i, [at, (at.0, at.1 - 0.5)])
    }),
    row("vertex_move", "shape.vertex_move", |s, i| {
        let at = point(s, i.s, 1);
        json!({"id": i.s, "section": 0, "row": 2, "x": at.0 + 0.3, "y": at.1 + 0.3, "page": 1})
    }),
    row("vertex_add", "shape.vertex_add", |s, i| {
        let at = middle(s, i.s, 0.0);
        json!({"id": i.s, "x": at.0, "y": at.1, "page": 1})
    }),
    row("vertex_delete", "shape.vertex_delete", |_, i| json!({"id": i.s, "section": 0, "row": 2, "page": 1})),
    row("segment_bend", "shape.segment_bend", |s, i| {
        let at = middle(s, i.s, 0.3);
        json!({"id": i.s, "section": 0, "row": 2, "x": at.0, "y": at.1, "page": 1})
    }),
    row("arc_eccentricity", "shape.arc_eccentricity", |s, i| {
        let at = middle(s, i.s, 0.3);
        tried(s, "shape.segment_bend", &json!({"id": i.s, "section": 0, "row": 2, "x": at.0, "y": at.1, "page": 1}));
        json!({"id": i.s, "section": 0, "row": 2, "angle": 30, "ratio": 2, "page": 1})
    }),
    row("fit_curve", "shape.fit_curve", |s, i| {
        // A line of two segments that lie on one straight line: there is something to fit, whatever the subject holds.
        let dense = draw(s, "line", json!([[7, 2], [8, 2]]));
        tried(s, "shape.draw", &json!({"page": 1, "tool": "line", "points": [[8, 2], [9, 2]], "continue": dense}));
        json!({"ids": [i.s, dense], "tolerance": 0.2, "page": 1})
    }),
    row("union", "shape.union", |_, i| json!({"ids": [i.s, i.h], "page": 1})),
    row("combine", "shape.combine", |_, i| json!({"ids": [i.s, i.h], "page": 1})),
    row("fragment", "shape.fragment", |_, i| json!({"ids": [i.s, i.h], "page": 1})),
    row("intersect", "shape.intersect", |_, i| json!({"ids": [i.s, i.h], "page": 1})),
    row("subtract", "shape.subtract", |_, i| json!({"ids": [i.s, i.h], "page": 1})),
    row("subtract from other", "shape.subtract", |_, i| json!({"ids": [i.h, i.s], "page": 1})),
    row("join", "shape.join", |_, i| json!({"ids": [i.s, i.h], "page": 1})),
    row("trim", "shape.trim", |_, i| json!({"ids": [i.s, i.h], "page": 1})),
    row("offset", "shape.offset", |_, i| json!({"ids": [i.s], "distance": 0.1, "page": 1})),
    row("update_alignment_box", "shape.update_alignment_box", |_, i| json!({"ids": [i.s], "page": 1})),
    row("restore_default_size", "shape.restore_default_size", |s, i| {
        tried(s, "sheet.add_section", &json!({"id": i.s, "section": "User"}));
        for (name, size) in [("DefaultWidth", "3 in"), ("DefaultHeight", "2 in")] {
            tried(s, "sheet.add_row", &json!({"id": i.s, "section": "User", "name": name}));
            tried(s, "sheet.set_cell", &json!({"id": i.s, "cell": format!("User.{name}.Value"), "formula": size}));
        }
        json!({"id": i.s, "page": 1})
    }),
    row("delete", "shape.delete", |_, i| json!({"ids": [i.s], "page": 1})),
    row("cut", "edit.cut", |_, i| json!({"ids": [i.s], "page": 1})),
    row("transfer_page", "shape.transfer_page", |_, i| json!({"ids": [i.s], "page": 1, "to": i.p2})),
    row("change", "shape.change", |_, i| json!({"ids": [i.s], "master": "ellipse", "page": 1})),
    row("group", "shape.group", |_, i| json!({"ids": [i.s, i.o], "page": 1})),
    row("group one", "shape.group", |_, i| json!({"ids": [i.s], "page": 1})),
    row("ungroup", "shape.ungroup", |s, i| {
        let group = grouped(s, &[i.s, i.h]);
        json!({"ids": [group], "page": 1})
    }),
    row("add_to_group", "shape.add_to_group", |s, i| {
        let group = grouped(s, &[i.o, i.o2]);
        json!({"group": group, "ids": [i.s], "page": 1})
    }),
    row("remove_from_group", "shape.remove_from_group", |s, i| {
        grouped(s, &[i.s, i.h]);
        json!({"ids": [i.s], "page": 1})
    }),
    row("reverse_ends", "connector.reverse_ends", |_, i| json!({"id": i.s, "page": 1})),
    row("reconnect", "connector.reconnect", |_, i| json!({"id": i.s, "end": "end", "target": {"x": 6.0, "y": 2.0}, "page": 1})),
    row("edit_path", "connector.edit_path", |_, i| json!({"id": i.s, "leg": 1, "to": 3.0, "page": 1})),
    row("reset", "connector.reset", |_, i| json!({"ids": [i.s], "page": 1})),
    row("style", "connector.style", |_, i| json!({"style": "straight", "ids": [i.s], "page": 1})),
    row("reroute", "connector.reroute", |_, i| json!({"ids": [i.s], "mode": "freely", "page": 1})),
    row("set_text", "shape.set_text", |_, i| json!({"id": i.s, "text": "other words"})),
    row("insert text", "text.insert", |_, i| json!({"id": i.s, "text": "y"})),
    row("block_move", "text.block_move", |s, i| {
        with_text(s, i.s);
        json!({"id": i.s, "dx": 0.2, "dy": 0.1, "page": 1})
    }),
    row("block_resize", "text.block_resize", |s, i| {
        with_text(s, i.s);
        let (x, y, ..) = joint_box(s, &[i.s]);
        json!({"id": i.s, "x": x, "y": y, "width": 1.0, "height": 0.5, "page": 1})
    }),
    row("block_rotate", "text.block_rotate", |s, i| {
        with_text(s, i.s);
        json!({"id": i.s, "by": 30, "page": 1})
    }),
    row("text format", "text.format", |s, i| {
        with_text(s, i.s);
        json!({"ids": [i.s], "size": 24, "page": 1})
    }),
    row("set_behavior", "shape.set_behavior", |_, i| json!({"ids": [i.s], "placement": "route_around"})),
    row("rename", "shape.rename", |_, i| json!({"id": i.s, "name": "Subject", "page": 1})),
    row("order", "shape.order", |_, i| json!({"ids": [i.s], "to": "front", "page": 1})),
    row("alt_text", "shape.alt_text", |_, i| json!({"id": i.s, "title": "words"})),
    row("container", "container.add", |_, i| json!({"ids": [i.s], "page": 1})),
    row("callout", "callout.insert", |_, i| json!({"ids": [i.s], "page": 1})),
    row("sketch", "shape.sketch", |_, i| json!({"ids": [i.s], "on": true, "page": 1})),
    row(
        "array",
        "shape.array",
        |_, i| json!({"ids": [i.s], "rows": 2, "row_spacing": -1.0, "columns": 2, "column_spacing": 1.0, "between": "centers", "match_rotation": false, "page": 1}),
    ),
    row("duplicate", "shape.duplicate", |_, i| json!({"ids": [i.s], "page": 1})),
    row("connection_points", "shape.connection_points", |_, i| json!({"id": i.s, "action": "double"})),
    row("format", "shape.format", |_, i| json!({"ids": [i.s], "weight": 3, "page": 1})),
    row("quick_style", "shape.quick_style", |s, i| {
        tried(s, "theme.apply", &json!({"theme": "tidepool", "page": 1}));
        json!({"ids": [i.s], "row": 2, "column": 2, "page": 1})
    }),
    row("gradient", "shape.gradient", |_, i| json!({"ids": [i.s], "on": true, "page": 1})),
    row("shadow", "shape.shadow", |_, i| json!({"ids": [i.s], "on": true, "page": 1})),
    row("reflection", "shape.reflection", |_, i| json!({"ids": [i.s], "size": 50, "page": 1})),
    row("glow", "shape.glow", |_, i| json!({"ids": [i.s], "size": 5, "page": 1})),
    row("soft_edges", "shape.soft_edges", |_, i| json!({"ids": [i.s], "size": 2.5, "page": 1})),
    row("bevel", "shape.bevel", |_, i| json!({"ids": [i.s], "top": "round", "page": 1})),
    row("rotation_3d", "shape.rotation_3d", |_, i| json!({"ids": [i.s], "x": 30, "page": 1})),
];

/// Commands with a parameter `id` or `ids` that the table does not run, each with why. A name that ends in `*` is a prefix.
const NOT_IN_TABLE: &[(&str, &str)] = &[
    ("calendar.configure", "rebuilds a calendar"),
    ("callout.attach", "ties a callout"),
    ("callout.detach", "unties a callout"),
    ("callout.fields", "text of a callout"),
    ("comment.add", "a comment"),
    ("connector.line_jumps", "line jump cells"),
    ("container.style", "a container"),
    ("container.heading", "a container"),
    ("container.margin", "a container"),
    ("container.fit", "a container"),
    ("container.auto_resize", "a container"),
    ("container.lock", "a container"),
    ("container.disband", "a container"),
    ("container.add_member", "a container"),
    ("container.attach_edge", "a container"),
    ("data_graphic.*", "data graphics"),
    ("edit.copy*", "changes no shape"),
    ("edit.replace", "text"),
    ("gantt.*", "a Gantt chart"),
    ("garden.repeat", "a plant repeat"),
    ("guide.*", "guides"),
    ("hyperlink.*", "links"),
    ("layer.assign", "layers"),
    ("list.*", "lists"),
    ("master.alt_text", "a master"),
    ("orgchart.*", "an organization chart"),
    ("page.*", "pages: `id` is a page"),
    ("shape.allow_themes", "theme cells"),
    ("shape.convert_to_group", "converts a picture only"),
    ("shape.move_control", "drags a control handle: writes its Controls cells"),
    ("shape.protect", "sets the locks"),
    ("shape.remove_theme", "theme cells"),
    ("shape.run_action", "Neither `GUARD` nor a lock stops what a formula sets"),
    ("shape.set_screen_tip", "a tip"),
    ("shapedata.*", "Shape Data"),
    ("sheet.*", "No lock bars the ShapeSheet"),
    ("spelling.*", "text"),
    ("stencil.*", "stencils"),
    ("style.rename", "a style"),
    ("swimlane.*", "swimlanes"),
    ("text.insert_field", "text fields"),
    ("text.update_fields", "text fields"),
    ("timeline.configure", "a timeline"),
];

/// The kinds whose shapes are two-dimensional.
const TWO_D: &[&str] = &["path", "rectangle", "master", "pentagon"];

const EDITS_A_PATH: &[&str] = &[
    "vertex_move",
    "vertex_add",
    "vertex_delete",
    "segment_bend",
    "arc_eccentricity",
    "draw continue end",
    "draw continue start",
    "close",
    "fit_curve",
];

const ALLOWED: &[Allowed] = &[
    Allowed {
        kinds: &["connector"],
        rows: &[],
        checks: &["LockVtxEdit", "GUARD Geometry"],
        rule: "connectors.md: the route is written as Geometry rows of constants, by the command",
    },
    Allowed {
        kinds: TWO_D,
        rows: EDITS_A_PATH,
        checks: &["LockWidth", "LockHeight", "LockAspect"],
        rule: "The size locks are read by shape.resize, shape.size and Restore Default Size",
    },
    Allowed {
        kinds: TWO_D,
        rows: &["set_end", "set_length", "reconnect", "reverse_ends", "update_alignment_box"],
        checks: &["LockWidth", "LockHeight", "LockAspect"],
        rule: "The size locks are read by shape.resize, shape.size and Restore Default Size",
    },
    Allowed {
        kinds: &[],
        rows: &[
            "resize",
            "resize one",
            "size",
            "restore_default_size",
            "rotate",
            "rotate about",
            "flip",
            "flip vertical",
            "pin",
            "set_end",
            "set_length",
            "reconnect",
            "update_alignment_box",
            "change",
        ],
        checks: &["LockMoveX", "LockMoveY"],
        rule: "Shape.move, shape.place and shape.align read the move locks",
    },
    Allowed {
        kinds: &[],
        rows: EDITS_A_PATH,
        checks: &["LockMoveX", "LockMoveY"],
        rule: "Shape.move, shape.place and shape.align read the move locks",
    },
    Allowed {
        kinds: &[],
        rows: &["autospace", "move_off_page_breaks"],
        checks: &["LockMoveX", "LockMoveY"],
        rule: ", what is not a person's move reads no lock: Auto Space and Move off Page Breaks",
    },
    Allowed {
        kinds: &["line"],
        rows: EDITS_A_PATH,
        checks: &["LockHeight", "LockAspect"],
        rule: "The size locks are not read by an edit that makes a drawn line two-dimensional, and only then has it a height",
    },
    Allowed {
        kinds: &[],
        rows: &["subtract", "subtract from other"],
        checks: &["LockWidth", "LockHeight", "LockAspect", "LockMoveX", "LockMoveY"],
        rule: "draw.md, shape.subtract, The locks: it reads LockDelete and LockVtxEdit",
    },
    Allowed {
        kinds: &[],
        rows: &["set_end", "set_length", "reconnect", "reverse_ends", "resize", "resize one", "size", "restore_default_size", "change"],
        checks: &["LockRotate"],
        rule: "LockRotate bars a turn and a flip",
    },
    Allowed { kinds: &[], rows: EDITS_A_PATH, checks: &["LockRotate"], rule: "LockRotate bars a turn and a flip" },
    Allowed {
        kinds: &[],
        rows: &[
            "move",
            "move_by",
            "place",
            "align",
            "distribute across",
            "distribute down",
            "rotate_diagram",
            "autospace",
            "autoalign",
            "autoalign_space",
            "move_off_page_breaks",
        ],
        checks: &["LockBegin", "LockEnd"],
        rule: "A move of the whole line is a move, held by LockMoveX and LockMoveY only",
    },
    Allowed {
        kinds: &[],
        rows: &["change"],
        checks: &["LockWidth", "LockHeight", "LockAspect", "LockVtxEdit", "GUARD Width", "GUARD Height", "GUARD LocPin", "GUARD Geometry"],
        rule: "Shape.change puts a shape of the master in the old one's place, with that master's geometry, local pin and size; its lock is LockReplace",
    },
    Allowed {
        kinds: &[],
        rows: &["reverse_ends"],
        checks: &["LockWidth", "LockVtxEdit", "GUARD Geometry"],
        rule: "Keeps the drawing, the same line walked the other way",
    },
    Allowed {
        kinds: &[],
        rows: &["subtract", "subtract from other", "fit_curve"],
        checks: &["GUARD Geometry"],
        rule: "draw.md, shape.fit_curve and shape.subtract: the sections are replaced, and a formula in a row of a replaced section is not kept, a GUARD neither",
    },
];

/// The shapes of a sheet of one kind: the subject `s`, two shapes away from it, one that overlaps it, and a second page.
struct Ids {
    s: u32,
    o: u32,
    o2: u32,
    h: u32,
    p2: u32,
}

/// One row of the table: a call of a command on the subject, with what it needs first. `name` is what [`ALLOWED`] names it by.
struct Row {
    name: &'static str,
    cmd: &'static str,
    params: Params,
}

/// What a rule of the docs allows: in shapes of `kinds` (all when empty), the calls `rows` (all when empty) change what the checks that start with one of `checks` hold.
struct Allowed {
    kinds: &'static [&'static str],
    rows: &'static [&'static str],
    checks: &'static [&'static str],
    rule: &'static str,
}

#[derive(Clone, Copy)]
enum Check {
    Lock(&'static str),
    Guard(&'static str),
}

type Params = fn(&mut Session, &Ids) -> Json;

impl Check {
    fn name(self) -> String {
        match self {
            Check::Lock(name) => name.to_owned(),
            Check::Guard(cell) => format!("GUARD {cell}"),
        }
    }
}

const fn row(name: &'static str, cmd: &'static str, params: Params) -> Row {
    Row { name, cmd, params }
}

/// The answer of a call, `None` when it is refused: a setup that a lock refuses leaves the row nothing to do.
fn tried(s: &mut Session, cmd: &str, params: &Json) -> Option<Json> {
    s.execute(cmd, params).ok()
}

fn made(s: &mut Session, cmd: &str, params: Json) -> u32 {
    tried(s, cmd, &params).and_then(|a| a["id"].as_u64()).and_then(|id| u32::try_from(id).ok()).unwrap_or(0)
}

fn draw(s: &mut Session, tool: &str, points: Json) -> u32 {
    id_of(&run(s, "shape.draw", json!({"page": 1, "tool": tool, "points": points})))
}

/// The box of shapes `ids` on page 1: its lower-left corner and size.
fn joint_box(s: &Session, ids: &[u32]) -> (f64, f64, f64, f64) {
    let corners: Vec<(f64, f64)> = ids.iter().filter_map(|id| shape_corners(doc(s), 1, *id)).flatten().collect();
    let (mut x0, mut y0, mut x1, mut y1) = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
    for (x, y) in corners {
        (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x), y1.max(y));
    }
    (x0, y0, (x1 - x0).max(0.5), (y1 - y0).max(0.5))
}

/// The box of `ids` made half as large again.
fn stretched(s: &Session, ids: &[u32]) -> (f64, f64, f64, f64) {
    let (x, y, w, h) = joint_box(s, ids);
    (x, y, w * 1.5, h * 1.5)
}

/// Point `n` of the path the subject draws.
fn point(s: &Session, id: u32, n: usize) -> (f64, f64) {
    on_page(doc(s), id).get(n).copied().unwrap_or((0.0, 0.0))
}

fn last_point(s: &Session, id: u32) -> (f64, f64) {
    on_page(doc(s), id).last().copied().unwrap_or((0.0, 0.0))
}

/// The middle of the first segment of the subject, and a place beside it.
fn middle(s: &Session, id: u32, beside: f64) -> (f64, f64) {
    let (a, b) = (point(s, id, 0), point(s, id, 1));
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let length = dx.hypot(dy).max(1.0e-9);
    ((a.0 + b.0) / 2.0 - dy / length * beside, (a.1 + b.1) / 2.0 + dx / length * beside)
}

/// Shapes `ids` grouped, and the group's id (0 when the group is refused).
fn grouped(s: &mut Session, ids: &[u32]) -> u32 {
    made(s, "shape.group", json!({"ids": ids, "page": 1}))
}

/// A connector from shape `from` to shape `to`, where the two can be joined.
fn joined(s: &mut Session, from: u32, to: u32) {
    tried(s, "connector.add", &json!({"from": {"id": from}, "to": {"id": to}, "page": 1}));
}

fn with_text(s: &mut Session, id: u32) {
    tried(s, "shape.set_text", &json!({"id": id, "text": "words"}));
}

fn pen(i: &Ids, points: [(f64, f64); 2]) -> Json {
    let points: Vec<[f64; 2]> = points.iter().map(|p| [p.0, p.1]).collect();
    json!({"page": 1, "tool": "line", "points": points, "continue": i.s})
}

fn round(v: f64) -> String {
    #[expect(clippy::cast_possible_truncation, reason = "a length of a drawing in millionths")]
    let units = (v * 1.0e6).round() as i64;
    units.to_string()
}

/// The sheet of shape `id` on page `page`, with a resolver for it.
fn sheet_of(d: &Document, page: u32, id: u32) -> Option<SheetRef> {
    d.find_shape(Owner::Page(page), id).map(SheetRef::Shape)
}

/// The formula a cell holds, or its value: of a direct cell, or of `Geometry1.X2`.
fn held(d: &Document, page: u32, id: u32, cell: &str) -> Option<String> {
    let res = Resolver::new(d);
    let sheet = sheet_of(d, page, id)?;
    // The formula is the one in force, the master's where the shape's own cell says `Inh`; the value is the shape's.
    let text = |formula: Option<&str>, value: Option<f64>| match formula {
        Some(f) if !f.is_empty() => Some(f.to_owned()),
        _ => value.map(|v| v.to_string()),
    };
    if let Some(rest) = cell.strip_prefix("Geometry1.") {
        let (name, row) = rest.split_at(1);
        let row = RowKey::Ix(row.parse().ok()?);
        let rows = res.effective_rows(&sheet, &SectionKey::new("Geometry", Some(0)))?;
        let found = &rows.iter().find(|r| r.key == row)?.cells.iter().find(|(n, _)| n.as_str() == name)?.1;
        return text(found.formula.cell.and_then(|c| c.formula.text()), found.value.cell?.value.as_ref().and_then(|v| v.number()));
    }
    let found = res.resolve(&sheet, &CellAddr::direct(cell))?;
    text(found.formula.cell.and_then(|c| c.formula.text()), found.value.cell?.value.as_ref().and_then(|v| v.number()))
}

/// Every cell of every `Geometry` section, by section and row: its formula, or its value.
fn geometry(d: &Document, sheet: &SheetRef) -> Vec<String> {
    let res = Resolver::new(d);
    let mut out = Vec::new();
    for key in res.effective_sections(sheet, "Geometry").unwrap_or_default() {
        for row in res.effective_rows(sheet, &key).unwrap_or_default() {
            for (name, cell) in &row.cells {
                let Some(found) = cell.value.cell else { continue };
                let text = match (cell.formula.cell.and_then(|c| c.formula.text()), found.value.as_ref()) {
                    (Some(f), _) if !f.is_empty() => f.to_owned(),
                    (_, Some(v)) => v.number().map_or_else(|| v.text().to_owned(), round),
                    _ => continue,
                };
                out.push(format!("{key:?} {:?} {} = {text}", row.key, name.as_str()));
            }
        }
    }
    out
}

/// What `check` reads of the subject `id` on page `page`: `None` when the shape is gone.
fn read(s: &Session, page: u32, id: u32, check: Check) -> Option<Vec<String>> {
    let d = doc(s);
    let sheet = sheet_of(d, page, id)?;
    let res = Resolver::new(d);
    let cell_number =
        |cell: &str| res.resolve(&sheet, &CellAddr::direct(cell)).and_then(|f| f.value.cell.and_then(|c| c.value.as_ref()).and_then(|v| v.number()));
    let c = shape_corners(d, page, id)?;
    let one_d = cell_number("BeginX").is_some();
    // The ends of a line: its cells on the page itself, and in a group, whose cells are the group's, the middles of the two short sides of its box.
    let ends = if one_d && d.find_shape(Owner::Page(page), id).is_some_and(|at| at.path.len() == 1) {
        let at = |x: &str, y: &str| (cell_number(x).unwrap_or(0.0), cell_number(y).unwrap_or(0.0));
        [at("BeginX", "BeginY"), at("EndX", "EndY")]
    } else {
        let half = |a: (f64, f64), b: (f64, f64)| ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
        [half(c[0], c[3]), half(c[1], c[2])]
    };
    let distance = |a: (f64, f64), b: (f64, f64)| (b.0 - a.0).hypot(b.1 - a.1);
    let point = |p: (f64, f64)| vec![round(p.0), round(p.1)];
    let mean = |pick: fn(&(f64, f64)) -> f64| round(c.iter().map(pick).sum::<f64>() / 4.0);
    Some(match check {
        Check::Guard(cell) => vec![held(d, page, id, cell).unwrap_or_else(|| "no cell".to_owned())],
        Check::Lock(name) => match name {
            "LockWidth" if one_d => point((ends[1].0 - ends[0].0, ends[1].1 - ends[0].1)),
            "LockWidth" => vec![round(distance(c[0], c[1]))],
            "LockHeight" if one_d => Vec::new(),
            "LockHeight" => vec![round(distance(c[1], c[2]))],
            "LockAspect" if one_d => Vec::new(),
            "LockAspect" => vec![round(distance(c[0], c[1]) / distance(c[1], c[2]).max(1.0e-9))],
            "LockMoveX" => vec![mean(|p| p.0)],
            "LockMoveY" => vec![mean(|p| p.1)],
            "LockRotate" => ["Angle", "FlipX", "FlipY"].iter().map(|n| round(cell_number(n).unwrap_or(0.0))).collect(),
            "LockBegin" if one_d => point(ends[0]),
            "LockEnd" if one_d => point(ends[1]),
            "LockVtxEdit" => geometry(d, &sheet),
            "LockCalcWH" => vec![round(cell_number("Width").unwrap_or(0.0)), round(cell_number("Height").unwrap_or(0.0))],
            _ => Vec::new(),
        },
    })
}

/// Whether `check` applies to the call on a shape of kind `kind`: `LockCalcWH` holds the box of a shape whose points are edited. A drawn line is left out of the rows of
/// `connector.reset` and `connector.style`: the connector commands are for connectors only. The refusal is not built yet; the case comes into the table with it.
fn applies(kind: &str, check: Check, row: &Row) -> bool {
    if kind == "line" && matches!(row.cmd, "connector.reset" | "connector.style") {
        return false;
    }
    !matches!(check, Check::Lock("LockCalcWH")) || (EDITS_A_PATH.contains(&row.name) && row.name != "fit_curve")
}

fn allowed(kind: &str, row: &Row, check: &str) -> bool {
    ALLOWED.iter().any(|a| {
        (a.kinds.is_empty() || a.kinds.contains(&kind))
            && (a.rows.is_empty() || a.rows.contains(&row.name))
            && a.checks.iter().any(|c| check.starts_with(c))
    })
}

/// A drawing with a subject of kind `kind`.
fn drawing(kind: &str) -> (Session, Ids) {
    let mut s = blank_session();
    let subject = match kind {
        "line" => draw(&mut s, "line", json!([[1, 1], [3, 1]])),
        "path" => {
            let id = draw(&mut s, "line", json!([[1, 1], [3, 1]]));
            run(&mut s, "shape.draw", json!({"page": 1, "tool": "line", "points": [[3, 1], [3, 2]], "continue": id}));
            id
        }
        "rectangle" => draw(&mut s, "rectangle", json!([[1, 3], [3, 4]])),
        "master" => drop_shape(&mut s, "rectangle", 5.0, 3.0),
        "pentagon" => drop_shape(&mut s, "pentagon", 9.0, 3.0),
        _ => line(&mut s, (1.0, 5.0), (4.0, 6.0)),
    };
    let o = draw(&mut s, "ellipse", json!([[5, 5], [6, 6]]));
    let o2 = draw(&mut s, "ellipse", json!([[7, 6], [8, 7]]));
    let (x, y, w, h) = joint_box(&s, &[subject]);
    let (mx, my) = (x + w / 2.0, y + h / 2.0);
    let h_id = draw(&mut s, "rectangle", json!([[mx, my - 0.5], [mx + 1.0, my + 0.5]]));
    let p2 = id_of(&run(&mut s, "page.add", json!({"name": "Second"})));
    (s, Ids { s: subject, o, o2, h: h_id, p2 })
}

fn steps(s: &Session) -> usize {
    s.history().map_or(0, |h| h.undo_len())
}

fn undo_to(s: &mut Session, base: usize) {
    while steps(s) > base {
        run(s, "edit.undo", json!({}));
    }
}

/// Where the subject is after a call: its page and id. `shape.change` and `shape.transfer_page` answer the new ids.
fn followed(row: &Row, answer: Option<&Json>, ids: &Ids) -> (u32, u32) {
    let number = |v: &Json| v.as_u64().and_then(|id| u32::try_from(id).ok());
    let renumbered =
        |a: &Json| a["renumbered"].as_array()?.iter().find(|pair| number(&pair["was"]) == Some(ids.s)).and_then(|pair| number(&pair["now"]));
    match (row.name, answer) {
        ("transfer_page", Some(a)) => (ids.p2, number(&a["ids"][0]).unwrap_or(ids.s)),
        ("change", Some(a)) => (1, renumbered(a).unwrap_or(ids.s)),
        _ => (1, ids.s),
    }
}

/// Runs every row on the sheet, and says which changed what `check` holds with no rule that allows it.
fn check_rows(s: &mut Session, ids: &Ids, kind: &str, check: Check, faults: &mut BTreeSet<String>) {
    let name = check.name();
    for row in ROWS {
        if !applies(kind, check, row) || allowed(kind, row, &name) {
            continue;
        }
        let base = steps(s);
        let params = (row.params)(s, ids);
        if let Some(before) = read(s, 1, ids.s, check) {
            let answer = s.execute(row.cmd, &params).ok();
            let (page, id) = followed(row, answer.as_ref(), ids);
            match read(s, page, id, check) {
                Some(after) if after != before => {
                    let differ: Vec<&String> = after.iter().filter(|a| !before.contains(a)).take(3).collect();
                    let was: Vec<&String> = before.iter().filter(|b| !after.contains(b)).take(3).collect();
                    faults.insert(format!("{kind} | {name} | {} ({}): {was:?} became {differ:?}", row.name, row.cmd));
                }
                None if matches!(check, Check::Lock("LockDelete")) => {
                    faults.insert(format!("{kind} | {name} | {} ({}): the shape is gone", row.name, row.cmd));
                }
                _ => {}
            }
        }
        undo_to(s, base);
    }
}

/// Every lock and every `GUARD` on a shape of one kind.
fn table(kind: &str) {
    let _declared = declared_default_size();
    let mut faults = BTreeSet::new();
    for name in LOCKS {
        let (mut s, ids) = drawing(kind);
        lock(&mut s, ids.s, name, "1");
        check_rows(&mut s, &ids, kind, Check::Lock(name), &mut faults);
    }
    for cell in GUARDED {
        let (mut s, ids) = drawing(kind);
        let Some(was) = held(doc(&s), 1, ids.s, cell) else { continue };
        let guarded = if was.starts_with("GUARD(") { was } else { format!("GUARD({was})") };
        run(&mut s, "sheet.set_cell", json!({"id": ids.s, "page": 1, "cell": cell, "formula": guarded}));
        check_rows(&mut s, &ids, kind, Check::Guard(cell), &mut faults);
    }
    assert!(faults.is_empty(), "a lock or a GUARD does not hold:\n{}", faults.into_iter().collect::<Vec<_>>().join("\n"));
}

#[test]
fn a_drawn_line_keeps_what_its_locks_and_guards_hold() {
    table("line");
}

#[test]
fn a_drawn_path_keeps_what_its_locks_and_guards_hold() {
    table("path");
}

#[test]
fn a_drawn_rectangle_keeps_what_its_locks_and_guards_hold() {
    table("rectangle");
}

#[test]
fn an_instance_of_a_rectangle_keeps_what_its_locks_and_guards_hold() {
    table("master");
}

#[test]
fn an_instance_of_a_pentagon_keeps_what_its_locks_and_guards_hold() {
    table("pentagon");
}

#[test]
fn a_connector_keeps_what_its_locks_and_guards_hold() {
    table("connector");
}

/// A row whose parameters are wrong would test nothing: each runs, on a shape of some kind with no lock.
#[test]
fn every_row_of_the_table_runs_on_some_shape() {
    let _declared = declared_default_size();
    let mut never: BTreeSet<&str> = ROWS.iter().map(|r| r.name).collect();
    let mut last = Vec::new();
    for kind in KINDS {
        let (mut s, ids) = drawing(kind);
        for row in ROWS {
            let base = steps(&s);
            let params = (row.params)(&mut s, &ids);
            match s.execute(row.cmd, &params) {
                Ok(_) => {
                    never.remove(row.name);
                }
                Err(e) if never.contains(row.name) => last.push(format!("{kind} | {}: {e}", row.name)),
                Err(_) => {}
            }
            undo_to(&mut s, base);
        }
    }
    let why: Vec<&String> = last.iter().filter(|l| never.iter().any(|n| l.contains(&format!("| {n}:")))).collect();
    assert!(never.is_empty(), "rows that ran on no shape: {never:?}\n{why:#?}");
}

#[test]
fn every_command_that_names_a_shape_is_in_the_table_or_says_why_not() {
    let listed = |id: &str| {
        ROWS.iter().any(|r| r.cmd == id) || NOT_IN_TABLE.iter().any(|(name, _)| name.strip_suffix('*').map_or(*name == id, |p| id.starts_with(p)))
    };
    let missing: Vec<&str> = command_specs()
        .iter()
        .filter(|c| c.journal && param_keys(c.params).is_ok_and(|k| k.contains(&"id") || k.contains(&"ids")))
        .map(|c| c.id)
        .filter(|id| !listed(id))
        .collect();
    assert!(missing.is_empty(), "add these to the table of lock_table.rs, or say why not: {missing:?}");
    assert!(ALLOWED.iter().all(|a| !a.rule.is_empty() && !a.checks.is_empty()), "each exception names its rule and its checks");
}
