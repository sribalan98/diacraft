//! What a shape has from its master by a formula, as the copy an `.odg` save writes holds it.
//!
//! The markup of the file says the value of each cell, for other programs. A cell of the look is held beside it as an inherited one (`F="Inh"`), so that the shape read again goes on taking the
//! formula from its master; a cell of the frame holds the master's formula itself, by the names of the page, because the reader works the pin of the shape out from that formula when another
//! program gave the shape another size.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, FormulaSlot, Resolved, Shape, Sheet, SheetRef, Source, Value};

use super::end::End;
use super::{
    ENDS, FRAME, FRAME_IF_SET, Flattener, MOST_INHERITED_FORMULA, Named, Work, is_style_cell, keeps_style_formula, mentions,
    names_what_the_copy_lacks,
};

impl Flattener<'_, '_, '_> {
    /// **The formulas a shape's style cells have from its master or its style sheets stay**. The copy holds each style cell as the constant the shape resolves to, so a formula
    /// found on the master or on a style sheet (an ERD relationship's `IF(Prop.Identifying,1,2)` for its pattern, and the formulas of its two line ends over the words of its Shape Data) would be lost,
    /// and the shape, opened again, would not follow its data, its group or its theme.
    ///
    /// **A formula of the master stays the master's**, whatever it reads (the theme, another shape of the master, the page): the cell is an inherited one with the value the shape shows, so the writer
    /// writes the value in the file's attribute and DiaCraft's data says that the shape holds no formula of its own. A custom line end or pattern (254) is held with its `USE`, which the writer
    /// draws it by, naming the shapes of the page ([`Flattener::rebound`]).
    ///
    /// **A formula of a style sheet is the shape's own in the copy**, for the copy has no link to the sheet: the writer carries it in DiaCraft's data as it carries the shape's own
    /// ([`Flattener::own_formulas`]). One that names the theme, one that names a shape and one longer than [`MOST_INHERITED_FORMULA`] stay the constant.
    ///
    /// A formula that is only a number or the `RGB(r,g,b)` of the colour it shows is no more than the constant ([`keeps_style_formula`]), of either.
    pub(super) fn inherited_formulas(&self, at: &SheetRef, sheet: &mut Sheet, work: &mut Work) -> Result<(), String> {
        for (name, cell) in sheet.cells.iter_mut() {
            if !is_style_cell(name.as_str()) || matches!(cell.formula, FormulaSlot::Local(_)) {
                continue;
            }
            work.tick(1)?;
            let Some(found) = self.look.res.resolve(at, &CellAddr::direct(name.as_str())) else { continue };
            let Some(FormulaSlot::Local(formula)) = found.formula.cell.map(|c| &c.formula) else { continue };
            let custom = cell.value.as_ref().and_then(Value::number) == Some(254.0);
            if matches!(found.formula.source, Source::Master(_)) && !custom {
                // A longer formula than one of a number or a colour is not looked at.
                if formula.source.len() > MOST_INHERITED_FORMULA
                    || keeps_style_formula(&Cell { formula: FormulaSlot::Local(Arc::clone(formula)), ..cell.clone() })
                {
                    cell.formula = FormulaSlot::Inherit;
                }
                continue;
            }
            if !matches!(found.formula.source, Source::Master(_) | Source::Style { .. }) {
                continue;
            }
            let Some(formula) = self.on_the_page(&found, work)? else { continue };
            let kept = Cell { formula, ..cell.clone() };
            if keeps_style_formula(&kept) {
                *cell = kept;
            }
        }
        Ok(())
    }

    /// **The frame a shape has from its master stays the master's formulas**. A member of a group master's instance
    /// holds no frame cell of its own: its place and size are formulas of the master (a BPMN task's marker 0.2 inch square, `GUARD(0.2*IF(Sheet.5!DropOnPageScale>0,...))`, and its name's block 0.1 inch
    /// narrower than the task, `GUARD(Sheet.5!Width-0.1*...)`), and the copy would hold each as the constant it resolves to. Read again, the member would hold those numbers as cells of its own, so a resize
    /// of the group would stretch the marker as it stretches a plain shape, where the drawing never saved keeps it 0.2 inch. So would a shape of the page lose the place of a pin that is not in its middle
    /// (`Height*1`) and a size that its data or its words give (`User.Rows*0.25`, `TEXTHEIGHT(TheText,Width)`), and a line of a group the ends that follow the group. Each such cell keeps the
    /// constant as its value (the file's attribute says where the shape is) and takes the master's formula, naming the shapes of the page ([`Flattener::rebound`]), which the writer carries in DiaCraft's
    /// data on the shape's style (a group's, in its entry of DiaCraft's document file). A formula that is a number stays its value, and one that cannot be the shape's own (it asks the theme, names a
    /// shape of the master that nothing of the instance stands for, or is longer than [`MOST_INHERITED_FORMULA`]) is held as an inherited one with its value.
    ///
    /// `ends` are those of a 1-D shape: a glued one has the glue's formula, and one that the reader works out from the box of the members is its value.
    pub(super) fn inherited_frame_formulas(&self, at: &SheetRef, ends: [End; 2], sheet: &mut Sheet, work: &mut Work) -> Result<(), String> {
        let of_the_frame = FRAME.into_iter().chain(FRAME_IF_SET);
        let ([begin_x, begin_y, end_x, end_y], [begin, end]) = (ENDS, ends);
        let of_the_ends = [(begin_x, begin), (begin_y, begin), (end_x, end), (end_y, end)].into_iter().filter(|(_, end)| *end == End::Own);
        for name in of_the_frame.chain(of_the_ends.map(|(name, _)| name)) {
            let Some(cell) = sheet.cells.get_mut(name) else { continue };
            // A pin at the centre may already have a formula generated by `centred`. Its source in the model decides what to carry.
            work.tick(1)?;
            let Some(found) = self.look.res.resolve(at, &CellAddr::direct(name)) else { continue };
            if !matches!(found.formula.source, Source::Master(_)) {
                continue;
            }
            let Some(FormulaSlot::Local(formula)) = found.formula.cell.map(|c| &c.formula) else { continue };
            if formula.source.len() <= MOST_INHERITED_FORMULA && formula.source.trim().parse::<f64>().is_ok() {
                continue;
            }
            cell.formula = self.on_the_page(&found, work)?.unwrap_or(FormulaSlot::Inherit);
        }
        Ok(())
    }

    /// The formula a resolution found on the master or on a style sheet, as a cell of a shape of the page may hold it: a formula of the master that names the master's shapes names the instance's. `None`
    /// when no shape of the page may: it asks the theme, it is too long to look at, or it names a shape that nothing of the page stands for (one of a style sheet names no shape of a page).
    fn on_the_page(&self, found: &Resolved<'_>, work: &mut Work) -> Result<Option<FormulaSlot>, String> {
        let Some(FormulaSlot::Local(formula)) = found.formula.cell.map(|c| &c.formula) else { return Ok(None) };
        if formula.source.len() > MOST_INHERITED_FORMULA {
            return Ok(None);
        }
        work.tick(1 + u64::try_from(formula.source.len() / 64).unwrap_or(0))?;
        if names_what_the_copy_lacks(&formula.source) {
            return Ok(None);
        }
        let same = || Some(FormulaSlot::Local(Arc::clone(formula)));
        if !mentions(&formula.source, "sheet.") {
            return Ok(same());
        }
        let Some(rebind) = &found.rebind else { return Ok(None) };
        Ok(match self.rebound(rebind, &formula.source, work)? {
            Named::Same => same(),
            Named::As(text) => Some(Cell::with_formula(&text, None).formula),
            Named::Unbound => None,
        })
    }

    /// Whether the copy says whether the fill of the shape is a gradient: it is one, or a formula of the shape's or its master's says that it is none (`GUARD(FALSE)`). A fill that nothing makes a gradient
    /// is none in every file.
    pub(super) fn gradient_is_said(&self, at: &SheetRef, work: &mut Work) -> Result<bool, String> {
        if self.num(at, "FillGradientEnabled", work)? != 0.0 {
            return Ok(true);
        }
        work.tick(1)?;
        let found = self.look.res.resolve(at, &CellAddr::direct("FillGradientEnabled"));
        Ok(found.is_some_and(|found| {
            matches!(found.formula.source, Source::Local | Source::Master(_))
                && found
                    .formula
                    .cell
                    .and_then(|cell| cell.formula.text())
                    .is_some_and(|text| text.len() > MOST_INHERITED_FORMULA || text.trim().parse::<f64>().is_err())
        }))
    }

    /// Whether the cell `name` of `shape` is its master's and not its own: the copy keeps the link and the master is written into DiaCraft's document file, so a file
    /// read again has the cell through the link and it is no loss. A cell the shape holds itself, or one that comes from a style, is not.
    pub(super) fn through_link(&self, at: &SheetRef, shape: &Shape, name: &str) -> bool {
        if shape.sheet.cells.contains_key(name) {
            return false;
        }
        if shape.master_shape.is_none() {
            return self.master_sheet(shape).is_some_and(|sheet| sheet.cells.contains_key(name));
        }
        let SheetRef::Shape(at) = at else { return false };
        let step = self.look.res.master_step(at).ok().flatten();
        step.and_then(|step| self.look.res.shape(&step.shape)).is_some_and(|made| made.sheet.cells.contains_key(name))
    }
}
