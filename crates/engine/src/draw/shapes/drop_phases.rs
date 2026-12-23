//! The phases of dropping a one-dimensional master: its size and units, its ends, its name, text, links, split, fill and frame, and its factor.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Document, Links, ShapeRef, Text, Value};

use super::{DropInfo, KEEPS_THE_MASTERS_FILL, LINK_FRAME, master_span, master_text, own_link};
use crate::draw::drop_scale::{self, Follow, Scaling};
use crate::draw::{End, Problem, checked, require_shape, shape_mut};
use crate::stencil::link_frame::Frame;
use crate::stencil::{self, MasterSpec};

/// The master, its length and its height, as the drop has them.
pub(super) struct Opened {
    pub(super) master: u32,
    pub(super) length: f64,
    pub(super) height: f64,
}

/// What the ends of the drop and the new connector settled.
pub(super) struct Ends {
    pub(super) keeps_frame: bool,
    pub(super) scaling: Scaling,
    pub(super) half: (f64, f64),
    pub(super) before: Document,
    pub(super) info_id: u32,
    pub(super) at: ShapeRef,
    pub(super) master_says_no_fill: bool,
    pub(super) own_text: Option<Arc<Text>>,
}

/// The drop of a one-dimensional master, through its phases.
pub(super) struct Drop<'a> {
    pub(super) doc: &'a mut Document,
    pub(super) page: u32,
    pub(super) spec: &'a MasterSpec,
    pub(super) above: u32,
    pub(super) master: u32,
    pub(super) height: f64,
    pub(super) keeps_frame: bool,
    pub(super) scaling: Scaling,
    pub(super) half: (f64, f64),
    pub(super) before: Document,
    pub(super) info_id: u32,
    pub(super) at: ShapeRef,
    pub(super) master_says_no_fill: bool,
    pub(super) own_text: Option<Arc<Text>>,
}

/// A master with a US and a metric length is the one of the units of the page it is dropped on.
pub(super) fn master_of(doc: &mut Document, page: u32, spec: &MasterSpec) -> Result<Opened, Problem> {
    let units = stencil::Units::of_page(doc, page);
    let master = stencil::ensure_master_in(doc, spec, units)?;
    let (length, height) = spec.size_in(units);
    Ok(Opened { master, length, height })
}

/// The ends lie along the master's direction: a line of its length to the right, or the slant or leftward span its own ends are written with, or the vector of
/// a master whose frame reads its ends. Beyond the range of eight the ends are that span times the ratio apart (`drop_scale.rs`, DROPSCALE-1D-1); a length or an end
/// that would not be a usable number makes it a drop within the range, with words.
pub(super) fn ends(
    doc: &mut Document,
    page: u32,
    spec: &MasterSpec,
    opened: &Opened,
    (x, y): (f64, f64),
    above: u32,
    follow: Follow,
) -> Result<Ends, Problem> {
    let own = own_link(doc, opened.master);
    let keeps_frame = own.is_some_and(|(_, follows)| follows);
    let span = own.map(|(vector, _)| vector).or_else(|| master_span(doc, opened.master)).unwrap_or((opened.length, 0.0));
    let unscaled = (span.0 / 2.0, span.1 / 2.0);
    let scaling = if follow == Follow::Never { Scaling::none() } else { Scaling::read(doc, page, opened.master) };
    let usable = |(hx, hy): &(f64, f64)| {
        let ends = [("begin x", x - hx), ("end x", x + hx), ("begin y", y - hy), ("end y", y + hy)];
        ends.iter().all(|(name, at)| checked(name, *at).is_ok())
    };
    let scaled = scaling.scale(unscaled.0).zip(scaling.scale(unscaled.1)).filter(|half| !scaling.beyond() || usable(half));
    let (scaling, half) = match scaled {
        Some(half) => (scaling, half),
        None => (scaling.too_big(), unscaled),
    };
    let begin = End::Point { x: checked("begin x", x - half.0)?, y: checked("begin y", y - half.1)? };
    let end = End::Point { x: checked("end x", x + half.0)?, y: checked("end y", y + half.1)? };
    let before = doc.clone();
    let info = if spec.is_fixed_1d() {
        crate::draw::attach_connector_above(doc, page, &begin, &end, above)?
    } else {
        crate::draw::add_connector_above(doc, page, &begin, &end, above)?
    };
    let at = require_shape(doc, page, info.id)?;
    let master_says_no_fill =
        doc.master(opened.master).and_then(|m| m.shapes.get(0)).and_then(|shape| shape.sheet.cell("FillPattern")?.value.as_ref()?.number())
            == Some(0.0);
    let own_text = own.and_then(|_| master_text(doc, opened.master));
    Ok(Ends { keeps_frame, scaling, half, before, info_id: info.id, at, master_says_no_fill, own_text })
}

/// The instance's name (`names.rs`): the connector it stands for is not counted among those that hold it.
pub(super) fn name(drop: &mut Drop<'_>) -> Result<Arc<str>, Problem> {
    let id = drop.info_id;
    let page = drop.page;
    let master = drop.master;
    let name = crate::draw::names::instance_name(drop.doc, page, drop.spec.name, id, Some(id));
    let shape = shape_mut(drop.doc, page, &drop.at.path).ok_or_else(|| Problem::failed("the connector went away"))?;
    shape.master = Some(master);
    crate::draw::names::set_name(shape, Arc::clone(&name));
    Ok(name)
}

/// A master whose text holds fields (a relationship's description over its technology: C4) or that carries a placeholder text (a message's `message()`: UML sequence) keeps a text of its own on the line, as a
/// dropped shape's is (`stencil::hooks::dropped_text`): the shown form of a field lives in the text that holds it, and an `.odg` holds no master to take a text from.
pub(super) fn text(drop: &mut Drop<'_>) -> Result<(), Problem> {
    let own_text = drop.own_text.take();
    let text = stencil::hooks::dropped_text(drop.spec);
    let shape = shape_mut(drop.doc, drop.page, &drop.at.path).ok_or_else(|| Problem::failed("the connector went away"))?;
    if let Some(text) = text {
        shape.text = Some(Arc::new(text));
    } else if own_text.is_some() {
        shape.text = own_text;
    }
    let mut counted = shape.counted_sheet();
    counted.remove_cell(&CellAddr::direct("EndArrow"));
    Ok(())
}

/// **No style link of its own**: the connector tool links the root style for the three families, as a shape with no master needs, and an instance takes its styles
/// from its master shape (the instances of files carry none). The VSDX application reads an instance's own link before the master's cells of that family, so a link
/// here hid the master's line ends, pattern and No Fill there (its check read `BeginArrow` 0, `EndArrow` 0 and `LinePattern` 1, the root's); DiaCraft reads the master shape's link when
/// the instance has none (R32 step 3), so it draws the same.
pub(super) fn links(drop: &mut Drop<'_>) -> Result<(), Problem> {
    let shape = shape_mut(drop.doc, drop.page, &drop.at.path).ok_or_else(|| Problem::failed("the connector went away"))?;
    let counted = shape.counted_sheet();
    counted.sheet.links = Links::default();
    Ok(())
}

/// Whether the line may be split is the master's to say (never local on an instance): a connector master holds `ShapeSplittable` 1 and a figure
/// drawn along a line (a wall, a dimension) none, so the connector tool's own cell is taken off.
pub(super) fn splittable(drop: &mut Drop<'_>) -> Result<(), Problem> {
    let shape = shape_mut(drop.doc, drop.page, &drop.at.path).ok_or_else(|| Problem::failed("the connector went away"))?;
    let mut counted = shape.counted_sheet();
    counted.remove_cell(&CellAddr::direct("ShapeSplittable"));
    Ok(())
}

/// The fill of a fresh drop is the stock rule's, whatever the drawing's copy of the master holds (a person may have given it another). A link with a declared closed filled body holds a solid
/// fill of its own. **The five routed dynamic connectors keep their master's fill cell** (`KEEPS_THE_MASTERS_FILL`): the instance holds no `FillPattern` of its own and reads
/// the master's. Every other holds the connector tool's No Fill (`connector_shape`): inherited where the master says it too (`ConnectorLook` writes `FillPattern` 0 on every
/// one-dimensional master), and else as the cell of its own the tool wrote.
pub(super) fn fill(drop: &mut Drop<'_>) -> Result<(), Problem> {
    let shape = shape_mut(drop.doc, drop.page, &drop.at.path).ok_or_else(|| Problem::failed("the connector went away"))?;
    let mut counted = shape.counted_sheet();
    let fill = CellAddr::direct("FillPattern");
    if stencil::drops_filled(drop.spec) {
        let solid = Cell::constant(Value::from_text("1"));
        counted.set_cell(&fill, solid).map_err(|e| Problem::failed(e.to_string()))?;
    } else if drop.master_says_no_fill || KEEPS_THE_MASTERS_FILL.contains(&drop.spec.id) {
        counted.remove_cell(&fill);
    }
    Ok(())
}

/// A master the frame table lists drops with what its row needs besides (`stencil/store/link_frame.rs`). A routed one in the frame of its run or rise, or level, reads the master's frame, in which the
/// route made below lies: it holds no frame cell of its own. A turned line's thickness is the instance's `Height`, and a rise's width its `Width`: each follows the drop's ratio as a figure's
/// does, and is written here, before the route, which is laid in the frame in drawing units before the drop writes its factor. A level line and a raised figure hold their height only where
/// the drop has a ratio, and read the master's otherwise.
pub(super) fn frame(drop: &mut Drop<'_>) -> Result<(), Problem> {
    let row = stencil::link_frame::of(drop.spec.id).map(|link| link.frame);
    let routed_row = row.filter(|_| !drop.spec.is_fixed_1d());
    let by_ratio = |mm: f64| drop.scaling.factor().and_then(|_| drop.scaling.scale(mm / 25.4));
    let height_cell = CellAddr::direct("Height");
    let shape = shape_mut(drop.doc, drop.page, &drop.at.path).ok_or_else(|| Problem::failed("the connector went away"))?;
    let mut counted = shape.counted_sheet();
    if matches!(routed_row, Some(Frame::Run | Frame::Level(_) | Frame::Rise(_))) {
        for cell in LINK_FRAME {
            counted.remove_cell(&CellAddr::direct(cell));
        }
    }
    let own_length = match routed_row {
        Some(Frame::Thick(mm)) => Some(("Height", by_ratio(mm).unwrap_or(mm / 25.4))),
        Some(Frame::Rise(mm)) => Some(("Width", by_ratio(mm).unwrap_or(mm / 25.4))),
        Some(Frame::Level(mm)) => by_ratio(mm).map(|inches| ("Height", inches)),
        _ => None,
    };
    if let Some((name, inches)) = own_length {
        let held = CellAddr::direct(name);
        counted.set_cell(&held, drop_scale::exact_length(inches)).map_err(|e| Problem::failed(e.to_string()))?;
    }
    if drop.spec.is_fixed_1d() {
        // No route marker, and no route section: the geometry is the master's. And no routable flag or dynamic glue: a figure no one routes is no connector to the VSDX
        // application either, which would lay a route over its geometry.
        counted.remove_sections(|section| matches!(section.name.as_str(), "User" | "Geometry"));
        // A figure with a thickness of its own and the connector's frame keeps its master's `Height` and not the connector's 0, beyond the range of eight that times the ratio.
        // A frame that reads the ends is the master's whole, its height with it.
        if drop.height > 0.0 && !drop.keeps_frame {
            let held = CellAddr::direct("Height");
            match drop.scaling.factor().and_then(|_| drop.scaling.scale(drop.height)) {
                Some(scaled) => {
                    counted.set_cell(&held, drop_scale::exact_length(scaled)).map_err(|e| Problem::failed(e.to_string()))?;
                }
                None => {
                    counted.remove_cell(&held);
                }
            }
        }
        counted.remove_cell(&CellAddr::direct(crate::draw::routable::OBJ_TYPE));
        counted.remove_cell(&CellAddr::direct(crate::draw::routable::GLUE_TYPE));
        if drop.keeps_frame {
            for cell in LINK_FRAME {
                counted.remove_cell(&CellAddr::direct(cell));
            }
            if let Some(Frame::Raised(mm)) = row
                && let Some(inches) = by_ratio(mm)
            {
                counted.set_cell(&height_cell, drop_scale::exact_length(inches)).map_err(|e| Problem::failed(e.to_string()))?;
            }
        }
        // A master whose one shape is a group gives the line its members, whose formulas follow the line's (GEN-1D-2); a page with no room for them takes nothing.
        if let Err(refused) = stencil::attach_members(drop.doc, drop.page, drop.info_id, drop.master, drop.above) {
            let before = std::mem::replace(&mut drop.before, Document::empty());
            *drop.doc = before;
            return Err(refused);
        }
    }
    Ok(())
}

/// What the master's cells read of the instance (a share of its width) is worked out for the drop's own frame, routed or not.
pub(super) fn readers(drop: &mut Drop<'_>) -> Result<(), Problem> {
    crate::draw::settle::settle(drop.doc, &drop.before, drop.page, &[drop.info_id], &[])?;
    Ok(())
}

/// The factor is written last, and what reads it is worked out again (the ends were placed by the ratio above; a connector has no box to centre). The instance is whole then, and holds
/// what it has like the last one of its master in common with it.
pub(super) fn factor(drop: &mut Drop<'_>, name: &str) -> Result<DropInfo, Problem> {
    let factor = drop.scaling.factor();
    if let Some(factor) = factor {
        if let Some(shape) = shape_mut(drop.doc, drop.page, &drop.at.path) {
            shape
                .counted_sheet()
                .set_cell(&CellAddr::direct("DropOnPageScale"), drop_scale::factor_cell(factor))
                .map_err(|e| Problem::failed(e.to_string()))?;
        }
        drop_scale::settle(drop.doc, drop.page, drop.info_id, None, &["DropOnPageScale"])?;
    }
    stencil::share_with_the_last(drop.doc, drop.page, &drop.at);
    Ok(DropInfo {
        id: drop.info_id,
        master: drop.master,
        name: name.to_string(),
        // A line's width is the distance between its ends.
        width: drop.half.0.hypot(drop.half.1) * 2.0,
        // Its height is the thickness the shape holds, which beyond the range of the scales is the master's times the factor.
        height: drop.scaling.scale(drop.height).unwrap_or(drop.height),
        drop_scale: factor,
        note: drop.scaling.note().map(str::to_owned),
        page_sized: false,
    })
}
