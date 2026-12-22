//! Each measured handle drag of the General masters, as the model has it: writing a control's cells as far as the drag asked
//! changes each sample the drag changed, on the shape or the selected member the drag was made on. A model test: no pointer drags a handle in DiaCraft's window yet (`docs/gaps.md`), and a
//! row the tester saw unchanged, unmarked or only moved asks nothing.

use diacraft_doc::{CellAddr, Document, Owner, Resolver, RowKey, SectionKey, ShapeRef, SheetRef};
use serde_json::{Value, json};

use super::handle_drags::DRAGS;
use crate::Session;

pub(super) const LABEL: u16 = 1;
pub(super) const TEXT_SIZE: u16 = 2;
pub(super) const SITES: u16 = 4;
pub(super) const MEMBERS: u16 = 8;
pub(super) const BEGIN: u16 = 16;
pub(super) const END: u16 = 32;

/// The distance a drag asked for, in inches (the spec's release examples).
const BY: (f64, f64) = (0.077, 0.051);

/// The drags whose change DiaCraft does not model: the readings the tester saw change do not say by what law, and forbids inventing one. Each is a known gap (`docs/gaps.md`),
/// listed here so that one that comes to work is taken off the list.
const NOT_MODELLED: [(&str, &str, bool, u32, u16); 8] = [
    // The head handle of the two arrow boxes and the shaft handle of the quad one move the words (and the sites), by no recorded rule.
    ("blocks", "Arrow box", false, 2, LABEL | TEXT_SIZE | SITES),
    ("blocks", "Double Arrow Box", false, 2, LABEL | TEXT_SIZE | SITES),
    ("blocks", "Quad Arrow Box", false, 2, LABEL | TEXT_SIZE),
    // The text handle of a concentric layer moved sites on the US file alone.
    ("blocks", "Concentric layer 2", true, 2, SITES),
    // The angle handle of a partial layer moved its begin and end.
    ("blocks", "Partial layer 1", false, 2, BEGIN | END),
    ("blocks", "Partial layer 2", false, 2, BEGIN | END),
    ("blocks", "Partial layer 3", false, 2, BEGIN | END),
    ("blocks", "Partial layer 3", true, 2, BEGIN | END),
];

fn run(s: &mut Session, command: &str, params: Value) -> Value {
    s.execute(command, &params).unwrap_or_else(|e| panic!("{command} {params}: {e}"))
}

/// The shape and its members, each as a sheet.
fn sheets(doc: &Document, id: u32) -> Vec<ShapeRef> {
    let page = doc.pages.iter().next().unwrap().id;
    let at = doc.find_shape(Owner::Page(page), id).unwrap();
    let members = doc.shape(&at).map_or(0, |s| s.children.len());
    std::iter::once(at.clone()).chain((0..members).map(|k| at.child(u32::try_from(k).unwrap()))).collect()
}

fn number(doc: &Document, sheet: &ShapeRef, addr: &CellAddr) -> Option<f64> {
    Resolver::new(doc).resolve(&SheetRef::Shape(sheet.clone()), addr).and_then(|r| r.value.cell?.value.as_ref()?.number())
}

/// The numbers of `cells` of each of `of`, a cell not held as nothing.
fn cells(doc: &Document, of: &[ShapeRef], cells: &[&str]) -> Vec<Option<f64>> {
    of.iter().flat_map(|sheet| cells.iter().map(|name| number(doc, sheet, &CellAddr::direct(name)))).collect()
}

/// The numbers of every cell of every row of `section` of each of `of`.
fn rows(doc: &Document, of: &[ShapeRef], section: &str) -> Vec<Option<f64>> {
    let res = Resolver::new(doc);
    let mut out = Vec::new();
    for sheet in of {
        let sheet = SheetRef::Shape(sheet.clone());
        for key in res.effective_sections(&sheet, section).unwrap_or_default() {
            for row in res.effective_rows(&sheet, &key).unwrap_or_default() {
                for name in ["X", "Y", "A", "B", "C", "D"] {
                    let addr = CellAddr::in_row(section, key.ix, row.key.clone(), name);
                    out.push(res.resolve(&sheet, &addr).and_then(|r| r.value.cell?.value.as_ref()?.number()));
                }
            }
        }
    }
    out
}

/// What a drag's samples read: by the effect's flag. The label is the text block's pin and angle; on a drag that changed the block's size too (`resized`), it is its local pin as well,
/// because the spec's "label" reports a block that is centred on a fixed pin as moved when its size changes: Button, the centred arrow boxes and the ribbons' front panels report it so,
/// and their pins stay where the drop recorded them.
fn samples(doc: &Document, id: u32, resized: bool) -> [(u16, Vec<Option<f64>>); 6] {
    let all = sheets(doc, id);
    let members = &all[1..];
    let label: &[&str] = if resized { &["TxtPinX", "TxtPinY", "TxtAngle", "TxtLocPinX", "TxtLocPinY"] } else { &["TxtPinX", "TxtPinY", "TxtAngle"] };
    let mut member_readings = cells(doc, members, &["PinX", "PinY", "Width", "Height", "TxtPinX", "TxtPinY", "TxtWidth", "TxtHeight"]);
    member_readings.extend(rows(doc, members, "Geometry"));
    [
        (LABEL, cells(doc, &all, label)),
        (TEXT_SIZE, cells(doc, &all, &["TxtWidth", "TxtHeight"])),
        (SITES, rows(doc, &all, "Connection")),
        (MEMBERS, member_readings),
        (BEGIN, cells(doc, &all[..1], &["BeginX", "BeginY"])),
        (END, cells(doc, &all[..1], &["EndX", "EndY"])),
    ]
}

fn changed(a: &[Option<f64>], b: &[Option<f64>]) -> bool {
    a.len() != b.len()
        || a.iter().zip(b).any(|(a, b)| match (a, b) {
            (Some(a), Some(b)) => (a - b).abs() > 1e-6,
            (a, b) => a.is_some() != b.is_some(),
        })
}

/// The effect words, for what a drag did not change.
fn words(flag: u16) -> &'static str {
    match flag {
        LABEL => "label",
        TEXT_SIZE => "text size",
        SITES => "sites",
        MEMBERS => "members",
        BEGIN => "begin",
        END => "end",
        _ => "?",
    }
}

#[test]
fn each_measured_handle_drag_changes_the_samples_it_changed() {
    let mut bad = Vec::new();
    let mut unmodelled = std::collections::BTreeSet::new();
    for (stencil, name, us, path, handles, effects) in DRAGS {
        let targets: Vec<Option<u32>> = if path.is_empty() { vec![None] } else { path.iter().map(|m| Some(*m)).collect() };
        for member in targets {
            for &handle in handles {
                let said = format!(
                    "{stencil} {name} {} {}H{handle}",
                    if us { "US" } else { "metric" },
                    member.map_or_else(String::new, |m| format!("member {m} "))
                );
                let mut s = Session::new();
                // US units: a blank drawing takes the system's measurement region; the metric case sets millimetres below.
                run(&mut s, "file.new", json!({"units": "us"}));
                let page = s.document().unwrap().pages.iter().next().unwrap().id;
                if !us {
                    run(&mut s, "page.scale", json!({"page": page, "paper": 1, "paper_unit": "mm", "drawing": 1, "drawing_unit": "mm"}));
                }
                let id = u32::try_from(
                    run(&mut s, "shape.drop", json!({"stencil": stencil, "master": name, "page": page, "x": 4, "y": 4}))["id"].as_u64().unwrap(),
                )
                .unwrap();
                let doc = s.document().unwrap();
                let all = sheets(doc, id);
                let Some(target) = member.map_or(Some(all[0].clone()), |m| all.get(m as usize).cloned()) else {
                    bad.push(format!("{said}: no such member"));
                    continue;
                };
                let target_id = doc.shape(&target).unwrap().id;
                let controls: Vec<String> = Resolver::new(doc)
                    .effective_rows(&SheetRef::Shape(target.clone()), &SectionKey::new("Control", None))
                    .unwrap_or_default()
                    .iter()
                    .filter_map(|row| if let RowKey::Name(n) = &row.key { Some(n.to_string()) } else { None })
                    .collect();
                let Some(row) = controls.get(handle as usize - 1) else {
                    bad.push(format!("{said}: {} controls", controls.len()));
                    continue;
                };
                let at = |cell: &str| number(doc, &target, &CellAddr::in_row("Control", None, RowKey::name(row), cell)).unwrap_or(0.0);
                let (x, y) = (at("X") + BY.0, at("Y") + BY.1);
                let resized = effects & TEXT_SIZE != 0;
                let before = samples(doc, id, resized);
                let writes = json!([{"cell": format!("Controls.{row}"), "formula": format!("{x} in")}, {"cell": format!("Controls.{row}.Y"), "formula": format!("{y} in")}]);
                if let Err(why) = s.execute("sheet.set_cells", &json!({"page": page, "id": target_id, "writes": writes})) {
                    bad.push(format!("{said}: {why}"));
                    continue;
                }
                let after = samples(s.document().unwrap(), id, resized);
                let mut missed = before
                    .iter()
                    .zip(&after)
                    .filter(|((flag, a), (_, b))| effects & flag != 0 && !changed(a, b))
                    .fold(0, |all, ((flag, _), _)| all | flag);
                let known = NOT_MODELLED.iter().position(|(of, master, file, row, _)| (*of, *master, *file, *row) == (stencil, name, us, handle));
                if let Some(at) = known {
                    if missed != 0 {
                        unmodelled.insert(at);
                    }
                    missed &= !NOT_MODELLED[at].4;
                }
                let missed: Vec<&str> =
                    [LABEL, TEXT_SIZE, SITES, MEMBERS, BEGIN, END].iter().filter(|flag| missed & **flag != 0).map(|flag| words(*flag)).collect();
                if !missed.is_empty() {
                    bad.push(format!("{said}: unchanged {}", missed.join(", ")));
                }
            }
        }
    }
    assert!(bad.is_empty(), "{} drags:\n{}", bad.len(), bad.join("\n"));
    let gone: Vec<_> = (0..NOT_MODELLED.len()).filter(|at| !unmodelled.contains(at)).map(|at| NOT_MODELLED[at]).collect();
    assert!(gone.is_empty(), "listed as not modelled, and every change they list is made: {gone:?}");
}
