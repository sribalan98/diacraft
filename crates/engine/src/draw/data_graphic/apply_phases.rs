//! The phases in which a design is applied to shapes: the graphics made and the tag fields added.

use std::sync::Arc;

use diacraft_doc::{Document, MAX_SHAPES_PER_PAGE, Owner, Shape, ShapeRef, SheetRef};

use super::build::Stand;
use super::host;
use super::{
    Applied, GAP, Linked, Made, PART_ROW, Request, TAG_PART, UNITS_PER_INCH, graphic_shape, item_parts, on_the_layer, size_of, text_formula,
    user_value,
};
use crate::draw::read::Reader;
use crate::draw::scan::Named;
use crate::draw::settle::settle;
use crate::draw::shapes::page_stats;
use crate::draw::{Problem, fields, page_mut, units_per_inch};

/// A graphic of a definition a shape had goes first: a shape has one data graphic.
pub(super) fn place_graphics(
    doc: &mut Document,
    page: u32,
    request: &Request<'_>,
    plans: &[(u32, Linked)],
    old: &[u32],
    old_count: usize,
    defined: &[u32],
) -> Result<(usize, Applied), Problem> {
    if !defined.is_empty() {
        host::strip(doc, page, defined)?;
    }
    let (highest, count) = page_stats(doc, page).ok_or_else(|| Problem::bad(format!("there is no page {page}")))?;
    let design = request.design;
    let per = item_parts(design) + 1;
    if count.saturating_sub(old_count).saturating_add(per.saturating_mul(plans.len())) > MAX_SHAPES_PER_PAGE {
        return Err(Problem::failed(format!("a page holds at most {MAX_SHAPES_PER_PAGE} shapes")));
    }
    if !old.is_empty() {
        host::locked::delete_graphics(doc, page, old)?;
    }
    let before = doc.clone();
    let k = units_per_inch(doc, page);
    let gap = GAP / UNITS_PER_INCH * k;
    let mut next = highest.max(request.above);
    let mut made: Vec<(u32, u32, Shape)> = Vec::with_capacity(plans.len());
    {
        let named = Named::of(doc, page, plans.iter().map(|p| p.0))?;
        let reader = Reader::new(doc);
        for (host, linked) in plans {
            let at = named.require(*host)?;
            let sheet = SheetRef::Shape(at.clone());
            let width = reader.number(&sheet, "Width");
            let foot = reader.to_page(&at, (width * 0.5, 0.0));
            let (w, h) = size_of(design, k);
            let now = (foot.0, foot.1 - h * 0.5 - gap);
            if !(now.0.is_finite() && now.1.is_finite() && width.is_finite() && w.is_finite()) {
                return Err(Problem::failed(format!("shape {host} has no box on the page")));
            }
            let id = next.checked_add(1).ok_or_else(|| Problem::failed("no shape ids are left on the page"))?;
            next = u32::try_from(per - 1).ok().and_then(|n| id.checked_add(n)).ok_or_else(|| Problem::failed("no shape ids are left on the page"))?;
            let stand = Stand::Below { host: *host, gap, now };
            made.push((*host, id, graphic_shape(id, design, k, Some((linked, *host, width)), &stand)));
        }
    }
    on_the_layer(doc, page, &mut made)?;
    let base = doc.page(page).map_or(0, |p| p.shapes.len());
    let mut applied = Applied { made: Vec::with_capacity(made.len()), highest: next };
    let mut ids = Vec::with_capacity(made.len());
    for (host, id, shape) in made {
        page_mut(doc, page).ok_or_else(|| Problem::failed("the page went away"))?.push_shape(Arc::new(shape));
        applied.made.push(Made { shape: host, graphic: id });
        ids.push(id);
    }
    settle(doc, &before, page, &ids, &[])?;
    Ok((base, applied))
}

/// The text of a field is a field of the tag's text, which reads the shape's row and follows it.
pub(super) fn insert_tag_fields(doc: &mut Document, page: u32, plans: &[(u32, Linked)], base: usize) -> Result<(), Problem> {
    let mut placings = Vec::new();
    for (n, (_, plan)) in plans.iter().enumerate() {
        let Linked::Text { source, format, kind, .. } = plan else { continue };
        let place = u32::try_from(base.saturating_add(n)).map_err(|_| Problem::failed("a page holds too many shapes"))?;
        let at_member = doc
            .page(page)
            .and_then(|p| p.shapes.get(base.saturating_add(n)))
            .and_then(|g| u32::try_from(g.children.iter().position(|c| user_value(c, PART_ROW).as_deref() == Some(TAG_PART))?).ok())
            .ok_or_else(|| Problem::failed("the tag went away"))?;
        let tag = ShapeRef { owner: Owner::Page(page), path: vec![place, at_member] };
        let formula = text_formula(source, *kind);
        let planned = fields::plan(doc, &tag, "custom", None, Some(&formula), format.as_deref())?;
        placings.push(fields::Placing { at: tag, lead: String::new(), at_char: None, plan: planned });
    }
    fields::insert_fields(doc, page, &placings, &fields::Env::none())?;
    Ok(())
}
