//! The connectors of a flowchart's links, after the shapes and in the order the links are made.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{Connect, Shape, Text};
use diacraft_mermaid::{Flowchart, Link, Mark, Stroke};

use super::ROUTES;
use super::look::{Look, Looks};
use super::nodes::{Nodes, text};
use crate::draw::{Beside, EndGlue, ImportedEnd, TextExtent, imported_connector};
use crate::graphpage::arrange::{Drawn, Named};
use crate::graphpage::cells::{PER_INCH, points, put};
use crate::graphpage::instances::{Instances, Unmade};
use crate::graphpage::lettering::paragraphs;
use crate::graphpage::lettering::{Letters, Ruler, letters_height, set_edge_block};
use crate::graphpage::node::{self, Bundles};
use crate::graphpage::path::{self, append, follow_width};
use crate::graphpage::{LABEL_SPACE, Meter};
use crate::stencil::plain;

/// What the model holds for a link beside its text, and how often it holds that.
const LINK_BYTES: usize = 40_960;
const TEXT_COPIES: usize = 3;

/// The width of a thick link, in points: 3.5 pixels.
const THICK: f64 = 2.625;

/// The width of a connector that asks for none, in points, and the size class of its marks: what the drawing gives them.
const USUAL_WIDTH: f64 = 0.72;
const USUAL_MARKS: i64 = 2;

/// `LinePattern` of a dotted line.
const DOTS: f64 = 3.0;

/// The flowchart's links as connectors.
#[derive(Default)]
pub(super) struct Links {
    pub(super) shapes: Vec<Shape>,
    pub(super) glue: Vec<Connect>,
    /// What the layout works on.
    pub(super) drawn: Drawn,
}

/// The labels that were written before, each with its size. The links of one statement share their label, so ten thousand of them set its letters once.
#[derive(Default)]
struct Written(HashMap<Key, Shown>);

/// A label by where it is held, and the size and the style of its letters.
type Key = (usize, u64, u8);

/// A label's text, and its size in inches.
type Shown = (Option<Arc<Text>>, (f64, f64));

impl Written {
    fn of(&mut self, label: &Arc<str>, letters: &Letters, ruler: &mut Ruler) -> Shown {
        let key = (Arc::as_ptr(label).cast::<u8>().addr(), letters.size.to_bits(), letters.style);
        self.0.entry(key).or_insert_with(|| (text(label), ruler.size(&paragraphs(label), letters))).clone()
    }
}

/// The number of the line end that `mark` is.
fn line_end(mark: Option<Mark>) -> i64 {
    match mark {
        None => 0,
        Some(Mark::Point) => 4,
        Some(Mark::Circle) => 10,
        // A slanted stroke across the line: no line end is a cross.
        Some(Mark::Cross) => 23,
    }
}

/// Makes the connectors of `chart` between the shapes of `nodes`.
pub(super) fn make(chart: &Flowchart, looks: &Looks, nodes: &mut Nodes, given: &mut Instances, meter: &mut Meter) -> Result<Links, Unmade> {
    let mut made = Links::default();
    let mut bundles = Bundles::new();
    let mut written = Written::default();
    for link in &chart.links {
        meter.charge(link.label.len().saturating_mul(TEXT_COPIES).saturating_add(LINK_BYTES))?;
        let Some((begin, end)) = ends(nodes, link) else { continue };
        let id = given.next_id()?;
        let look = looks.together(&link.styles);
        let (mut connector, glue) = imported_connector(id, begin, end);
        let reach = dress(&mut connector, link, &look);
        let mut size = (0.0, 0.0);
        if !link.label.is_empty() {
            let letters = Letters { size: look.letters(), style: look.letter_style(), ..Letters::USUAL };
            (connector.text, size) = written.of(&link.label, &letters, &mut nodes.ruler);
            look.write_letters(Arc::make_mut(&mut connector.sheet), Letters::USUAL.size);
            set_edge_block(&mut connector);
            let block = (size.0 + 2.0 * LABEL_SPACE.0, size.1 + 2.0 * LABEL_SPACE.1);
            made.drawn.texts.push(TextExtent { place: nodes.shapes.len().saturating_add(made.shapes.len()), size: block });
            if link.from != link.to {
                made.drawn.names.push(Named { id, size: (size.0, letters_height(size.1, letters.size)), reach });
            }
        }
        straight(&mut connector, (begin.at, end.at));
        made.drawn.unrouted.push(id);
        if link.stroke != Stroke::Invisible {
            bundles.entry(node::between([begin, end])).or_default().push(Beside { id, label: size });
        }
        made.glue.extend(glue);
        made.shapes.push(connector);
    }
    made.drawn.bundles = bundles.into_values().filter(|bundle| bundle.len() > 1).collect();
    Ok(made)
}

/// The two ends of `link`, each glued to the whole of its shape.
fn ends(nodes: &Nodes, link: &Link) -> Option<(ImportedEnd, ImportedEnd)> {
    let (from, to) = (nodes.places.get(link.from)?, nodes.places.get(link.to)?);
    let places = node::facing(from, to, link.from == link.to);
    let end = |node: usize, at| nodes.shapes.get(node).map(|shape| ImportedEnd { glue: EndGlue::Whole { shape: shape.id }, at });
    end(link.from, places.0).zip(end(link.to, places.1))
}

/// Draws `connector` straight from one end to the other until it is routed.
fn straight(connector: &mut Shape, (from, to): ((f64, f64), (f64, f64))) {
    let width = (to.0 - from.0).hypot(to.1 - from.1);
    let Some(rows) = path::rows(connector) else { return };
    append(rows, "MoveTo", (0.0, 0.0));
    append(rows, "LineTo", (width, 0.0));
    follow_width(rows, width);
}

/// The look of a connector: its line, its marks and how it is routed. → how far in from its end the longer of its marks reaches, in inches.
#[expect(clippy::cast_precision_loss, reason = "a line end's number is 0, 4, 10 or 23, exact in f64")]
fn dress(connector: &mut Shape, link: &Link, look: &Look) -> f64 {
    let sheet = Arc::make_mut(&mut connector.sheet);
    match link.stroke {
        Stroke::Normal => {}
        Stroke::Thick => put(sheet, "LineWeight", points(THICK)),
        Stroke::Dotted => put(sheet, "LinePattern", plain(DOTS)),
        Stroke::Invisible => {}
    }
    look.write_line(sheet);
    if link.stroke == Stroke::Invisible {
        put(sheet, "LinePattern", plain(0.0));
    }
    let width = look.width().unwrap_or(if link.stroke == Stroke::Thick { THICK } else { USUAL_WIDTH });
    let mut reach = 0.0_f64;
    for (cell, mark) in [("BeginArrow", link.begin), ("EndArrow", link.end)] {
        let number = line_end(mark);
        reach = reach.max(diacraft_render::line_end_reach(number, USUAL_MARKS, width / PER_INCH));
        put(sheet, cell, plain(number as f64));
    }
    put(sheet, "ShapeRouteStyle", plain(ROUTES.0));
    put(sheet, "ConLineRouteExt", plain(ROUTES.1));
    reach
}
