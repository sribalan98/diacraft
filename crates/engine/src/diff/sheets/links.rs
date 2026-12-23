//! The styles and layers a shape follows, compared **by name** and not by the number each drawing gives them. Many shapes follow one name, so a
//! name is charged to the walk's budget as long as it is each time a shape reads it. The layers of a page are paired here too: by name, and a renamed one by its number.

use std::borrow::Cow;
use std::collections::{HashMap, HashSet, VecDeque};

use diacraft_doc::{CellAddr, Page, Row, Sheet, SheetRef};

use super::{CellChange, Mode, RESOLVE_STEPS, SheetCtx, effective};
use crate::check::meter::Stop;
use crate::diff::show::{VALUE_CHARS, listed, plain};
use crate::diff::{Item, Kind, Side, Walk};

/// The most layers of a page whose names a shape's `LayerMember` is read against.
const MOST_LAYERS: usize = 4_096;

impl<'d> Walk<'d> {
    /// The layers of a page: one that only one side holds, one that was renamed, and one whose cells differ.
    pub(in crate::diff) fn layer_items(
        &self,
        page_item: &dyn Fn(Kind, Option<String>, Option<String>, Option<String>) -> Item,
        op: &'d Page,
        np: &'d Page,
    ) -> Result<(), Stop> {
        let (old_rows, new_rows) = (layer_rows(op).collect::<Vec<_>>(), layer_rows(np).collect::<Vec<_>>());
        self.step(old_rows.len().saturating_add(new_rows.len()))?;
        let sheets = (SheetRef::Page(op.id), SheetRef::Page(np.id));
        let unit = self.page_unit(if self.req.this_is_newer { np.id } else { op.id });
        let ctx = SheetCtx { mode: Mode::Layer, unit, layers: None };
        let partners = partners(&old_rows, &new_rows);
        for ((_, row), partner) in old_rows.iter().zip(&partners) {
            let name = layer_name(row);
            let Some((_, found)) = partner.and_then(|at| new_rows.get(at)) else {
                self.emit(Kind::LayerList, || page_item(Kind::LayerList, Some(format!("Layer {name}")), Some("present".to_owned()), None));
                continue;
            };
            let mut changes = Vec::new();
            self.layer_row_changes(&ctx, &sheets, row, found, &mut changes)?;
            let now = layer_name(found);
            let renamed = now != name;
            // The old and new names of a renamed layer say what its two name cells would.
            changes.retain(|change| !(renamed && (change.name == "Name" || change.name == "NameUniv")));
            if !renamed && changes.is_empty() {
                continue;
            }
            let cells: Vec<String> = changes.into_iter().map(|change| change.name).collect();
            let item = if cells.is_empty() { format!("Layer {name}") } else { format!("Layer {name}: {}", listed(&cells)) };
            let (was, now) = renamed.then(|| (plain(name, VALUE_CHARS), plain(now, VALUE_CHARS))).unzip();
            self.emit(Kind::LayerList, || page_item(Kind::LayerList, Some(item), was, now));
        }
        let taken: HashSet<usize> = partners.into_iter().flatten().collect();
        for (at, (_, row)) in new_rows.iter().enumerate() {
            if !taken.contains(&at) {
                let name = layer_name(row);
                self.emit(Kind::LayerList, || page_item(Kind::LayerList, Some(format!("Layer {name}")), None, Some("present".to_owned())));
            }
        }
        Ok(())
    }

    /// The numbers of the layers of `op` that `np` holds under another name, in order.
    pub(in crate::diff) fn renamed_layers(&self, op: &'d Page, np: &'d Page) -> Result<Vec<usize>, Stop> {
        let (old_rows, new_rows) = (layer_rows(op).collect::<Vec<_>>(), layer_rows(np).collect::<Vec<_>>());
        self.step(old_rows.len().saturating_add(new_rows.len()))?;
        let mut renamed: Vec<usize> = old_rows
            .iter()
            .zip(partners(&old_rows, &new_rows))
            .filter(|((_, row), partner)| partner.and_then(|at| new_rows.get(at)).is_some_and(|(_, found)| layer_name(found) != layer_name(row)))
            .map(|((number, _), _)| *number)
            .collect();
        renamed.sort_unstable();
        Ok(renamed)
    }

    /// The styles a shape follows, by name: a shape that follows another style is a change of format. Each look up is one probe of a table made once.
    pub(super) fn link_changes(&self, old: &Sheet, new: &Sheet, into: &mut Vec<CellChange>) -> Result<(), Stop> {
        for (label, a, b) in [
            ("Line style", old.links.line, new.links.line),
            ("Fill style", old.links.fill, new.links.fill),
            ("Text style", old.links.text, new.links.text),
        ] {
            let (was, now) = (style_name(&self.old, a), style_name(&self.new, b));
            self.step((was.map_or(0, str::len) + now.map_or(0, str::len)) / 16)?;
            if was != now {
                let (was, now) = (was.map(|name| plain(name, VALUE_CHARS)), now.map(|name| plain(name, VALUE_CHARS)));
                into.push(CellChange { kind: Kind::Format, name: label.to_owned(), was, now, row: None });
            }
        }
        Ok(())
    }

    /// The layers a shape is on: each side's `LayerMember`, read whole and turned into the names of its page's layers, **whether or not the numbers differ** (a layer that was
    /// deleted leaves its number to another). Only the words an item shows are cut.
    pub(super) fn layer_changes(
        &self,
        ctx: &SheetCtx<'_>,
        sheets: &(SheetRef, SheetRef),
        old: &Sheet,
        new: &Sheet,
        into: &mut Vec<CellChange>,
    ) -> Result<(), Stop> {
        let Some((old_names, new_names, renamed)) = ctx.layers else { return Ok(()) };
        // A drawing with no layers has no names: the numbers were compared as the cell's value.
        if old_names.is_empty() && new_names.is_empty() {
            return Ok(());
        }
        let was = self.member_of(&self.old, &sheets.0, old)?;
        let now = self.member_of(&self.new, &sheets.1, new)?;
        // A layer that was renamed is the same layer under its new name: the shapes on it did not change.
        let as_now =
            self.member_names(was, |number| if renamed.binary_search(&number).is_ok() { new_names.get(number) } else { old_names.get(number) })?;
        let now = self.member_names(now, |number| new_names.get(number))?;
        // The change in the raw cell, if any, was told by its numbers: what is told is the change in the names.
        into.retain(|change| !(change.kind == Kind::Layers && change.name == "LayerMember"));
        if as_now != now {
            let was = self.member_names(was, |number| old_names.get(number))?;
            into.push(CellChange { kind: Kind::Layers, name: "LayerMember".to_owned(), was: shown_names(&was), now: shown_names(&now), row: None });
        }
        Ok(())
    }

    /// The names of the layers a `LayerMember` value lists, sorted and each once, `name_of` giving the name of a number: **each number is read once**, as a value may list one
    /// layer as often as it likes. A number the page has no layer for stands for itself. The names are charged as long as they are.
    fn member_names<'t>(&self, member: &str, name_of: impl Fn(usize) -> Option<&'t String>) -> Result<Vec<Cow<'t, str>>, Stop> {
        let mut numbers: Vec<usize> = member.split(';').filter_map(|part| part.trim().parse().ok()).collect();
        numbers.sort_unstable();
        numbers.dedup();
        let mut names: Vec<Cow<'t, str>> = numbers
            .into_iter()
            .map(|number| name_of(number).map_or_else(|| Cow::Owned(number.to_string()), |name| Cow::Borrowed(name.as_str())))
            .collect();
        self.step(names.iter().map(|name| name.len()).sum::<usize>() / 16)?;
        names.sort_unstable();
        names.dedup();
        Ok(names)
    }

    /// The text of the `LayerMember` cell a shape reads, its own or what the sheets above it give, charged as it is long.
    fn member_of<'a>(&self, side: &Side<'d>, sheet: &SheetRef, own: &'a Sheet) -> Result<&'a str, Stop>
    where
        'd: 'a,
    {
        let text = match own.cells.get("LayerMember").and_then(|cell| cell.value.as_ref()) {
            Some(value) => Some(value.text()),
            None => {
                self.step(RESOLVE_STEPS)?;
                effective(&side.resolver, sheet, &CellAddr::direct("LayerMember")).0
            }
        };
        let text = text.unwrap_or("");
        self.step(text.len() / 16 + 1)?;
        Ok(text)
    }
}

/// The names of a page's layers by their number.
pub(in crate::diff) fn layer_names(page: &Page) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for (number, row) in layer_rows(page).take(MOST_LAYERS) {
        while out.len() <= number {
            out.push(String::new());
        }
        if let Some(slot) = out.get_mut(number) {
            layer_name(row).clone_into(slot);
        }
    }
    out
}

/// The layers of a page, each with its number, which is what a `LayerMember` lists: the rows of the page sheet's `Layer` section that are there.
fn layer_rows(page: &Page) -> impl Iterator<Item = (usize, &Row)> {
    let section = page.sheet.sections.iter().find(|s| !s.del && s.name.as_str() == "Layer");
    section.into_iter().flat_map(|section| section.rows.iter().enumerate()).filter(|(_, row)| !row.del).map(|(position, row)| {
        let number = row.ix.and_then(|ix| usize::try_from(ix).ok()).unwrap_or(position).min(MOST_LAYERS);
        (number, &**row)
    })
}

fn layer_name(row: &Row) -> &str {
    row.cells.get("Name").and_then(|cell| cell.value.as_ref()).map_or("", |value| value.text())
}

/// For each of the `old` layers of a page the place among `new` of the layer it is paired with: by name, and then by number for a name that only one page holds, which is a layer
/// that was renamed. A number moves only when a layer before it is removed, so a rename is told by its number where none can have moved: there are no fewer layers than
/// before, and each layer paired by its name kept its number.
fn partners(old: &[(usize, &Row)], new: &[(usize, &Row)]) -> Vec<Option<usize>> {
    let mut by_name: HashMap<&str, VecDeque<usize>> = HashMap::new();
    for (at, (_, row)) in new.iter().enumerate() {
        by_name.entry(layer_name(row)).or_default().push_back(at);
    }
    let mut found: Vec<Option<usize>> = old.iter().map(|(_, row)| by_name.get_mut(layer_name(row)).and_then(VecDeque::pop_front)).collect();
    let stayed = old.iter().zip(&found).all(|((number, _), partner)| partner.is_none_or(|at| new.get(at).is_some_and(|(other, _)| other == number)));
    if stayed && new.len() >= old.len() {
        let taken: HashSet<usize> = found.iter().flatten().copied().collect();
        let mut free: HashMap<usize, usize> =
            new.iter().enumerate().filter(|(at, _)| !taken.contains(at)).map(|(at, (number, _))| (*number, at)).collect();
        for ((number, _), partner) in old.iter().zip(&mut found) {
            if partner.is_none() {
                *partner = free.remove(number);
            }
        }
    }
    found
}

/// The name of the style a side knows by `id`.
fn style_name<'s>(side: &'s Side<'_>, id: Option<u32>) -> Option<&'s str> {
    let style = side.resolver.style(id?)?;
    Some(style.name_u.as_deref().or(style.name.as_deref()).unwrap_or(""))
}

/// The names as an item shows them: joined, and cut to the length of a value. `None` for no layer. No more is joined than an item can show.
fn shown_names(names: &[Cow<'_, str>]) -> Option<String> {
    let mut joined = String::new();
    for name in names {
        if joined.len() > 4 * VALUE_CHARS {
            break;
        }
        if !joined.is_empty() {
            joined.push_str(", ");
        }
        joined.extend(name.chars().take(VALUE_CHARS + 1));
    }
    (!joined.is_empty()).then(|| plain(&joined, VALUE_CHARS))
}
