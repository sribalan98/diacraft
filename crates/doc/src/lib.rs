//! The DiaCraft document model: the ShapeSheet.
//!
//! A [`Document`]'s pages, masters, styles and shapes each hold a [`Sheet`] of cells, a formula and a cached value with a unit each, and nothing here
//! caches what a cell says. Text is held as the file gave it, what no field holds stays in [`RawAttrs`] and [`Passthrough`], and a typed reading
//! ([`Value`]) is derived on each call. Inheritance is a lookup, never a copy or an evaluation ([`Resolver::resolve`]). Every part is behind an `Arc`
//! and every list is a [`SharedVec`], so a clone (an undo step) copies counts and a write copies the few nodes on the way to its cell. The data of
//! VSDX and OpenDocument sit tagged beside the cells ([`package`], [`odf`], [`stamp`]; `docs/architecture.md`, "The document model").
//!
//! **Hostile input.** Nothing indexes without `.get()` or recurses without a bound, and every walk of a link is capped ([`MAX_STYLE_STEPS`],
//! [`MAX_SHAPE_DEPTH`]). A name is checked at the write that sets it ([`check_page_name`]), so a page a file named blank stops no other edit.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]
#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    reason = "model sizes and counts are bounded by the document limits, and style bits, stand-in pixels and bevel steps are range-checked or clamped before the cast"
)]

pub mod bevel;
pub mod formula_glue;
pub mod lang;
pub mod print_header_footer;

mod catalogue;
pub(crate) mod data;
mod digits;
pub(crate) mod held;
pub(crate) mod parts;
mod sheet;
mod splitmix;
#[cfg(not(any(test, feature = "test-support", kani)))]
mod test_support;
mod theme_data;

pub use catalogue::{
    CellClass, CellInfo, DISPLAY_ORDER, DisplaySection, Family, Keying, SECTION_NAMES, SECTION_SPELLINGS, SectionKind, SectionRules, SheetKind,
    cell_info, direct_cell_spelling, display_group, display_section, ix_to_row_number, keying, listed_cells, next_row_number, row_number_to_ix,
    section_class, section_spelling,
};
pub use data::alt_text;
pub use data::comments::{
    Comment, CommentAuthor, CommentError, Comments, MAX_COMMENT_AUTHORS, MAX_COMMENT_TEXT_BYTES, MAX_COMMENTS, MAX_COMMENTS_TEXT_BYTES, NewComment,
};
pub use data::data_sets;
pub use data::shape_data_sets::{
    ChangeLog, LogItem, LogList, MAX_FIELD_CELLS, MAX_LOG_ITEMS, MAX_SET_FIELDS, MAX_SET_NAME_CHARS, MAX_SHAPE_DATA_SET_BYTES, MAX_SHAPE_DATA_SETS,
    SET_CELLS, SHAPE_DATA_SETS_ELEMENT, SetCell, SetField, ShapeDataSet, ShapeDataSets, ShapeDataSetsError,
};
pub use data::validation::{
    Issue, MAX_EXPRESSION_BYTES, MAX_ISSUES, MAX_RULE_SETS, MAX_RULES, MAX_VALIDATION_TEXT_BYTES, Properties, Rule, RuleSet, Validation,
    ValidationError,
};
pub use diacraft_formula::Formula;
pub use digits::digits;
pub use held::odf;
pub use held::odf::{
    DefFamily, Definition, ELEMENT_IDS, FILL_STYLE_CELLS, FILL_STYLE_SECTIONS, Held, HeldGroup, HeldStyleValue, KeptStyle, MAX_DEFINITIONS,
    MAX_LIST_LEVELS, OWN_GRADIENT_PREFIX, OdfDoc, OdfListLevel, OdfPage, OdfParagraph, OdfRow, OdfRun, OdfShape, OdfStyle, OdfText, OdfTextStyle,
    TextGroup, count_read_here, ext_without_element_ids, fill_style_stamp, held_fill_attr, read_here, without_element_ids,
};
pub use held::stamp;
pub use held::stamp::{Digest, Stamp, stamp_all, stamp_cells, stamp_row, stamp_rows_named, stamp_sections, stamp_text_group, stamp_text_row};
pub use held::standin;
pub use parts::diacraft_data::{DIACRAFT_URN, DIACRAFT_VERSION, PAGE_BREAKS_CHILD};
pub use parts::document::{ColorEntry, DocProps, Document, FaceName};
pub use parts::package;
pub use parts::package::{
    ContentTypeRow, CustomProp, DIACRAFT_APPLICATION, Ext, ExtData, ExtSide, Format, KEPT_BLOB, Kept, MAX_PARTS, Part, PartRole, Rel,
    VSDX_OBJECT_FOLDERS, VsdxHeld, VsdxRest, is_macro_name, is_macro_part, is_object_part, odf_role_of,
};
pub use parts::page_names::{is_page_and_digits, page_name_key};
pub use parts::part::{Connect, Connects, Master, Page, SchemeId, Style, Theme};
pub use parts::program_properties::{PROGRAM_PROPERTIES, is_program_property};
pub use parts::shape::{ForeignData, MAX_SHAPE_DEPTH, Media, REL_SOURCE, Shape, ShapeList, ShapeType, ShapeWalk, Text, TextPart};
pub use parts::snap_words::{MAX_SNAP_ANGLES_READ, SnapWords, is_other_namespace, namespace_attribute};
pub use parts::window_flags::{WindowFlags, with_drawing_window};
pub use sheet::cached_unit::CachedUnit;
pub use sheet::cell::{Cell, CellExtra, FormulaSlot, INHERIT_MARKER, NO_FORMULA_MARKER, Origin, TEXT_VALUE_CELL};
pub use sheet::name::{CellName, SectionName};
pub use sheet::order::{CellPlace, Cells, first_ten_rank};
pub use sheet::places::{Counted, cell_names, cells_changed, owner_places_after, owner_places_after_where, places_as_new};
pub use sheet::raw::{Passthrough, Placed, RawAttrs, RawElement, RawNode, local_name};
pub use sheet::resolve::{
    DefaultSpec, EffectiveRow, INSTANCE_ANSWERED_CALLS, Located, MAX_STYLE_STEPS, MasterStep, Member, PathEntry, Rebind, Resolved, Resolver,
    ResolverStats, RowShape, Source, Warnings, resolve,
};
pub use sheet::root_text;
pub use sheet::shared_vec::{CHUNK, Iter, OutOfRange, SharedVec};
pub use sheet::sheet_ref::{Owner, ShapeRef, SheetRef};
pub use sheet::string_unit::units_are_ours_to_state;
pub use sheet::value::{Reading, Value, ValueKind, round6, round9};
pub use sheet::write::{CellEdit, CellWrite, WriteOrigin, WriteOutcome};
pub use sheet::{
    CellAddr, Links, Lookup, MAX_CELLS_PER_CONTAINER, MAX_NAME_BYTES, MAX_ROWS_PER_SECTION, MAX_SECTIONS_PER_SHEET, ROW_SCAN_LIMIT, Row, RowKey,
    Rows, Section, SectionKey, Sheet, cells_of,
};
pub use splitmix::splitmix64;
pub use test_support::work;
pub use theme_data::{
    BevelEntry, CameraEntry, ColourVariant, EffectEntry, FillEntry, FillProps, FillToRect, FontProps, GlowEntry, GradientEntry, GradientKind,
    LightRigEntry, LineEntry, LineEx, MAX_THEME_ENTRIES, MAX_THEME_MODIFIERS, MAX_THEME_STOPS, ReflectionEntry, Rotation3d, Scene3dEntry,
    ShadowEntry, Shape3dEntry, SketchEntry, StyleLists, StyleVariant, ThemeBase, ThemeColour, ThemeEntries, ThemeStop, VarStyle,
};

// The caps of a document. Each is a project rule, not a number from a spec or a file: gives
// the nesting depth (200) and nothing for pages, masters, styles or shapes, so the others are ours, and the sample-file run confirms them
// against real files. A cap holds at each door a document enters: the reader of a file ([`Document::check_limits`] is its
// check) and the commands (`Document::add_page`, `add_style` and `add_master`). A document built in memory, by a test, may be past one,
// and everything in this crate still reads it without a panic.

/// Most pages a document holds. A page is cheap, but a history of whole-document snapshots keeps a list of them for each step, so the
/// list is bounded. A project rule (see above).
pub const MAX_PAGES: usize = 1_000;

/// Most styles a document holds: 65,536. A project rule (see above): real files hold about twenty each, and 38,092 across the census's
/// 1,937 files.
pub const MAX_STYLES: usize = 65_536;

/// Most masters a document holds: 65,536. A project rule (see above): gives 1,925 parts at the most, and a master is
/// a part.
pub const MAX_MASTERS: usize = 65_536;

/// Most shapes in one page part or master part, nested ones counted: 1,000,000. A project rule (see above).
pub const MAX_SHAPES_PER_PAGE: usize = 1_000_000;

/// Most `ColorEntry` rows in the colour table: 4,096. A project rule (see above): the fixed palette holds 24 colours and a table adds the
/// few a drawing defines. A lookup of an entry is a scan of this many at the most.
pub const MAX_COLOR_ENTRIES: usize = 4_096;

/// Most shapes one command names: 5,000. The window reads at most this many top-level shapes of a page (`edit/scene.rs`, `MAX_ITEMS`), so that what Select All takes
/// is never more than one command does. A project rule (see above): a list of shapes is checked against it before any is looked for.
pub const MAX_SHAPES_NAMED: usize = 5_000;

/// Longest page name the model holds, in characters: what a file may give a page.
pub const MAX_NAME_CHARS: usize = 255;

/// Longest name a command gives a page, in characters: **a page name has at most 31 characters** (the page setup dialog's Page Properties tab). A name a file holds stays as it is,
/// up to [`MAX_NAME_CHARS`]; [`check_given_page_name`] is the rule of the commands that name a page.
pub const MAX_PAGE_NAME_CHARS: usize = 31;

/// What can be wrong with a page, a name, a write or a document.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum DocError {
    #[error("a page name must not be empty")]
    EmptyName,
    #[error("a page name must be at most {max} characters", max = MAX_NAME_CHARS)]
    NameTooLong,
    /// A name a command gave a page that has more than [`MAX_PAGE_NAME_CHARS`] characters.
    #[error("a page name must be at most {max} characters", max = MAX_PAGE_NAME_CHARS)]
    PageNameTooLong,
    #[error("a page name must not contain control characters")]
    ControlCharacter,
    /// A name a command gave a page that is "page" and digits (`page1`): programs that open the drawing rename such a page ([`is_page_and_digits`]).
    #[error("a page name must not be \"page\" and digits (page1, Page2), which programs that open the drawing rename: give the page another name")]
    PageNameReserved,
    /// A name a command gave a page that another page has, compared without regard to case ([`page_name_key`]).
    #[error("another page has this name, and names are compared without regard to case: give the page another name")]
    PageNameTaken,
    #[error("no page has id {0}")]
    NoSuchPage(u32),
    #[error("a document holds at most {max} pages", max = MAX_PAGES)]
    TooManyPages,
    #[error("no page ids are left")]
    IdsExhausted,
    #[error("page id {0} is used by more than one page")]
    DuplicatePageId(u32),
    /// A sheet that is not in the document: a page, master, style or shape that does not exist.
    #[error("there is no such sheet in the document")]
    NoSuchSheet,
    /// A name that is empty or longer than [`MAX_NAME_BYTES`]: the kind of name is given.
    #[error("{0} must not be empty or longer than {max} bytes", max = MAX_NAME_BYTES)]
    BadName(&'static str),
    /// A write that would pass a limit of the model, or a document past one.
    #[error("a document cannot hold more than {max} {what}")]
    Limit { what: &'static str, max: usize },
    /// A write into a row or section that is deleted here (`Del`): it would be lost, since nothing in a deleted row is read.
    /// Write to the row to bring it back first. Our rule: no spec settles it.
    #[error("the {0} is deleted here (Del), so a write into it would be lost; bring it back first")]
    Deleted(&'static str),
    /// An edit other than a cached result under [`WriteOrigin::Evaluation`]: that origin is not stopped by a guard, so only a cached result
    /// (which leaves the formula as it is) may use it. Our rule: no spec settles it.
    #[error("an evaluation writes cached results only: any other edit under that origin would remove a guard")]
    EvaluationEdit,
}

/// What is wrong with a piece of text a person reads or types as a name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum TextProblem {
    #[error("must not be empty")]
    Empty,
    #[error("must be at most {max} characters", max = MAX_NAME_CHARS)]
    TooLong,
    #[error("must not contain control characters")]
    ControlCharacter,
}

impl From<TextProblem> for DocError {
    fn from(problem: TextProblem) -> DocError {
        match problem {
            TextProblem::Empty => DocError::EmptyName,
            TextProblem::TooLong => DocError::NameTooLong,
            TextProblem::ControlCharacter => DocError::ControlCharacter,
        }
    }
}

/// The one rule for text that is shown to people as a name, which page names and the names of undo
/// steps both follow: not empty or blank, at most [`MAX_NAME_CHARS`] characters, no control
/// characters (a newline, a NUL or an escape in a name would reach menus, logs and terminals).
/// Surrounding spaces are allowed and kept.
pub fn check_text(text: &str) -> Result<(), TextProblem> {
    if text.trim().is_empty() {
        return Err(TextProblem::Empty);
    }
    // One past the limit is enough to know the text is too long, however long it is.
    if text.chars().take(MAX_NAME_CHARS + 1).count() > MAX_NAME_CHARS {
        return Err(TextProblem::TooLong);
    }
    if text.chars().any(char::is_control) {
        return Err(TextProblem::ControlCharacter);
    }
    Ok(())
}

/// Checks a page name by [`check_text`]: the rule of the model, which holds the name of any file (at most [`MAX_NAME_CHARS`] characters). [`Document::add_page`],
/// [`Document::rename_page`] and the audit use it, so that an importer can name a page as its file does.
pub fn check_page_name(name: &str) -> Result<(), DocError> {
    check_text(name).map_err(DocError::from)
}

/// Checks the name a command gives a page: the rule of [`check_page_name`], **at most [`MAX_PAGE_NAME_CHARS`] characters**, counted as characters and not bytes, and **not "page" and
/// digits** ([`is_page_and_digits`]). The commands that name a page (`page.add`, `page.rename`, `page.duplicate`) use it before they write, and
/// [`Document::check_free_page_name`] adds that no other page has the name; a reader does not, so a name a file holds stays as it is.
pub fn check_given_page_name(name: &str) -> Result<(), DocError> {
    // One past the limit is enough to know the name is too long, however long it is.
    if name.chars().take(MAX_PAGE_NAME_CHARS + 1).count() > MAX_PAGE_NAME_CHARS {
        return Err(DocError::PageNameTooLong);
    }
    check_page_name(name)?;
    if is_page_and_digits(name) {
        return Err(DocError::PageNameReserved);
    }
    Ok(())
}

#[cfg(any(test, feature = "test-support", kani))]
#[path = "../../../unit-tests/crates/doc/test_support.rs"]
pub mod test_support;

#[cfg(kani)]
#[path = "../../../kani-tests/crates/doc/src/lib/kani_proofs.rs"]
mod kani_proofs;
