//! The stencils of the index as the catalogue lists them: every built-in stencil outside the basic set is a descriptor made of its record, with
//! no outline, no dress and no table behind it. What a command asks of such a master (its size, whether it is a connector, its connection points, its layers) is answered from the
//! record, and its drawing comes from its stencil's file (`store.rs`). The basic set is the tables'.
//!
//! Made once, when first asked, and leaked, as the descriptors of the tables are static.

use std::collections::HashMap;
use std::sync::LazyLock;

use crate::stencil::dress::{FieldDef, FieldKind, More};
use crate::stencil::family::Member;
use crate::stencil::meta::{Size, Sizes};
use crate::stencil::store::BASIC_SET;
use crate::stencil::{MasterSpec, Outline, StencilSpec, index, shipped_stencils, tree};

/// The stencils of the index that a listing shows, in its order; `None` for a build whose index cannot be read (the generator's own, after a conflict).
pub(in crate::stencil) fn stencils() -> Option<&'static [StencilSpec]> {
    static MADE: LazyLock<Option<Vec<StencilSpec>>> =
        LazyLock::new(|| Some(index::records()?.iter().filter(|record| !record.bundled).filter_map(stencil_of).collect()));
    MADE.as_deref()
}

fn stencil_of(record: &'static index::Stencil) -> Option<StencilSpec> {
    if BASIC_SET.contains(&record.id.as_str()) {
        return shipped_stencils().iter().find(|stencil| stencil.id == record.id).copied();
    }
    let masters: &'static [MasterSpec] = Vec::leak(record.masters.iter().map(master_of).collect());
    let also: &'static [&'static tree::Folder] = Vec::leak(record.also.iter().filter_map(|id| tree::by_id(id)).collect());
    let quick: Option<&'static [&'static str]> = record.quick.as_ref().map(|ids| &*Vec::leak(ids.iter().map(String::as_str).collect::<Vec<_>>()));
    let members: &'static [Member] = Vec::leak(record.members.iter().map(|member| Member::of(&member.id)).collect());
    Some(StencilSpec {
        id: &record.id,
        name: &record.title,
        folder: tree::by_id(&record.folder)?,
        also,
        masters,
        default_open: record.default_open,
        quick,
        members,
    })
}

fn master_of(record: &'static index::Master) -> MasterSpec {
    MasterSpec {
        id: &record.id,
        name: &record.name,
        width: record.size.0,
        height: record.size.1,
        identity: (record.series, record.ordinal),
        outline: Outline::Record(record),
        points: &[],
        more: &More::NONE,
    }
}

/// The sizes a source gives that make no variant, as the record holds them; `None` for none.
pub(in crate::stencil) fn observed(us: Option<index::Size>, metric: Option<index::Size>) -> Option<Sizes> {
    let size = |(width, height): index::Size| Size { width, height };
    (us.is_some() || metric.is_some()).then(|| Sizes::Observed { us: us.map(size), metric: metric.map(size) })
}

/// The Shape Data rows a drop of the master of `record` puts on the page.
pub(in crate::stencil) fn page_data(record: &'static index::Master) -> &'static [FieldDef] {
    static ROWS: LazyLock<HashMap<&'static str, Vec<FieldDef>>> = LazyLock::new(|| {
        let masters = index::records().unwrap_or_default().iter().flat_map(|stencil| stencil.masters.iter());
        let mut rows = HashMap::new();
        for master in masters.filter(|master| !master.data.is_empty()) {
            rows.entry(master.id.as_str()).or_insert_with(|| master.data.iter().map(field_of).collect());
        }
        rows
    });
    ROWS.get(record.id.as_str()).map_or(&[][..], Vec::as_slice)
}

fn field_of(field: &'static index::Field) -> FieldDef {
    let kind = match field.kind.as_str() {
        "fixed-list" => FieldKind::FixedList(&field.items),
        "boolean" => FieldKind::Boolean,
        "number" => FieldKind::Number,
        "variable-list" => FieldKind::VariableList(&field.items),
        "date" => FieldKind::Date,
        "currency" => FieldKind::Currency,
        _ => FieldKind::String,
    };
    FieldDef { row: &field.row, label: &field.label, kind, value: &field.value, prompt: &field.prompt }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/stencil/catalogue/records/tests.rs"]
mod tests;
