//! **The paragraph and text properties of a shape's automatic graphic style**. A text takes its formatting from its runs' styles, then its
//! paragraphs', then its shape's graphic style: a text with no style of its own, and a shape with no text at all, are formatted by the graphic style alone. The `.odg` reader keeps each property
//! element of an automatic graphic style as it stated it ([`crate::read`](mod@crate::read)), and the style written for a shape says it again, **each attribute the cells read from what the shape's cells say**:
//!
//! * an attribute the cells only approximate (an underline other than a solid one, a font family, a lowercase transform) is written as the file had it, as is one no cell reads;
//! * one whose group of cells row 0 of the shape lacks is written as the file had it while the style sheet of the shape's text says the same (the reader makes no cell of what a style sheet gives),
//!   and is left out otherwise: the shape then takes it from there, or from the default; so is a size ODF 1.4 refuses (0);
//! * for a shape with characters it is written as the file had it, since a run or a paragraph style states what an edit changed;
//! * for a shape with none, where the graphic style is the one thing that states the text's formatting, it is written as the cells of row 0 say it (as the file had it while that says the same).

use std::collections::HashSet;
use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, CellName, RawAttrs, RawElement, Row, RowKey, Section, Shape, Sheet, SheetRef, TextGroup, TextPart};

use super::Editor;
use crate::ext::odf14;
use crate::read::values::units::length;
use crate::read::{styling, values::names::Ns};
use crate::write::WriteError;
use crate::write::markup::emit::Pfx;
use crate::write::markup::kept::{Bindings, declared_by};
use crate::write::markup::lengths::{length_text, same};
use crate::write::model::shapes_as_read::attr_ns;
use crate::write::model::sheets::{face_named, row_zero};
use crate::write::paragraphs::runs::{Props, owned};
use crate::write::styling::stylemap::Val;
use crate::write::styling::styles::{KeptProperties, KeptRest, ReadAttribute, Said, SaidElement};

/// What row 0 of a sheet says of a paragraph's or a run's attributes, as the writer of a style asks it: the row, and its attributes for a shape with no characters.
struct First<'a> {
    row: Option<&'a Row>,
    props: Option<Arc<Props>>,
    /// What the style sheet of the shape's text gives for the cells the row lacks.
    inherited: Option<Arc<Props>>,
    /// The shape is one of a master, which gives it those cells before any style sheet does.
    of_a_master: bool,
}

impl Editor<'_, '_> {
    /// Takes the paragraph or text properties `element` of a kept style: the element as written, and the element as kept when a cell reads one of its attributes. `None` for one that cannot be
    /// written (the style is then not complete).
    pub(in crate::write) fn kept_properties(
        &mut self,
        element: &RawElement,
        text: bool,
        bound: [&Bindings; 2],
        pfx: &Pfx,
    ) -> Result<Option<KeptProperties>, WriteError> {
        self.work.charge_steps(element.attrs.len())?;
        let once = once_each(element);
        let element = once.as_ref().unwrap_or(element);
        let Some(written) = self.style_element(element, bound, pfx)? else { return Ok(None) };
        self.work.charge_steps(element.attrs.len())?;
        let read: Vec<ReadAttribute> = element
            .attrs
            .iter()
            .enumerate()
            .filter(|(_, (name, _))| declared_by(name).is_none())
            .filter_map(|(at, (name, value))| {
                let (ns, local) = attr_ns(name)?;
                let cells = cells_of(!text, ns, local)?;
                Some(ReadAttribute { at, ns, local: local.to_owned(), value: value.to_owned(), cells })
            })
            .collect();
        let said = if read.is_empty() {
            None
        } else {
            self.work.charge_copy(written.len(), self.limits)?;
            Some(SaidElement { element: element.clone(), read })
        };
        Ok(Some(KeptProperties { text, written: Arc::from(written), said }))
    }

    /// The paragraph and text properties elements of the graphic style of `shape`, from what the style `name` it names kept (`rest`).
    pub(in crate::write) fn style_properties(&mut self, shape: &Shape, name: &str, rest: &KeptRest) -> Result<Vec<Arc<str>>, WriteError> {
        if rest.properties.is_empty() {
            return Ok(Vec::new());
        }
        // The shape's text is looked at once.
        self.work.charge_steps(shape.text.as_ref().map_or(0, |text| text.parts.len()))?;
        let characters = holds_characters(shape);
        let mut out = Vec::with_capacity(rest.properties.len());
        for kept in &rest.properties {
            let Some(said) = &kept.said else {
                out.push(Arc::clone(&kept.written));
                continue;
            };
            let decisions = self.decisions(shape, characters, !kept.text, said)?;
            let key = (name.to_owned(), kept.text, decisions);
            if let Some(made) = self.book.as_ref().and_then(|book| book.said_elements.get(&key)) {
                out.push(Arc::clone(made));
                continue;
            }
            let made: Arc<str> = Arc::from(self.said_element(kept, said, &key.2, &rest.own_bound)?);
            let book = self.book.as_mut().ok_or(WriteError::Mismatch("a new shape without the styles of the part"))?;
            book.said_elements.try_reserve(1).map_err(|_| WriteError::Limit { what: "memory for the styles of a part", max: 0 })?;
            book.said_elements.insert(key, Arc::clone(&made));
            out.push(made);
        }
        Ok(out)
    }

    /// What each attribute of `said` that the cells read is written as for `shape`, which holds characters when `characters` ([the module's rules](self)).
    fn decisions(&mut self, shape: &Shape, characters: bool, paragraph: bool, said: &SaidElement) -> Result<Vec<Said>, WriteError> {
        let sheet: &Sheet = &shape.sheet;
        self.work.charge_steps(said.read.len())?;
        let row = row_zero(sheet, if paragraph { "Paragraph" } else { "Character" });
        let of_a_master = shape.master.is_some() || shape.master_shape.is_some();
        let lacks = |read: &&ReadAttribute| !row.is_some_and(|row| read.cells.iter().any(|cell| row.cells.contains_key(*cell)));
        let lacking: HashSet<&'static str> =
            if of_a_master { HashSet::new() } else { said.read.iter().filter(lacks).flat_map(|read| read.cells.iter().copied()).collect() };
        let first = First {
            row,
            props: if characters { None } else { self.first_row_props(sheet, paragraph)? },
            inherited: self.inherited_props(sheet, paragraph, &lacking)?,
            of_a_master,
        };
        Ok(said
            .read
            .iter()
            .map(|read| {
                let value = read.value.as_str();
                // A size ODF 1.4 refuses (an earlier version took 0) is not said back: the cells' least size and the 0 are the writer's of the shape's own data.
                if !self.legacy && read.local == "font-size" && !crate::read::size_is_positive(value) {
                    return Said::Left;
                }
                if only_approximated(&read.local, value) {
                    return Said::Stated;
                }
                let stated = if self.legacy { value } else { in_1_4_form(read.ns, &read.local, value) };
                if !first.row.is_some_and(|row| read.cells.iter().any(|cell| row.cells.contains_key(*cell))) {
                    return if self.is_inherited(&first, read.ns, &read.local, stated) { Said::Stated } else { Said::Left };
                }
                match self.said_by_cells(first.props.as_deref(), read.ns, &read.local, stated) {
                    Some(cells) if !same_value(&read.local, stated, &cells) => Said::Cells(cells),
                    _ => Said::Stated,
                }
            })
            .collect())
    }

    /// The element of `said` written with `decisions`, one for each attribute the cells read, and every other attribute as the style had it; no text for one that comes to nothing.
    fn said_element(&mut self, kept: &KeptProperties, said: &SaidElement, decisions: &[Said], own_bound: &Bindings) -> Result<String, WriteError> {
        self.work.charge_steps(said.element.attrs.len())?;
        self.work.charge_copy(kept.written.len(), self.limits)?;
        let mut next = said.read.iter().zip(decisions).peekable();
        let mut attrs: Vec<(&str, &str)> = Vec::new();
        for (at, (name, value)) in said.element.attrs.iter().enumerate() {
            let Some((read, decision)) = next.next_if(|(read, _)| read.at == at) else {
                attrs.push((name, value));
                continue;
            };
            match decision {
                Said::Stated => attrs.push((name, if self.legacy { value } else { in_1_4_form(read.ns, &read.local, value) })),
                Said::Cells(cells) => attrs.push((name, cells)),
                Said::Left => {}
            }
        }
        if said.element.children.is_empty() && attrs.iter().all(|(name, _)| declared_by(name).is_some()) {
            return Ok(String::new());
        }
        let made = RawElement { name: said.element.name.clone(), attrs: RawAttrs::from_pairs(attrs), children: said.element.children.clone() };
        let scope =
            self.book.as_ref().and_then(|b| b.auto.as_ref()).map(|a| a.scope).ok_or(WriteError::Unsupported("a part with no automatic styles"))?;
        let pfx = Pfx::of(&mut self.scopes, scope, self.work);
        let bound = self.book.as_ref().and_then(|b| b.remainder_bound.clone()).unwrap_or_default();
        self.work.charge_steps(bound.len())?;
        Ok(self.style_element(&made, [own_bound, &bound], &pfx)?.unwrap_or_default())
    }

    /// What the style sheet of a shape's text gives for the cells `lacking` that row 0 of the shape's own `sheet` lacks, as the attributes they write.
    fn inherited_props(&mut self, sheet: &Sheet, paragraph: bool, lacking: &HashSet<&'static str>) -> Result<Option<Arc<Props>>, WriteError> {
        self.work.charge_steps(lacking.len())?;
        let at = SheetRef::Style(sheet.links.text.unwrap_or(0));
        let name = if paragraph { "Paragraph" } else { "Character" };
        let mut row = Row { ix: Some(0), ..Row::default() };
        for cell in TextGroup::ALL.iter().flat_map(|group| group.cells()).chain(&["LangID"]).filter(|cell| lacking.contains(*cell)) {
            let found = self.resolver.resolve(&at, &CellAddr::in_row(name, None, RowKey::Ix(0), cell));
            if let Some(value) = found.and_then(|found| found.value.cell?.value.clone()) {
                row.put_cell(&CellName::new(cell), Cell::constant(value))
                    .map_err(|_| WriteError::Limit { what: "cells of a row", max: diacraft_doc::MAX_CELLS_PER_CONTAINER as u64 })?;
            }
        }
        if row.cells.is_empty() {
            return Ok(None);
        }
        let mut section = Section::new(name, None);
        section.append_row(Arc::new(row));
        let mut given = Sheet::default();
        given.push_section(Arc::new(section));
        self.first_row_props(&given, paragraph)
    }

    /// Whether the shape has what `stated` says of the attribute `local` of `ns` from the style sheet of its text, or, for a writing mode, from the default: the reader makes no cell of such an
    /// attribute, and one written again changes nothing.
    fn is_inherited(&self, first: &First<'_>, ns: Ns, local: &str, stated: &str) -> bool {
        if first.of_a_master {
            return false;
        }
        match self.said_by_cells(first.inherited.as_deref(), ns, local, stated) {
            Some(given) => same_value(local, stated, &given),
            None => local == "writing-mode" && !styling::props::right_to_left(stated),
        }
    }

    /// What the cells that come to `props` write for the attribute `local` of `ns`, which the file stated as `stated`: `None` for a shape with characters, and when they write none (the file's value
    /// is then kept).
    fn said_by_cells(&self, props: Option<&Props>, ns: Ns, local: &str, stated: &str) -> Option<String> {
        let props = props?;
        if let Some(op) = props.ops.iter().find(|op| op.ns == ns && op.local == local) {
            return match &op.val {
                Val::Text(text) => Some(text.clone()),
                Val::Length(inches) => length_text(*inches, length(stated).map_or(self.unit, |l| l.unit)),
                Val::Remove => None,
            };
        }
        let (_, family) = props.faces.iter().find(|(face, _)| ns == Ns::Style && *face == local)?;
        face_named(self.doc, family)
    }
}

/// The cells of row 0 that feed the attribute `local` of the namespace `ns` of a paragraph's (`paragraph`) or a run's row: `None` for an attribute the reader reads into no cell of those rows.
fn cells_of(paragraph: bool, ns: Ns, local: &str) -> Option<&'static [&'static str]> {
    if !crate::read::reads_text_attribute(paragraph, ns, local) {
        return None;
    }
    let owns = |group: &str| owned(group).iter().any(|&(owner, name)| owner == ns && name == local);
    if let Some(group) = TextGroup::ALL.iter().find(|group| group.is_paragraph() == paragraph && owns(group.id())) {
        return Some(group.cells());
    }
    // A run's language is one cell, whichever triplet of the script types states it.
    (!paragraph && ["LangLatin", "LangAsian", "LangComplex"].into_iter().any(owns)).then_some(&["LangID"])
}

/// Whether the cells only approximate the value `value` of the mapped attribute `local` (the values `held::found_text` lists, and a size or a position in percent): it is written as the file had it.
fn only_approximated(local: &str, value: &str) -> bool {
    match local {
        "text-align" | "text-align-last" => matches!(value, "start" | "end"),
        "font-size" | "text-position" => value.contains('%'),
        "text-transform" => value == "lowercase",
        "text-underline-style" | "text-line-through-style" | "text-overline-style" => !matches!(value, "none" | "solid"),
        "text-underline-type" | "text-line-through-type" => !matches!(value, "single" | "double"),
        _ => local.starts_with("font-family"),
    }
}

/// Whether `stated`, a value of the attribute `local`, says what `said`, the value the cells write, does.
fn same_value(local: &str, stated: &str, said: &str) -> bool {
    if matches!(local, "font-name" | "font-name-asian" | "font-name-complex") {
        return stated == said;
    }
    if stated.eq_ignore_ascii_case(said) {
        return true;
    }
    match local {
        "font-weight" | "font-weight-complex" => styling::props::bold(stated).is_some_and(|bold| styling::props::bold(said) == Some(bold)),
        "text-position" => stated.split_ascii_whitespace().next() == said.split_ascii_whitespace().next(),
        // `Flags` says no more than which side a line begins at.
        "writing-mode" => styling::props::right_to_left(stated) == styling::props::right_to_left(said),
        _ => matches!((length(stated), length(said)), (Some(a), Some(b)) if same(a.inches, b.inches)),
    }
}

/// `value` in the form ODF 1.4 takes: a weight, a slant or a variant 1.4 lists no value for is the value it lists nearest.
fn in_1_4_form<'v>(ns: Ns, local: &str, value: &'v str) -> &'v str {
    let space = match ns {
        Ns::Fo => odf14::Space::Fo,
        Ns::Style => odf14::Space::Style,
        _ => return value,
    };
    odf14::listed(space, local).and_then(|(kind, _)| odf14::form_14(kind, value)).unwrap_or(value)
}

/// Whether the shape's text holds a character other than the ends of its paragraphs, or a field.
fn holds_characters(shape: &Shape) -> bool {
    shape.text.as_ref().is_some_and(|text| {
        text.parts.iter().any(|part| match part {
            TextPart::Chars(characters) => characters.chars().any(|c| c != '\n'),
            TextPart::Fld { .. } => true,
            _ => false,
        })
    })
}

/// `element` with each attribute name once, the first of each; `None` for one that repeats no name. A drawing an earlier version saved holds an underline's colour and width, and a least line
/// height, twice in the graphic style it kept (the reader keeps each once), and an element that names an attribute twice is no XML.
fn once_each(element: &RawElement) -> Option<RawElement> {
    let mut seen: HashSet<&str> = HashSet::with_capacity(element.attrs.len());
    if element.attrs.iter().all(|(name, _)| seen.insert(name)) {
        return None;
    }
    seen.clear();
    let attrs = RawAttrs::from_pairs(element.attrs.iter().filter(|(name, _)| seen.insert(name)));
    Some(RawElement { name: element.name.clone(), attrs, children: element.children.clone() })
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/write/elements/shapes/graphic_text/tests.rs"]
mod tests;
