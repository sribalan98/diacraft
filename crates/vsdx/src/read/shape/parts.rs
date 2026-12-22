//! The phases and children of one `Shape` element: its caps and charges, its attributes, its sheet sections and its typed children.

use std::sync::Arc;

use diacraft_doc::{Shape, ShapeType, Sheet};
use diacraft_opc::xml::{El, Node};
use diacraft_sheetxml::price::arc_str;

use super::PartState;
use crate::error::{LimitKind, VsdxError};
use crate::ns::{Scope, ScopeExt};
use crate::passthrough::{read_flag, read_u32};
use crate::read::cost;
use crate::read::reader::Reader;
use crate::read::sheet::{SheetTally, Took, style_link};
use crate::read::unheld::KeptOrder;

impl Reader<'_> {
    /// Checks the caps of a shape before anything is stored for it, then takes its items, its bytes and its place in the part's counts.
    pub(super) fn admit_shape(&mut self, ps: &mut PartState<'_>, el: &El, depth: usize, before: usize) -> Result<(), VsdxError> {
        if depth > self.caps.shape_depth {
            return Err(VsdxError::Limit { kind: LimitKind::ShapeDepth, max: self.caps.shape_depth as u64 });
        }
        if ps.shapes >= self.caps.shapes_per_part {
            return Err(VsdxError::Limit { kind: LimitKind::ShapesInAPart, max: self.caps.shapes_per_part as u64 });
        }
        if self.shapes_left == 0 {
            return Err(VsdxError::Limit { kind: LimitKind::Shapes, max: self.caps.shapes as u64 });
        }
        self.take_items(1 + el.attrs.len())?;
        let bytes = cost::attrs_bytes(cost::shape_bytes(before), &el.attrs, cost::shape_attr(ps.is_master));
        self.take_bytes(bytes)?;
        ps.shapes += 1;
        self.shapes_left -= 1;
        self.max_shape_depth = self.max_shape_depth.max(depth);
        Ok(())
    }

    /// The attributes of a `Shape`: its fields, its sheet's style links and its kept raw attributes, and whether it has an `ID` and whether it is a number.
    pub(super) fn shape_attrs(&mut self, ps: &PartState<'_>, el: &El, shape: &mut Shape, sheet: &mut Sheet) -> (bool, bool) {
        let mut has_id = false;
        let mut id_is_a_number = false;
        for (k, v) in &el.attrs {
            match k.as_str() {
                "ID" => {
                    has_id = true;
                    let (id, needs_raw) = read_u32(v);
                    id_is_a_number = id.is_some();
                    shape.id = id.unwrap_or(0);
                    if needs_raw {
                        shape.raw.push(k, v);
                        self.notes.warn("shape_id_not_a_number", || {
                            format!("a shape in {} has an ID that is not a plain unsigned number", ps.name.escape_debug())
                        });
                    }
                }
                "Name" => shape.name = Some(Arc::from(v.as_str())),
                "NameU" => shape.name_u = Some(Arc::from(v.as_str())),
                "Type" => shape.kind = ShapeType::read(Some(v)),
                "Master" if !ps.is_master => {
                    let (master, needs_raw) = read_u32(v);
                    shape.master = master;
                    if needs_raw {
                        shape.raw.push(k, v);
                    }
                }
                "MasterShape" if !ps.is_master => {
                    let (master_shape, needs_raw) = read_u32(v);
                    shape.master_shape = master_shape;
                    if needs_raw {
                        shape.raw.push(k, v);
                    }
                }
                "Del" => {
                    let (del, needs_raw) = read_flag(v);
                    shape.del = del;
                    if needs_raw {
                        shape.raw.push(k, v);
                    }
                }
                _ => {
                    if !style_link(sheet, k, v) {
                        shape.raw.push(k, v);
                    }
                }
            }
        }
        (has_id, id_is_a_number)
    }

    /// The children of a `Shape`: its sheet sections, its typed children, and its own and its sheet's kept order.
    #[expect(
        clippy::too_many_arguments,
        reason = "the shape's part, element, scope, sheet, depth and master scope are the places its children are read from"
    )]
    pub(super) fn shape_children(
        &mut self,
        ps: &mut PartState<'_>,
        el: &El,
        sc: &Scope,
        shape: &mut Shape,
        sheet: &mut Sheet,
        depth: usize,
        master_scope: Option<usize>,
    ) -> Result<(SheetTally, KeptOrder), VsdxError> {
        let own_master = shape.master.and_then(|id| self.master_index.get(&id).copied());
        let scope_for_members = if shape.master.is_some() { own_master } else { master_scope };
        let mut typed = 0usize;
        let mut tally = SheetTally::default();
        let mut text_seen = false;
        let mut foreign_seen = false;
        let mut shapes_seen = false;
        let mut order = KeptOrder::default();
        for node in &el.children {
            order.note(shape.passthrough.len(), sheet.passthrough.len());
            let Node::El(child) = node else {
                self.pass_other(&mut shape.passthrough, typed, node)?;
                continue;
            };
            let csc = sc.enter(child);
            if !csc.ns_of(child).is_ours() {
                self.pass_element(&mut shape.passthrough, typed, child)?;
                continue;
            }
            if self.shape_section(sheet, &mut tally, child, &csc, ps.name, &mut typed)? {
                continue;
            }
            let typed_here = match child.local() {
                "Text" if !text_seen => {
                    text_seen = true;
                    self.shape_text(child, &csc, shape)?;
                    true
                }
                "Data1" | "Data2" | "Data3" => self.shape_data(child, shape)?,
                // `ForeignData` is read only when `Type` is `Foreign`; on any other shape it is an unknown element (kept, no picture loaded).
                "ForeignData" if !foreign_seen && shape.kind == ShapeType::Foreign => {
                    foreign_seen = true;
                    self.shape_foreign(ps, child, &csc, shape)?;
                    true
                }
                "Shapes" if !shapes_seen => {
                    shapes_seen = true;
                    self.shape_shapes(ps, child, &csc, (depth, scope_for_members), shape)?;
                    true
                }
                _ => false,
            };
            if typed_here {
                typed += 1;
            } else {
                self.pass_element(&mut shape.passthrough, typed, child)?;
            }
        }
        Ok((tally, order))
    }

    /// A sheet child of a shape: `Cell`, `Section` or `Trigger`, as `sheet_child` takes it; `true` when it was taken or kept there.
    pub(super) fn shape_section(
        &mut self,
        sheet: &mut Sheet,
        tally: &mut SheetTally,
        child: &El,
        csc: &Scope,
        part: &str,
        typed: &mut usize,
    ) -> Result<bool, VsdxError> {
        match self.sheet_child(sheet, tally, child, csc, part, *typed)? {
            Took::Typed => {
                *typed += 1;
                Ok(true)
            }
            Took::Kept => Ok(true),
            Took::No => Ok(false),
        }
    }

    /// A `Text` child of a shape.
    pub(super) fn shape_text(&mut self, child: &El, csc: &Scope, shape: &mut Shape) -> Result<(), VsdxError> {
        shape.text = Some(Arc::new(self.read_text(child, csc)?));
        Ok(())
    }

    /// A `Data1`, `Data2` or `Data3` child of a shape; `true` when it fills an empty slot.
    pub(super) fn shape_data(&mut self, child: &El, shape: &mut Shape) -> Result<bool, VsdxError> {
        let slot = match child.local() {
            "Data1" => &mut shape.data1,
            "Data2" => &mut shape.data2,
            _ => &mut shape.data3,
        };
        match child.plain_text() {
            Some(text) if slot.is_none() => {
                self.take_bytes(arc_str(text.len()))?;
                *slot = Some(Arc::from(text));
                Ok(true)
            }
            _ => Ok(false),
        }
    }

    /// A `ForeignData` child of a shape.
    pub(super) fn shape_foreign(&mut self, ps: &mut PartState<'_>, child: &El, csc: &Scope, shape: &mut Shape) -> Result<(), VsdxError> {
        shape.foreign = Some(Arc::new(self.read_foreign(ps, child, csc)?));
        Ok(())
    }

    /// A `Shapes` child of a shape: its members read at the next depth and its rest kept on the shape.
    pub(super) fn shape_shapes(
        &mut self,
        ps: &mut PartState<'_>,
        child: &El,
        csc: &Scope,
        place: (usize, Option<usize>),
        shape: &mut Shape,
    ) -> Result<(), VsdxError> {
        let (depth, scope_for_members) = place;
        let (members, rest) = self.read_shapes(ps, child, csc, depth + 1, scope_for_members)?;
        shape.children = members;
        self.put_rest(&mut shape.ext, "Shapes", rest)?;
        Ok(())
    }
}
