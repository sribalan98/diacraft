//! The phases of flattening one shape: its frame, its style, its sections, its text and its copy.

use super::super::{Lost, THEME_LINK, Work};
use super::{ENDS, Entry, FRAME, FRAME_IF_SET, Flattener, FrameFormulas, Shown, ext_without_ids, holds_own_formula, own_markup, without_ids};
use crate::draw::pen::oned::keeps_its_path;
use crate::draw::{PathStyle, path_style};
use crate::stencil::number_text;
use diacraft_doc::{Cell, CellName, FormulaSlot, Links, Passthrough, Shape, ShapeRef, Sheet, SheetRef, Value, owner_places_after};
use std::sync::Arc;

impl Flattener<'_, '_, '_> {
    /// Whether the shape is a connector: a 1-D shape that is glued, marked or routed, and not a drawn line ([`Flattener::shape_at`]).
    pub(super) fn is_connector(&self, shape: &Shape, shape_ref: &ShapeRef, one_d: bool, marked: bool, routed: bool) -> bool {
        // A drawn line is no connector, glued or not: with route cells an arc or a curve would be a connector whose path the writer does not write, and the file read again
        // would route it.
        one_d && (self.glued.contains(&shape.id) || marked || routed) && !keeps_its_path(self.draw, shape_ref)
    }

    /// The style the copy keeps its links to, and the sheet the copy begins from ([`Flattener::shape_at`]).
    pub(super) fn linked_sheet(&self, shape: &Shape, shape_ref: &ShapeRef) -> (Option<u32>, Sheet) {
        // **The link to the `Theme` style is carried**: a shape whose three links name it is written as a shape whose automatic style has it as its parent
        // And so a shape dropped after `theme.apply` follows `theme.variant` when the file is read again (a copy with the root's links
        // and the theme's look as constants would not move with a variant). Then a cell the shape has from the style, and from no cell of its own or of its master's, is left to the
        // link: a constant would be the look of the theme as it is, and would be the shape's own after the file is read again. Links of any other kind are the root's.
        let carried = self.carried_link(shape, shape_ref);
        let link = carried.unwrap_or(0);
        let sheet = Sheet { links: Links { line: Some(link), fill: Some(link), text: Some(link) }, ..Sheet::default() };
        (carried, sheet)
    }

    /// The frame cells of a shape as the shape resolves them, with a pin at the centre as its formula ([`Flattener::shape_at`]).
    pub(super) fn frame_cells(&self, at: &SheetRef, sheet: &mut Sheet, work: &mut Work) -> Result<(), String> {
        for name in FRAME {
            let cell = self.number(at, name, work)?;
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
            if self.num(at, name, work)? != 0.0
                || self.zero_over_master(shape_ref, shape, name, work)?
                || (frame_too && holds_own_formula(shape, name))
            {
                put(sheet, name, self.number(at, name, work)?);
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
            put(sheet, name, self.number(at, name, work)?);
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

    /// The shape's own formulas and the style formulas its master or style sheets give it ([`Flattener::shape_at`]).
    pub(super) fn own_formulas_kept(&self, shape: &Shape, at: &SheetRef, frame_too: bool, sheet: &mut Sheet, work: &mut Work) -> Result<(), String> {
        // **Every drawing keeps all the shape's own formulas**: a fixed colour's `RGB(r,g,b)`, a formula a person typed and the formulas of a pin
        // would otherwise be values in the file, and the formula of a style cell that a master or a style sheet gives it (a pattern, a line end)
        // stays too.
        Self::own_formulas(shape, frame_too, self.glued.contains(&shape.id), self.from_vsdx, sheet, work)?;
        self.inherited_formulas(at, sheet, work)
    }

    /// The frame formulas a member of a group has from its master ([`Flattener::shape_at`]).
    pub(super) fn member_frame_formulas(
        &self,
        at: &SheetRef,
        one_d: bool,
        frame_too: bool,
        sheet: &mut Sheet,
        work: &mut Work,
    ) -> Result<(), String> {
        // The frame a member has from its master stays the master's formulas, a member of groups that keep their frame by a face too: a classifier's parts follow their group by
        // formulas of the master, which the file would otherwise hold as values.
        let SheetRef::Shape(shape_ref) = at else { return Ok(()) };
        if !one_d && (!frame_too || shape_ref.path.len() > 1) {
            self.inherited_frame_formulas(at, sheet, FrameFormulas::All, work)?;
        } else if !one_d && self.master_height_measures_words(shape_ref, work)? {
            self.inherited_frame_formulas(at, sheet, FrameFormulas::MeasuredHeight, work)?;
        }
        Ok(())
    }

    /// The route cells of a connector, and the path style the writer draws it in ([`Flattener::shape_at`]).
    pub(super) fn route_cells(
        &self,
        shape: &Shape,
        at: &SheetRef,
        connector: bool,
        routed: bool,
        sheet: &mut Sheet,
        work: &mut Work,
    ) -> Result<Option<PathStyle>, String> {
        let mut style = None;
        if connector {
            let found = path_style(self.draw, self.page, at);
            style = Some(found);
            let (kind, appearance) = match found {
                PathStyle::RightAngle => (1.0, 1.0),
                PathStyle::Straight => (2.0, 1.0),
                PathStyle::Curved => (1.0, 2.0),
                PathStyle::CentreToCentre => (16.0, 1.0),
            };
            // A route cell the shape holds already (a copy of a connector of the file) is kept as the shape resolves it.
            let held = |name: &str, otherwise: f64, work: &mut Work| -> Result<Cell, String> {
                Ok(self
                    .number(at, name, work)?
                    .filter(|_| shape.sheet.cell(name).is_some())
                    .unwrap_or_else(|| Cell::constant(Value::from_text(&number_text(otherwise)))))
            };
            let (kind, appearance) = if routed {
                (held("ShapeRouteStyle", kind, work)?, held("ConLineRouteExt", appearance, work)?)
            } else {
                (Cell::constant(Value::from_text(&number_text(kind))), Cell::constant(Value::from_text(&number_text(appearance))))
            };
            sheet.cells.insert(CellName::new("ShapeRouteStyle"), kind);
            sheet.cells.insert(CellName::new("ConLineRouteExt"), appearance);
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
        Self::own_rest(shape, one_d, sheet, work)?;
        self.style_look(at, shape, carried, sheet, work)?;
        sheet.raw = without_ids(&shape.sheet.raw);
        Ok(())
    }

    /// The text and the picture the shape shows, its own or its master's ([`Flattener::shape_at`]).
    pub(super) fn shown_text(&self, shape_ref: &ShapeRef, shape: &Shape, sheet: &mut Sheet, work: &mut Work) -> Result<Shown, String> {
        // The text, whole: its characters, the markers of its runs, paragraphs and tabs, and its fields (the writer carries what a text holds beyond its characters in DiaCraft's
        // own data on the shape's style). Only the formatting a style sheet gives it is lost, and said. **What the shape shows through its master is the shape's own in the file**:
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

    /// The sheet's nodes, its owner's nodes and what the shape lost ([`Flattener::shape_at`]).
    pub(super) fn finish_sheet(&self, shape: &Shape, sheet: &mut Sheet, work: &mut Work) -> Result<(Passthrough, Lost), String> {
        // The sheet is complete: the nodes of the shape's sheet and of the shape count the cells and the sections the shape holds, and the copy holds the frame and the style as constants,
        // the sections merged with the master's and the cells its master gives the text, so each node is moved to stand after the cell or the section it followed.
        sheet.take_places_of(&shape.sheet);
        let owner_nodes = owner_places_after(&shape.passthrough, &shape.sheet, sheet);
        let lost = self.audit(shape, work)?;
        Ok((owner_nodes, lost))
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

/// Whether the frame's own formulas come back for a 2-D shape ([`Flattener::shape_at`]).
pub(super) fn frame_formulas(one_d: bool, up: bool) -> bool {
    // The frame's own formulas come back for a 2-D shape: at the top of the page, and as a member of groups that are each read back on the frame the session has (every
    // group is, but one whose frame is not numbers or past what the reader reads). A line has its frame from its ends, so theirs are said lost.
    !one_d && up
}

/// Puts the cell `cell` in `sheet` when it is there.
fn put(sheet: &mut Sheet, name: &str, cell: Option<Cell>) {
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
        raw: without_ids(&shape.raw),
        passthrough: owner_nodes,
        // The slot goes with the copy, as for a group above.
        ext: ext_without_ids(&shape.ext),
    };
    Entry { flat: Arc::new(copy), lost, style }
}
