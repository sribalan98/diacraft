//! `ID`s for new members: above every `ID` of the page and the session's mark.

use std::sync::Arc;

use diacraft_doc::{Shape, ShapeList, ShapeType, Text, TextPart};

use crate::draw::Problem;
use crate::stencil::container::designs::{self, Parts};

/// `ID`s for new members: above every `ID` of the page and the session's mark.
pub(in crate::draw::container) struct Ids {
    last: u32,
}

impl Ids {
    pub(in crate::draw::container) fn above(last: u32) -> Ids {
        Ids { last }
    }

    /// The highest `ID` given.
    pub(in crate::draw::container) fn highest(&self) -> u32 {
        self.last
    }

    pub(super) fn next(&mut self) -> Result<u32, Problem> {
        self.last = self.last.checked_add(1).ok_or_else(|| Problem::failed("no shape ids are left on the page"))?;
        Ok(self.last)
    }
}

/// A new container of a design, empty: the group `parts.group`, its members drawn with `ID`s from `ids`, and `heading` on its title member.
pub(in crate::draw::container) fn new_container(
    parts: &Parts<'_>,
    centre: (f64, f64),
    margin: f64,
    resize: u8,
    heading: &str,
    ids: &mut Ids,
) -> Result<Shape, Problem> {
    let names = designs::part_names(parts.design);
    let mut taken = Vec::with_capacity(names.len());
    for _ in &names {
        taken.push(ids.next()?);
    }
    let mut members = designs::members(&Parts { ids: &taken, ..*parts });
    if !heading.is_empty()
        && let Some(title) = members.last_mut()
    {
        title.text = Some(Arc::new(Text { parts: vec![TextPart::Chars(Arc::from(heading))], ..Default::default() }));
    }
    let sheet = designs::group_sheet(parts.design, parts.side, parts.size, centre, margin, resize);
    let children = ShapeList::from_vec(members.into_iter().map(Arc::new).collect());
    Ok(Shape { kind: ShapeType::Group, sheet: Arc::new(sheet), children, ..Shape::new(parts.group) })
}
