//! The shapes of a page as its rows of glue name them.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{Connect, Page, Shape, ShapeType};
use diacraft_sheetxml::passthrough::canonical_u32;

use super::{Role, end_of, is_row};
use crate::read::Affine;
use crate::read::elements::connectors::glue_formula;
use crate::write::elements::own;
use crate::write::elements::shapes::is_new_picture;

/// The most bytes of the formula of an end glued to a connection point: two numbers of ten digits, each written twice. A longer formula is none, and is not looked through once for each row that names its shape.
const MOST_GLUE_BYTES: usize = 128;

/// The shapes of a page by their `ID` (the first that has a number), each with the map of the groups round it to the page (`None` where a cell of one is no number).
pub(crate) struct OnPage<'a> {
    by_id: HashMap<u32, (&'a Shape, Option<Affine>)>,
}

impl<'a> OnPage<'a> {
    /// The shapes of `page` at every depth, each a step.
    pub(crate) fn of(page: &'a Page, steps: &mut u64) -> OnPage<'a> {
        let mut by_id: HashMap<u32, (&Shape, Option<Affine>)> = HashMap::new();
        let mut stack: Vec<(&Arc<Shape>, Option<Affine>)> = page.shapes.iter().rev().map(|shape| (shape, Some(Affine::IDENTITY))).collect();
        while let Some((shape, outer)) = stack.pop() {
            *steps = steps.saturating_add(1);
            // A deleted-member marker is no shape of the page.
            if shape.del {
                continue;
            }
            by_id.entry(shape.id).or_insert((&**shape, outer));
            if !shape.children.is_empty() {
                let inner = outer.and_then(|outer| own::local_to_parent(&shape.sheet).map(|map| own::compose(&outer, &map)));
                stack.extend(shape.children.iter().rev().map(|member| (member, inner)));
            }
        }
        OnPage { by_id }
    }

    /// What the shape `id` is to a row of glue; `None` for one the page does not hold.
    pub(crate) fn role(&self, id: u32) -> Option<Role> {
        let (shape, _) = self.by_id.get(&id)?;
        let one_d = shape.sheet.cell("BeginX").is_some();
        // A guide of a VSDX file may hold ends too.
        Some(match (shape.kind == ShapeType::Guide, one_d) {
            (true, _) => Role::Guide,
            (false, true) if !shape.children.is_empty() => Role::LineGroup,
            (false, true) if !is_new_picture(shape) => Role::Line,
            _ => Role::Other,
        })
    }

    /// The row of the connection point that the formula of the end `begin` of the shape `row` is from glues it to, when it is the formula of an end glued to a point of the shape the row is to.
    pub(super) fn point_of_end(&self, row: &Connect, begin: bool) -> Option<u32> {
        let (shape, _) = self.by_id.get(&row.from_sheet)?;
        let formula = shape.sheet.cell(if begin { "BeginX" } else { "EndX" })?.formula.text().filter(|formula| formula.len() <= MOST_GLUE_BYTES)?;
        let (_, point) = formula.split_once("!Connections.X")?;
        let point = canonical_u32(point.split_once(',')?.0)?.checked_sub(1).filter(|point| is_row(*point))?;
        (formula == glue_formula(row.to_sheet, point)).then_some(point)
    }

    /// Where the row `row` holds the shape it is from, on the page in millionths of an inch: the end it is from, or the middle of a line and the pin of any other shape. `None` for a shape the page does
    /// not hold, and for a place that is no number.
    pub(crate) fn place(&self, row: &Connect) -> Option<(i64, i64)> {
        let (shape, outer) = self.by_id.get(&row.from_sheet)?;
        let outer = outer.as_ref()?;
        let at = if shape.sheet.cell("BeginX").is_some() {
            let [begin, end] = own::ends(&shape.sheet, outer)?;
            match end_of(row) {
                Some(true) => begin,
                Some(false) => end,
                None => (f64::midpoint(begin.0, end.0), f64::midpoint(begin.1, end.1)),
            }
        } else {
            outer.apply(own::cell_number(&shape.sheet, "PinX")?, own::cell_number(&shape.sheet, "PinY")?)
        };
        own::place_micro(at)
    }
}
