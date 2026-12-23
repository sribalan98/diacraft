//! Fits the board motifs into their measured functional boxes on a newly built master.
//! Geometry stays in shares of its member's frame. Members spanning the box keep the shape's frame, including its open margins, on an ODG round trip.

use super::{
    BURR_DISK, COPPER_BASE, FIRTH_DOT, FOLIO_CENTRE, Frame, KELP_LEAVES, KELP_STEM, Placed, REED_CORE, REEF_CENTRE, REEF_TICKS, SALT_STITCHES, WHOLE,
};
use crate::stencil::{Co, Factor, MasterSpec, Outline, OwnedPath, Seg, fh, fw, number_text, path_sections, put};
use diacraft_doc::{Cell, Shape, Sheet};
use std::sync::Arc;

#[derive(Clone, Copy)]
struct Stamp {
    left: f64,
    bottom: f64,
    width: f64,
    height: f64,
    quarter_turn: bool,
    mirror: bool,
    paper_unit: f64,
}

type Pair = (f64, f64);

impl Stamp {
    fn fit(glyph: &MasterSpec, box_size: Pair, region: (f64, f64, f64, f64), quarter_turn: bool, mirror: bool) -> Stamp {
        let (x, y, w, h) = region;
        let (gw, gh) = if quarter_turn { (glyph.height, glyph.width) } else { (glyph.width, glyph.height) };
        let scale = (box_size.0 * w / gw).min(box_size.1 * h / gh);
        let (width, height) = (gw * scale / box_size.0, gh * scale / box_size.1);
        let original_unit =
            glyph.identity.1.checked_sub(19).and_then(|i| super::ADDITIONS.get(usize::from(i))).map_or(super::UNIT, |recipe| recipe.paper_unit);
        Stamp { paper_unit: scale * original_unit, left: x + (w - width) * 0.5, bottom: y + (h - height) * 0.5, width, height, quarter_turn, mirror }
    }

    fn point(self, part: Placed, (x, y): Pair) -> Pair {
        let (x, y) = (part.left + part.across * x, part.bottom + part.up * y);
        let (x, y) = if self.quarter_turn { (1.0 - y, x) } else { (x, y) };
        let x = if self.mirror { 1.0 - x } else { x };
        (self.left + x * self.width, self.bottom + y * self.height)
    }

    fn segment(self, part: Placed, seg: Seg) -> Seg {
        let absolute = |(x, y): (Co, Co)| {
            let (x, y) = self.point(part, (x.w, y.h));
            (fw(x), fh(y))
        };
        match seg {
            Seg::Move(x, y) => {
                let (x, y) = absolute((x, y));
                Seg::Move(x, y)
            }
            Seg::Line(x, y) => {
                let (x, y) = absolute((x, y));
                Seg::Line(x, y)
            }
            Seg::Half { to, via, rx, ry } => {
                let (rx, ry) = (rx.w * part.across, ry.h * part.up);
                let (rx, ry) = if self.quarter_turn { (ry, rx) } else { (rx, ry) };
                Seg::Half { to: absolute(to), via: absolute(via), rx: fw(rx * self.width), ry: fh(ry * self.height) }
            }
            Seg::RelativeCubic { first, second, end } => {
                Seg::RelativeCubic { first: self.point(part, first), second: self.point(part, second), end: self.point(part, end) }
            }
            // The board builders use axis-aware half arcs for both circles and ellipses.
            other => other,
        }
    }
}

/// The existing member boxes that the first two boards use. The later boards already use a common frame.
fn member_box(at: u16, part: usize) -> Placed {
    match (at, part) {
        (2, 1) => SALT_STITCHES,
        (3, 1) => REED_CORE,
        (7, 0) => KELP_STEM,
        (7, 1) => KELP_LEAVES,
        (8, 1) => FOLIO_CENTRE,
        (14, 1) => COPPER_BASE,
        (15, 1) => BURR_DISK,
        (16, 1) => REEF_CENTRE,
        (16, 2) => REEF_TICKS,
        (17, 1) => FIRTH_DOT,
        _ => WHOLE,
    }
}

/// Distinct copies form the repeat unit. The returned placements depend only on the closed catalogue.
fn stamps(at: u16, glyph: &MasterSpec, size: Pair) -> Vec<Stamp> {
    let count = match at {
        15 => 9,
        21 | 40 => 2,
        _ => 1,
    };
    let inset = matches!(at, 13 | 27 | 28 | 37);
    (0..count)
        .map(|i| {
            let across = 1.0 / f64::from(count);
            let region = if inset {
                (0.13, 0.13, 0.74, 0.74)
            } else if at == 21 {
                // Continue the Cascade's two-unit gutter across the seam between its mirrored repeats.
                let gutter = across / 43.0;
                (f64::from(i) * across + gutter, 0.0, across - 2.0 * gutter, 1.0)
            } else {
                (f64::from(i) * across, 0.0, across, 1.0)
            };
            Stamp::fit(glyph, size, region, at == 40 && i == 1, at == 21 && i == 1)
        })
        .collect()
}

fn add_joins(at: u16, part: usize, paths: &mut Vec<OwnedPath>, stamp: Stamp, box_size: Pair) {
    let f = Frame::new(1., 1.);
    let x = |part: f64| stamp.left + stamp.width * part;
    let y = |part: f64| stamp.bottom + stamp.height * part;
    match (at, part) {
        (13, 0) | (27, 0) | (37, 2) => {
            // Join the outer spiral, a triangle edge, or the buoy's oval and mast. The rules end on the silhouette.
            let (left_y, top_x) = match at {
                27 => (y(0.5), x(16.0 / 39.0)),
                37 => (y(7.5 / 25.0), x(0.5)),
                _ => (y(0.5), x(0.5)),
            };
            paths.extend([f.stroke(&[(0.0, left_y), (x(0.0), left_y)]), f.stroke(&[(top_x, y(1.0)), (top_x, 1.0)])]);
        }
        (28, 1) => {
            // The dot's ink supplies the two joining rules. Their nominal thickness is the count on the board, in paper units.
            let line = 1.5 * stamp.paper_unit;
            let left_y = y(25.3361 / 37.0);
            let top_x = x(12.4399 / 21.0);
            paths.extend([
                f.rect(0.0, left_y - line / box_size.1 / 2.0, x(0.0), line / box_size.1),
                f.rect(top_x - line / box_size.0 / 2.0, y(1.0), line / box_size.0, 1.0 - y(1.0)),
            ]);
        }
        _ => {}
    }
}

/// A repeated mark stays a subpath of its original paint section, so the sections of a member do not grow with the stamps.
fn figure(outline: &Outline, glyph: &MasterSpec, part: usize, box_size: Pair, stamps: &[Stamp]) -> Vec<OwnedPath> {
    let Outline::Code { build, .. } = outline else { return Vec::new() };
    let at = glyph.identity.1;
    let originals = build();
    let placed = member_box(at, part);
    let mut paths = Vec::new();
    for original in &originals {
        let mut segs = Vec::new();
        for stamp in stamps {
            let mut run = original.segs.iter().map(|seg| stamp.segment(placed, *seg));
            if original.fill
                && let Some(Seg::Move(ax, ay)) = segs.first().copied()
                && let Some(Seg::Move(x, y)) = run.next()
            {
                // Join the closed marks with a retraced, unpainted segment. Each fill remains one closed run.
                segs.push(Seg::Line(x, y));
                segs.extend(run);
                segs.push(Seg::Line(ax, ay));
            } else {
                segs.extend(run);
            }
        }
        paths.push(OwnedPath { fill: original.fill, no_line: original.no_line, no_show: original.no_show, segs });
    }
    if let Some(first) = stamps.first() {
        add_joins(at, part, &mut paths, *first, box_size);
    }
    paths
}

fn set_geometry(sheet: &mut Sheet, paths: &[OwnedPath], size: Pair, factor: Factor) {
    let borrowed: Vec<_> = paths.iter().map(|p| (p.fill, p.segs.as_slice(), &p.no_show, &p.no_line)).collect();
    let sections = path_sections(&borrowed, size, factor);
    sheet.remove_sections(|s| s.name.as_str() == "Geometry");
    for section in sections {
        sheet.insert_section(sheet.sections.len(), Arc::new(section));
    }
}

fn following_control(sheet: &mut Sheet, glyph: &MasterSpec, size: Pair, part: usize) {
    let at = glyph.identity.1;
    let (control, offset) = match at {
        13 => ("Controls.Corner.X", 0.5),
        29 => ("Sheet.5!Controls.Depth.X", 0.1),
        _ => return,
    };
    let adjustment = format!("MAX(0.1,MIN(1,{control}/(Width*{})))", number_text(offset));
    let stamp = Stamp::fit(glyph, size, (0.0, 0.0, 1.0, 1.0), false, false);
    for section in sheet.sections.iter_mut().filter(|s| s.name.as_str() == "Geometry") {
        let section = Arc::make_mut(section);
        for row in section.rows.iter_mut() {
            let row = Arc::make_mut(row);
            let arc = row.row_type.as_deref() == Some("EllipticalArcTo");
            let coordinates: &[&str] = if at == 13 {
                &["X", "Y"]
            } else if at == 29 {
                if arc { &["Y", "B"] } else { &["Y"] }
            } else {
                &["X"]
            };
            for key in coordinates {
                let Some(cell) = row.cells.get_mut(*key) else { continue };
                let original = cell.formula.text().or_else(|| cell.value.as_ref().map(|v| v.text())).unwrap_or("0");
                let formula = match (at, part) {
                    // The plinth is nine units high in the 19-unit figure. Its base stays put; the disks move without changing their radii.
                    (29, 0) => format!("Height*{base}+(({original})-Height*{base})*{adjustment}", base = number_text(stamp.bottom)),
                    (29, _) => format!("({original})+Height*{}*({adjustment}-1)", number_text(stamp.height * 9.0 / 19.0)),
                    // Drift Knot's corner turns between its left and top edges, so it is sized from the top left: both its joins stay short.
                    (13, _) if *key == "Y" => format!("Height-(Height-({original}))*{adjustment}"),
                    _ => format!("({original})*{adjustment}"),
                };
                cell.formula = Cell::with_formula(&formula, None).formula;
                cell.value = None;
            }
        }
    }
}

/// A fitted recipe stroke becomes a fixed paper length once. Neither a later shape resize nor rendering at another DPI changes it.
fn fit_part(sheet: &mut Sheet, outline: &Outline, glyph: &MasterSpec, part: usize, size: Pair, factor: Factor, stamps: &[Stamp]) {
    set_geometry(sheet, &figure(outline, glyph, part, size, stamps), size, factor);
    if let Some((_, units)) = super::looks(glyph.identity.1).get(part).and_then(|look| look.line)
        && let Some(stamp) = stamps.first()
    {
        put(&mut sheet.cells, "LineWeight", super::length(units * stamp.paper_unit));
    }
    following_control(sheet, glyph, size, part);
}

pub(super) fn fit(spec: &MasterSpec, glyph: &MasterSpec, shape: &mut Shape) {
    let size = (spec.width, spec.height);
    let stamps = stamps(glyph.identity.1, glyph, size);
    let Outline::Group { members, .. } = &glyph.outline else {
        fit_part(Arc::make_mut(&mut shape.sheet), &glyph.outline, glyph, 0, size, Factor::Shape, &stamps);
        return;
    };
    // The two spools fit their cells at different scales. Each copy needs independently painted winding strokes.
    // Copies with equal scales can share the same geometry sections and paint.
    let copies_per_member = if glyph.identity.1 == 40 { 1 } else { stamps.len().max(1) };
    let mut children = Vec::new();
    for (copy, batch) in stamps.chunks(copies_per_member).enumerate() {
        for (part, (member, source)) in members.iter().zip(shape.children.iter()).enumerate() {
            let mut child = source.as_ref().clone();
            if copy > 0 {
                child.id = child.id.saturating_add(u32::try_from(members.len()).unwrap_or(0));
                let name: Arc<str> = format!("Turned {}", member.name.to_lowercase()).into();
                child.name = Some(name.clone());
                child.name_u = Some(name);
            }
            let sheet = Arc::make_mut(&mut child.sheet);
            for (name, formula) in [
                ("PinX", "GUARD(Sheet.5!Width*0.5)"),
                ("PinY", "GUARD(Sheet.5!Height*0.5)"),
                ("Width", "GUARD(Sheet.5!Width)"),
                ("Height", "GUARD(Sheet.5!Height)"),
            ] {
                put(&mut sheet.cells, name, Cell::with_formula(formula, None));
            }
            fit_part(sheet, &member.outline, glyph, part, size, Factor::Group, batch);
            children.push(Arc::new(child));
        }
    }
    shape.edit_members(|members| *members = children.into_iter().collect());
}
