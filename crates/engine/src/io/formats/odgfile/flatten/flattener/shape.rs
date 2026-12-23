//! The phases of flattening one shape: its frame, its style, its sections, its text and its copy.

use super::super::{Lost, THEME_LINK, Work};
use super::{ENDS, End, Entry, FRAME, FRAME_IF_SET, Flattener, MOST_INHERITED_FORMULA, Shown, deletions, holds_own_formula, own_markup};
use crate::draw::pen::oned::keeps_its_path;
use crate::draw::{PathStyle, path_style};
use diacraft_doc::{Cell, CellAddr, CellName, FormulaSlot, Links, Passthrough, Shape, ShapeRef, Sheet, SheetRef, Source, Value, owner_places_after};
use std::sync::Arc;

impl Flattener<'_, '_, '_> {
    /// Whether the shape is a connector: a 1-D shape that is glued, marked or routed, and not a drawn line ([`Flattener::shape_at`]).
    pub(super) fn is_connector(&self, shape: &Shape, shape_ref: &ShapeRef, one_d: bool, marked: bool, routed: bool) -> bool {
        // A drawn line is no connector, glued or not: with route cells an arc or a curve would be a connector whose path the writer does not write, and the file read again
        // would route it.
        one_d && (self.glued.contains_key(&shape.id) || marked || routed) && !keeps_its_path(self.draw, shape_ref)
    }

    /// The style the copy keeps its links to, and the sheet the copy begins from ([`Flattener::shape_at`]).
    pub(super) fn linked_sheet(&self, shape: &Shape, shape_ref: &ShapeRef) -> (Option<u32>, Sheet) {
        // **The link to the `Theme` style is carried**: a shape whose three links name it is written as a shape whose automatic style has it as its parent,
        // and so a shape dropped after `theme.apply` follows `theme.variant` when the file is read again (a copy with the root's links
        // and the theme's look as constants would not move with a variant). Then a cell the shape has from the style, and from no cell of its own or of its master's, is left to the
        // link: a constant would be the look of the theme as it is, and would be the shape's own after the file is read again. Links of any other kind are the root's.
        let carried = self.carried_link(shape, shape_ref);
        let link = carried.unwrap_or(0);
        let sheet = Sheet { links: Links { line: Some(link), fill: Some(link), text: Some(link) }, ..Sheet::default() };
        (carried, sheet)
    }

    /// A cell of the frame of a shape as the shape resolves it: its number, or **a value that is no number as it is** (`Themed`). The shape is drawn by the 0 such a value counts for, which is
    /// what the markup says, and the writer carries the value itself in DiaCraft's data.
    pub(super) fn frame_cell(&self, at: &SheetRef, name: &str, work: &mut Work) -> Result<Option<Cell>, String> {
        if let Some(cell) = self.number(at, name, work)? {
            return Ok(Some(cell));
        }
        let found = self.look.res.resolve(at, &CellAddr::direct(name));
        let value = found.and_then(|found| found.value.cell?.value.clone());
        Ok(value.filter(|value| value.number().is_none() && !value.text().is_empty()).map(Cell::constant))
    }

    /// The frame cells of a shape as the shape resolves them, with a pin at the centre as its formula ([`Flattener::shape_at`]).
    pub(super) fn frame_cells(&self, at: &SheetRef, sheet: &mut Sheet, work: &mut Work) -> Result<(), String> {
        for name in FRAME {
            let cell = self.frame_cell(at, name, work)?;
            let cell = match (name, cell) {
                ("LocPinX", Some(c)) => Some(self.centred(at, c, "Width", work)?),
                ("LocPinY", Some(c)) => Some(self.centred(at, c, "Height", work)?),
                (_, c) => c,
            };
            put(sheet, name, cell);
        }
        Ok(())
    }

    /// The turn and flips of a shape: those not 0, those that turn a master's back to 0, and the shape's own formulas when its frame's formulas come back ([`Flattener::shape_at`]).
    pub(super) fn turn_and_flips(
        &self,
        at: &SheetRef,
        shape_ref: &ShapeRef,
        shape: &Shape,
        frame_too: bool,
        sheet: &mut Sheet,
        work: &mut Work,
    ) -> Result<(), String> {
        // A turn or a flip is in the copy when it is not 0, when it turns a master's back to 0, and **when the shape holds a formula of its own for
        // it that comes to 0** where its frame's formulas come back: otherwise the copy would leave that cell out and its formula would be lost
        // (`ANGLETOPAR(0 deg, ...)`, the angle of a pin glued to a shape, would come back as no `Angle`, and the connection the open works out of it
        // with it). A constant 0, the default, stays out, and the file grows by nothing for it.
        for name in FRAME_IF_SET {
            let cell = self.frame_cell(at, name, work)?;
            if !is_zero(cell.as_ref()) || self.zero_over_master(shape_ref, shape, name, work)? || (frame_too && holds_own_formula(shape, name)) {
                put(sheet, name, cell);
            }
        }
        Ok(())
    }

    /// The ends and the frame formulas of a 1-D shape, and the pin formula of an arc ([`Flattener::shape_at`]).
    pub(super) fn line_cells(
        &self,
        at: &SheetRef,
        shape: &Shape,
        marked: bool,
        routed: bool,
        sheet: &mut Sheet,
        work: &mut Work,
    ) -> Result<(), String> {
        for name in ENDS {
            put(sheet, name, self.frame_cell(at, name, work)?);
        }
        // The frame of a segment is worked out from its ends by the formulas the reader gives it: the copy holds them so, when what the shape resolves to is what
        // they give, and the writer finds the frame what the file gives back and carries nothing of it in DiaCraft's extension.
        let (bx, by) = (self.num(at, "BeginX", work)?, self.num(at, "BeginY", work)?);
        let (ex, ey) = (self.num(at, "EndX", work)?, self.num(at, "EndY", work)?);
        let frame = [
            ("PinX", "(BeginX+EndX)/2", (bx + ex) / 2.0),
            ("PinY", "(BeginY+EndY)/2", (by + ey) / 2.0),
            ("Width", "SQRT((EndX-BeginX)^2+(EndY-BeginY)^2)", (ex - bx).hypot(ey - by)),
            ("Angle", "ATAN2(EndY-BeginY,EndX-BeginX)", (ey - by).atan2(ex - bx)),
        ];
        for (name, formula, value) in frame {
            if let Some(held) = self.number(at, name, work)?
                && held.value.as_ref().and_then(Value::number).is_some_and(|n| (n - value).abs() <= 1e-9 * (1.0 + value.abs()))
                && let Some(text) = held.value.as_ref().map(Value::text)
            {
                put(sheet, name, Some(Cell::read(Some(formula), Some(text), held.unit.as_deref(), None, &mut 64)));
            }
        }
        // The reader gives a segment its pin at half its height. A drawn arc holds it where its chord lies, as another share of the height (`Height*0`, `Height*1`): the copy
        // holds that formula too, so that the writer carries it and the arc reads back with it. Only a drawn line has it so: a shape of no master that is no connector of a route.
        if !marked
            && !routed
            && shape.master.is_none()
            && shape.master_shape.is_none()
            && let Some(FormulaSlot::Local(own)) = shape.sheet.cells.get("LocPinY").map(|c| &c.formula)
            && let Some(share) = own.source.strip_prefix("Height*").and_then(|k| k.parse::<f64>().ok()).filter(|k| k.is_finite())
        {
            let height = self.num(at, "Height", work)?;
            if let Some(held) = self.number(at, "LocPinY", work)?
                && let Some(value) = held.value.as_ref()
                && value.number().is_some_and(|n| (n - share * height).abs() <= 1e-9 * (1.0 + height.abs()))
            {
                put(sheet, "LocPinY", Some(Cell::read(Some(&own.source), Some(value.text()), held.unit.as_deref(), None, &mut 64)));
            }
        }
        Ok(())
    }

    /// What becomes of the formulas of the two ends of a 1-D shape: those the glue gives stay the reader's to make ([`Flattener::shape_at`]).
    pub(super) fn ends_of(&self, shape: &Shape, at: &SheetRef, up: bool, work: &mut Work) -> Result<[End; 2], String> {
        let glued = self.glued.get(&shape.id).copied().unwrap_or_default();
        let mut ends = [if up { End::Own } else { End::Lost }; 2];
        for ((end, glue), names) in ends.iter_mut().zip(glued).zip(ENDS.chunks(2)) {
            let Some(glue) = glue else { continue };
            work.tick(names.len() as u64)?;
            if names.iter().all(|name| self.end_formula(shape, at, name).is_none_or(|formula| glue.gives(formula))) {
                *end = End::Glued;
            }
        }
        Ok(ends)
    }

    /// The formula of the cell `name` of an end: the shape's own, or its master's where the shape holds no cell for it. The copy holds a cell of each end, so a formula the master gives (the walk round the
    /// whole of a shape) is no longer found there. One that is a number is its value.
    fn end_formula<'s>(&'s self, shape: &'s Shape, at: &SheetRef, name: &str) -> Option<&'s str> {
        if let Some(own) = shape.sheet.cells.get(name).and_then(|cell| cell.formula.text()) {
            return Some(own);
        }
        let found = self.look.res.resolve(at, &CellAddr::direct(name))?.formula;
        let of_master = found.cell.filter(|_| matches!(found.source, Source::Master(_)))?.formula.text()?;
        Some(of_master).filter(|text| text.len() > MOST_INHERITED_FORMULA || text.trim().parse::<f64>().is_err())
    }

    /// The shape's own formulas and the style formulas its master or style sheets give it ([`Flattener::shape_at`]).
    pub(super) fn own_formulas_kept(
        &self,
        shape: &Shape,
        at: &SheetRef,
        (frame_too, ends): (bool, [End; 2]),
        sheet: &mut Sheet,
        work: &mut Work,
    ) -> Result<(), String> {
        // **Every drawing keeps all the shape's own formulas**: a fixed colour's `RGB(r,g,b)`, a formula a person typed and the formulas of a pin
        // would otherwise be values in the file, and the formula of a style cell that a master or a style sheet gives it (a pattern, a line end)
        // stays too.
        Self::own_formulas(shape, frame_too, ends, self.from_vsdx, sheet, work)?;
        self.inherited_formulas(at, sheet, work)
    }

    /// The route cells of a connector, and the path style it is drawn in ([`Flattener::shape_at`]).
    ///
    /// **A connector that says no route of its own goes on following its page**: the copy holds the route its cells and its master's work out to, which is 0 where neither says one. The writer
    /// takes the type of the `draw:connector` from what the connector is drawn in, which the reader gives back as a route of the connector's own, and the 0 rides in DiaCraft's data.
    pub(super) fn route_cells(
        &self,
        shape: &Shape,
        at: &SheetRef,
        connector: bool,
        sheet: &mut Sheet,
        work: &mut Work,
    ) -> Result<Option<PathStyle>, String> {
        let mut style = None;
        if connector {
            style = Some(path_style(self.draw, self.page, at));
            for name in ["ShapeRouteStyle", "ConLineRouteExt"] {
                let cell = self.number(at, name, work)?.unwrap_or_else(|| Cell::constant(Value::from_text("0")));
                sheet.cells.insert(CellName::new(name), cell);
            }
            // The triggers of the ends name the shapes they are glued to; the reader of an `.odg` makes none, so the writer carries them, as it does the formula of an end that walks round its shape.
            for name in ["BegTrigger", "EndTrigger"] {
                put(sheet, name, shape.sheet.cells.get(name).cloned());
            }
        }
        Ok(style)
    }

    /// The shape's geometry and connection sections merged with its master's, and its kept markup ([`Flattener::shape_at`]).
    pub(super) fn merge_sections(&self, shape: &Shape, at: &SheetRef, sheet: &mut Sheet, work: &mut Work) -> Result<(), String> {
        // The sections: the geometry and the connection points, merged with the master's (a line's master may hold points too, which its drop has worked out for the line).
        // **A 1-D shape's connection points are in the copy too**: the writer carries them in DiaCraft's data on the shape's style, and a copy that leaves them out loses them,
        // so a shape glued by formula to a point of a line would have nothing to be glued to after a reopen.
        self.sections(at, "Geometry", sheet, work)?;
        self.sections(at, "Connection", sheet, work)?;
        repeated_sections(shape, sheet, work)?;
        deletions::keep(shape, sheet, work)?;
        own_markup(shape, sheet, work)
    }

    /// What the shape holds of its own and what a style gives it that has no attribute of a file ([`Flattener::shape_at`]).
    pub(super) fn keep_own_rest(
        &self,
        shape: &Shape,
        at: &SheetRef,
        one_d: bool,
        carried: Option<u32>,
        sheet: &mut Sheet,
        work: &mut Work,
    ) -> Result<(), String> {
        // **What the shape holds of its own that is carried as it is** (the marker of a route that is the engine's to make again, `User` rows, the layer, rounded corners, a moved text
        // block, any other cell or section) and what a style gives it that has no attribute of a file (rounded corners and a shadow).
        self.own_rest(shape, at, one_d, sheet, work)?;
        self.style_look(at, shape, carried, sheet, work)?;
        if !one_d {
            self.outline_line_ends(at, shape, carried, sheet, work)?;
        }
        sheet.raw = diacraft_doc::without_element_ids(&shape.sheet.raw);
        Ok(())
    }

    /// The text and the picture the shape shows, its own or its master's ([`Flattener::shape_at`]).
    pub(super) fn shown_text(&self, shape_ref: &ShapeRef, shape: &Shape, sheet: &mut Sheet, work: &mut Work) -> Result<Shown, String> {
        // The text, whole: its characters, the markers of its runs, paragraphs and tabs, and its fields (the writer carries what a text holds beyond its characters in DiaCraft's
        // own data on the shape's style). **What the shape shows through its master is the shape's own in the file**:
        // another program has no master to ask.
        self.through_master(shape_ref, shape, sheet, work)
    }

    /// The line look a connector takes from its master ([`Flattener::shape_at`]).
    pub(super) fn inherited_line_look(
        &self,
        shape_ref: &ShapeRef,
        shape: &Shape,
        one_d: bool,
        sheet: &mut Sheet,
        work: &mut Work,
    ) -> Result<(), String> {
        // The line look a connector takes from its master stays the master's.
        if one_d {
            self.inherited_look(shape_ref, shape, sheet, work)?;
        }
        Ok(())
    }

    /// Notes the link to the `Theme` style that the copy does not carry, when the shape has one ([`Flattener::shape_at`]).
    pub(super) fn dropped_theme_link(&self, shape: &Shape, carried: Option<u32>, lost: &mut Lost) {
        // A link to the `Theme` style the copy does not carry (the three links are not that one style: a master that links a style of its own for a family) is dropped:
        // said, as every other thing a new shape has that the file does not hold is.
        if carried.is_none()
            && self.theme.is_some_and(|t| [shape.sheet.links.line, shape.sheet.links.fill, shape.sheet.links.text].contains(&Some(t)))
        {
            *lost |= THEME_LINK;
        }
    }
}

/// Puts the nodes of the shape's sheet in their places in the copy's. → The nodes of its owner ([`Flattener::shape_at`]).
pub(super) fn finish_sheet(shape: &Shape, sheet: &mut Sheet) -> Passthrough {
    // The sheet is complete: the nodes of the shape's sheet and of the shape count the cells and the sections the shape holds, and the copy holds the frame and the style as constants,
    // the sections merged with the master's and the cells its master and its style sheet give the text, so each node is moved to stand after the cell or the section it followed.
    sheet.take_places_of(&shape.sheet);
    owner_places_after(&shape.passthrough, &shape.sheet, sheet)
}

/// Whether the frame's own formulas come back for a shape ([`Flattener::shape_at`]).
pub(super) fn frame_formulas(one_d: bool, up: bool) -> bool {
    // The frame's own formulas come back for a 2-D shape: at the top of the page, and as a member of groups that are each read back on the frame the session has (every
    // group is, but one whose frame is not numbers or past what the reader reads). **A line keeps its frame's formulas everywhere**, glued or not (`GUARD(EndX-BeginX)` for its `Width`): they reckon
    // from its ends, its frame is often not the reader's, and one held as numbers would stay as it is when an end moves.
    one_d || up
}

/// Whether a turn or a flip is none: no cell, or one that holds the number 0.
pub(super) fn is_zero(cell: Option<&Cell>) -> bool {
    cell.is_none_or(|cell| cell.value.as_ref().and_then(Value::number) == Some(0.0))
}

/// Puts into the copy the outlines and the lists of points the shape holds under a number that one before them has. The first of a number is the one the shape is drawn by, which the merge with the
/// master gives; the others are the shape's own, and are kept as they are. Each is a step.
fn repeated_sections(shape: &Shape, sheet: &mut Sheet, work: &mut Work) -> Result<(), String> {
    let mut seen: std::collections::HashSet<(&str, Option<u32>)> = std::collections::HashSet::new();
    for section in shape.sheet.sections.iter().filter(|section| matches!(section.name.as_str(), "Geometry" | "Connection")) {
        if !seen.insert((section.name.as_str(), section.ix)) {
            work.tick(1)?;
            sheet.push_section(Arc::clone(section));
        }
    }
    Ok(())
}

/// Puts the cell `cell` in `sheet` when it is there.
pub(super) fn put(sheet: &mut Sheet, name: &str, cell: Option<Cell>) {
    if let Some(cell) = cell {
        sheet.cells.insert(CellName::new(name), cell);
    }
}

/// The copy of a flattened shape with its sheet, shown text and picture, nodes and loss ([`Flattener::shape_at`]).
pub(super) fn shape_copy(shape: &Shape, sheet: Sheet, shown: Shown, owner_nodes: Passthrough, lost: Lost, style: Option<PathStyle>) -> Entry {
    let (text, foreign) = shown;
    let copy = Shape {
        id: shape.id,
        name: shape.name.clone(),
        name_u: shape.name_u.clone(),
        kind: shape.kind.clone(),
        master: shape.master,
        master_shape: shape.master_shape,
        del: false,
        sheet: Arc::new(sheet),
        text,
        data1: shape.data1.clone(),
        data2: shape.data2.clone(),
        data3: shape.data3.clone(),
        foreign,
        // None, or the markers of a shape whose members are all deleted, which the writer keeps in the shape's data.
        children: shape.children.clone(),
        raw: diacraft_doc::without_element_ids(&shape.raw),
        passthrough: owner_nodes,
        // The slot goes with the copy, as for a group above.
        ext: diacraft_doc::ext_without_element_ids(&shape.ext),
    };
    Entry { flat: Arc::new(copy), lost, style }
}
