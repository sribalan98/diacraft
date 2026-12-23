//! DiaCraft draw.io reader and writer: a file read into the ShapeSheet model within budgets, and cells written back as files, selections, stencils and labels.
//!
//! The contract is (R rows to read, W-R rows to write), (S-R and S-W).
//! [`sniff()`] tells a file by its first bytes; [`read()`] decodes its pages ([`decode`], [`mod@file`], [`cells`], [`geom`]), reads the labels through [`html`] and
//! builds the model. [`mod@write`] writes the clipboard's selection, [`write_file`] a whole file, [`write_stencil`] an outline and [`write_html`] a label.
//!
//! **The bytes are hostile.** The crate reads only the bytes it is given: no file system, no clock, no network, and nothing a file names is fetched or run.
//! Its XML and its inflate are the container's, which refuses DTDs and entities and caps depth, items and sizes. Every cap is a named constant of [`limits`], and
//! every loop charges its units to [`Reading`] before it runs, so the work ([`ReadWork`]) and the memory ([`Limits::max_model_bytes`]) of a read are bounded.
//! Nothing panics, and every refusal has a [`class`](DrawioError::class), the specification's word.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]
#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    reason = "sizes and counts are checked against MAX_FILE_BYTES, MAX_PAGE_TEXT, MAX_PAGE_ELEMENTS and the other limits of the format before the cast, and colour channels, coordinates and style fields are clamped or range-checked first"
)]

pub mod error;
pub mod html;
pub mod limits;
pub mod report;
pub mod style;
pub mod write;

mod model;
pub(crate) mod read;

pub use error::{DrawioError, ErrorKind};
pub use limits::Limits;
pub use model::{MIDDLE_X, MIDDLE_Y, figures::library, glue_formula, nearest_end_size};
pub use read::cells;
pub use read::decode;
pub use read::embed;
pub use read::file;
pub use read::geom;
pub use read::sniff;
pub use read::sniff::{Kind, sniff};
pub use report::{Anchor, Form, LabelTurn, Noted, OnConnector, PageUnits, ReadWork, Reading, Report, ToRoute, Unit};
pub use write::file as write_file;
pub use write::html as write_html;
pub use write::stencil as write_stencil;

use diacraft_doc::Document;
use model::{Builder, Names, page_name};
use read::cells::Graph;
use read::decode::warn;
use read::file::{PageSettings, PageSource};

/// What a read gives: the drawing and what the read says beside it.
#[derive(Debug)]
pub struct Read {
    /// The drawing, a new one: a page for each page of the file.
    pub doc: Document,
    /// The warnings, the counts and the connectors to route.
    pub report: Report,
}

/// What a counting read ([`count`]) says.
#[derive(Debug, Clone, PartialEq)]
pub struct Counted {
    /// The report of the read: what [`read()`] reports for the same bytes and limits.
    pub report: Report,
    /// What the model the counting read still held at its end comes to, in the bytes the model's budget counts.
    pub kept_bytes: u64,
}

/// Reads the draw.io file in `bytes` into a new drawing, within `limits`. `NotMine` ([`ErrorKind`]) means the bytes are not a drawing of this reader's kind, so that the
/// engine goes on to the next reader; any other error is a refusal in words, with its class.
pub fn read(bytes: &[u8], limits: &Limits) -> Result<Read, DrawioError> {
    read_counted(bytes, limits, &mut ReadWork::default())
}

/// [`read()`], and the work it did added to `work` **whether it reads or refuses**: the refusals are where a hostile file spends what it can.
pub fn read_counted(bytes: &[u8], limits: &Limits, work: &mut ReadWork) -> Result<Read, DrawioError> {
    let mut reading = Reading::new(limits);
    let result = read_with(bytes, &mut reading, false).map(|(doc, _)| doc);
    *work = reading.report.work;
    result.map(|doc| Read { doc, report: reading.report })
}

/// **The read without the drawing**: every charge of [`read()`], made in the same order against the same `limits`, and so every refusal of a budget, with each shape let go as it
/// is counted. A sheet past a limit of the model is refused at its shape, where [`read()`] refuses at its end. For a caller that asks only whether a file is read, which the writer
/// does of every file it writes (W-R12).
///
/// # Errors
/// What [`read()`] refuses, in its words.
pub fn count(bytes: &[u8], limits: &Limits) -> Result<Counted, DrawioError> {
    let mut reading = Reading::new(limits);
    let (_, kept_bytes) = read_with(bytes, &mut reading, true)?;
    Ok(Counted { report: reading.report, kept_bytes })
}

/// The read of `bytes`, and what its model still holds. A read that is `counting` makes every charge and lets each shape go once it is charged.
fn read_with(bytes: &[u8], reading: &mut Reading<'_>, counting: bool) -> Result<(Document, u64), DrawioError> {
    let mut doc = Document::empty();
    let mut names = Names::of_pages();
    let mut builder = Builder::new(&mut doc, reading.limits);
    if counting {
        builder.count_only();
    }
    let file = read::file::read_sources(bytes, reading, |reading, file, page| add_page(&mut doc, &mut names, &mut builder, reading, (file, &page)))?;
    if reading.report.pages == 0 {
        // No page at all is one empty page.
        reading.note(warn::NO_PAGES, "mxfile");
        let empty = PageSource {
            position: 1,
            id: "0".to_owned(),
            name: None,
            units: None,
            settings: PageSettings::default(),
            defs: Vec::new(),
            graph: Graph::default(),
        };
        add_page(&mut doc, &mut names, &mut builder, reading, (&file, &empty))?;
    }
    let kept = builder.finish(&mut doc, reading, &file)?;
    doc.check_limits().map_err(model::past_limits)?;
    Ok((doc, kept))
}

/// Adds the page the walk gave to the drawing, named, with its layers and shapes.
fn add_page(
    doc: &mut Document,
    names: &mut Names,
    builder: &mut Builder,
    reading: &mut Reading<'_>,
    (file, page): (&read::file::Mxfile, &PageSource),
) -> Result<(), DrawioError> {
    let name = names.unique(page_name(page.name.as_deref(), page.position), reading)?;
    let id = doc.add_page(Some(&name)).map_err(|e| DrawioError::too_complex(format!("The drawing cannot take another page: {e}.")))?;
    reading.report.pages = reading.report.pages.saturating_add(1);
    // One entry a page, in the drawing's order.
    reading.report.page_units.push(PageUnits { units: page.units, paper: page.settings.paper });
    builder.page(doc, reading, id, page, file)
}

#[cfg(any(test, feature = "test-support"))]
#[path = "../../../unit-tests/crates/mxfile/test_support.rs"]
pub mod test_support;

#[cfg(kani)]
#[path = "../../../kani-tests/crates/mxfile/src/lib/kani_proofs.rs"]
mod kani_proofs;
