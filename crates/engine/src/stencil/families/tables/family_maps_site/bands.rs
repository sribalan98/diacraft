//! **The site and map masters whose own line is off** (`LinePattern` 0) but whose figure is drawn by lines: the lines are bands ([`crate::stencil::bands`]). A
//! sign's pictogram is cut out of its painted plate, a metro curve is a quarter ring, and a station and a chain-link gate are groups that hold their lines in the
//! member "Figure", filled with the colour of their line.

use std::sync::Arc;

use diacraft_doc::{Section, Shape};

use crate::stencil::bands::{self, At, Drawing, Ends};
use crate::stencil::family_general::figure::{filled, grouped, grouped_over, inked};
use crate::stencil::group_master::Factor;
use crate::stencil::{Co, Flag, MasterSpec, Outline, PathSpec, Seg, Units, fh, fw, path_sections};

/// How a master shows a figure drawn by lines.
#[derive(Clone, Copy)]
enum Shown {
    /// As holes of the plate the first path draws, so that the paper shows through whatever the plate is filled with.
    CutFromThePlate,
    /// As filled sections of its own.
    InItsSections,
    /// As the member "Figure" of a group, over the painted paths, which are its first member.
    InAMember,
}

/// How master `id` shows its figure, the width of a band as a share of the smaller side of the box and how a line ends; `None` for a master drawn as its paths say.
fn shown(id: &str) -> Option<(Shown, f64, Ends)> {
    match id.split_once('.')? {
        ("recreation-shapes", _) | (_, "accessible-sign") => Some((Shown::CutFromThePlate, 0.06, Ends::Round)),
        ("metro-shapes", "metro-curve-1" | "metro-curve-2") => Some((Shown::InItsSections, 0.08, Ends::Flat)),
        ("metro-shapes", "station") => Some((Shown::InAMember, 0.1, Ends::Round)),
        (_, "chain-link-gate") => Some((Shown::InAMember, 0.05, Ends::Round)),
        _ => None,
    }
}

/// Puts the figure of a master whose line is off in bands, in the place of the geometry the generic build drew.
pub(super) fn show(spec: &MasterSpec, units: Units, shape: &mut Shape) {
    let Some((how, share, ends)) = shown(spec.id) else { return };
    let Outline::Paths { paths, .. } = &spec.outline else { return };
    let size = spec.size_in(units);
    // A box with next to no height (the classic chain-link gate's) takes its band's width from its longer side.
    let width = (share * size.0.min(size.1)).max(0.03 * size.0.max(size.1));
    let drawn = |figure: &mut dyn Iterator<Item = &PathSpec>| {
        let mut drawing = Drawing::default();
        for path in figure {
            for run in runs(path.segs, size) {
                if path.fill { drawing.area(run) } else { drawing.line(run) }
            }
        }
        drawing.outlines(width, ends)
    };
    match how {
        Shown::CutFromThePlate => {
            let Some((plate, figure)) = paths.split_first() else { return };
            let cut = pieces(&drawn(&mut figure.iter()), size);
            let mut sections = vec![(true, plate.segs, &plate.no_show, &plate.no_line)];
            sections.extend(cut.iter().map(|segs| (true, segs.as_slice(), &plate.no_show, &plate.no_line)));
            replace(shape, path_sections(&sections, size, Factor::Shape));
        }
        Shown::InItsSections => {
            let bands = pieces(&drawn(&mut paths.iter()), size);
            let sections: Vec<_> = bands.iter().map(|segs| (true, segs.as_slice(), &Flag::Off, &Flag::Off)).collect();
            replace(shape, path_sections(&sections, size, Factor::Shape));
        }
        Shown::InAMember => {
            let member = inked("Figure", filled(&drawn(&mut paths.iter().filter(|p| !p.fill)), size));
            let painted: Vec<_> = paths.iter().filter(|p| p.fill).map(|p| (p.fill, p.segs, &p.no_show, &p.no_line)).collect();
            replace(shape, Vec::new());
            if painted.is_empty() {
                grouped(shape, &[member]);
            } else {
                grouped_over(shape, "Sign", path_sections(&painted, size, Factor::Group), &member);
            }
        }
    }
}

fn replace(shape: &mut Shape, sections: Vec<Section>) {
    let sheet = Arc::make_mut(&mut shape.sheet);
    sheet.remove_sections(|s| s.name.as_str() == "Geometry");
    for section in sections {
        sheet.push_section(Arc::new(section));
    }
}

/// Each closed run of `outlines` as a path of its own, in shares of a box `size` inches.
fn pieces(outlines: &[Vec<At>], (w, h): (f64, f64)) -> Vec<Vec<Seg>> {
    let closed = |run: &Vec<At>| {
        let first = run.first()?;
        let mut segs = vec![Seg::Move(fw(first.0 / w), fh(first.1 / h))];
        segs.extend(run.iter().skip(1).chain([first]).map(|p| Seg::Line(fw(p.0 / w), fh(p.1 / h))));
        Some(segs)
    };
    outlines.iter().filter_map(closed).collect()
}

/// The places of `segs` in a box `size` inches, each run apart.
fn runs(segs: &[Seg], (w, h): (f64, f64)) -> Vec<Vec<At>> {
    let at = |x: Co, y: Co| (x.value(w, h), y.value(w, h));
    let mut out: Vec<Vec<At>> = Vec::new();
    for seg in segs {
        match *seg {
            Seg::Move(x, y) => out.push(vec![at(x, y)]),
            Seg::Ellipse => out.push(bands::ellipse((w / 2.0, h / 2.0), (w / 2.0, h / 2.0))),
            _ => {
                let Some(run) = out.last_mut() else { continue };
                let Some(&from) = run.last() else { continue };
                match *seg {
                    Seg::Line(x, y) => run.push(at(x, y)),
                    Seg::Arc { to, via } => run.extend(bands::arc(from, at(via.0, via.1), at(to.0, to.1)).into_iter().skip(1)),
                    Seg::Half { to, via, rx, ry } => {
                        let radii = (rx.value(w, h), ry.value(w, h));
                        run.extend(bands::ellipse_arc(from, at(via.0, via.1), at(to.0, to.1), radii).into_iter().skip(1));
                    }
                    // No figure here draws one: its chord stands for it.
                    Seg::RelativeCubic { end, .. } => run.push((end.0 * w, end.1 * h)),
                    Seg::Move(..) | Seg::Ellipse => {}
                }
            }
        }
    }
    out
}
