//! A read in progress: the limits it is held to, the report it makes, and the budgets it spends.

use super::{CASE_CHARS, Cap, NAME_CHARS, Report};
use crate::error::{DrawioError, shown};
use crate::limits::Limits;

/// A unit of work: what a loop of the reader walks. A task that adds a loop adds its unit here and a field to [`ReadWork`](crate::report::ReadWork).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unit {
    /// A byte the sniff looked at.
    SniffBytes,
    /// A byte of XML handed to the parser.
    XmlBytes,
    /// An event of the XML parser.
    XmlEvents,
    /// A character of Base64 text.
    Base64Chars,
    /// A byte the inflate made.
    Inflated,
    /// A byte of URI-encoded text.
    UriBytes,
    /// A byte of text the clean walked.
    CleanBytes,
    /// A step of the reader of labels.
    LabelSteps,
    /// A page.
    Pages,
    /// A node of a page's XML tree (a child of an element the reader expands, an attribute it looks at).
    TreeNodes,
    /// A cell, in one pass of the walk that makes a page's cells a tree.
    Cells,
    /// A byte of a JSON attribute.
    JsonBytes,
    /// A byte of a style string, hashed to find its style or walked to read it.
    StyleBytes,
    /// A piece of a style string, or a key a named style adds.
    StylePieces,
    /// A cell of a page, in one pass of the builder of the model.
    ModelCells,
    /// A cell, a row or a section written into a shape of the model.
    ModelItems,
    /// A name tried for a page or a layer.
    NameTries,
    /// A byte of an image the unwrapping walks.
    ImageBytes,
}

/// A read in progress: the limits it is held to, the report it makes, and the budgets it spends. The stages of the reader take it by `&mut` and charge their units to it.
#[derive(Debug)]
pub struct Reading<'l> {
    /// What the read is held to.
    pub limits: &'l Limits,
    /// What the read has told so far.
    pub report: Report,
    /// The name of the page being decoded, escaped and cut, for the words of a refusal; empty when no page is named.
    pub(crate) page: String,
    spent: Cap,
    file_text: Cap,
}

impl<'l> Reading<'l> {
    /// A read that has done nothing yet, held to `limits`.
    pub fn new(limits: &'l Limits) -> Reading<'l> {
        Reading {
            limits,
            report: Report::new(),
            page: String::new(),
            spent: Cap::new(limits.max_read_work),
            file_text: Cap::new(limits.max_file_text),
        }
    }

    /// Charges `n` units of `unit` to the work of the read: kept, and counted in [`Report::work`](crate::report::Report::work), when the sum of every unit stays within [`Limits::max_read_work`](crate::limits::Limits::max_read_work);
    /// refused as `drawio_too_complex` when it does not, and then nothing is counted.
    pub fn charge(&mut self, unit: Unit, n: u64) -> Result<(), DrawioError> {
        if !self.spent.charge(n) {
            return Err(DrawioError::too_complex(format!(
                "The file needs more work than DiaCraft will do to read one file (more than {} steps).",
                self.limits.max_read_work
            )));
        }
        let work = &mut self.report.work;
        let slot = match unit {
            Unit::SniffBytes => &mut work.sniff_bytes,
            Unit::XmlBytes => &mut work.xml_bytes,
            Unit::XmlEvents => &mut work.xml_events,
            Unit::Base64Chars => &mut work.base64_chars,
            Unit::Inflated => &mut work.inflated,
            Unit::UriBytes => &mut work.uri_bytes,
            Unit::CleanBytes => &mut work.clean_bytes,
            Unit::LabelSteps => &mut work.label_steps,
            Unit::Pages => &mut work.pages,
            Unit::TreeNodes => &mut work.tree_nodes,
            Unit::Cells => &mut work.cells,
            Unit::JsonBytes => &mut work.json_bytes,
            Unit::StyleBytes => &mut work.style_bytes,
            Unit::StylePieces => &mut work.style_pieces,
            Unit::ModelCells => &mut work.model_cells,
            Unit::ModelItems => &mut work.model_items,
            Unit::NameTries => &mut work.name_tries,
            Unit::ImageBytes => &mut work.image_bytes,
        };
        *slot = slot.saturating_add(n);
        Ok(())
    }

    /// Notes a warning of `class`, with `case` (raw: it is escaped and cut here) among its cases when it has room.
    pub fn note(&mut self, class: &'static str, case: &str) {
        let max = self.limits.max_cases;
        let noted = self.report.warnings.entry(class).or_default();
        noted.count = noted.count.saturating_add(1);
        if noted.cases.len() < max {
            noted.cases.push(shown(case, CASE_CHARS));
        }
    }

    /// Notes a warning of `class` with a case that is made (and so escaped and cut) only when the class has room for it: the notes of a page of a million cells cost a count each
    /// and the first [`MAX_CASES`](crate::limits::MAX_CASES) cases. `case` gives the finished text, as [`page_case`](crate::report::page_case) makes it.
    pub(crate) fn note_lazy(&mut self, class: &'static str, case: impl FnOnce() -> String) {
        let max = self.limits.max_cases;
        let noted = self.report.warnings.entry(class).or_default();
        noted.count = noted.count.saturating_add(1);
        if noted.cases.len() < max {
            noted.cases.push(case());
        }
    }

    /// Notes a warning of `class` for a page, with the case `<name>: step <n> (<what>)`.
    pub(crate) fn note_step(&mut self, class: &'static str, page: &str, step: crate::read::decode::Step) {
        let max = self.limits.max_cases;
        let case = format!("{}: step {} ({})", shown(page, NAME_CHARS), step.number(), step.words());
        let noted = self.report.warnings.entry(class).or_default();
        noted.count = noted.count.saturating_add(1);
        if noted.cases.len() < max {
            noted.cases.push(case);
        }
    }

    /// What is left of the text of all the pages together, in bytes.
    pub(crate) fn file_text_left(&self) -> u64 {
        self.file_text.left()
    }

    /// Spends `n` bytes of the text of all the pages together: `false` when they would pass the cap.
    pub(crate) fn spend_file_text(&mut self, n: u64) -> bool {
        self.file_text.charge(n)
    }
}
