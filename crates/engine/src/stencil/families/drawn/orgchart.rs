//! The Outline - Organization Chart Shapes stencil (`orgchart`): the first of the eleven org chart families, its fifteen masters built
//! by the family's one builder (`family_business_org.rs`). "Organization Chart Shapes" is a title alias and a search word. The rules
//! are in `docs/commands/diagrams.md`, "The Organization Chart".
//!
//! A position is a group: the group holds the marker `User.DiaCraftOrgPosition`, M10's five Shape Data fields, the menu, the points and the words,
//! which show `Prop.Name` and `Prop.Title` as fields, and each member holds its part (`User.DiaCraftOrgPart`). A drop gives the
//! group its own text and marker and each member its part row ([`dress_drop`]), so a format that keeps no masters knows them; the marker is what
//! makes a shape a position (`draw/relayout/org.rs`). The twelve style families ([`families`]) are the position's own cells over these masters
//! (`draw/relayout/org_style.rs`).

pub(crate) mod families;

use std::sync::Arc;

use diacraft_doc::{Cell, Document, Row, Section, Sheet, Text, Value};

use crate::stencil::MasterSpec;
/// The masters, in the spec's order: the seven positions by rank, the team frame, the two masters that drop several positions, the two titles and the three reporting lines.
#[cfg(feature = "stencil-tables")]
pub(in crate::stencil) use crate::stencil::family_business_org::OUTLINE as MASTERS;

/// The id of the stencil.
pub(crate) const ID: &str = "orgchart";

/// The name of the stencil, as the Shapes window shows it.
pub(crate) const NAME: &str = crate::stencil::names::stencil("orgchart");

/// The user row that makes a shape a position of an org chart, and the value it holds: the kind of position.
pub(crate) const MARKER_ROW: &str = "DiaCraftOrgPosition";

/// The size both lines of a position drop with, in inches (1/72 to the point): 8 points. The styles tell a size a family set from a person's by it where a shape has no
/// master size.
pub(crate) const DROPPED_SIZE: f64 = 8.0 / 72.0;

/// How deep the parts of a position are read and copied: the group's members and 3 levels below them (Belt's Name sits 3 levels down).
const PART_DEPTH: usize = 4;

/// A cell that holds a string: `STR`.
fn string_cell(text: &str) -> Cell {
    Cell::constant(Value::from_text(text)).with_unit("STR")
}

/// The user section holding the marker `kind`.
pub(crate) fn marker_section(kind: &str) -> Section {
    let mut row = Row { name: Some(Arc::from(MARKER_ROW)), ..Row::default() };
    crate::stencil::put(&mut row.cells, "Value", string_cell(kind));
    let mut user = Section::new("User", None);
    user.append_row(Arc::new(row));
    user
}

/// What a position's master of any of the eleven families adds to the shape the generic build made: its Shape Data, its fields, its character formats and its marker; and its text.
#[cfg(feature = "stencil-tables")]
pub(in crate::stencil) fn decorate(spec: &MasterSpec, sheet: &mut Sheet) -> Text {
    crate::stencil::family_business_org::position_sheet(spec, sheet).unwrap_or_default()
}

/// Whether `spec` is a position of one of the org chart families.
pub(crate) fn is_position(spec: &MasterSpec) -> bool {
    crate::stencil::hooks::family_of(spec).is_some_and(|(_, kind)| kind.is_position())
}

/// The part row of each shape of a master's tree, by the shape's `ID`, to [`PART_DEPTH`] levels.
fn part_rows(list: &diacraft_doc::ShapeList, depth: usize, out: &mut Vec<(u32, Section)>) {
    if depth > PART_DEPTH {
        return;
    }
    for member in list.iter() {
        let section = member
            .sheet
            .sections
            .iter()
            .find(|s| s.name.as_str() == "User" && s.rows.iter().any(|r| r.name.as_deref() == Some(crate::draw::relayout::org_group::PART_ROW)));
        if let Some(section) = section {
            out.push((member.id, Section::clone(section)));
        }
        part_rows(&member.children, depth + 1, out);
    }
}

/// Copies onto each shape of an instance's tree the part row of the master shape it names, to [`PART_DEPTH`] levels. The shapes keep their places in the lists: only their sheets
/// change.
fn put_parts(list: &mut diacraft_doc::ShapeList, parts: &[(u32, Section)], depth: usize) {
    if depth > PART_DEPTH {
        return;
    }
    for at in 0..list.len() {
        let Some(member) = list.get_mut(at) else { continue };
        let member = std::sync::Arc::make_mut(member);
        if let Some((_, part)) = parts.iter().find(|(of, _)| Some(*of) == member.master_shape) {
            let mut counted = member.counted_sheet();
            counted.insert_section(usize::MAX, std::sync::Arc::new(part.clone()));
        }
        put_parts(&mut member.children, parts, depth + 1);
    }
}

/// After a drop of the position master `spec` as the group `id` of `page` (`stencil/store/instance.rs`): the group's own text and marker, and the part row of each member, at every depth to
/// [`PART_DEPTH`], copied from its master shape ("the drop copies each member's part row, at every depth, onto the instance member's own sheet, as it copies the marker
/// onto the group"). The `name` member's own text, a field, is the drop's (a member whose master shape's text holds fields keeps it). Nothing for any other master.
pub(crate) fn dress_drop(doc: &mut Document, page: u32, id: u32, spec: &MasterSpec) -> Result<(), crate::draw::Problem> {
    let Some((text, marker)) = crate::stencil::hooks::dressing(spec) else { return Ok(()) };
    let at = crate::draw::page_index::find_shape(doc, page, id).ok_or_else(|| crate::draw::Problem::failed("the new position went away"))?;
    let master = doc.shape(&at).and_then(|s| s.master).and_then(|m| doc.master(m)).and_then(|m| m.shapes.iter().find(|s| !s.del).cloned());
    let mut parts: Vec<(u32, Section)> = Vec::new();
    if let Some(master) = &master {
        part_rows(&master.children, 1, &mut parts);
    }
    let shape = crate::draw::shape_mut(doc, page, &at.path).ok_or_else(|| crate::draw::Problem::failed("the new position went away"))?;
    shape.counted_sheet().insert_section(usize::MAX, std::sync::Arc::new(marker));
    shape.text = Some(std::sync::Arc::new(text));
    put_parts(&mut shape.children, &parts, 1);
    Ok(())
}
