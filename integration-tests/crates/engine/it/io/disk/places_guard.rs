//! **No writer of the engine forgets the unknown nodes among the cells, the rows, the sections and the shapes it changes** (a ratchet). An unknown
//! node (a foreign element, a comment) is kept as the count of typed children that stood before it, and a model writer puts it back after that many;
//! a writer that changes a list by its own methods (`section.cells.insert(..)`, `section.rows.push(..)`, `sheet.sections.retain(..)`,
//! `page.shapes.remove(..)`) leaves the count as it was and the node one place off. The writers of the model move the counts themselves ([`HELD`]
//! names them).
//!
//! These tests count, file by file, the places where production code changes one of those lists by its own methods, and **hold each count to the list
//! below**. Each place listed makes a sheet or a list nobody holds a node in, reads a file, is another list of the name, or keeps the count right by
//! hand (and says so). A new place is a new count: use the writers above, or, for a new list, add the count here and say why.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

const LISTS: [&str; 4] = ["sections", "rows", "shapes", "children"];

const OPS: [&str; 17] = [
    "push",
    "insert",
    "remove",
    "retain",
    "truncate",
    "clear",
    "extend",
    "drain",
    "sort",
    "sort_by",
    "sort_by_key",
    "dedup",
    "swap",
    "pop",
    "splice",
    "append",
    "swap_remove",
];

/// The places held, with the count of each. **A file that holds more than its count has a new writer; a file that holds fewer has lost one, and its count comes down.**
/// **The writers of the model move the counts themselves**: `Sheet::section_mut`, `row_mut` and `set_cell`, `Row::put_cell`, `Section::put_cell`,
/// `Row::replace_cells`, `Section::insert_row`, `append_row`, `remove_rows`, `retain_rows`, `sort_rows_by_key` and `replace_rows`,
/// `Sheet::insert_section` and `remove_sections`, `Counted`, and `Page::push_shape`, `insert_shape`, `remove_shape` and `edit_shapes` with their kin
/// for a master and a group; a list **made again** from another takes the nodes of the old one (`Sheet::take_places_of`, `Section::take_places_of`,
/// `owner_places_after`).
const HELD: &[(&str, usize)] = &[
    // The lists a Save As across the formats rebuilds (it puts back what the other format left out, and strips what it cannot show), **one shape for one**: each shape of a list is given back as
    // itself or as the shape it was, in the same place, so no shape comes or goes and the counts of the nodes among them stay right (`across::dropped`'s test holds it).
    ("io/across/dropped.rs", 2),
    // (`hold.rs` puts a list of shapes on a page or a master whole, a shape for a shape: what each pass across the formats changes goes through it.)
    ("io/across/hold.rs", 4),
    // (`text_rows.rs` gives the text rows past the first of a shape the cells they lack, one shape for one as well: a group's members are put whole, a shape for a shape; the
    // cells go in by `Row::put_cell`.)
    ("io/across/text_rows.rs", 1),
    // The check after a save compares two **copies** of what stands in a shape's element, both without the empty paragraph (`kept.rs`): the children are XML nodes of the copy, and no shape's.
    ("io/check/kept.rs", 1),
    // A sheet, a section or a list of shapes that is **new**: a shape, a connector, a guide, a path, a master or a style a command makes, the sections a stencil dresses an instance with, the
    // geometry a shape operation makes for its result. Nobody holds a node in it.
    ("draw/change.rs", 1),
    ("draw/copy/clipboard.rs", 1),
    // The group a picture becomes is a new sheet with new sections and rows (Convert to Group); and a count of shapes read, which is another list of the name.
    ("draw/group/convert_group.rs", 4),
    // The shapes a metafile picture becomes, new and in a list of their own until they are brought in as the group's members; and a count of shapes read, another list of the name.
    ("draw/group/convert_group/metafile.rs", 4),
    ("draw/connect/connectors.rs", 3),
    // A data graphic's group is made new with its list of members.
    ("draw/data_graphic/build.rs", 1),
    // The shapes of a page design are made new, each with its sheet, its sections and its rows. The design page's own list of shapes is changed with `Page::edit_shapes`.
    ("draw/decor/shape.rs", 13),
    // The shapes of a BPMN model just made hold no node. The members that draw nothing are taken off them while the page is laid out, and all are put back in their order.
    ("io/formats/bpmnfile/arrange/unseen.rs", 3),
    // The drawing of a graph a file holds is made new: the shapes of its nodes, the connectors of its edges and their rows of text, geometry and connection points.
    ("io/formats/dotfile/edges.rs", 1),
    ("io/formats/dotfile/nodes.rs", 3),
    ("io/formats/bpmnfile/nodes.rs", 1),
    ("io/formats/graphmlfile/edges.rs", 1),
    ("io/formats/graphmlfile/nodes.rs", 3),
    ("io/formats/mermaidfile/figures.rs", 3),
    ("io/formats/mermaidfile/links.rs", 1),
    ("io/formats/mermaidfile/look.rs", 1),
    ("io/formats/mermaidfile/nodes.rs", 1),
    ("io/formats/graphpage/arrange/drawn.rs", 1),
    ("io/formats/graphpage/lettering.rs", 2),
    ("io/formats/graphpage/node.rs", 1),
    ("draw/pen/edit.rs", 1),
    ("draw/shapeops/apply.rs", 2),
    ("draw/shapeops/carry.rs", 1),
    ("draw/shapeops/look.rs", 3),
    ("draw/shapes.rs", 1),
    ("snap/guides.rs", 2),
    // (One of these cuts a finisher's members to a master's cap: the list is a new master's, which nobody holds a node in.)
    ("stencil.rs", 10),
    // (The two of `bring.rs`: `remap_list` gives the shapes of a list back one shape for one, a page's or a master's, and `plan` puts that list on the master it makes.)
    ("stencil/store/bring.rs", 2),
    // A new callout's own sections, and the text rows of a basic tile's.
    ("stencil/families/drawn/callout.rs", 13),
    ("stencil/families/drawn/container.rs", 13),
    // The connection points a new gallery container is given before it is put on a page.
    ("stencil/families/drawn/container/reference.rs", 3),
    ("stencil/model/drawn.rs", 2),
    ("stencil/model/dress.rs", 16),
    // The members of a group a General stencil family builds into a new master: the list is new and nobody holds a node in it.
    ("stencil/families/tables/family_general/figure.rs", 1),
    // The sections of the first member of a group a finisher makes for a new master.
    ("stencil/families/tables/family_general/figure/bands.rs", 1),
    // The sections and rows a family's finisher gives the masters of the Extras stencils, new when each is built.
    ("stencil/families/tables/extras/plan.rs", 7),
    ("stencil/families/tables/extras/plan/phases.rs", 13),
    ("stencil/model/group_master.rs", 3),
    // (One lists the members of a new one-dimensional group instance.)
    ("stencil/store/instance.rs", 3),
    ("stencil/store/instance/placement.rs", 1),
    ("stencil/model/picture.rs", 1),
    ("stencil/model/text_box.rs", 2),
    ("theme/style.rs", 4),
    // The copy of shapes that crosses to another drawing: the members of a group and the shapes of a master given back **one shape for one**, with their pictures, masters, layers,
    // formulas or kept data made the destination's, so no shape comes or goes and the counts stay right; and `carry.rs` puts the shapes copied on a page that is **new**. The layer rows its
    // page leaves out are taken with `Section::retain_rows`.
    ("draw/copy/clipboard/adopt.rs", 7),
    ("draw/copy/clipboard/carry.rs", 2),
    ("draw/copy/clipboard/clean.rs", 2),
    // The merge of the rows a copy into an instance puts in (`put_in_order`), which moves the nodes by hand in one pass.
    ("draw/sheet/sheet_copy.rs", 1),
    // The copy an `.odg` save is given (`odgfile/flatten.rs`): the sections of a sheet it builds again, whose nodes are moved with the cells and the sections they followed once the sheet is
    // complete (`Sheet::take_places_of`, `Section::take_places_of` and `owner_places_after`), and the members of a group, one for one; and the text rows of a group's words
    // (`Flattener::words`), put on a sheet made new that holds no node and is no model's: the writer reads it, and it goes with the save.
    ("io/formats/odgfile/flatten.rs", 1),
    ("io/formats/odgfile/flatten/flattener.rs", 9),
    // (The deleted rows and sections the shape says, put back in the copy before the nodes are moved to it, and a section for the text rows a style sheet gives the shape.)
    ("io/formats/odgfile/flatten/flattener/deletions.rs", 2),
    ("io/formats/odgfile/flatten/flattener/group.rs", 1),
    ("io/formats/odgfile/flatten/flattener/text_of_styles.rs", 1),
    ("io/formats/odgfile/flatten/flattener/through_master.rs", 5),
    ("io/formats/odgfile/hold.rs", 2),
    // A field of another name that the count takes for a list (`layer.shapes`, `Remap::rows`, a builder's `rows`, `Spent::Rows`, the budget of a scene, the number of shapes a set command
    // says it changed, the number of shapes a spelling check visited).
    ("draw/data/shapedata_sets.rs", 2),
    ("language/proof/state/proofing.rs", 1),
    // The top shapes a sheet of a print of a selection draws (`Sheet::shapes`), a print plan's list and no model's.
    ("io/export/print.rs", 1),
    ("draw/connect/conn_points/edges.rs", 2),
    ("draw/connect/conn_refs.rs", 1),
    ("draw/find/replace/phases.rs", 1),
    ("draw/page/layers.rs", 1),
    // The new numbers of the layer rows after a delete, which the formulas that name a layer are written with: `Remap::rows`, a map of another name.
    ("draw/page/layers/delete.rs", 1),
    // The rows of a section the points editor reads into its own model (`vertices::read`), which it builds one by one and never gives back as a list.
    ("draw/pen/vertices/read.rs", 4),
    ("draw/route/route_scene/put.rs", 7),
    ("draw/route/route_scene/put/phases.rs", 1),
    ("draw/shapeops/operand.rs", 4),
    ("draw/sheet/sheet_rows.rs", 4),
    ("formatting.rs", 4),
    ("formatting/runs.rs", 1),
    ("sheetview/outline.rs", 2),
];

// ---------------------------------------------------------------------------------------------------------------------------------- the cells

/// The methods of a list of cells that put a cell in it or take one out. (A cell put under a name the list holds replaces the cell and moves no node, which a line of text cannot tell: such a place is
/// listed, with that reason.)
const CELL_OPS: [&str; 11] =
    ["insert", "remove", "entry", "retain", "clear", "extend", "append", "pop_first", "pop_last", "split_off", "remove_entry"];

/// The places held, by their path below `crates/`, with the count of each. **A file that holds more than its count has a new writer; a file that holds fewer has lost one, and its count comes down.**
const HELD_CELLS: &[(&str, usize)] = &[
    // The writers of the model themselves: `put` and `take` of `Sheet::set_cell` and `remove_cell` (and so of `Row::put_cell`, `Section::put_cell` and `Counted`) move the nodes with the cell, and
    // `Row::replace_cells` does with `cells_changed`.
    ("doc/src/sheet/places.rs", 1),
    ("doc/src/sheet.rs", 4),
    // A sheet, a section or a row that is **new**: the cells of a blank document, a stencil's master, the instance and the members a drop makes, the shape or the connector a command makes, a
    // style, a guide, the geometry a shape operation makes for its result, a route's rows, a row of `alt_text`. Nobody holds a node in it.
    ("doc/src/data/alt_text.rs", 2),
    ("doc/src/parts/document.rs", 2),
    ("engine/src/draw/connect/connectors.rs", 1),
    // The picture shape a bitmap of a metafile becomes, new when Convert to Group makes it.
    ("engine/src/draw/group/convert_group/metafile/bitmaps.rs", 1),
    // The shapes of a page design are made new, each with its sheet, its sections and its rows.
    ("engine/src/draw/decor/shape.rs", 6),
    // The shapes of a data graphic are made new, each with its sheet, its sections and its rows.
    ("engine/src/draw/data_graphic/build.rs", 5),
    ("engine/src/draw/container/swimlane.rs", 1),
    ("engine/src/draw/page/drop_scale/writes.rs", 2),
    ("engine/src/draw/group.rs", 1),
    ("engine/src/draw/route/rows.rs", 1),
    ("engine/src/draw/connect/conn_points/edit.rs", 1),
    ("engine/src/draw/shapeops/apply.rs", 3),
    ("engine/src/draw/shapeops/carry.rs", 2),
    ("engine/src/draw/shapeops/rows.rs", 1),
    ("engine/src/draw/shapes.rs", 1),
    ("engine/src/draw/sheet/sheet_rows.rs", 2),
    ("engine/src/snap/guides.rs", 1),
    ("engine/src/stencil.rs", 1),
    ("engine/src/stencil/families/drawn/container.rs", 1),
    ("engine/src/stencil/model/dress.rs", 5),
    // The cells of the rows and the sheet a family's finisher gives the masters of the Extras stencils, new when each is built.
    ("engine/src/stencil/families/tables/extras/plan.rs", 3),
    ("engine/src/stencil/store/instance/placement.rs", 6),
    ("engine/src/stencil/model/meta.rs", 3),
    ("engine/src/stencil/families/drawn/swimlane.rs", 3),
    ("engine/src/theme/style.rs", 3),
    // The master of one of DiaCraft's line ends, with its shapes, sections and rows, which a command makes new (`line_styles/build.rs`).
    ("engine/src/formatting/line_styles/build.rs", 1),
    // The cells of a row a command **plans** in a map of its own (a copy of the row's, or a new row's), which `Row::replace_cells` or a new row writes: the model's writers move the nodes.
    ("engine/src/draw/change.rs", 2),
    ("engine/src/formatting/effects.rs", 3),
    ("engine/src/formatting/quick.rs", 1),
    ("engine/src/formatting/text/work.rs", 2),
    // The cells a row past the first is given (`root_text::complete_row_cells`) in the map a command plans for a row it writes whole, or a stencil makes new; a row of the model is
    // given them by `Row::put_cell` (`complete_row_with`).
    ("doc/src/sheet/root_text.rs", 1),
    // The merge of the rows a copy into an instance puts in, which keeps the count right by hand (`cell_names` and `cells_changed`, `put_in_order`).
    ("engine/src/draw/sheet/sheet_copy.rs", 3),
    // A cell **put under the name it holds** replaces it and makes none: no node moves (the colours of a stencil's style a bring maps to the drawing's palette).
    ("engine/src/stencil/store/bring.rs", 3),
    // The copy an `.odg` save is given (`flatten.rs`): a sheet, a section or a row it makes new, whose nodes are put on it when it is complete (`Sheet::take_places_of`, `Section::take_places_of` and
    // `owner_places_after`), the merge of a master's row, which keeps the count right by hand, the colour cells a copy of a shape the file holds puts over their own (a run's colour keeps its formula), the size a line end is
    // drawn at, put in a new copy of a connector before its nodes are, and the cells of the sheet of a group's own figure and words (`Flattener::figure`; `Flattener::words`),
    // a sheet made new that holds no node and is no model's: the writer reads it, and it goes with the save.
    ("engine/src/io/formats/odgfile/flatten.rs", 1),
    ("engine/src/io/formats/odgfile/flatten/flattener.rs", 15),
    ("engine/src/io/formats/odgfile/flatten/flattener/group.rs", 1),
    ("engine/src/io/formats/odgfile/flatten/flattener/shape.rs", 2),
    // (The cells of a look that a style sheet gives the shape, and its text cells, put in the copy before its nodes are.)
    ("engine/src/io/formats/odgfile/flatten/flattener/sheet_look.rs", 1),
    ("engine/src/io/formats/odgfile/flatten/flattener/sheet_look/rest_of_styles.rs", 1),
    ("engine/src/io/formats/odgfile/flatten/flattener/text_of_styles.rs", 2),
    ("engine/src/io/formats/odgfile/flatten/flattener/through_master.rs", 1),
    // Another list of the name: the names of the cells the style sheets of a shape hold, the cells to work out again (`Vec<(SheetRef, CellAddr)>`), the numbers a command asks for, a count of cells, a list of a view, a plan of a page's cells.
    ("engine/src/io/formats/odgfile/flatten/style_names.rs", 1),
    ("calc/src/propagate/changes.rs", 1),
    // The bytes of the values one commit has made, by the cell that holds each: `CommitMemory::cells`, a map of another name.
    ("calc/src/propagate/commit_memory.rs", 1),
    ("doc/src/sheet/resolve.rs", 1),
    ("engine/src/cmd/diagrams/relayout.rs", 3),
    ("engine/src/draw/connect/conn_refs/scan_work.rs", 1),
    // The layer cells of a `.drawio` save, put in the order the page's stacking needs: `Layers::cells` and `Stacking::cells`, lists of another name.
    ("engine/src/draw/copy/diagram_copy/layers.rs", 1),
    ("engine/src/draw/copy/diagram_copy/stacking.rs", 1),
    ("engine/src/draw/page/page_setup.rs", 1),
    ("engine/src/draw/relayout.rs", 1),
    ("engine/src/draw/route/route_scene/put.rs", 1),
    ("engine/src/draw/shapeops/snap.rs", 1),
    ("engine/src/draw/sheet.rs", 1),
    // (The size a page of an `.odg` is given, a list of names and numbers.)
    ("engine/src/io/formats/odgfile/fit_pages.rs", 1),
    ("engine/src/sheetview/cell.rs", 1),
    ("engine/src/sheetview/lines.rs", 3),
    ("ui-egui/src/sheet/view.rs", 2),
    ("vsdx/src/read.rs", 2),
    // The draw.io reader's memo of the properties of cells it looked up: a map of another name.
    ("mxfile/src/model/contents/lookup.rs", 2),
    ("odg/src/figures.rs", 1),
    ("odg/src/read.rs", 2),
    // Test support: a fixture of the tests.
    ("testkit/src/fixtures.rs", 1),
    ("testkit/src/strategies/model.rs", 1),
    // A file being read: a reader makes a sheet from the file's elements, and **the nodes of the file are put on it as it is made** (the count of the children seen so far), or, for an `.odg`, after
    // the cells (`shell::apply`), so no node is held while a cell goes in.
    ("sheetxml/src/sheet/read.rs", 1),
    ("odg/src/read/elements/connectors.rs", 1),
    ("odg/src/read/kept/keep.rs", 1),
    ("odg/src/read/elements/custom.rs", 3),
    // The fingerprints of the effect cells a read took from the markup, kept for the writer (`judge_data`): `Natives::cells`, a map of another name.
    ("odg/src/read/elements/extrude.rs", 1),
    ("odg/src/read/document/layers.rs", 1),
    ("odg/src/read/kept/outputs.rs", 1),
    ("odg/src/read/document/pages.rs", 1),
    // (One more: the formulas of a member group's entry taken out of the cells the entry puts over the sheet, `put_group_entry`: `Cells` of a document file's entry, which hold no node.)
    // (Two more: the carried end cells of an end whose glue to a connector is not held, `keep_glue_held`: `Cells` of a payload, which hold no node.)
    ("odg/src/read/elements/shapes.rs", 2),
    ("odg/src/read/elements/shapes/frame_shows.rs", 10),
    // (The ends of a one-dimensional group, taken out of the cells of its entry: `Cells` of a document file's entry, which hold no node.)
    ("odg/src/read/elements/shapes/frame_shows/group_ends.rs", 1),
    // (The place and the ends of a line another program moved, in a sheet made to compare its path and taken out of the `Cells` of a payload, which hold no node.)
    ("odg/src/read/elements/shapes/frame_shows/moved_line.rs", 2),
    ("odg/src/ext/payload.rs", 3),
    // The draw.io reader (`put`) makes every sheet new: the model it builds holds no node of the file.
    // The drawing of a graph a file holds is made new, so nobody holds a node in a sheet or a row of it.
    ("engine/src/io/formats/bpmnfile/links.rs", 2),
    ("engine/src/io/formats/graphmlfile/nodes.rs", 1),
    ("engine/src/io/formats/graphmlfile/values.rs", 1),
    ("engine/src/io/formats/graphpage/cells.rs", 1),
    ("engine/src/io/formats/graphpage/lettering.rs", 1),
    ("engine/src/io/formats/graphpage/path.rs", 2),
    // The scene reader constructs new sheets and keeps no unknown source nodes beside their cells.
    ("scenejson/src/model/cells.rs", 3),
    // The draw.io reader's counting read (`Builder::let_go`) drops the cells of a sheet it made new, in a drawing that is thrown away: it holds no node of a file.
    ("mxfile/src/model/passes/builder.rs", 2),
    // The reader of pasted SVG (`put`) makes every sheet new: the model it builds holds no node of the file.
    // What an `.odg` writer compares: the sheet the reader would rebuild from the markup, and the data a shape carries beside it (`Tier2`, which holds cells and sections and no node: the nodes ride in
    // the shell). None of them is the model's, and none is given back to it.
    // (One more: the cells of a group's frame that a flat drawing's check takes as data of no consequence.)
    ("odg/src/ext/docfile.rs", 3),
    // (One of the two is the `ObjType` the routing gives a group, put in the copy of its markup that its entry is compared with.)
    ("odg/src/ext/docfile/groups_write.rs", 2),
    ("odg/src/ext/docfile/native.rs", 2),
    // (A page cell that says another value than the layout, taken out of the cells of the page's entry.)
    ("odg/src/ext/docfile/page_layout.rs", 1),
    // (Two of its writes put a shape's inherited style cells in the data it carries, or take them out.)
    ("odg/src/ext/native.rs", 6),
    ("odg/src/ext/native/outline.rs", 1),
    // (One of the rebuild's puts the reader's form of a colour under the name the rebuilt sheet holds already: that sheet is no model's, and it goes with the save.)
    ("odg/src/ext/native/rebuild.rs", 7),
    ("odg/src/ext/tier3.rs", 6),
    // (Two sheets made new to work out where the carried cells put a picture and a segment.)
    ("odg/src/ext/tier3/framed.rs", 1),
    ("odg/src/ext/tier3/held.rs", 1),
    ("odg/src/ext/tier3/segment_drawn.rs", 1),
    // (The sheet a shape with a side below 0 is drawn by, a copy with its sides above 0 that the markup alone is made from.)
    ("odg/src/write/elements/drawn_frame.rs", 1),
    // (One of the two is the turn of a connector's label, put in the data that rides with the shape: `Cells` of a payload, which hold no node.)
    ("odg/src/write/changes/compare/classify_shape.rs", 2),
    ("odg/src/write/elements/own.rs", 1),
    ("odg/src/write/elements/own/sheet_compare.rs", 3),
    ("odg/src/write/changes/plan.rs", 2),
    ("odg/src/write/model/runs_model.rs", 2),
    // The shadow cells of the data a style carries, taken out and put again after an edit of the shadow (`restate`): `Cells` of a payload, which hold no node.
    ("odg/src/write/styling/shadow.rs", 2),
    // The effect cells put in the data a style carries, once that data speaks of an extrusion (`restate`): `Cells` of a payload, which hold no node.
    ("odg/src/write/splice/shapes/extrude.rs", 1),
    // The cells a text face's style says (`text_face_ops`): a sheet made new that the style is made from, and no model's.
    ("odg/src/write/elements/shapes.rs", 1),
    // The tier 2 a style carries, made from the held data and the edit's (`merged_dia` and its helpers): a list of the extension's own, which holds no node of the file. The sixth
    // is the `TxtAngle` that data first made for a 1-D element takes, so that the level label stays.
    ("odg/src/write/styling/styles.rs", 4),
    ("odg/src/write/styling/styles/merged.rs", 2),
];

/// The `.rs` files below `dir`.
fn sources(dir: &Path, found: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            sources(&path, found);
        } else if path.extension().is_some_and(|e| e == "rs") {
            found.push(path);
        }
    }
}

/// The writes of lists one line holds: a call of a method that changes `.rows`, `.sections`, `.shapes` or `.children`, and an assignment to one.
fn writes_in(line: &str) -> usize {
    let line = line.trim_start();
    if line.starts_with("//") {
        return 0;
    }
    let mut n = 0;
    for list in LISTS {
        for op in OPS {
            n += line.matches(&format!(".{list}.{op}(")).count();
        }
        n += line.matches(&format!(".{list} = ")).count();
    }
    n
}

/// The production lines of a file: those before its test module (a module of tests with its body in the file: `mod tests {`; a `#[cfg(test)] mod name;` that names a file of tests
/// ends nothing).
fn production(text: &str) -> Vec<&str> {
    let lines: Vec<&str> = text.lines().collect();
    let end = lines
        .iter()
        .enumerate()
        .position(|(at, line)| {
            line.trim() == "#[cfg(test)]"
                && lines.get(at + 1).is_some_and(|next| next.trim_start().starts_with("mod ") && next.trim_end().ends_with('{'))
        })
        .unwrap_or(lines.len());
    lines.into_iter().take(end).collect()
}

/// The count of writes of each file of the engine's `src` that holds any, by its path below `src`.
fn counts() -> BTreeMap<String, usize> {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    sources(&src, &mut files);
    let mut found = BTreeMap::new();
    for path in files {
        // The files of the tests: a `tests.rs`, a `..._tests.rs` and anything in a `tests` folder of `src`.
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or_default();
        let below = path.strip_prefix(&src).unwrap_or(&path);
        if name == "tests.rs" || name.ends_with("_tests.rs") || below.components().any(|c| c.as_os_str() == "tests") {
            continue;
        }
        let text = std::fs::read_to_string(&path).unwrap();
        let n: usize = production(&text).into_iter().map(writes_in).sum();
        if n > 0 {
            found.insert(path.strip_prefix(&src).unwrap().to_str().unwrap().to_owned(), n);
        }
    }
    found
}

/// Holds `found` to `held`: the two are the same, or the test fails saying which files differ and what the counts now are.
fn hold_to(found: BTreeMap<String, usize>, held: &[(&str, usize)], advice: &str) {
    let held: BTreeMap<String, usize> = held.iter().map(|(file, n)| ((*file).to_owned(), *n)).collect();
    if found == held {
        return;
    }
    let mut report = Vec::new();
    for (file, n) in &found {
        match held.get(file) {
            None => report.push(format!("{file}: {n} writes, and the file is not on the list")),
            Some(held) if held != n => report.push(format!("{file}: {n} writes, and the list holds {held}")),
            Some(_) => {}
        }
    }
    for file in held.keys().filter(|file| !found.contains_key(*file)) {
        report.push(format!("{file}: no write any more, and the file is on the list"));
    }
    let table: Vec<String> = found.iter().map(|(file, n)| format!("    (\"{file}\", {n}),")).collect();
    panic!("{advice}:\n{}\n\nthe counts now:\n{}", report.join("\n"), table.join("\n"));
}

#[test]
fn no_writer_of_the_engine_changes_a_list_of_rows_sections_or_shapes_by_its_own_methods_but_where_this_list_says() {
    hold_to(
        counts(),
        HELD,
        "a writer changes a list of rows, sections or shapes by the list's own methods, and the unknown nodes among them are left where they stood: use `Section::insert_row`, `remove_rows`, \
         `retain_rows`, `replace_rows`, `Sheet::insert_section`, `remove_sections`, `Counted` or `Page::push_shape` and its kin, or put the count on the list in `places_guard.rs` with the reason",
    );
}

/// The lines of production code with each chain that rustfmt broke (a line that begins with `.`) joined to the line before it, and the comments left out.
fn logical_lines(lines: &[&str]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for line in lines {
        let line = line.trim();
        if line.starts_with("//") || line.is_empty() {
            continue;
        }
        match out.last_mut() {
            Some(last) if line.starts_with('.') => last.push_str(line),
            _ => out.push(line.to_owned()),
        }
    }
    out
}

/// The writes of lists of cells one logical line holds: a call of a method that changes a list called `cells` (a field, `section.cells`, or a local that holds one) and an assignment to one.
/// A name that only ends in `cells` (`new_cells`, `own_cells`) is another list.
fn cell_writes_in(line: &str) -> usize {
    let mut n = 0;
    for op in CELL_OPS {
        let needle = format!("cells.{op}(");
        n += line.match_indices(&needle).filter(|(at, _)| !line[..*at].chars().next_back().is_some_and(|c| c.is_alphanumeric() || c == '_')).count();
    }
    n + line.matches(".cells = ").count()
}

#[test]
fn a_write_to_a_list_of_cells_is_counted_and_a_list_of_changed_cells_is_not() {
    assert_eq!(cell_writes_in("section.cells.insert(CellName::new(name), cell);"), 1);
    assert_eq!(cell_writes_in("row.cells = kept;"), 1);
    assert_eq!(cell_writes_in("changed.extend(names.iter().map(|name| (sheet.clone(), CellAddr::direct(name))));"), 0);
}

/// The count of writes of lists of cells of each production file of every crate's `src`, by its path below `crates/` (`engine/src/draw/rows.rs`).
fn cell_counts() -> BTreeMap<String, usize> {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).parent().expect("the engine is in the crates folder").to_path_buf();
    let mut found = BTreeMap::new();
    for entry in std::fs::read_dir(&crates).unwrap() {
        let src = entry.unwrap().path().join("src");
        if !src.is_dir() {
            continue;
        }
        let mut files = Vec::new();
        sources(&src, &mut files);
        for path in files {
            let name = path.file_name().and_then(|n| n.to_str()).unwrap_or_default();
            let below = path.strip_prefix(&src).unwrap_or(&path);
            if name == "tests.rs" || name.ends_with("_tests.rs") || below.components().any(|c| c.as_os_str() == "tests") {
                continue;
            }
            let text = std::fs::read_to_string(&path).unwrap();
            let n: usize = logical_lines(&production(&text)).iter().map(|line| cell_writes_in(line)).sum();
            if n > 0 {
                found.insert(path.strip_prefix(&crates).unwrap().to_str().unwrap().to_owned(), n);
            }
        }
    }
    found
}

#[test]
fn no_writer_puts_a_cell_in_a_list_of_cells_or_takes_one_out_by_the_list_s_own_methods_but_where_this_list_says() {
    hold_to(
        cell_counts(),
        HELD_CELLS,
        "a writer puts a cell in a list of cells, or takes one out, by the list's own methods, and the unknown nodes among the cells are left where they stood: use `Sheet::set_cell`, `remove_cell`, \
         `Row::put_cell`, `Section::put_cell`, `Row::replace_cells` or `Counted` (`Shape::counted_sheet`, `Document::counted_mut`), or put the count on the list in `places_guard.rs` with the reason",
    );
}
