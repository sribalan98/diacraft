//! What the tests of the General batch share: a master as the shipped catalogue builds it for a page of either units, in a document of its own, and the readings of it that
//! each family's tests hold to the numbers its spec records.

use std::sync::Arc;

use diacraft_calc::{Budget, CommitReport, EvalOptions, commit};
use diacraft_doc::{Cell, CellAddr, CellName, Document, Owner, Resolver, RowKey, SectionKey, Shape, ShapeList, ShapeRef, SheetRef, Value};
use diacraft_render::export::unpremultiply;
use diacraft_render::{Renderer, View};

use super::Facts;
use crate::stencil::{Units, build_master_in, catalogue};

/// One master of a figure as a drawing of its units holds it, in a document of its own, worked out.
pub(in crate::stencil) struct Built {
    pub doc: Document,
    pub facts: &'static Facts,
    pub width: f64,
    pub height: f64,
}

impl Built {
    pub(in crate::stencil) fn top(&self) -> SheetRef {
        SheetRef::Shape(ShapeRef::top(Owner::Master(1), 0))
    }

    /// The sheet of the shape and, after it, of each member of its group.
    pub(in crate::stencil) fn sheets(&self) -> Vec<SheetRef> {
        let top = ShapeRef::top(Owner::Master(1), 0);
        let members = self.doc.shape(&top).map_or(0, |s| s.children.len());
        let mut all = vec![SheetRef::Shape(top.clone())];
        all.extend((0..members).map(|k| SheetRef::Shape(top.child(u32::try_from(k).unwrap()))));
        all
    }

    pub(in crate::stencil) fn members(&self) -> usize {
        self.sheets().len() - 1
    }

    pub(in crate::stencil) fn number(&self, sheet: &SheetRef, addr: &CellAddr) -> Option<f64> {
        let res = Resolver::new(&self.doc);
        res.resolve(sheet, addr)?.value.cell?.value.as_ref()?.number()
    }

    pub(in crate::stencil) fn cell(&self, name: &str) -> Option<f64> {
        self.number(&self.top(), &CellAddr::direct(name))
    }

    /// The rows of a section of the top shape: the key of each, and its cells' numbers by name.
    pub(in crate::stencil) fn rows(&self, section: &str) -> Vec<(RowKey, std::collections::BTreeMap<String, f64>)> {
        self.rows_of(&self.top(), section, None)
    }

    pub(in crate::stencil) fn rows_of(
        &self,
        sheet: &SheetRef,
        section: &str,
        ix: Option<u32>,
    ) -> Vec<(RowKey, std::collections::BTreeMap<String, f64>)> {
        let res = Resolver::new(&self.doc);
        let key = SectionKey::new(section, ix);
        res.effective_rows(sheet, &key)
            .unwrap_or_default()
            .iter()
            .map(|row| {
                let cells = row.cells.iter().filter_map(|(n, r)| Some((n.as_str().to_owned(), r.value.cell?.value.as_ref()?.number()?))).collect();
                (row.key.clone(), cells)
            })
            .collect()
    }

    /// The `X` and `Y` of each connection point.
    pub(in crate::stencil) fn points(&self) -> Vec<(f64, f64, f64, f64, f64)> {
        self.rows("Connection")
            .into_iter()
            .map(|(_, c)| {
                (c["X"], c["Y"], c.get("DirX").copied().unwrap_or(0.0), c.get("DirY").copied().unwrap_or(0.0), c.get("Type").copied().unwrap_or(0.0))
            })
            .collect()
    }

    /// The `X` and `Y` of each control handle.
    pub(in crate::stencil) fn handles(&self) -> Vec<(String, f64, f64, f64, f64)> {
        self.rows("Control")
            .into_iter()
            .map(|(key, c)| {
                let name = match key {
                    RowKey::Name(n) => n.to_string(),
                    RowKey::Ix(i) => i.to_string(),
                };
                (name, c["X"], c["Y"], c["XCon"], c["YCon"])
            })
            .collect()
    }

    /// Every formula of the shape and its members that has no number, after the work-out: a formula that failed or names nothing.
    pub(in crate::stencil) fn unsettled(&self) -> Vec<String> {
        let mut bad = Vec::new();
        let top = ShapeRef::top(Owner::Master(1), 0);
        let shape = self.doc.shape(&top).unwrap();
        for s in std::iter::once(shape).chain(shape.children.iter()) {
            let mut check = |name: &str, cell: &Cell| {
                if let diacraft_doc::FormulaSlot::Local(parsed) = &cell.formula {
                    // An action cell is never worked out.
                    if name == "Action" {
                        return;
                    }
                    // A number, or a colour (`TINT` and `SHADE` give one), with no error beside it.
                    let worked = cell.error.is_none() && cell.value.as_ref().is_some_and(|v| v.number().is_some() || is_colour(v.text()));
                    if parsed.ast.is_err() || !worked {
                        bad.push(format!("{} {name} = {} : {:?}", s.name.as_deref().unwrap_or("top"), parsed.source, cell.value));
                    }
                }
            };
            for (n, c) in &s.sheet.cells {
                check(n.as_str(), c);
            }
            for section in &s.sheet.sections {
                for (n, c) in &section.cells {
                    check(n.as_str(), c);
                }
                for row in section.rows.iter() {
                    for (n, c) in &row.cells {
                        check(n.as_str(), c);
                    }
                }
            }
        }
        bad
    }

    /// Sets a cell of the top shape to a constant number of inches and works the master out again.
    pub(in crate::stencil) fn write(&mut self, section: Option<(&str, &str)>, cell: &str, value: f64) -> CommitReport {
        let mut master = (**self.doc.master(1).unwrap()).clone();
        let shape = Arc::make_mut(master.shapes.get_mut(0).unwrap());
        let sheet = Arc::make_mut(&mut shape.sheet);
        let target = match section {
            None => sheet.cells.entry(CellName::new(cell)).or_default(),
            Some((name, row)) => {
                let section = sheet.sections.iter_mut().find(|s| s.name.as_str() == name).expect("section");
                let section = Arc::make_mut(section);
                let row = section.rows.iter_mut().find(|r| r.name.as_deref() == Some(row)).expect("row");
                Arc::make_mut(row).cells.entry(CellName::new(cell)).or_default()
            }
        };
        *target = length(value);
        let mut doc = Document::new_blank();
        doc.add_master(master).unwrap();
        let report = commit(&mut doc, &Budget::default(), EvalOptions::default());
        self.doc = doc;
        report
    }

    /// The figure drawn alone in the middle of a square page, as `cell` by `cell` pixels of straight RGBA on white.
    pub(in crate::stencil) fn picture(&self, cell: u32) -> Vec<u8> {
        let mut shape: Shape = (**self.doc.shape(&ShapeRef::top(Owner::Master(1), 0)).unwrap()).clone();
        // A one-dimensional figure may draw about its begin point, so it needs more room than its frame.
        let longest = self.width.max(self.height).max(0.5);
        let side = longest * if self.facts.one_d() { 2.6 } else { 1.3 };
        let sheet = Arc::make_mut(&mut shape.sheet);
        for pin in ["PinX", "PinY"] {
            sheet.cells.insert(CellName::new(pin), length(side * 0.5));
        }
        let mut doc = Document::new_blank();
        crate::draw::set_size(&mut doc, 1, crate::draw::SizeChoice::Custom { width: side, height: side }).unwrap();
        crate::draw::page_mut(&mut doc, 1).unwrap().shapes = ShapeList::from_vec(vec![Arc::new(shape)]);
        commit(&mut doc, &Budget::default(), EvalOptions::default());
        let view = View::fit_page(&doc, 1, f64::from(cell) / side).unwrap();
        let mut renderer = Renderer::with_shared_fonts(crate::measure::renderer_fonts());
        renderer.set_paper(Some(diacraft_color::Rgba::WHITE));
        let rendered = renderer.render(&doc, 1, &view);
        let straight = unpremultiply(&rendered.rgba_premul);
        // The view rounds its sides up, so the picture is cut to the cell.
        let mut out = vec![255_u8; (cell * cell * 4) as usize];
        for y in 0..cell.min(rendered.height) {
            let from = (y * rendered.width * 4) as usize;
            let to = (y * cell * 4) as usize;
            let run = (cell.min(rendered.width) * 4) as usize;
            out[to..to + run].copy_from_slice(&straight[from..from + run]);
        }
        out
    }

    /// Every vertex of every path, as `(sheet, x, y)`.
    pub(in crate::stencil) fn vertices(&self) -> Vec<(usize, String, f64, f64)> {
        let mut out = Vec::new();
        for (k, sheet) in self.sheets().into_iter().enumerate() {
            let res = Resolver::new(&self.doc);
            for key in res.effective_sections(&sheet, "Geometry").unwrap_or_default() {
                for (_, cells) in self.rows_of(&sheet, "Geometry", key.ix) {
                    if let (Some(x), Some(y)) = (cells.get("X"), cells.get("Y")) {
                        out.push((k, format!("{:?}", key.ix), *x, *y));
                    }
                }
            }
        }
        out
    }

    /// The paths of a filled `Geometry` section that do not come back to where they started.
    pub(in crate::stencil) fn open_fills(&self) -> Vec<String> {
        let mut bad = Vec::new();
        for (k, sheet) in self.sheets().into_iter().enumerate() {
            let res = Resolver::new(&self.doc);
            for key in res.effective_sections(&sheet, "Geometry").unwrap_or_default() {
                let flag = |name: &str| self.number(&sheet, &CellAddr::in_section("Geometry", key.ix, name)).unwrap_or(0.0);
                let rows = res.effective_rows(&sheet, &key).unwrap();
                if flag("NoFill") == 1.0 || rows.first().and_then(|r| r.row_type.as_deref()) == Some("Ellipse") {
                    continue;
                }
                let at =
                    |row: &diacraft_doc::EffectiveRow<'_>, n: &str| self.number(&sheet, &CellAddr::in_row("Geometry", key.ix, row.key.clone(), n));
                let (first, last) = (rows.first().unwrap(), rows.last().unwrap());
                let (Some(ax), Some(ay), Some(bx), Some(by)) = (at(first, "X"), at(first, "Y"), at(last, "X"), at(last, "Y")) else {
                    bad.push(format!("sheet {k} section {:?}: a first or last row has no X or Y", key.ix));
                    continue;
                };
                let (a, b) = ((ax, ay), (bx, by));
                if (a.0 - b.0).abs() > 1e-9 || (a.1 - b.1).abs() > 1e-9 {
                    bad.push(format!("sheet {k} section {:?}: {a:?} to {b:?}", key.ix));
                }
            }
        }
        bad
    }
}

/// Whether `text` is a colour as a cell holds one: `#` and six hex digits (an error reads `#REF!` and the like).
fn is_colour(text: &str) -> bool {
    text.strip_prefix('#').is_some_and(|hex| hex.len() == 6 && hex.bytes().all(|b| b.is_ascii_hexdigit()))
}

fn length(v: f64) -> Cell {
    Cell::constant(Value::from_text(&crate::stencil::number_text(v))).with_unit("IN")
}

/// Builds the master of the figure `facts` describes, as the catalogue builds it for a US page (`us`) or a metric one, and works its document out.
pub(in crate::stencil) fn build(facts: &'static Facts, us: bool) -> (Built, CommitReport) {
    let spec = catalogue::current().find_exact(facts.id).unwrap_or_else(|| panic!("{} is registered", facts.id));
    let units = if us { Units::Us } else { Units::Metric };
    let (width, height) = spec.size_in(units);
    let mut doc = Document::new_blank();
    doc.add_master(build_master_in(spec, 1, units)).unwrap();
    let report = commit(&mut doc, &Budget::default(), EvalOptions::default());
    (Built { doc, facts, width, height }, report)
}
