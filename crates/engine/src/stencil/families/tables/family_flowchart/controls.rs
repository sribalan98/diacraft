//! Control handles and the geometry that reads them, for the core Flowchart families' finisher. A handle is a row of the master's `Controls` section named
//! `Row_1` and up, with its place as a formula that keeps the handle where its behaviour says on a resize; a [`Outline`] is a `Geometry` section written as formulas that may read the handles.
//!
//! **Tokens.** A formula writes `{c}` for the middle line (`Height*0.5`), `{1x}` and `{1y}` for `Controls.Row_1` (its `X`) and `Controls.Row_1.Y` (and so on for each row), and `{1x0}` and `{1y0}` for the
//! place the handle has before anyone moves it, so that `{1x}-{1x0}` is how far it has been moved. **Fixed lengths follow the drop scale** like every other built-in length.

use std::sync::Arc;

use diacraft_doc::{Cell, Row as DocRow, Section, Shape, Value};

use crate::stencil::put;

/// The factor a fixed length of a master is written with.
const FACTOR: &str = "IF(DropOnPageScale>0,DropOnPageScale,1)";

/// How one axis of a handle behaves on a resize, and where it is on drop.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Axis {
    /// The share of the width (x) or height (y) the handle sits at on drop; ignored when `inches` is set.
    pub share: f64,
    /// A distance in inches from the middle line (for a 1-D figure, whose height is 0), or from 0.
    pub inches: Option<f64>,
    /// The behaviour code, 0 to 9.
    pub code: u8,
}

/// One control handle.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Handle {
    /// The row number: `Row_<n>`.
    pub n: u8,
    pub x: Axis,
    pub y: Axis,
    pub glue: bool,
    /// What it moves, in DiaCraft's words (the handle's tip).
    pub tip: &'static str,
}

/// A row of a formula geometry.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Row {
    /// `MoveTo`.
    M(&'static str, &'static str),
    /// `LineTo`.
    L(&'static str, &'static str),
    /// `EllipticalArcTo` through a third point, of a circle: `(x, y, via x, via y)`.
    A(&'static str, &'static str, &'static str, &'static str),
}

/// One `Geometry` section of formulas.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Outline {
    pub fill: bool,
    /// The `NoShow` formula, or empty for a section always shown.
    pub no_show: &'static str,
    pub rows: &'static [Row],
}

impl Axis {
    pub(crate) const fn share(share: f64, code: u8) -> Axis {
        Axis { share, inches: None, code }
    }

    pub(crate) const fn inches(inches: f64, code: u8) -> Axis {
        Axis { share: 0.0, inches: Some(inches), code }
    }

    /// The formula of the handle's place along `of` (`Width` or `Height`), whose size on drop is `size` inches.
    fn formula(self, of: &str, size: f64) -> String {
        if let Some(inches) = self.inches {
            return format!("{of}*0.5+{}*{FACTOR}", number(inches));
        }
        let fixed = |v: f64| format!("{}*{FACTOR}", number(v));
        match self.code % 5 {
            // Keeps its distance from the left edge or the bottom.
            2 => fixed(self.share * size),
            // Keeps its distance from the centre.
            3 => format!("{of}*0.5+{}", fixed((self.share - 0.5) * size)),
            // Keeps its distance from the right edge or the top.
            4 => format!("{of}-{}", fixed((1.0 - self.share) * size)),
            // Moves in proportion (0 and 1).
            _ => format!("{of}*{}", number(self.share)),
        }
    }
}

/// A number as a formula writes it: to nine places where that is all its digits, else every digit, so that a handle's place and the share of the size a figure reads beside it are one
/// number (a handle 0.267 of a height whose product is no nine-place number left a residue that a drop beyond the range of eight kept as the master's).
fn number(v: f64) -> String {
    let short = crate::stencil::number_text(v);
    if short.parse::<f64>().ok() == Some(v) { short } else { format!("{v}") }
}

/// A formula with no cached value, which the master's build settles.
fn formula(text: &str) -> Cell {
    Cell::with_formula(text, None).with_unit("IN")
}

fn constant(v: u8) -> Cell {
    Cell::constant(Value::from_text(&v.to_string()))
}

/// The `Controls` section of `handles` for a master whose drop size is `(width, height)`.
pub(crate) fn controls_section(handles: &[Handle], (width, height): (f64, f64)) -> Section {
    // The section's name in the model and in files is `Control`; a formula spells it `Controls`.
    let mut section = Section::new("Control", None);
    for handle in handles {
        let name = format!("Row_{}", handle.n);
        let mut row = DocRow { name: Some(Arc::from(name.as_str())), ..DocRow::default() };
        let cells = [
            ("X", formula(&handle.x.formula("Width", width))),
            ("Y", formula(&handle.y.formula("Height", height))),
            ("XDyn", formula(&format!("Controls.{name}"))),
            ("YDyn", formula(&format!("Controls.{name}.Y"))),
            ("XCon", constant(handle.x.code)),
            ("YCon", constant(handle.y.code)),
            ("CanGlue", constant(u8::from(handle.glue)).with_unit("BOOL")),
            ("Prompt", Cell::constant(Value::from_text(handle.tip)).with_unit("STR")),
        ];
        for (cell, value) in cells {
            put(&mut row.cells, cell, value);
        }
        section.append_row(Arc::new(row));
    }
    section
}

/// `text` with its tokens written out for the handles of a master whose drop size is `size`.
pub(crate) fn expand(text: &str, handles: &[Handle], (width, height): (f64, f64)) -> String {
    let mut out = text.replace("{c}", "Height*0.5");
    // The highest row first, so that `{1x}` never eats the start of `{11x}`.
    for handle in handles.iter().rev() {
        let n = handle.n;
        for (token, value) in [
            (format!("{{{n}x0}}"), format!("({})", handle.x.formula("Width", width))),
            (format!("{{{n}y0}}"), format!("({})", handle.y.formula("Height", height))),
            (format!("{{{n}x}}"), format!("Controls.Row_{n}")),
            (format!("{{{n}y}}"), format!("Controls.Row_{n}.Y")),
        ] {
            out = out.replace(&token, &value);
        }
    }
    out
}

/// The `Geometry` sections of `outlines`, `IX` from `first`.
pub(crate) fn geometry_sections(outlines: &[Outline], handles: &[Handle], size: (f64, f64), first: u32) -> Vec<Section> {
    outlines
        .iter()
        .enumerate()
        .map(|(n, outline)| {
            let ix = first.saturating_add(u32::try_from(n).unwrap_or(u32::MAX));
            let mut section = Section::new("Geometry", Some(ix));
            for flag in ["NoFill", "NoLine", "NoShow", "NoSnap", "NoQuickDrag"] {
                let on = flag == "NoFill" && !outline.fill;
                put(&mut section.cells, flag, constant(u8::from(on)));
            }
            if !outline.no_show.is_empty() {
                put(&mut section.cells, "NoShow", Cell::with_formula(&expand(outline.no_show, handles, size), None));
            }
            for (at, row) in outline.rows.iter().enumerate() {
                let (kind, cells): (&str, Vec<(&str, &str)>) = match row {
                    Row::M(x, y) => ("MoveTo", vec![("X", x), ("Y", y)]),
                    Row::L(x, y) => ("LineTo", vec![("X", x), ("Y", y)]),
                    Row::A(x, y, a, b) => ("EllipticalArcTo", vec![("X", x), ("Y", y), ("A", a), ("B", b)]),
                };
                let mut doc_row = DocRow {
                    ix: Some(u32::try_from(at.saturating_add(1)).unwrap_or(u32::MAX)),
                    row_type: Some(Arc::from(kind)),
                    ..DocRow::default()
                };
                for (cell, text) in cells {
                    // A plain 0 is a constant and no formula: the `.odg` writer takes it as the edge of the box.
                    let text = expand(text, handles, size);
                    let held = if text == "0" { constant(0).with_unit("IN") } else { formula(&text) };
                    put(&mut doc_row.cells, cell, held);
                }
                if kind == "EllipticalArcTo" {
                    // The axis along the box's x, and a circle.
                    put(&mut doc_row.cells, "C", constant(0));
                    put(&mut doc_row.cells, "D", constant(1));
                }
                section.append_row(Arc::new(doc_row));
            }
            section
        })
        .collect()
}

/// Puts the formula geometry of `outlines` on the shape in place of the `Geometry` sections it has.
pub(crate) fn replace_geometry(shape: &mut Shape, outlines: &[Outline], handles: &[Handle], size: (f64, f64)) {
    let sheet = Arc::make_mut(&mut shape.sheet);
    sheet.remove_sections(|s| s.name.as_str() == "Geometry");
    for section in geometry_sections(outlines, handles, size, 0) {
        sheet.insert_section(usize::MAX, Arc::new(section));
    }
}
