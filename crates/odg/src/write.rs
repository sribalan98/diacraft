//! Saving a drawing as an `.odg`: a save that changes only what an edit touched, spliced into the package the drawing was read from.
//!
//! [`write_with`] takes the model and the package it was read from ([`OriginalPackage`]: the file's bytes and the [`ShapeIndex`] that maps each shape
//! to its element), and gives the bytes of the package saved; its doc gives the steps of a save. It writes no file. With no original, `model` makes
//! a package for the drawing and the same splice runs on it.
//!
//! `changes` finds what the model changed and plans the edits, `markup` finds where the elements of a part lie, `elements`, `styling` and
//! `paragraphs` write a shape's element, styles and text, `bookkeeping` the package's own entries, `save` holds the steps, notes and errors, and
//! `splice` makes the edits in the bytes.

mod bookkeeping;
mod changes;
mod check_made;
pub(crate) mod elements;
pub(crate) mod markup;
mod model;
pub(crate) mod paragraphs;
mod save;
pub(crate) mod splice;
pub(crate) mod styling;

pub use self::changes::structure::file_order;
pub use self::elements::geometry::matches_flipped_outline;
pub use self::elements::shapes::rows_are_listed_glue;
pub use self::model::{model_refusal, without_carried_objects};
pub use elements::groups::group_frame_reads_back;
pub use save::save_note::SaveNote;
pub use save::write_error::WriteError;
pub use save::written::Written;
pub use splice::styles::tiles::{PatternTile, TileRepeat};

pub(crate) use self::changes::structure::Structure;
/// The cells of a shape's own style that the writer writes natively: what the reader takes as a group's look from the figure the group draws itself.
pub(crate) use self::elements::shapes::native_style_as;
pub(crate) use self::markup::scan::is_legacy;
pub(crate) use self::model::style_group_of_cells;
pub(crate) use self::splice::styles::backgrounds::{Entries, Paper};
pub(crate) use self::styling::stylemap::is_colour;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_container::Work;
use diacraft_container::xml_scan::{AttrSpan, tag_attributes};
use diacraft_container::zip::Method;
use diacraft_doc::Document;

use self::bookkeeping::manifest::Manifest;
pub(crate) use self::bookkeeping::meta::GENERATOR;
use self::bookkeeping::objects::PartRefs;
use self::changes::compare::{Diff, PageDiff};
use self::markup::scan::{Ask, Fam, HrefAt, PartKind, scan_part, scan_part_asking};
use self::save::check_tier2_phases::{GlueKey, PageIndex};
use self::save::splice_into_phases::{Baseline, compare_and_plan, flat_save, name_parent_styles};
use self::save::splice_into_phases::{open_package, prepare_save, read_baseline, unedited_save};
use self::splice::package::PackageChanges;
use self::splice::package::archive::Changes;
use self::splice::package::media::Retype;
use self::splice::package::parts::{Made, Source};
use crate::index::{Fingerprint, ITEM_BYTES, OriginalPackage, PageShapes, PageSource, ReadCost, ShapeIndex};
use crate::package::{MANIFEST_PATH, Opened};
use crate::read::values::units::LenUnit;
use crate::read::{values, values::names::Ns};
use crate::{Form, LimitKind, OdgError, ReadWork, Variant, read};
use crate::{limits::Limits, write::markup::scan};
use changes::edited_tag::EditedTag;
pub(crate) use changes::page_outputs::PageOutputs;
use check_made::{check_made_kids, check_made_markers, check_made_styles, check_made_texts};
use save::beside::Beside;

/// The cells of a page that a save writes into its layout: native, and so never in DiaCraft's document file.
pub(crate) const PAGE_CELL_NAMES: [&str; 7] = styling::stylemap::PAGE_CELLS;

/// The most connectors a note of a group's frame names (the rest are counted): a group can have a connector glued for each of a million shapes.
pub(crate) const MOST_GLUED_NAMED: usize = 8;

/// The words a refusal over one of the save's limits starts with, also when a check of the bytes made says it ([`WriteError::SelfCheck`]): [`budget`](save::budget) looks for them.
pub(crate) const PAST_A_LIMIT: &str = "the save is past a limit";

/// Bytes of memory a save holds for each shape element beside the models: the nodes of the two walks of the comparison, the entry of the scan,
/// and the diff. Measured at about 150; this is the round figure above it.
const WALK_BYTES: u64 = 256;

/// Items the reader charges for one cell.
const CELL_ITEMS: u64 = 4;

/// Items charged for one row, section, kept attribute or kept node of a model: an allocation of its own, rounded up to whole items.
const NODE_ITEMS: u64 = 2;

/// The most bytes of a package the read-back of the paragraphs reads again.
const MOST_READ_BACK: usize = 16 << 20;

/// What a save may be asked.
#[derive(Clone, Debug, Default)]
pub struct WriteOptions {
    /// The picture of the drawing's first page, a PNG of at most 256 pixels on its long side, which an edited save writes as the thumbnail
    /// (the engine renders it; this crate renders nothing). Without it an edited save keeps the package's own thumbnail, and an
    /// unedited one always does, unless it is a first save ([`WriteOptions::first_save`]). A flat drawing has no thumbnail: the picture is checked and
    /// not written.
    pub thumbnail: Option<Vec<u8>>,
    /// The save is the first of a new drawing, which has no file yet and was made from a package of DiaCraft's own or from a template:
    /// **a package with no thumbnail gains the one passed even when the model is not edited**, with its manifest row and nothing else changed
    /// ([`first`](crate::write::splice::package::first)), and a package that has one keeps it. Only the caller knows that a drawing has not been saved before, so it says so; it is false for a
    /// drawing opened from a file, whose unedited save is the file's own bytes. An edited save, and a flat drawing, are as they are without it.
    pub first_save: bool,
    /// Saving to another format leaves macros out only when the caller says so. An `.odg` save keeps the file's own (ODF) macro project whatever this says; the macro project of another format that
    /// DiaCraft's document file carries is left out when this says so, by the model writer and by a save into a file (the engine says so for a file a model save made with it).
    pub drop_macros: bool,
    /// Likewise for embedded objects: an `.odg` save keeps them.
    pub drop_objects: bool,
    /// The kind of package to write: a drawing (`.odg`) or a drawing template (`.otg`). `None` keeps the kind the original says it is (a template
    /// is saved as a template, a drawing as a drawing). **Asking for a kind always states it**: asking for the other kind
    /// changes the media type in the two places the package states it, `mimetype` and the manifest's root row, and in nothing else of the package
    /// (a template that a new drawing was made from is saved as a drawing with `Some(Variant::Drawing)`); asking for
    /// the kind the package says it is writes `mimetype` as R2 asks (first and stored) when it is not, even for a model that is not edited. A
    /// package that has no root row in its manifest to state another kind in is refused ([`WriteError::MediaType`]), before the file is read.
    pub variant: Option<Variant>,
    /// The form to write: a package (`.odg`, `.otg`) or one flat XML document (`.fodg`). `None` keeps the form the original is in, and a flat
    /// original is saved flat (whatever its file is called). `Some(Form::Flat)` for a package original writes the drawing as a flat document: the package's
    /// parts become the document's children, its pictures inline; `Some(Form::Package)` for a flat original is refused in words.
    pub form: Option<Form>,
    /// **The content of the drawing is as it was when it was read** (the content stamp of the native format): a save from the model alone has no file to
    /// compare with, so the caller says whether the model is the one it read. With `true` the model writer writes the bookkeeping as the file had it: `meta.xml`'s generator
    /// (and, as the model holds them, its dates) and the thumbnail. With `false` (the default) it writes the bookkeeping of an edited save: DiaCraft's generator and the thumbnail
    /// passed. **Only the model writer reads it** (`write_with` with no original): a save into a file judges for itself, by comparing the model with the file's.
    pub content_unchanged: bool,
    /// **The time of this save** (`YYYY-MM-DDThh:mm:ssZ`), which a save into a file writes as `dc:date`, the drawing's modified time, when the model is edited or the save is a Save As
    /// ([`WriteOptions::save_as`]). `None` leaves the date as the file has it, and any other unedited save is the file's bytes. **Only a save into a file
    /// reads it**: the model writer writes the model's dates, which its caller sets.
    pub modified: Option<std::sync::Arc<str>>,
    /// **A Save As**: a save into a file writes `modified` as `dc:date` even when the model is not edited, and nothing else of `meta.xml`. `false` leaves an unedited
    /// save the file's bytes.
    pub save_as: bool,
    /// The caps of the read of the original and of the writer's own.
    pub limits: Limits,
    /// The tiles of the custom fill patterns the drawing's shapes use, drawn by the caller (this crate draws nothing): a fill whose pattern is one of these masters is
    /// written as a bitmap fill of its tile, and one with no tile here keeps its cells in DiaCraft's data alone, as before.
    pub pattern_tiles: Vec<PatternTile>,
    /// **The figure and the words each group draws itself, as the caller resolved them**, by the `ID` of the group's page and the group's
    /// own: a shape whose sheet holds the group's frame, its `DisplayMode`, the style cells it shows (its fill, its line), the `Geometry` sections it has once its master's are merged in, each cell
    /// with the value it works out to for the group, and, for a group that shows words, its text block, its margins and its `Character`, `Paragraph`, `Tabs` and `Field` rows merged with its
    /// master's; and whose text is the words the group shows (its own, or its master's). The writer writes them as one more member of the group, its face ([`elements::groups::Face`]), so that other programs
    /// draw them. A group that has none here is written from its own sheet and text, as the model holds them; one whose figure is its master's alone and has none here is written with no figure,
    /// and its entry carries what it has, as before.
    pub group_figures: GroupFigures,
    /// **The shapes whose text is hidden** (`HideText` worked out to 1 for the shape, by the caller: a shape that holds no cell of its own for it has it from its master, and this crate reads the model's cells as
    /// they are), by the `ID` of the page and of the shape. A hidden text takes no part in drawing, so the markup of such a shape holds no character: other programs
    /// draw nothing of it, as DiaCraft does (a Class's keyword line, which its `User.StereoType` hides, was drawn over its name, and its template parameter box, 0 by 0 and hidden, made LibreOffice
    /// route every connector glued to the classifier round a rectangle metres wide). The text rides in DiaCraft's data (tier 2) and comes back. A shape that holds a `HideText` cell of its own that
    /// is not 0 is judged hidden too, with or without an entry here.
    pub hidden_text: HiddenText,
    /// **The standard glue ids of the groups whose connection rows 0 to 3 are the four side middles in another order than DiaCraft's**, by the `ID` of the page and
    /// of the group: element *r* is the id LibreOffice gives the side row *r* is on (0 top, 1 right, 2 bottom, 3 left), as the caller worked the rows out (a classifier's rows come from its master). A
    /// connector end glued to such a group's row *r* names that id, and the group's entry in DiaCraft's document file says the four, so that a file read again gives the row back. A group with none here
    /// is numbered as every shape is.
    pub group_sides: GroupSides,
    /// **What shapes show of the effect cells that they do not hold themselves** (`shape-effects.md`: a bevel or a 3-D turn from a theme, a master or a style sheet), by the
    /// `ID` of the page and of the shape, worked out by the caller: this crate reads the model's cells as they are. Each is a sheet of the [`crate::EXTRUSION_CELLS`] the shape shows, and of its
    /// `Width` and `Height` for a perspective, as constants. The writer makes the extrusion from this sheet and never puts these cells into the shape or into DiaCraft's data, so the shape keeps
    /// following its theme, its master and its style sheet. A shape with none here shows what it holds.
    pub shown_effects: ShownEffects,
    /// The same of the drawing **as the file was last read or saved**, which a save into the file compares with: a theme that changed changes what a shape shows and none of its cells.
    pub shown_effects_before: ShownEffects,
}

/// What a save cost, in the units each loop walks. Every field only grows; [`WriteWork::default`] is all zeros but the two caps, which a save
/// sets from its [`Limits`] when it starts.
#[derive(Clone, Debug)]
pub struct WriteWork {
    /// The package: the archive's directory, bytes inflated, bytes of the tag scans' events, and the extra-field records walked.
    pub package: Work,
    /// What reading the original again cost: the baseline.
    pub baseline_read: ReadWork,
    /// Bytes of parts scanned for the elements a change reaches.
    pub scan_bytes: u64,
    /// Elements those scans walked.
    pub elements_walked: u64,
    /// Bytes of start tags looked at for their attributes.
    pub attribute_bytes: u64,
    /// Bytes of the parts a save made that were read through for a start tag that names an attribute twice or declares a prefix twice: counted apart from the
    /// scans, and held to [`Limits::max_write_bytes`] on their own.
    pub checked_name_bytes: u64,
    /// Bytes copied: of the parts the splice wrote between its edits, and of the entries copied or replaced.
    pub bytes_copied: u64,
    /// Bytes of text the edits wrote.
    pub bytes_written: u64,
    /// Bytes the save held to write the annotations of the comments, as it charged them before it made any: never fewer than the annotations come to.
    pub comment_bytes_held: u64,
    /// Edits made to parts.
    pub edits: u64,
    /// Attributes written, added or taken out.
    pub attributes_written: u64,
    /// Shapes compared with the baseline's.
    pub shapes_compared: u64,
    /// Cells compared with the baseline's.
    pub cells_compared: u64,
    /// Items the tier 2 that styles carry cost the save, over all of it: a decode of a style takes the items its attributes stand for, and each shape whose edit
    /// uses what a style carries is charged what that decode took. Charged against [`Limits::max_items`], the budget one read of the drawing has, so
    /// that the decodes of a save with many styles share one budget and do not each have a whole one.
    pub tier2_items: u64,
    /// Decodes of the tier 2 that a style carries that the save made: a style that many shapes name is decoded once, and the shapes that name it take a copy.
    pub tier2_decodes: u64,
    /// Steps along the chain of namespace declarations a prefix was looked up in.
    pub scope_steps: u64,
    /// Shapes and elements the plan of `draw:z-index` and of the order walked.
    pub order_steps: u64,
    /// What a retext did with zero-width elements and fields: the bytes of a paragraph it took out that it looked at for a tag, the elements it listed, carried
    /// over to where the new text has them, and put in, and the characters its block comparisons walked.
    pub zero_steps: u64,
    /// Looks in the sets and maps of names the manifest's rows are chosen by: each entry of the package is looked up in the rows the manifest
    /// has, the entries a save drops, and the names already queued, once each.
    pub manifest_probes: u64,
    /// The comparisons of names those looks made: the units they walked, which is about one a look for a set that is looked up and a pass over
    /// the set for each look for one that is searched (the calls are not the cost).
    pub manifest_compares: u64,
    /// The entries of the model compared to tell whether the image a frame keeps behind its picture is the PNG replacement of one: one for
    /// each look, since the entry its link names is found in the index of the names the save holds and not by a walk of the entries.
    pub replacement_compares: u64,
    /// Looks in the prefixes in force on `meta.xml`'s elements, and among those that name the meta namespace when the generator's prefix is chosen.
    pub meta_probes: u64,
    /// The comparisons of prefixes those looks made.
    pub meta_compares: u64,
    /// What the save estimated it would hold at its peak, in bytes, before it read the file again and again once the read's cost was known (the
    /// larger): the figure the gate compares with [`Limits::max_write_memory`].
    pub estimated_memory: u64,
    /// The work of drawing the markers of the line ends a save wrote or checked: the pairs of edges tried when pieces of a mark are united, and the edges walked
    /// by each winding count that tells which part of an edge is the union's (`marker_art.rs`). A marker is drawn once to write it and once to check it.
    pub marker_art_steps: u64,
    /// The pages a save found, matched, moved, planned and wrote: each page of the model and of the index once for the matching, and each page the save adds, takes
    /// away or moves for its own work. Charged to [`Limits::max_write_steps`] with the other steps.
    pub page_steps: u64,
    /// The names of master pages looked at and the numbers tried when a copy of a master page is named: the units that choice walks (it was a walk
    /// from `_2` for each split; it is the names in use once and a cursor that only moves on).
    pub master_name_tries: u64,
    /// What the walk of the caller's model counted: shapes, cells and text parts, each once ([`crate::figures`]).
    pub model_walk_steps: u64,
    /// The shapes of the caller's model, members included (the same walk): what a read of the file made charges the walk that maps the links to the style sheets.
    pub model_shapes: u64,
    /// Bytes the caller's model has grown by since the read that made it, by that walk against the read's: charged to the memory a save holds
    /// before the file is read again.
    pub grown_bytes: u64,
    /// Bytes of start tags the check of the bytes made looked at: those the save wrote attributes on.
    pub checked_tag_bytes: u64,
    /// Attributes those tags hold, each looked at once.
    pub checked_attributes: u64,
    /// Paragraphs the save wrote that the check of the bytes made read back, and shapes whose geometry element it read back.
    pub checked_paragraphs: u64,
    pub checked_outlines: u64,
    /// Paragraphs the save put in whose paragraph style the check of the bytes made looked for (each is one of `checked_paragraphs` too).
    pub checked_inserted: u64,
    /// Members of new groups the save gathered into their groups' elements: each is looked at once to be listed under its group and once in each of the two passes that
    /// assemble the elements, so a save of `m` members counts `3m` (review: a scan of every new shape for each new group was quadratic).
    pub group_members: u64,
    /// New shapes the pass that finds what each new group's members take up looked at: one each, from the last to the first, whatever the groups hold, so a
    /// save of `n` new shapes of which any is a member of a group counts `n`, and one with no member of a group counts none.
    pub group_boxes: u64,
    /// Paragraphs the check of the bytes made read again for the zero-width elements put in them.
    pub checked_zero: u64,
    /// Bytes of a paragraph's content the retext tokenized (the paragraph it edits, and a neighbour it takes the styles of its runs from, each once: charged to
    /// [`WriteWork::scan_bytes`] too, before the tokens are made).
    pub tokenized_bytes: u64,
    /// Bytes of the package the check of the bytes made read again through the reader, to count the paragraphs of the shapes that had one put in, taken out or
    /// made a list's (charged to [`WriteWork::scan_bytes`] too).
    pub read_back_bytes: u64,
    /// The memory a save may hold (`Limits::max_write_memory`), and what is left of it after the estimate the gate made before the read: the lists a retext makes
    /// of the paragraphs of the two texts and of its plan are charged against it, before they are made ([`paragraphs::text::text_edit`]).
    pub memory_cap: u64,
    pub memory_room: u64,
    /// The most steps ([`WriteWork::steps_used`]) and bytes of start tags the save may take, as its limits say ([`Limits::max_write_steps`],
    /// [`Limits::max_write_bytes`]): the loops that walk a chain of namespace declarations or a start tag hold them from inside, as they walk.
    pub step_cap: u64,
    pub byte_cap: u64,
    /// What the file's own markup gives each style sheet of the baseline (the name it holds it by, and the sheet before the document file was put over it): what the
    /// writer names a style by and judges a change of a style sheet against (`newstyles.rs`). Empty for a model no read made.
    pub(crate) file_styles: Vec<crate::ext::docfile::NativeStyle>,
    /// The `Layer` section each page of the file reads from the file's own markup (the layer set of the page, else the document's), before DiaCraft's document file puts
    /// its rows over it, by the page's place in the file; and the section a page the save adds reads (the document's set). A new shape's `draw:layer` is resolved by the
    /// reader against these and not against the model's rows ([`layers`](elements::layers)).
    pub(crate) file_layers: Vec<Option<std::sync::Arc<diacraft_doc::Section>>>,
    pub(crate) new_page_layers: Option<std::sync::Arc<diacraft_doc::Section>>,
    /// What the trees the reader reads may still grow by: the lesser of [`Limits::max_read_xml_nodes`] and `container.xml.max_nodes` (what the reader caps a tree at) less what the read of the file counted ([`ReadCost::tree_nodes`], which
    /// is at least the items of either tree). What a save adds to a part that is more than a few items (a style copied whole) is charged against it
    /// before it is made, so that a save never writes a file the reader refuses ([`WriteWork::charge_tree_items`]).
    pub(crate) tree_room: u64,
    /// The items (elements, attributes, texts) the styles this save copied add to their part, net of those given back when a copy turned out to change nothing.
    pub copied_items: u64,
    /// The bytes of the styles this save copied, and of the keys it holds to find them again: each is charged to [`WriteWork::bytes_copied`] too, before the copy is put in.
    pub style_copy_bytes: u64,
    pub style_key_bytes: u64,
    /// The most bytes of memory a save held at once for the trees of DiaCraft's document file, each taken from the room of [`WriteWork::memory_room`] **before** the tree was
    /// made, from the figures of the models: the masters' trees, and the sheets of the entries.
    pub docfile_held: u64,
    /// The trees of masters the save made for the document file. A save refused for its memory before the first tree is made counts none.
    pub docfile_trees: u64,
    /// The items (elements, attributes and text nodes) of the tree of the document file the save wrote, which the memory held for it is never below.
    pub docfile_items: u64,
    /// The model writer asks the splice to leave `meta.xml`'s generator as the package it made holds it, because the content is as it was read (`WriteOptions::content_unchanged`):
    /// an edited save writes DiaCraft's generator otherwise. Set and cleared by the model writer; false for every save into a file.
    pub(crate) keep_meta: bool,
    /// The save is the model writer's (`write_with` with no original): every shape is new, and a new shape **writes the markup of the file it was read from** that it keeps in its `odf`
    /// slot. Set and cleared by the model writer; false for every save into a file, which says what a new shape held that it did not write instead.
    pub(crate) model_path: bool,
    /// The automatic paragraph and text styles the model writer wrote **under the names the file's paragraphs and runs gave them**: `(is a text style, name)`. The styles of the
    /// file the model holds that are not among them are still unwritten, and the note says so.
    pub(crate) text_names_written: std::collections::HashSet<(bool, String)>,
    /// The fingerprint of the formatting of the text the model writer's first pass wrote for each new shape that carries its text in DiaCraft's data, as a read of the file that pass made gives
    /// it, by the page's place in the model and the shape's `ID`: the second pass stamps `diacraft:fp-format` with them. Empty in the first pass.
    pub(crate) formats: std::collections::HashMap<(usize, u32), crate::ext::fingerprint::Fp>,
    /// How many new shapes carried their text in DiaCraft's data: the model writer makes its second pass only when there are some.
    pub(crate) carried_texts: u64,
    /// A save into a file wrote the words of a shape whose text's formatting rides in DiaCraft's data and had no fingerprint of the markup written: [`write_counted`] reads what it made and saves once more.
    pub(crate) words_unstamped: bool,
    /// A grouped member carries a formula for a native position, or the input already marks one.
    pub(crate) member_positions: bool,
    pub(crate) member_group_edits: HashSet<(usize, u32)>,
    /// The shapes of the file that this write is asked to give their `ID`s, by the page's place in the model and the shape's `ID`: those a first writing showed that the file made reads
    /// under another number than the model's, though something names them. Empty in the first writing.
    pub(crate) stamps: splice::shapes::named::Wanted,
    /// The pages (by place in the model) whose shapes this write puts, takes away or moves the places of: the reader numbers a shape by its place, so what names a shape on such a page may name another.
    pub(crate) moved_pages: std::collections::BTreeSet<usize>,
    /// The groups that this write puts an `ID` on in DiaCraft's document file (item 5), by the page's `ID` and the group's: what the file lacks of them is written even when the
    /// entries of the model and the file's are the same.
    pub(crate) stamped_groups: HashSet<(u32, u32)>,
    /// The form of each style sheet the model writer writes in ODF 1.4's form where the drawing holds an earlier version's, by its place (`ext::odf14::prepare`): worked out
    /// once a save, before anything is written, and read by the step that writes the styles and by the document file's. Empty for a save into a file.
    pub(crate) odf14: std::sync::Arc<Vec<Option<std::sync::Arc<crate::ext::odf14::Form14>>>>,
    /// **The model writer wrote some of the drawing in the form ODF 1.4 takes where the drawing held an earlier version's**: a style's property 1.4 has no place for, a list style with
    /// no name, a negative label width, a font size of 0, and a weight, a slant or a variant 1.4 lists no value for, and the `text:enable-numbering` of a style kept whole.
    /// DiaCraft's data carries the source's form, so a DiaCraft read gives it back; the engine's card says it in the group of what is written as values the file format holds.
    pub forms_1_4: bool,
    /// How many new shapes and groups carried VSDX data on their own style or in an item of the document file (the note says it).
    pub(crate) carried_shapes: u64,
    /// The caller chose to leave out the macro projects of the other formats (`WriteOptions::drop_macros`), which the document file's writer asks.
    pub(crate) drop_macros: bool,
    /// The entries of DiaCraft's own that the document file's items name, for the save to put in the package.
    pub(crate) carried: Vec<crate::ext::items::Blob>,
    /// The classes of data the save carried, for the note: see `ext::items::Built::classes`.
    pub(crate) carried_classes: Vec<&'static str>,
    pub(crate) carried_macros: bool,
    pub(crate) carried_objects: bool,
    /// The parts of a macro project the caller chose to leave out.
    pub(crate) macros_dropped: Vec<String>,
    /// What the model writer made of the whole model's data before it handed the splice a model with that data taken out (the document file's items and the entries they name): the document file's writer
    /// takes it from here, since the model it is given no longer holds it.
    pub(crate) built: Option<Arc<crate::ext::items::Built>>,
    /// The automatic graphic styles whose kept attributes (the ones no cell reads) the model writer wrote with the style, by name: the rest of the model's kept styles of that
    /// family are still unwritten, and the note says so.
    pub(crate) graphic_remainders_written: std::collections::HashSet<String>,
    /// The largest number among the ids of the form `id` and digits that the shapes of the model hold (the model writer writes the ids a shape was read with, and a new target
    /// is given one above them): found once for a save, at the first page that has a new shape.
    pub(crate) held_id_max: Option<u64>,
    /// The figures groups draw themselves, as the caller resolved them ([`WriteOptions::group_figures`]).
    pub(crate) figures: GroupFigures,
    /// The shapes whose text is hidden ([`WriteOptions::hidden_text`]).
    pub(crate) hidden_text: HiddenText,
    /// The standard glue ids of the groups' rows ([`WriteOptions::group_sides`]).
    pub(crate) sides: GroupSides,
    /// What shapes show of the effect cells now ([`WriteOptions::shown_effects`]).
    pub(crate) shown: ShownEffects,
    /// And as the file was last read or saved ([`WriteOptions::shown_effects_before`]).
    pub(crate) shown_before: ShownEffects,
    /// The shapes whose polyline outlines are past what a read of the file takes (`save::budget::over_budget`), by page place and `ID`.
    pub(crate) outline_over: Arc<HashSet<(usize, u32)>>,
    /// How many of them the save wrote as rectangles, for the one note that says so.
    pub(crate) outline_rectangles: usize,
    /// The writes made with every polyline outline a rectangle to measure a drawing whose outlines may not fit a read: none for an ordinary drawing.
    pub outline_trials: u64,
    /// The reads of such a file.
    pub outline_reads: u64,
    /// The reads of a first file a save made for the formatting of its words ([`model::formats_of`]), started: a read refused before it inflates anything is not counted.
    pub format_reads: u64,
    /// The reads of a file a save made for the positions of its group members ([`member_places`](crate::write::splice::shapes::member_places)), started.
    pub member_reads: u64,
    /// The bytes those two reads inflated out of the files they read, whether they read them or refused them.
    pub reread_inflated: u64,
    /// The rectangles a first pass over the same drawing chose, for the next one to take with no measure.
    pub(crate) outline_known: Option<Arc<HashSet<(usize, u32)>>>,
    /// The deleted-member markers taken out of the drawing the save was given (`delmarkers`): what DiaCraft's data of this save holds of them.
    pub(crate) del_markers: Arc<crate::delmarkers::Markers>,
    /// The markers of the file read again: what its data holds of them now.
    pub(crate) base_del_markers: Arc<crate::delmarkers::Markers>,
}

/// What the splice of one part gave: the part itself is not in it (it is moved to the package's changes, never copied).
struct PartOut {
    /// Each page changed: its place in the document and its new index.
    applied: Vec<(usize, PageShapes)>,
    hrefs: Vec<HrefAt>,
    /// Which elements are gone, by the page's place in the part's scan.
    gone: HashMap<u32, Vec<bool>>,
    /// The attributes written, placed in the part made.
    edited: Vec<EditedTag>,
    /// The styles the save made in the part, which the check of the bytes made looks for by name.
    styles: Vec<styling::styles::Written>,
    /// The master pages a copy was put after, by their order among the part's (`styles.xml`): the master pages after them are one further on.
    masters_inserted: Vec<usize>,
    /// The master pages taken out because no page names them after the save, by their order among the part's: those after them are one back.
    masters_removed: Vec<usize>,
    /// The paragraphs the save rewrote: the page's place in the part, the element's ordinal after the save, and the paragraphs with the text each reads as.
    texts: Vec<PagedParas>,
    /// The paragraphs the save put in, among those: the paragraph style written for each, which the paragraph must name in the part made.
    inserted: Vec<PagedStyles>,
    /// The zero-width elements and fields put in paragraphs: what each paragraph written, kept or edited in place that took one must hold, by the page's
    /// place in the part and the element's ordinal after the save.
    zero: Vec<PagedZero>,
    /// The attributes written on the geometry elements of custom shapes: the page's place in the part, the element's ordinal after the save, and which.
    kid_edits: Vec<PagedAttrs>,
    /// The line ends whose markers the styles of this part name (`content.xml`), which `styles.xml` holds the elements of; and, in `styles.xml`, the
    /// markers the save wrote there, which the check of the bytes made looks for.
    markers: std::collections::BTreeSet<splice::styles::markers::Def>,
    /// In `styles.xml`, the markers among them that this save put there (the others the file held): the check of the bytes made looks at the form of these.
    markers_written: std::collections::BTreeSet<splice::styles::markers::Def>,
    /// In `styles.xml`, the markers of DiaCraft's name that this save took out because no style names them after it: the check of the bytes made
    /// looks that they are gone. In `content.xml`, the markers its styles named before the save, when it looked (the splice of `styles.xml` is asked about those no
    /// style names after it).
    markers_removed: std::collections::BTreeSet<splice::styles::markers::Def>,
    marker_refs: std::collections::BTreeSet<splice::styles::markers::Def>,
    /// The `style:font-face` declarations the save added to the part: the name and the family of each.
    faces: Vec<(String, String)>,
    /// A paragraph was put in, taken out or made a list's in the part: the reader is asked how many paragraphs each shape it changed has.
    restructured: bool,
    /// The shapes written with tier 2: the page's place in the document, the element's ordinal after the save and what the shape carries. The file made is
    /// read again and what each carries is compared with it.
    tier2: Vec<(usize, u32, Arc<crate::ext::payload::Tier2>)>,
    /// The shapes whose text was edited: the page's place in the document, the element's ordinal after the save, and how many paragraphs the model has.
    read_back: Vec<ReadBack>,
    /// The ends of connectors of the file that the save glued or took off their shapes: the file made is read again and each is held to the glue the model has.
    glued: Vec<GluedBack>,
}

/// A shape whose text was edited, as the read of the file made is asked about it.
#[derive(Clone, Debug)]
pub(crate) struct ReadBack {
    page_at: usize,
    ordinal: u32,
    paragraphs: usize,
    /// The paragraphs written, by their place in the text, with the characters each reads as.
    written: Vec<(usize, String)>,
}

/// What an edited save is made from besides the package: the model, what it changed, the options, the office version of the file and the cost of
/// the read the next save counts from.
struct Saving<'a> {
    doc: &'a Document,
    diff: &'a Diff,
    options: &'a WriteOptions,
    version: Option<&'a str>,
    cost: ReadCost,
    /// What the save writes of the package's kind, when a kind was asked for ([`splice::package::media::wanted`]).
    retype: Option<Retype>,
    /// The notes for the shapes the read found to be copies.
    copies: Vec<SaveNote>,
}

/// An end of a connector of the file that the save glued, or took off its shape, as the file made is to read it: the page's place in the document, the connector's
/// ordinal after the save, which end, and what it is glued to after the save (the shape's ordinal and the part, as `ToPart` says it), or `None` for an end the file must read free.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct GluedBack {
    page_at: usize,
    connector: u32,
    start: bool,
    to: Option<(u32, u32)>,
}

/// What a part's splice is told besides its pages: the page edits (which master pages and layouts they go into), and the names of the automatic
/// styles an earlier part of this save made, which no new name of this part may be.
struct PartCtx<'c> {
    plans: &'c splice::styles::pages::PagesPlan,
    /// What the model did to the pages of the drawing, and the pages it added, which the splice of `content.xml` writes.
    structure: &'c changes::structure::Structure,
    added: &'c [&'c PageDiff],
    doc: &'c Document,
    taken: &'c [(Fam, String)],
    /// The markers the styles the save made in `content.xml` name: `styles.xml` gets the elements.
    markers: &'c std::collections::BTreeSet<splice::styles::markers::Def>,
    /// The markers of DiaCraft's name that the styles of `content.xml` named before the save and name no longer: `styles.xml` takes them out, those that none of
    /// its own styles names.
    orphans: &'c std::collections::BTreeSet<splice::styles::markers::Def>,
    /// The style sheets the save adds and takes out (`styles.xml` gets them as common styles, or loses them) and the names the file holds each by, which the parent of a
    /// shape's automatic style is written with (`newstyles.rs`).
    styles: &'c splice::styles::newstyles::Plan,
    /// The layers the save adds to the document's layer set of `styles.xml`.
    layers: &'c [elements::layers::NewLayer],
    /// The layers of that set whose flags the model changed, with their new flags.
    layer_flags: &'c [elements::layers::NewLayer],
}

/// The arguments of one part's splice, gathered as its context.
struct PartSplice<'a, 's, 'o, 'p> {
    source: &'a mut Source<'s, 'o>,
    name: &'a str,
    kind: PartKind,
    pages: &'a [&'a PageDiff],
    held: &'a ShapeIndex,
    part_ctx: &'a PartCtx<'p>,
    pictures: Option<&'a mut elements::picture::PictureBook>,
    limits: &'a Limits,
    work: &'a mut WriteWork,
    notes: &'a mut Vec<SaveNote>,
}

/// The figures and words groups draw themselves, by the `ID` of the page and of the group ([`WriteOptions::group_figures`]).
pub type GroupFigures = Arc<HashMap<(u32, u32), Arc<diacraft_doc::Shape>>>;

/// The shapes whose text is hidden, by the `ID` of the page and of the shape ([`WriteOptions::hidden_text`]).
pub type HiddenText = Arc<HashSet<(u32, u32)>>;

/// What shapes show of the effect cells, by the `ID` of the page and of the shape ([`WriteOptions::shown_effects`]).
pub type ShownEffects = Arc<HashMap<(u32, u32), Arc<diacraft_doc::Sheet>>>;

/// The standard glue ids of the four first rows of a group, by the `ID` of the page and of the group ([`WriteOptions::group_sides`]).
pub type GroupSides = Arc<HashMap<(u32, u32), [u32; 4]>>;

/// The references of a part, and which elements of each of its pages are gone.
type Scanned = (Vec<HrefAt>, HashMap<u32, Vec<bool>>);

/// What the file made says of the glue of one page: the `ID` each element ordinal reads as, and the page's glue by the connector's `ID` and the end (the begin first): the shape's
/// `ID` and the part.
type PageGlue = (HashMap<u32, u32>, HashMap<(u32, bool), (u32, u32)>);

/// The paragraphs written on a shape: the page's place in the part, the element's ordinal after the save, and each paragraph with the text it reads as.
pub(crate) type PagedParas = (usize, u32, Vec<(usize, String)>);

/// The paragraph style written for each paragraph a retext put in (by its number in the text), of the shape of a part's page that its ordinal names.
pub(crate) type PagedStyles = (usize, u32, StyleNames);

/// What a retext expects of the zero-width elements of the paragraphs of the shape of a part's page that its ordinal names.
pub(crate) type PagedZero = (usize, u32, Vec<paragraphs::zero::Expect>);

/// The paragraph style written for each paragraph a retext put in, by the paragraph's number in the model's text.
pub(crate) type StyleNames = Vec<(usize, Option<String>)>;

/// The attributes written on a shape's geometry element: the page's place in the part, the element's ordinal after the save, and which.
type PagedAttrs = (usize, u32, Vec<(Ns, &'static str)>);

/// What [`other_names`] gives: the automatic styles of the other part (a family and a name each), and the names of its common styles.
type OtherNames = (Vec<(Fam, String)>, Vec<String>);

impl WriteWork {
    /// The steps of every loop charged to [`Limits::max_write_steps`]: shapes and cells compared, steps along a chain of declarations, and the pages a save works on.
    pub fn steps_used(&self) -> u64 {
        self.shapes_compared.saturating_add(self.cells_compared).saturating_add(self.scope_steps).saturating_add(self.page_steps)
    }

    /// Takes from `attempt`, a write that started from a copy of this work, what it used of what the caps bound, so that the caps hold over all the writes of one save. What says how the
    /// output was made stays as it was.
    pub(crate) fn carry_consumed(&mut self, attempt: &WriteWork) {
        self.package = attempt.package;
        self.scan_bytes = attempt.scan_bytes;
        self.attribute_bytes = attempt.attribute_bytes;
        self.checked_name_bytes = attempt.checked_name_bytes;
        self.bytes_copied = attempt.bytes_copied;
        self.shapes_compared = attempt.shapes_compared;
        self.cells_compared = attempt.cells_compared;
        self.scope_steps = attempt.scope_steps;
        self.page_steps = attempt.page_steps;
        self.attributes_written = attempt.attributes_written;
        self.tier2_items = attempt.tier2_items;
        self.outline_trials = attempt.outline_trials;
        self.outline_reads = attempt.outline_reads;
        self.format_reads = attempt.format_reads;
        self.member_reads = attempt.member_reads;
        self.reread_inflated = attempt.reread_inflated;
    }

    /// One step along a chain of namespace declarations, charged before it is taken: `false` when it is past the step cap, and the walk stops
    /// (its answer is then no answer: [`WriteWork::check_steps`] refuses the save at the next write, and at the end of each part).
    pub(crate) fn step(&mut self) -> bool {
        self.scope_steps = self.scope_steps.saturating_add(1);
        self.steps_used() <= self.step_cap
    }

    /// `Err` once the steps taken are past the cap: a loop that stopped at the cap said nothing, and the save is refused.
    pub(crate) fn check_steps(&self) -> Result<(), WriteError> {
        if self.steps_used() > self.step_cap {
            return Err(WriteError::Limit {
                what: "steps of looking namespace prefixes up and of comparing the drawing with the file",
                max: self.step_cap,
            });
        }
        Ok(())
    }

    /// Charges `bytes` of start tags looked at for their attributes, before they are: refused past the byte cap.
    pub(crate) fn charge_attribute_bytes(&mut self, bytes: usize) -> Result<(), WriteError> {
        let next = self.attribute_bytes.saturating_add(bytes as u64);
        if next > self.byte_cap {
            return Err(WriteError::Limit { what: "bytes of start tags looked at", max: self.byte_cap });
        }
        self.attribute_bytes = next;
        Ok(())
    }

    /// Charges `bytes` of a part scanned, before the scan: refused past [`Limits::max_write_bytes`] over the save.
    pub(crate) fn charge_scan(&mut self, bytes: usize, limits: &Limits) -> Result<(), WriteError> {
        let next = self.scan_bytes.saturating_add(bytes as u64);
        if next > limits.max_write_bytes {
            return Err(WriteError::Limit { what: "bytes of parts scanned", max: limits.max_write_bytes });
        }
        self.scan_bytes = next;
        Ok(())
    }

    /// Charges `bytes` of a paragraph's content about to be tokenized: counted apart, and against the bytes a save may scan.
    pub(crate) fn charge_tokens(&mut self, bytes: usize, limits: &Limits) -> Result<(), WriteError> {
        self.charge_scan(bytes, limits)?;
        self.tokenized_bytes = self.tokenized_bytes.saturating_add(bytes as u64);
        Ok(())
    }

    /// Takes `bytes` of the memory a save may hold for a time (a paragraph's tokens, while it is planned): refused as a limit, in the words `what`, when there is not
    /// that much of it left, and given back by [`WriteWork::release`] when what holds it is done. What is kept for good is charged from `memory_room` and never given
    /// back.
    pub(crate) fn hold(&mut self, bytes: u64, what: &'static str) -> Result<(), WriteError> {
        self.memory_room = self.memory_room.checked_sub(bytes).ok_or(WriteError::Limit { what, max: self.memory_cap })?;
        Ok(())
    }

    /// Gives back the `bytes` that [`WriteWork::hold`] took.
    pub(crate) fn release(&mut self, bytes: u64) {
        self.memory_room = self.memory_room.saturating_add(bytes);
    }

    /// Charges `bytes` copied, before the copy.
    pub(crate) fn charge_copy(&mut self, bytes: usize, limits: &Limits) -> Result<(), WriteError> {
        let next = self.bytes_copied.saturating_add(bytes as u64);
        if next > limits.max_write_bytes {
            return Err(WriteError::Limit { what: "bytes copied", max: limits.max_write_bytes });
        }
        self.bytes_copied = next;
        Ok(())
    }

    /// What the save has left of the budget of items its decodes of tier 2 share ([`Limits::max_items`]).
    pub(crate) fn tier2_room(&self, limits: &Limits) -> u64 {
        (limits.max_items as u64).saturating_sub(self.tier2_items)
    }

    /// Charges `items` that a use of the tier 2 a style carries takes: refused past [`Limits::max_items`] over the save.
    pub(crate) fn charge_tier2(&mut self, items: u64, limits: &Limits) -> Result<(), WriteError> {
        let next = self.tier2_items.saturating_add(items);
        if next > limits.max_items as u64 {
            return Err(WriteError::Limit { what: "items of the tier 2 the styles of the drawing carry", max: limits.max_items as u64 });
        }
        self.tier2_items = next;
        Ok(())
    }

    /// Charges `n` steps of a loop over what a shape's edit carries, before the loop: refused past the steps a save may take.
    pub(crate) fn charge_steps(&mut self, n: usize) -> Result<(), WriteError> {
        self.cells_compared = self.cells_compared.saturating_add(n as u64);
        self.check_steps()
    }

    /// The most items the reader reads in one tree: the lesser of [`Limits::max_read_xml_nodes`] and `container.xml.max_nodes`, as `read` and the flat reader set the
    /// limit of the trees they parse.
    fn tree_cap(limits: &Limits) -> u64 {
        limits.max_read_xml_nodes.min(limits.container.xml.max_nodes) as u64
    }

    /// Sets what a tree may still grow by from the cost the read of the file had (see [`WriteWork::tree_room`]).
    pub(crate) fn set_tree_room(&mut self, cost: &crate::index::ReadCost, limits: &Limits) {
        self.tree_room = Self::tree_cap(limits).saturating_sub(cost.tree_nodes);
    }

    /// Charges `items` that a style copied whole adds to a part, before it is made: refused when the part would hold more than the reader reads.
    pub(crate) fn charge_tree_items(&mut self, items: u64, limits: &Limits) -> Result<(), WriteError> {
        match self.tree_room.checked_sub(items) {
            Some(room) => {
                self.tree_room = room;
                self.copied_items = self.copied_items.saturating_add(items);
                Ok(())
            }
            None => Err(WriteError::Limit {
                what: "items in a part, counting the styles this save copies for the runs and paragraphs whose formatting changed (the most DiaCraft reads in one part)",
                max: Self::tree_cap(limits),
            }),
        }
    }

    /// Charges the bytes of a style copied whole, before the copy is put in ([`WriteWork::style_copy_bytes`]).
    pub(crate) fn charge_style_copy(&mut self, bytes: usize, limits: &Limits) -> Result<(), WriteError> {
        self.charge_copy(bytes, limits)?;
        self.style_copy_bytes = self.style_copy_bytes.saturating_add(bytes as u64);
        Ok(())
    }

    /// Charges the bytes of the key a style made is found again by, before it is kept ([`WriteWork::style_key_bytes`]).
    pub(crate) fn charge_style_key(&mut self, bytes: usize, limits: &Limits) -> Result<(), WriteError> {
        self.charge_copy(bytes, limits)?;
        self.style_key_bytes = self.style_key_bytes.saturating_add(bytes as u64);
        Ok(())
    }

    /// Gives back `items` charged for a copy that was not made.
    pub(crate) fn refund_tree_items(&mut self, items: u64) {
        self.tree_room = self.tree_room.saturating_add(items);
        self.copied_items = self.copied_items.saturating_sub(items);
    }

    /// Takes from what the read found the layers the file's own markup gives each of its pages and a page the save adds (see [`WriteWork::file_layers`]).
    pub(crate) fn take_markup_layers(&mut self, native: &crate::ext::docfile::Native) {
        let key = diacraft_doc::SectionKey::new("Layer", None);
        self.file_layers = native.pages.iter().map(|p| p.sheet.section(&key).cloned()).collect();
        self.new_page_layers.clone_from(&native.new_page_layers);
    }

    /// Charges one attribute written, before it is.
    pub(crate) fn charge_attribute(&mut self, limits: &Limits) -> Result<(), WriteError> {
        self.check_steps()?;
        if self.attributes_written >= limits.max_write_attributes as u64 {
            return Err(WriteError::Limit { what: "attributes written", max: limits.max_write_attributes as u64 });
        }
        self.attributes_written += 1;
        Ok(())
    }

    /// Charges one shape compared, and the steps its cells and the namespace lookups have taken, against [`Limits::max_write_steps`].
    pub(crate) fn charge_compared(&mut self, limits: &Limits) -> Result<(), WriteError> {
        self.shapes_compared = self.shapes_compared.saturating_add(1);
        if self.steps_used() > limits.max_write_steps {
            return Err(WriteError::Limit { what: "steps of comparing the drawing with the file", max: limits.max_write_steps });
        }
        Ok(())
    }
}

impl Default for WriteWork {
    #[expect(clippy::too_many_lines, reason = "value table: one field a line")]
    fn default() -> WriteWork {
        WriteWork {
            package: Work::default(),
            baseline_read: ReadWork::default(),
            scan_bytes: 0,
            elements_walked: 0,
            attribute_bytes: 0,
            checked_name_bytes: 0,
            bytes_copied: 0,
            bytes_written: 0,
            comment_bytes_held: 0,
            edits: 0,
            attributes_written: 0,
            shapes_compared: 0,
            cells_compared: 0,
            tier2_items: 0,
            tier2_decodes: 0,
            scope_steps: 0,
            order_steps: 0,
            zero_steps: 0,
            manifest_probes: 0,
            manifest_compares: 0,
            replacement_compares: 0,
            meta_probes: 0,
            meta_compares: 0,
            checked_tag_bytes: 0,
            checked_attributes: 0,
            checked_paragraphs: 0,
            checked_outlines: 0,
            checked_inserted: 0,
            group_members: 0,
            group_boxes: 0,
            checked_zero: 0,
            tokenized_bytes: 0,
            read_back_bytes: 0,
            memory_cap: u64::MAX,
            memory_room: u64::MAX,
            model_walk_steps: 0,
            model_shapes: 0,
            master_name_tries: 0,
            page_steps: 0,
            grown_bytes: 0,
            estimated_memory: 0,
            marker_art_steps: 0,
            step_cap: crate::limits::MAX_WRITE_STEPS,
            byte_cap: crate::limits::MAX_WRITE_BYTES,
            file_styles: Vec::new(),
            file_layers: Vec::new(),
            new_page_layers: None,
            tree_room: u64::MAX,
            copied_items: 0,
            style_copy_bytes: 0,
            style_key_bytes: 0,
            docfile_held: 0,
            docfile_trees: 0,
            docfile_items: 0,
            keep_meta: false,
            model_path: false,
            text_names_written: std::collections::HashSet::new(),
            formats: std::collections::HashMap::new(),
            carried_texts: 0,
            words_unstamped: false,
            member_positions: false,
            member_group_edits: HashSet::new(),
            stamps: splice::shapes::named::Wanted::new(),
            moved_pages: std::collections::BTreeSet::new(),
            stamped_groups: HashSet::new(),
            odf14: std::sync::Arc::new(Vec::new()),
            forms_1_4: false,
            carried_shapes: 0,
            drop_macros: false,
            carried: Vec::new(),
            carried_classes: Vec::new(),
            carried_macros: false,
            carried_objects: false,
            macros_dropped: Vec::new(),
            built: None,
            graphic_remainders_written: std::collections::HashSet::new(),
            held_id_max: None,
            figures: GroupFigures::default(),
            hidden_text: HiddenText::default(),
            sides: GroupSides::default(),
            shown: ShownEffects::default(),
            shown_before: ShownEffects::default(),
            outline_over: Arc::default(),
            outline_rectangles: 0,
            outline_trials: 0,
            outline_reads: 0,
            format_reads: 0,
            member_reads: 0,
            reread_inflated: 0,
            outline_known: None,
            del_markers: Arc::default(),
            base_del_markers: Arc::default(),
        }
    }
}

/// Whether `shape` holds the element of a callout, a dimension line or a 3-D scene among its held values: a copy writes such a shape as its own element again (the bullet
/// on objects written again), so a save is not refused for one that the file does not hold.
pub fn holds_object_element(shape: &diacraft_doc::Shape) -> bool {
    elements::shapes::holds_object_element(shape)
}

/// Whether the held value `held` is the turn and the flips the reader gave an object (a callout, a dimension line, a 3-D scene): what was read, which a flip given since changes in the copy.
pub fn is_object_pose(held: &diacraft_doc::Held) -> bool {
    held.group == diacraft_doc::HeldGroup::Frame && held.attrs.get("FlipX").is_some()
}

/// Whether the held value `held` is the record of an extrusion whose effect cells `sheet` has changed since the read: the writer writes the extrusion from the cells, and the save check does
/// not ask for what the record says.
pub fn is_stale_extrusion(held: &diacraft_doc::Held, sheet: &diacraft_doc::Sheet) -> bool {
    is_extrusion_record(held) && held.stamp != crate::read::HeldValue::Extrusion.stamp(sheet)
}

/// Whether a save of the model writes the geometry element `shape` holds of its file with other extrusion attributes than it had: the save check then compares the element without them
/// (the effect cells are compared). `shown` and `before` are what the shape shows of the effect cells now and as the file was read ([`WriteOptions::shown_effects`]).
pub fn remakes_extrusion(shape: &diacraft_doc::Shape, shown: Option<&diacraft_doc::Sheet>, before: Option<&diacraft_doc::Sheet>) -> bool {
    splice::shapes::extrude::remakes(shape, shown, before)
}

/// Whether the held value `held` is the record of an extrusion ([`is_stale_extrusion`] asks it of the shape's own cells; a save check asks it of every shape that shows a bevel or a turn it does not
/// hold).
pub fn is_extrusion_record(held: &diacraft_doc::Held) -> bool {
    held.group == diacraft_doc::HeldGroup::Geometry && held.attrs.get(crate::read::EXTRUSION_HELD).is_some()
}

/// Whether the attribute `name` (with ODF's conventional prefix) of a custom shape's geometry element is one the effect cells make.
pub fn is_extrusion_attribute(name: &str) -> bool {
    name.split_once(':').is_some_and(|(prefix, local)| {
        crate::extrusion::made_names().any(|(ns, l)| l == local && prefix == if ns == values::names::Ns::Dr3d { "dr3d" } else { "draw" })
    })
}

/// Whether the held value `held` is a path of an outline `sheet` no longer has (a connector's `svg:d` and `draw:line-skew`, a path's `svg:d`): its stamp is not that of the `Geometry`
/// sections now, so the writer writes the path from the cells, and the save check does not ask for this one.
pub fn is_stale_path(held: &diacraft_doc::Held, sheet: &diacraft_doc::Sheet) -> bool {
    held.group == diacraft_doc::HeldGroup::Geometry
        && (held.attrs.get("svg:d").is_some() || held.attrs.get("draw:line-skew").is_some())
        // A connector's route and a path's data are stamped alike.
        && held.stamp != crate::read::HeldValue::Route.stamp(sheet)
}

/// A connector's `svg:d` moved down the page by `by` hundredths of a millimetre, as a save that changes the page's height moves the path of a connector no edit touched
/// (`splice::shapes::route::shifted`): `None` for a path the writer cannot place, which a save keeps as it is and says so. **Public for the `odg_write` fuzz target only**, which
/// holds a save to it byte for byte; no part of the crate's interface.
#[doc(hidden)]
pub fn shifted_path(path: &str, by: f64) -> Option<String> {
    splice::shapes::route::shifted(path, by)
}

/// Saves `doc`, read from `original`, with `options`: the bytes of the package saved, or why not, with nothing written.
///
/// 1. **The baseline.** The model the original bytes give is read again while the caller's model is alive, so the save is charged first what the two
///    hold together: the cost the read that made the caller's model left on the index ([`crate::ReadCost`]), and beside it (`Beside`) sizes the
///    archive states, the file, its biggest part, the shapes the index holds and the edit's own buffers (an estimate of items alone passed a file of
///    250 shapes with 1 MB of text in an attribute each). A save whose estimate is past [`Limits::max_write_memory`] is refused as
///    [`WriteError::Limit`] before the read, and the read is held to the room left. An index no read made (no cost, other pages than the model's,
///    fewer shapes than it) is refused before a byte is read. Every large buffer (the part inflated, the splice's output, the part deflated, the
///    package, the lists of a scan and of a plan) is made by `try_reserve`: memory that is not had is an error (`write_limit` or `out_of_memory`),
///    never an abort.
/// 2. **The comparison** (`compare`): page by page, shape by shape, matched by the element each came from, so a second save, whose model keeps the
///    first's `ID`s, still finds each shape's element. A change of a family the table owns (`own`) is written; one the writer does not write yet
///    refuses the save as [`WriteError::Unsupported`], with nothing written: a change is never dropped.
/// 3. **An unedited save** copies every entry as it is, except that a Save As writes `dc:date` ([`WriteOptions::save_as`]) and the
///    first save of a new drawing ([`WriteOptions::first_save`]) gives a package that has no thumbnail the one passed, with its manifest row
///    (`first`).
/// 4. **An edited save** scans only the parts a change reaches (`content.xml`, and `styles.xml` for a master page's shapes) for each changed element
///    (`scan`), makes the edits in the bytes in one counted sweep (`frame`, `plan`, `splice`), writes DiaCraft's `meta:generator` and the thumbnail
///    passed (`meta`), takes out the object entries and manifest rows of a deleted frame (`objects`, `manifest`), adds the rows a manifest lacked,
///    and copies every other entry (`archive`). `office:version` is never written, so the file's own is kept.
/// 5. **The new index** numbers the file's elements anew by the reader's rule and maps the model's `ID`s to them; the engine keeps it with the file.
/// 6. **The check**, by a scan of the tags of `content.xml` and `styles.xml` and not a third read (a third model beside the caller's): the package
///    opens, the parts scan, each page holds the shape elements the new index says and each of its ordinals once, and each start tag the save wrote
///    attributes on names no attribute twice and holds each attribute written, read by the reader's own parser for it (`read::readback`). That
///    read-back skips `xmlns` declarations, so each XML part changed or added, and a flat document made (`flat`), is also looked through for a start
///    tag that names an attribute, a declaration included, twice (`unique`): the backstop of the writers, which declare a prefix of their own once
///    (`splice::Splicer::declare`). A package that does not check is an error, and the caller never sees it.
///
/// **The kind of package** (`media`, [`WriteOptions::variant`]): a template is saved as a template and a drawing as a drawing. The other kind changes
/// the media type in `mimetype` and the manifest's root row and nothing else; the package's own kind writes `mimetype` as R2 asks when it is not (an
/// unedited model included, and [`Written::edited`] is then false); a package that cannot state the other kind is refused before the file is read
/// ([`WriteError::MediaType`]).
///
/// What each edit writes is in its module: a restyle (`styles`, `stylemap`, line ends `markers`), a retext (`text`, `runs`), an outline (`geometry`,
/// `outline`), a page's size (`pages`), new shapes and connectors (`shapes`, in the model's order with `draw:z-index` where the page carries it:
/// `plan`), new pictures (`picture`) and pages added, taken out, moved or renamed (`structure`). What it cannot write is a [`WriteError`], with
/// nothing written; what it says is a [`SaveNote`]. Every loop is counted in the units it walks and charged before it runs ([`WriteWork`];
/// [`crate::Limits`]'s `max_write_*`): a cap passed is [`WriteError::Limit`], and the caller's file is untouched.
pub fn write_with(doc: &Document, original: Option<&OriginalPackage<'_>>, options: &WriteOptions) -> Result<Written, WriteError> {
    write_counted(doc, original, options, &mut WriteWork::default())
}

/// [`write_with`], adding what the save cost to `work` whether it saved or was refused.
pub fn write_counted(
    doc: &Document,
    original: Option<&OriginalPackage<'_>>,
    options: &WriteOptions,
    work: &mut WriteWork,
) -> Result<Written, WriteError> {
    // **A deleted-member marker is given no element**: the markers are taken out before anything is made of the drawing, and ride in DiaCraft's data.
    let split = crate::delmarkers::take(doc);
    let (doc, markers) = match &split {
        Some((doc, markers)) => (doc, Arc::new(markers.clone())),
        None => (doc, Arc::default()),
    };
    work.del_markers = markers;
    write_taken(doc, original, options, work)
}

/// [`write_counted`] for a drawing whose markers are taken out ([`WriteWork::del_markers`]): the model writer's splice calls it with the drawing it was given.
fn write_taken(doc: &Document, original: Option<&OriginalPackage<'_>>, options: &WriteOptions, work: &mut WriteWork) -> Result<Written, WriteError> {
    // The tiles of the custom fill patterns, for the style writers of this save (`tiles.rs`).
    let _tiles = splice::styles::tiles::in_force(&options.pattern_tiles);
    // No original: the drawing is written from the model alone (`model`).
    let Some(original) = original else { return model::write(doc, options, work) };
    // The pages in the order a file reads them, the background pages after the others (a drawing of a VSDX or a draw.io file lists them first).
    let ordered = changes::structure::file_order(doc);
    let doc = ordered.as_ref().unwrap_or(doc);
    let before = work.clone();
    work.words_unstamped = false;
    let first = write_stamped(doc, original, options, work);
    // **The words of a shape whose formatting rides in DiaCraft's data are fingerprinted from what was written**: the file made is read as any file is, and the save is made once
    // more with what the read gave. A read that cannot be made (a file past what a save may hold beside the model) leaves the first file, whose rows are taken as they are. The model writer's
    // own splice stamps its new shapes itself.
    if !work.words_unstamped || work.model_path {
        return first;
    }
    let mut made = first?;
    // **The read of the file made, and the second pass, are held to what the save has left** (the security review): the first file is held beside both, the read is given a share of
    // the room of the first pass and the second pass what is left of its memory, steps and bytes. A save past that keeps the first file.
    let held = u64::try_from(made.bytes.len()).unwrap_or(u64::MAX);
    let share = work.memory_room.saturating_sub(held) / 3;
    let Some(formats) = model::formats_of(&made.bytes, doc, &formats_limits(&options.limits, share), work) else {
        made.work = work.clone();
        return Ok(made);
    };
    let second_options = beside_first(options, made.bytes.len());
    let after_first = work.clone();
    // The second pass is of the same drawing: the outlines the first wrote as rectangles are its too, with no second measure.
    let chosen = Arc::clone(&work.outline_over);
    // It starts with what the first took of the caps, so that the two passes share one save's.
    *work = before;
    work.carry_consumed(&after_first);
    work.formats = formats;
    work.outline_known = Some(chosen);
    let second = write_stamped(doc, original, &second_options, work);
    work.formats = std::collections::HashMap::new();
    // Never a refusal: a second pass that cannot be made keeps the first, and what it took stays counted.
    match second {
        Ok(second) => Ok(second),
        Err(_) => {
            let attempt = std::mem::replace(work, after_first);
            work.carry_consumed(&attempt);
            made.work = work.clone();
            Ok(made)
        }
    }
}

/// The options of the second pass of a save that stamps its words: **the first pass's file, of `first` bytes, is held beside it**, so it may hold less memory by twice that (the model
/// writer's second pass too).
fn beside_first(options: &WriteOptions, first: usize) -> WriteOptions {
    let held = (first as u64).saturating_mul(2);
    let limits = Limits { max_write_memory: options.limits.max_write_memory.saturating_sub(held), ..options.limits.clone() };
    WriteOptions { limits, ..options.clone() }
}

/// [`write_within_a_read`], made again while the file it made numbers a shape that something names otherwise than the model does (`splice::shapes::named`). The reader numbers the shapes of a page
/// by their place unless a number is carried, so a shape put, or taken away, before a shape that a formula or a `Connect` row names moves the place: the first writing says which shapes (the file made
/// is read), and the next writes their `ID`s on them. Each writing after the first starts from the state the first did and keeps what the caps counted of those before it. The last gives a number to
/// every shape that something names on the pages that moved, which leaves none to be numbered otherwise; a file past what a read back reads has only that one.
fn write_stamped(doc: &Document, original: &OriginalPackage<'_>, options: &WriteOptions, work: &mut WriteWork) -> Result<Written, WriteError> {
    work.stamps.clear();
    let clean = work.clone();
    let mut made = write_within_a_read(doc, original, options, work)?;
    // The model writer's own splice has every shape new, and gives each its number as it writes it.
    if work.model_path {
        return Ok(made);
    }
    for pass in 1..=splice::shapes::named::MOST_PASSES {
        if work.moved_pages.is_empty() {
            return Ok(made);
        }
        let held = u64::try_from(made.bytes.len()).unwrap_or(u64::MAX);
        let share = work.memory_room.saturating_sub(held) / 3;
        let last = pass == splice::shapes::named::MOST_PASSES;
        let found = splice::shapes::named::misread(&made.bytes, doc, &made.index, (&options.limits, share), work, last)?;
        let more: splice::shapes::named::Wanted = found.wrong.difference(&work.stamps).copied().collect();
        if more.is_empty() {
            return Ok(made);
        }
        let mut stamps = work.stamps.clone();
        stamps.extend(more);
        let chosen = Arc::clone(&work.outline_over);
        let attempt = std::mem::replace(work, clean.clone());
        work.carry_consumed(&attempt);
        work.outline_known = Some(chosen);
        work.stamps = stamps;
        made = write_within_a_read(doc, original, options, work)?;
        if last || !found.told {
            return Ok(made);
        }
    }
    Ok(made)
}

/// What the read of the first file, for the formatting of its words, is held to: `share` bytes of memory for all it holds, the XML it parses among them.
fn formats_limits(limits: &Limits, share: u64) -> Limits {
    Limits {
        max_write_memory: share,
        max_xml_bytes: limits.max_xml_bytes.min(share),
        max_small_part_bytes: limits.max_small_part_bytes.min(share),
        max_manifest_bytes: limits.max_manifest_bytes.min(share),
        max_items: limits.max_items.min(usize::try_from(share / ITEM_BYTES).unwrap_or(usize::MAX)),
        max_media_bytes: limits.max_media_bytes.min(share),
        max_read_xml_nodes: limits.max_read_xml_nodes.min(usize::try_from(share / crate::index::TREE_NODE_BYTES).unwrap_or(usize::MAX)),
        ..limits.clone()
    }
}

/// [`splice_into`] with the polyline outlines a read of the file cannot take written as rectangles ([`budget`](save::budget)). A drawing whose outlines surely fit is written once; when that write is
/// refused all the same, for what a save may take, it is measured. Any other is measured first ([`measured`]). A caller that already measured the drawing (the model writer's second pass) says
/// so in [`WriteWork::outline_known`].
fn write_within_a_read(doc: &Document, original: &OriginalPackage<'_>, options: &WriteOptions, work: &mut WriteWork) -> Result<Written, WriteError> {
    if let Some(over) = work.outline_known.take() {
        work.outline_over = over;
        return splice_into(doc, original, options, work);
    }
    work.outline_over = Arc::default();
    let shapes = save::budget::polylines(doc);
    if shapes.is_empty() {
        return splice_into(doc, original, options, work);
    }
    if save::budget::surely_fits(doc, &shapes, &options.limits) {
        let before = work.clone();
        match splice_into(doc, original, options, work) {
            // The cheap count was short for this drawing (a read takes more items, or the save more memory, than it said): it is measured as any drawing above it is, with what this write used of the
            // caps used.
            Err(e) if save::budget::past_what_a_save_may_take(&e) => {
                let attempt = std::mem::replace(work, before);
                work.carry_consumed(&attempt);
            }
            result => return result,
        }
    }
    measured(doc, original, options, work, &shapes)
}

/// The drawing written first with every polyline outline a rectangle, that file read to learn what the drawing itself takes, and written again with the outlines that fit beside it. A file of
/// rectangles the read cannot take (the drawing alone is past it) is refused as it was before the polylines were written. A second write refused by a limit of the save, or whose file a read refuses,
/// gives the rectangles, and so does a measure that cannot be made. The writes and the read share the caps of one save.
fn measured(
    doc: &Document,
    original: &OriginalPackage<'_>,
    options: &WriteOptions,
    work: &mut WriteWork,
    shapes: &[save::budget::Polyline],
) -> Result<Written, WriteError> {
    let limits = &options.limits;
    let all = save::budget::past(shapes, 0);
    let mut trial = work.clone();
    trial.outline_over = Arc::new(all.clone());
    trial.outline_trials = trial.outline_trials.saturating_add(1);
    let mut rectangles = splice_into(doc, original, options, &mut trial)?;
    let over = match save::budget::items_of_a_read(&rectangles.bytes, limits, &mut trial) {
        Some(items) => save::budget::past_the_room(shapes, limits, items),
        None => all.clone(),
    };
    if over == all {
        *work = trial;
        rectangles.work = work.clone();
        return Ok(rectangles);
    }
    work.carry_consumed(&trial);
    work.outline_over = Arc::new(over);
    // The rectangles stay held beside the second write, in case it is refused.
    let held = save::budget::beside(options, rectangles.bytes.len(), trial.model_shapes);
    match splice_into(doc, original, &held, work) {
        Err(e) if save::budget::past_what_a_save_may_take(&e) => {
            trial.carry_consumed(work);
            *work = trial;
            rectangles.work = work.clone();
            Ok(rectangles)
        }
        result => result,
    }
}

/// The splice of `doc` into the file it was read from: [`write_counted`] with the outlines of [`WriteWork::outline_over`] as rectangles.
fn splice_into(doc: &Document, original: &OriginalPackage<'_>, options: &WriteOptions, work: &mut WriteWork) -> Result<Written, WriteError> {
    prepare_save(doc, options, work)?;
    if let Some(written) = flat_save(doc, original, options, work)? {
        return Ok(written);
    }
    let (mut opened, retype) = open_package(doc, original, options, work)?;
    let Baseline { doc: baseline, report, cost, figures } = read_baseline(doc, original, &opened, options, work)?;
    let mut diff = compare_and_plan(doc, &mut opened, original, &baseline, &report, &options.limits, work)?;
    name_parent_styles(doc, &baseline, &mut diff, work);
    drop(baseline);
    // The shapes read as copies of another (their style carries a DiaCraft id an earlier shape carries): said on every save, edited or not.
    let copies = duplicate_notes(&report.index);
    if !diff.any() {
        return unedited_save(&mut opened, original, options, report.office_version.as_deref(), retype, copies, work);
    }
    let version = report.office_version.clone();
    drop(report);
    // The next save counts from the model this one saved: the cost of the read, with the growth since taken in.
    let mut cost = cost;
    cost.items = cost.items.saturating_add(work.grown_bytes / ITEM_BYTES);
    cost.figures = figures;
    edited(&mut opened, original, Saving { doc, diff: &diff, options, version: version.as_deref(), cost, retype, copies }, work)
}

/// The notes for the shapes of each page that were read as copies: one note a page, with the first shapes named.
fn duplicate_notes(index: &ShapeIndex) -> Vec<SaveNote> {
    /// The most shapes a note names.
    const MOST_NAMED: usize = 20;
    (0..index.pages())
        .filter_map(|at| {
            let page = index.page(at)?;
            let copies = page.copies();
            (!copies.is_empty()).then(|| SaveNote::DuplicateIds {
                page: at,
                shapes: copies.iter().copied().take(MOST_NAMED).collect(),
                count: copies.len(),
            })
        })
        .collect()
}

/// The refusal of a save that would hold more memory than it may.
/// The media type a manifest row of a carried entry has: the part's own, or `application/octet-stream` when it has none or is not a `type/subtype` of token characters (a media type comes from a file and may be
/// anything).
pub(crate) fn media_for_blob(media_type: &str) -> String {
    let token = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric() || b"!#$&^_.+-".contains(&b));
    match media_type.split_once('/') {
        Some((kind, sub)) if token(kind) && token(sub) => media_type.to_owned(),
        _ => "application/octet-stream".to_owned(),
    }
}

/// Whether an entry's name is one of DiaCraft's carried entries, `DiaCraft/blob<n>.<ext>` (`ext::items`): the entries that a document file names by number, and nothing else of the folder (the
/// document file itself, or an entry a later version of DiaCraft put there, which is kept as any unknown entry is).
fn is_carried_entry(name: &str) -> bool {
    name.strip_prefix(crate::ext::items::FOLDER).and_then(|rest| rest.strip_prefix("blob")).is_some_and(|rest| {
        let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
        digits > 0 && rest.get(digits..).is_some_and(|tail| tail.starts_with('.') && !tail.contains('/'))
    })
}

/// **The entries of DiaCraft's own are what the document file names**. `carried` are the entries the document file this save made names, each `blob<n>` by its place
/// among the byte strings the parts hold, and the place of a byte string moves when the parts that ride change (an object whose frame was deleted rides from then on). A save that **writes the document
/// file** writes each entry that the package does not hold with the bytes the file names (an entry of that name that holds other bytes is written anew), and **takes out the carried entries it no
/// longer names**: taken by its name alone, an entry that holds the object's bytes would be named for the VBA project's, and the project would go
/// into the next name, held twice. A save that **takes the document file out** takes out every carried entry, which nothing names. One that **leaves
/// it as the file has it** adds only an entry the package lacks: the file's document file names what its entries hold.
fn carry_entries(
    opened: &mut Opened<'_>,
    carried: &[crate::ext::items::Blob],
    docfile_written: bool,
    changes: &mut Changes,
    rows_new: &mut Vec<(String, String)>,
    rows_gone: &mut HashSet<String>,
    work: &mut WriteWork,
) -> Result<(), WriteError> {
    let docfile_removed = changes.remove.contains(crate::ext::docfile::PATH);
    if docfile_written || docfile_removed {
        let named: HashSet<&str> = carried.iter().map(|blob| blob.name.as_str()).collect();
        let stale: Vec<String> = opened
            .archive
            .entries()
            .iter()
            .filter(|e| !e.folder && is_carried_entry(&e.name) && !named.contains(e.name.as_str()))
            .map(|e| e.name.clone())
            .collect();
        for name in stale {
            changes.remove.insert(name.clone());
            rows_gone.insert(name);
        }
    }
    for blob in carried {
        let at = opened.archive.position(&blob.name);
        if let Some(at) = at {
            // (`holds` reads nothing when the row's size or checksum is another, and otherwise reads the entry through and keeps none of it.)
            if !docfile_written || opened.archive.holds(at, &blob.bytes, &mut work.package).map_err(WriteError::Package)? {
                continue;
            }
            // The entry holds other bytes than the ones named: it is written anew, under its row.
            changes.remove.insert(blob.name.clone());
        } else {
            rows_new.push((blob.name.clone(), media_for_blob(&blob.media_type)));
        }
        let method = if blob.bytes.len() >= crate::ext::items::STORED_FROM { Method::Stored } else { Method::Deflated };
        changes.pictures.push((blob.name.clone(), Arc::clone(&blob.bytes), method));
    }
    Ok(())
}

/// Adds the picture of each tile of DiaCraft's own that `styles.xml` names after the save and the package lacks, with its row of the manifest. A tile is named by a hash of
/// its bytes, so an entry of that name is the tile's, kept as it is.
fn put_tile_pictures(
    opened: &Opened<'_>,
    outs: &[(PartKind, PartOut)],
    changes: &mut Changes,
    rows_new: &mut Vec<(String, String)>,
    work: &mut WriteWork,
) -> Result<(), WriteError> {
    for (_, out) in outs.iter().filter(|(kind, _)| *kind == PartKind::Styles) {
        for def in &out.markers {
            let splice::styles::markers::Def::Fx(styling::fx::Fx::Tile(tile)) = def else { continue };
            let name = splice::styles::tiles::picture_name(tile.hash);
            if opened.archive.position(&name).is_some() || changes.pictures.iter().any(|(n, ..)| *n == name) {
                continue;
            }
            let Some(bytes) = splice::styles::tiles::picture(tile.hash) else {
                return Err(WriteError::Unsupported("a fill image of DiaCraft's own whose picture the save was not given"));
            };
            work.hold((bytes.len() as u64).saturating_mul(2), "bytes of memory a save holds for the pictures it adds to a package")?;
            changes.pictures.push((name.clone(), bytes, Method::Deflated));
            // A manifest that lists the picture already (a damaged package: a row for a file it lacks) gets no second row, as a first thumbnail does.
            if opened.manifest.entry(&name).is_none() {
                rows_new.push((name, "image/png".to_owned()));
            }
        }
    }
    Ok(())
}

pub(crate) fn too_much_memory(limits: &Limits) -> WriteError {
    WriteError::Limit { what: "bytes of memory a save holds (the model and the file read again beside it)", max: limits.max_write_memory }
}

/// What the caller's model has grown by since the read that made it, in bytes of memory: the cells, shapes, nodes and bytes it holds now beyond
/// those the read's model held, the cells and shapes at what the reader charges for each, the nodes (rows, sections, kept attributes and kept
/// elements) at [`NODE_ITEMS`] and the text and the pictures at a byte a byte. A model that shrank grew by nothing.
fn growth(now: &crate::figures::Figures, then: &crate::figures::Figures) -> u64 {
    let more = |a: u64, b: u64| a.saturating_sub(b);
    more(now.cells, then.cells)
        .saturating_mul(CELL_ITEMS * ITEM_BYTES)
        .saturating_add(more(now.shapes, then.shapes).saturating_mul(crate::read::cost::SHAPE as u64 * ITEM_BYTES))
        .saturating_add(more(now.nodes, then.nodes).saturating_mul(NODE_ITEMS * ITEM_BYTES))
        .saturating_add(more(now.text_bytes, then.text_bytes))
        .saturating_add(more(now.media_bytes, then.media_bytes))
}

/// Whether a save of a model that cost `cost` to read fits in the memory it may hold.
fn check_memory(cost: &ReadCost, beside: &Beside, limits: &Limits) -> Result<(), WriteError> {
    if beside.holds(cost) > limits.max_write_memory { Err(too_much_memory(limits)) } else { Ok(()) }
}

/// The refusal of an index that is not the one a read of this drawing made: one that carries no cost (the only index code outside
/// this crate can make is `ShapeIndex::default`), one of other pages than the drawing's, and one that holds fewer shapes than the model, which
/// is a model that grew after it was read. A save does not read the file to find these out: its gate goes by what the index says.
fn check_index(doc: &Document, index: &ShapeIndex, limits: &Limits) -> Result<(), WriteError> {
    if *index.read_cost() == ReadCost::default() {
        return Err(WriteError::Mismatch("the index carries no cost: no read of this drawing made it"));
    }
    // A model of other pages than the index's is a model whose pages were added, taken away or put in another order, which a save writes (`structure`); one of more
    // pages than a drawing may hold is refused before the file is read.
    if doc.pages.len() > changes::structure::most_pages(limits) {
        return Err(changes::structure::too_many(limits));
    }
    // A model with more shapes than the index holds is a model with new shapes, which a save writes: what they hold is charged to the memory
    // gate as the growth of the model since the read (`growth`), counted from the model itself.
    Ok(())
}

/// The limits the file is read again under: the caller's, with the items lowered to what is left of the memory a save may hold once the
/// caller's model and what its read held are taken from it, so that a file that costs more than its index said is refused as it is read. A
/// save whose estimate is past the memory it may hold is refused (`write_limit`) with nothing read.
fn save_limits(limits: &Limits, cost: &ReadCost, beside: &Beside) -> Result<Limits, WriteError> {
    check_memory(cost, beside, limits)?;
    let held = cost
        .model_bytes()
        .saturating_add(beside.grown)
        .saturating_add(cost.transient_bytes())
        .saturating_add(beside.file)
        .saturating_add(beside.part);
    let room = limits.max_write_memory.saturating_sub(held).saturating_sub(beside.shapes.saturating_mul(WALK_BYTES));
    let items = usize::try_from(room / ITEM_BYTES).unwrap_or(usize::MAX);
    Ok(Limits { max_items: limits.max_items.min(items), ..limits.clone() })
}

/// What a read of the file again refused as: an item cap the save lowered is the save's memory limit, and any other is the reader's.
fn baseline_error(e: OdgError, lowered: &Limits, limits: &Limits) -> WriteError {
    match e {
        OdgError::Limit { kind: LimitKind::Items, .. } if lowered.max_items < limits.max_items => too_much_memory(limits),
        other => WriteError::Original(other),
    }
}

/// An edited save: step 4 of [`write_with`].
fn edited(opened: &mut Opened<'_>, original: &OriginalPackage<'_>, saving: Saving<'_>, work: &mut WriteWork) -> Result<Written, WriteError> {
    save::edited_phases::run(opened, original, saving, work)
}

/// The glue of the page at `page_at` of the file made, indexed once: one pass over the page's shapes and connections, counted.
fn page_glue(doc: &Document, report: &crate::ReadReport, page_at: usize, limits: &Limits, work: &mut WriteWork) -> Result<PageGlue, WriteError> {
    let failed = |words: &str| WriteError::SelfCheck(words.to_owned());
    let shapes = report.index.page(page_at).ok_or_else(|| failed("a page whose connector was glued is not read again"))?;
    let page = doc.pages.get(page_at).ok_or_else(|| failed("a page whose connector was glued is not read again"))?;
    work.charge_steps(shapes.ordinal_map().len().saturating_add(page.connects.len()))?;
    let ids: HashMap<u32, u32> = shapes.ordinal_map().iter().map(|(id, ord)| (*ord, *id)).collect();
    let mut glue: HashMap<(u32, bool), (u32, u32)> = HashMap::new();
    glue.try_reserve(page.connects.len()).map_err(|_| too_much_memory(limits))?;
    for c in page.connects.iter() {
        if let (Some(start), Some(part)) = (changes::compare::end_named(c.from_cell.as_deref()), c.to_part) {
            glue.entry((c.from_sheet, start)).or_insert((c.to_sheet, part));
        }
    }
    Ok((ids, glue))
}

/// Reads the file made again and holds each end the save glued to what the model says: the connector has a connection for the end, to the shape and the part the
/// save named, or has none when the end was taken off its shape. **This is what makes a glue the save numbered wrongly (a point of a shape the file numbers another way) a refused save and
/// never a connector glued to another point.** A package past the most the read back reads is left unchecked, as the other checks leave it.
fn check_glue(bytes: &[u8], outs: &[(PartKind, PartOut)], limits: &Limits, work: &mut WriteWork) -> Result<(), WriteError> {
    use std::collections::hash_map::Entry;
    if !outs.iter().any(|(_, out)| !out.glued.is_empty()) || bytes.len() > MOST_READ_BACK {
        return Ok(());
    }
    let failed = |words: &str| WriteError::SelfCheck(words.to_owned());
    work.charge_scan(bytes.len(), limits)?;
    work.read_back_bytes = work.read_back_bytes.saturating_add(bytes.len() as u64);
    let (doc, report) = crate::read::read(bytes, limits).map_err(|e| WriteError::SelfCheck(format!("the file made does not read again: {e}")))?;
    // Each page asked about is indexed once.
    let mut pages: HashMap<usize, PageGlue> = HashMap::new();
    for (_, out) in outs {
        for g in &out.glued {
            work.charge_steps(1)?;
            let (ids, glue) = match pages.entry(g.page_at) {
                Entry::Occupied(held) => held.into_mut(),
                Entry::Vacant(room) => room.insert(page_glue(&doc, &report, g.page_at, limits, work)?),
            };
            let connector = ids.get(&g.connector).ok_or_else(|| failed("a connector the save glued is not read again"))?;
            let want = match g.to {
                None => None,
                Some((ordinal, part)) => {
                    Some((*ids.get(&ordinal).ok_or_else(|| failed("a shape the save glued a connector to is not read again"))?, part))
                }
            };
            if glue.get(&(*connector, g.start)).copied() != want {
                return Err(failed(
                    "a connector end the save glued is not read back glued as the model has it (to the shape and the point the save named): the glue point the file numbers it by is another",
                ));
            }
        }
    }
    Ok(())
}

/// The part's `office:automatic-styles`, made at `anchor` (the child it goes before) when the part has none and a style is to be put in it (`wants_book`).
fn auto_styles_at(auto: Option<scan::AutoStyles>, anchor: Option<scan::RootChild>, wants_book: bool) -> Result<Option<scan::AutoStyles>, WriteError> {
    Ok(match (auto, anchor) {
        (None, Some(anchor)) if wants_book => {
            if anchor.declares {
                return Err(WriteError::Unsupported(
                    "a part with no office:automatic-styles whose office:body (or office:master-styles) declares a namespace of its own",
                ));
            }
            let qname = match anchor.qname.split_once(':') {
                Some((prefix, _)) => format!("{prefix}:automatic-styles"),
                None => "automatic-styles".to_owned(),
            };
            Some(markup::scan::AutoStyles {
                open: (anchor.start, anchor.start),
                empty: false,
                close_start: anchor.start,
                end: anchor.start,
                scope: anchor.scope,
                qname,
                made: true,
            })
        }
        (auto, _) => auto,
    })
}

/// Splices one part: inflates it, scans it, applies the pages' changes and makes the edits.
fn splice_part(args: PartSplice<'_, '_, '_, '_>) -> Result<(Vec<u8>, PartOut), WriteError> {
    save::splice_part_phases::run(args)
}

/// The markers of DiaCraft's name that the styles of the part the save made (`content.xml`) name no more, of those they named before (`before`, found when the
/// part was scanned for its styles): what `styles.xml` is asked to take out. A part that named none of them is not looked at again.
fn orphaned_markers(
    part: &[u8],
    before: &std::collections::BTreeSet<splice::styles::markers::Def>,
    limits: &Limits,
    work: &mut WriteWork,
) -> Result<std::collections::BTreeSet<splice::styles::markers::Def>, WriteError> {
    if before.is_empty() {
        return Ok(std::collections::BTreeSet::new());
    }
    let ask = Ask { styles: true, ..Ask::default() };
    let scan = scan_part_asking(part, PartKind::Content, &ask, limits, work)
        .map_err(|e| WriteError::SelfCheck(format!("the part made does not scan: {e}")))?;
    Ok(before.difference(&scan.marker_refs).copied().collect())
}

/// The names and families of the automatic styles of the part that `kind` is not, and the names of its common styles: a new name of the part being edited is a name
/// neither has.
fn other_names(source: &mut Source<'_, '_>, kind: PartKind, limits: &Limits, work: &mut WriteWork) -> Result<OtherNames, WriteError> {
    let (name, other) = match kind {
        PartKind::Content => ("styles.xml", PartKind::Styles),
        PartKind::Styles => ("content.xml", PartKind::Content),
    };
    // A flat drawing has one container of automatic styles, which the scan of the part being edited holds whole: no name of another part to avoid.
    if source.is_flat() {
        return Ok((Vec::new(), Vec::new()));
    }
    let Some(bytes) = source.part(name, work)? else { return Ok((Vec::new(), Vec::new())) };
    if diacraft_container::xml_scan::is_utf16(&bytes) {
        return Ok((Vec::new(), Vec::new()));
    }
    let ask = Ask { styles: true, ..Ask::default() };
    let scan = scan_part_asking(&bytes, other, &ask, limits, work)?;
    let commons = scan.common_styles.into_iter().map(|c| c.name).collect();
    Ok((scan.defs.into_iter().map(|d| (d.family, d.name)).collect(), commons))
}

/// Where each attribute written is in the part made: the start tag it was written on is a shape element of the part read, and the plan says
/// the ordinal that element has after the save (an element that is gone has none, and nothing of it is checked). The tags are found by the
/// place of their start in the page's elements, which lie in document order.
fn place_written(
    written: &[splice::WrittenAttr],
    scan_pages: &[markup::scan::ScanPage],
    new_ords: &HashMap<usize, Vec<u32>>,
    kind: PartKind,
) -> Result<Vec<EditedTag>, WriteError> {
    let mut placed: Vec<EditedTag> = Vec::new();
    placed
        .try_reserve_exact(written.len())
        .map_err(|_| WriteError::Limit { what: "memory for the attributes written", max: written.len() as u64 })?;
    let lost = || WriteError::Mismatch("an attribute was written on a tag that is not an element of the page");
    for w in written {
        let page = scan_pages.partition_point(|p| p.end <= w.tag_start);
        let shapes = scan_pages.get(page).map(|p| p.shapes.as_slice()).unwrap_or_default();
        let place = shapes.binary_search_by_key(&w.tag_start, |s| s.open.0).map_err(|_| lost())?;
        let now = new_ords.get(&page).and_then(|ords| ords.get(place + 1)).copied().ok_or_else(lost)?;
        if now != 0 {
            placed.push(EditedTag { kind, page, ordinal: now, ns: w.ns, local: w.local });
        }
    }
    Ok(placed)
}

/// The entries and manifest rows that go with the shapes the model deleted.
fn doomed_entries(
    opened: &mut Opened<'_>,
    diff: &Diff,
    outs: &[(PartKind, PartOut)],
    limits: &Limits,
    work: &mut WriteWork,
) -> Result<bookkeeping::objects::Doomed, WriteError> {
    if diff.pages.iter().all(|p| p.deleted.is_empty()) && diff.structure.deleted.is_empty() {
        return Ok(bookkeeping::objects::Doomed::default());
    }
    // What the whole drawing names, in both parts: a part the splice did not reach is scanned for its references alone.
    let mut scanned: Vec<Scanned> = Vec::new();
    for (kind, name) in [(PartKind::Content, "content.xml"), (PartKind::Styles, "styles.xml")] {
        match outs.iter().find(|(k, _)| *k == kind) {
            Some((_, out)) => scanned.push((out.hrefs.iter().map(clone_href).collect(), out.gone.clone())),
            None => {
                let Some(at) = opened.archive.position(name) else { continue };
                let bytes = opened.archive.inflate(at, &mut work.package).map_err(WriteError::Package)?;
                if diacraft_container::xml_scan::is_utf16(&bytes) {
                    continue;
                }
                scanned.push((scan_part(&bytes, kind, limits, work)?.hrefs, HashMap::new()));
            }
        }
    }
    let refs: Vec<PartRefs<'_>> = scanned.iter().map(|(hrefs, gone)| PartRefs { hrefs, gone }).collect();
    let mut names: Vec<&str> = opened.archive.entries().iter().map(|e| e.name.as_str()).collect();
    names.sort_unstable();
    Ok(bookkeeping::objects::doomed(&refs, &names))
}

fn clone_href(h: &HrefAt) -> HrefAt {
    HrefAt { page: h.page, shape: h.shape, holder: h.holder, href: h.href.clone() }
}

/// The media type a manifest row gets for a file it omitted, when the extension says: R10 gives `""` when it cannot be told.
pub(crate) fn media_for(name: &str) -> &'static str {
    match name.rsplit_once('.').map(|(_, ext)| ext.to_ascii_lowercase()).as_deref() {
        Some("png") => "image/png",
        Some("jpg" | "jpeg") => "image/jpeg",
        Some("gif") => "image/gif",
        Some("svg") => "image/svg+xml",
        Some("xml") => "text/xml",
        _ => "",
    }
}

/// The package `bytes` with `dc:date` of `meta.xml` the time of the save, `meta.xml` made with it (and its manifest row) when there is none; nothing else of the package changes. `None`
/// for a `meta.xml` that cannot be edited, which is left as it is.
fn dated(bytes: &[u8], date: &str, version: Option<&str>, limits: &Limits, work: &mut WriteWork) -> Result<Option<Vec<u8>>, WriteError> {
    let mut made = crate::package::open(bytes, limits, &mut work.package).map_err(WriteError::Original)?;
    let mut changes = Changes::default();
    match made.archive.position("meta.xml") {
        Some(at) => {
            let part = made.archive.inflate(at, &mut work.package).map_err(WriteError::Package)?;
            match bookkeeping::meta::with_date(&part, date, limits, work)? {
                Some(new) => {
                    changes.replace.insert("meta.xml".to_owned(), new);
                }
                None => return Ok(None),
            }
        }
        None => {
            changes.add.push(("meta.xml".to_owned(), bookkeeping::meta::new_meta(version, Some(date)).into_bytes(), Method::Deflated));
            let held = std::mem::take(&mut made.manifest_bytes);
            let manifest = bookkeeping::manifest::Manifest::scan(&held, limits, work)?;
            let row = vec![("meta.xml".to_owned(), "text/xml".to_owned())];
            changes.replace.insert(MANIFEST_PATH.to_owned(), manifest.edit(&HashSet::new(), &row, limits, work)?);
            made.manifest_bytes = held;
        }
    }
    splice::package::archive::assemble(&made, &changes, limits, work).map(Some)
}

/// The package-level changes of an edited save: the generator, the thumbnail, the `mimetype` and the manifest rows.
fn package_changes(args: PackageChanges<'_, '_>) -> Result<(), WriteError> {
    save::package_changes_phases::run(args)
}

/// The page with its master page's place moved on by the master pages copied before it and back by those taken out before it: `inserted` are the
/// places a copy was put after and `removed` the places of those taken out, each sorted.
fn shifted(mut page: PageShapes, inserted: &[usize], removed: &[usize]) -> PageShapes {
    if let PageSource::MasterPage(k) = page.source {
        let (more, fewer) = (inserted.partition_point(|m| *m < k), removed.partition_point(|m| *m < k));
        page.source = PageSource::MasterPage((k + more).saturating_sub(fewer));
    }
    page
}

/// The checksum and size of `content.xml` and `styles.xml` in a package, as its directory states them.
fn fingerprint_of(opened: &Opened<'_>) -> Fingerprint {
    let of = |name: &str| opened.archive.position(name).and_then(|at| opened.archive.entries().get(at)).map_or((0, 0), |e| (e.crc, e.size));
    Fingerprint { content: of("content.xml"), styles: of("styles.xml") }
}

/// [`fingerprint_of`] for the package a save has just made.
fn fingerprint_of_made(bytes: &[u8], limits: &Limits, work: &mut WriteWork) -> Result<Fingerprint, WriteError> {
    let opened = crate::package::open(bytes, limits, &mut work.package).map_err(|e| WriteError::SelfCheck(format!("{e} ({})", e.class())))?;
    Ok(fingerprint_of(&opened))
}

/// The index of the save: each page the splice changed has its new index, every other the one the caller held; the cost is that of the read of
/// the file just before the edits, which the file saved costs nearly the same as.
///
/// **The writer owns repeat saves.** The next save compares the model with the file read again, and a file read again is not the model
/// saved (a new shape comes back with the sections, formulas and attributes a read gives every shape; a shape a connector names comes back with an
/// id the model has not; a page that moved to a copy of its master page comes back naming it). So each page this save made or changed carries the
/// model's page as the model had it, which is what the next save compares the model with for that page; the file read again still says how many
/// elements there are, and the package's fingerprint says the index goes with the bytes. A page this save did not change keeps what it had.
///
/// **Every page carries the glue ids the save gave its groups** (`sides`), whether or not the save changed the page: the document file says them, and the next save compares them
/// with the ones it writes to know whether the connectors glued to a group are to be named again.
fn new_index(
    held: &ShapeIndex,
    outs: &[(PartKind, PartOut)],
    cost: ReadCost,
    (doc, diff): (&Document, &Diff),
    (fingerprint, sides): (Fingerprint, &GroupSides),
) -> ShapeIndex {
    let mut sides_of: HashMap<u32, HashMap<u32, [u32; 4]>> = HashMap::new();
    for ((page, group), ids) in sides.iter() {
        sides_of.entry(*page).or_default().insert(*group, *ids);
    }
    let mut changed: HashMap<usize, &PageShapes> = HashMap::new();
    for (_, out) in outs {
        for (at, shapes) in &out.applied {
            changed.insert(*at, shapes);
        }
    }
    // A master page copied is put after the master page it is the copy of, and the master pages after it are one further on. The places are sorted
    // once and each page is one binary search in them (a count of them for each page was quadratic in the pages and the splits).
    let mut inserted: Vec<usize> = outs.iter().flat_map(|(_, out)| out.masters_inserted.iter().copied()).collect();
    inserted.sort_unstable();
    let mut removed: Vec<usize> = outs.iter().flat_map(|(_, out)| out.masters_removed.iter().copied()).collect();
    removed.sort_unstable();
    let mut places: HashMap<&str, usize> = HashMap::new();
    for (place, name) in diff.pages_plan.order.iter().enumerate() {
        places.entry(name.as_str()).or_insert(place);
    }
    // A page of the file that stays is put at the place its element has after the save, and each carries the `ID` of the page of the model it is.
    let mut foreground = 0usize;
    let pages = doc
        .pages
        .iter()
        .enumerate()
        .filter_map(|(at, model)| {
            let entry = diff.structure.matched.get(at).copied().flatten();
            let page = match (changed.get(&at), entry) {
                // A page this save changed (every page it applied is one that has a change) or added is read back as more than the model had of it (what its new shapes were
                // written with, the markup of its element): the next save compares the model with the model as it was saved.
                (Some(shapes), _) => (*shapes).clone().with_saved(Arc::clone(model)),
                // A page that names another master page now is the model as saved too: the file read again says the page's own markup, which names it.
                (None, Some(h)) if diff.pages_plan.back.repointed.contains(&at) => held.page(h).cloned()?.with_saved(Arc::clone(model)),
                (None, Some(h)) => held.page(h).cloned()?,
                (None, None) => return None,
            };
            let mut page = shifted(page, &inserted, &removed).with_page_id(model.id).with_sides(sides_of.remove(&model.id).unwrap_or_default());
            if !model.background {
                page.source = PageSource::Page(foreground);
                foreground += 1;
            } else if let Some((name, _)) = diff.pages_plan.back.entries.backgrounds.get(&at)
                && let Some(&place) = places.get(name.as_str())
            {
                // The master pages are not where the file had them once some are added or taken out: each background page's is found by its name.
                page.source = PageSource::MasterPage(place);
            }
            Some(page)
        })
        .collect();
    ShapeIndex::from_pages(pages, cost).with_fingerprint(fingerprint)
}

/// Checks the bytes just made against the new index ([`write_with`], step 6), by a scan of the tags of the two parts and not by a
/// read: a read would build a third model beside the caller's, which a drawing near the reader's caps has not the memory for. The
/// package must open, `content.xml` and `styles.xml` must scan, each page the index names must hold as many shape elements as the index says,
/// and the ordinals the index gives must lie within them, each once.
///
/// **The start tags the save wrote attributes on are read back** (a scan of tags sees neither a tag that names an attribute twice
/// nor a value the reader refuses, and a read of the file made both visible): `edited` says which, sorted by where they are (`content.xml`'s
/// first). Each attribute written is on its tag **once**, by namespace and local name as the reader finds them, and is read by the reader's
/// own parser for it (an attribute of the file's own that shares a name with another is the file's, and is not looked at). The work is linear
/// in the bytes of those tags, and holds no model.
fn self_check(bytes: &[u8], flat: bool, index: &ShapeIndex, edited: &[EditedTag], limits: &Limits, work: &mut WriteWork) -> Result<(), WriteError> {
    let failed = |words: &str| WriteError::SelfCheck(words.to_owned());
    let mut made = Made::open(bytes, flat, limits, work)?;
    let (content_tags, styles_tags) = edited.split_at(edited.partition_point(|t| t.kind == PartKind::Content));
    let mut scanned: Vec<(PartKind, Option<markup::scan::Scan>)> = Vec::new();
    for (kind, name, tags) in [(PartKind::Content, "content.xml", content_tags), (PartKind::Styles, "styles.xml", styles_tags)] {
        let Some(part) = made.part(name, work)? else {
            if !tags.is_empty() {
                return Err(failed("an attribute was written in a part the package does not hold"));
            }
            scanned.push((kind, None));
            continue;
        };
        let mut scan = scan_part(&part, kind, limits, work).map_err(|e| WriteError::SelfCheck(format!("{name} does not scan: {e}")))?;
        check_edited_tags(&part, &mut scan, tags, limits, work)?;
        scanned.push((kind, Some(scan)));
    }
    let pages_of =
        |kind: PartKind| scanned.iter().find(|(k, _)| *k == kind).and_then(|(_, s)| s.as_ref()).map(|s| s.pages.as_slice()).unwrap_or_default();
    let (content, styles) = (pages_of(PartKind::Content), pages_of(PartKind::Styles));
    let drawing_pages = (0..index.pages()).filter(|at| matches!(index.page(*at).map(|p| p.source), Some(PageSource::Page(_)))).count();
    if content.len() != drawing_pages {
        return Err(failed("the pages read back are not the pages saved"));
    }
    for at in 0..index.pages() {
        let Some(planned) = index.page(at) else { continue };
        let page = match planned.source {
            PageSource::Page(k) => content.get(k),
            PageSource::MasterPage(k) => styles.get(k),
        };
        if page.map(|p| p.shapes.len()) != usize::try_from(planned.elements()).ok() {
            return Err(failed("a page does not hold the shape elements the save planned"));
        }
        if !planned.ordinals_fit() {
            return Err(failed("the index names an element twice or one the page does not hold"));
        }
    }
    Ok(())
}

/// Reads back the start tags of `part` that `tags` (those of one part, sorted by element) say attributes were written on: see [`self_check`].
/// What the lookups of prefixes cost is counted apart from the save's own steps, which the edit has used, and is bounded by the bytes of the
/// tags (charged to the same byte cap as the edit's own looks at them).
fn check_edited_tags(part: &[u8], scan: &mut scan::Scan, tags: &[EditedTag], limits: &Limits, work: &mut WriteWork) -> Result<(), WriteError> {
    let failed = |words: &str| WriteError::SelfCheck(words.to_owned());
    let mut own = WriteWork { step_cap: work.step_cap, byte_cap: work.byte_cap, ..WriteWork::default() };
    for group in tags.chunk_by(|a, b| a.key() == b.key()) {
        let Some(first) = group.first() else { continue };
        let Some(shape) = scan.pages.get(first.page).and_then(|p| p.shape(first.ordinal)).copied() else {
            return Err(failed("an element written on is not in the part"));
        };
        let wanted: Vec<(Ns, &'static str)> = group.iter().map(|t| (t.ns, t.local)).collect();
        check_tag(part, &mut scan.scopes, shape.open, shape.scope, &wanted, limits, &mut own)?;
    }
    work.checked_tag_bytes = work.checked_tag_bytes.saturating_add(own.attribute_bytes);
    work.checked_attributes = work.checked_attributes.saturating_add(own.checked_attributes);
    Ok(())
}

/// Reads back the start tag at `open` of `part`, seeing the namespaces in `scope`: each attribute of `wanted` is on it, none twice by its full
/// namespace URI (ODF's `svg:x` and an `x` of the W3C's SVG namespace are two names, though the reader folds both), and every attribute
/// of the folded name is one the reader reads (`read::readback`).
fn check_tag(
    part: &[u8],
    scopes: &mut markup::scan::Scopes,
    open: (usize, usize),
    scope: u32,
    wanted: &[(Ns, &'static str)],
    limits: &Limits,
    own: &mut WriteWork,
) -> Result<(), WriteError> {
    let failed = |words: &str| WriteError::SelfCheck(words.to_owned());
    let mut spans: Vec<AttrSpan> = Vec::new();
    own.charge_attribute_bytes(open.1.saturating_sub(open.0))?;
    if tag_attributes(part, open.0, open.1, &mut spans).is_none() {
        return Err(failed("a tag written on does not read as a start tag"));
    }
    let names: HashSet<(Ns, &str)> = wanted.iter().copied().collect();
    let mut found: HashMap<(Ns, bool, &str), (usize, usize)> = HashMap::new();
    found.try_reserve(names.len()).map_err(|_| too_much_memory(limits))?;
    // The values of each wanted name as the reader folds it: every attribute that reads as the name written is read back.
    let mut folded: HashMap<(Ns, &str), Vec<(usize, usize)>> = HashMap::new();
    folded.try_reserve(names.len()).map_err(|_| too_much_memory(limits))?;
    for a in &spans {
        let name =
            part.get(a.name.0..a.name.1).and_then(|n| std::str::from_utf8(n).ok()).ok_or_else(|| failed("a tag has a name that is not text"))?;
        if name == "xmlns" || name.starts_with("xmlns:") {
            continue;
        }
        let ((ns, w3c), local) = match name.split_once(':') {
            Some((prefix, local)) => (scopes.ns_of_prefix_exact(scope, prefix, own), local),
            None => ((Ns::None, false), name),
        };
        if names.contains(&(ns, local)) {
            if found.insert((ns, w3c, local), a.value).is_some() {
                return Err(failed("a tag names an attribute twice"));
            }
            let values = folded.entry((ns, local)).or_default();
            values.try_reserve(1).map_err(|_| too_much_memory(limits))?;
            values.push(a.value);
        }
    }
    own.check_steps()?;
    own.checked_attributes = own.checked_attributes.saturating_add(spans.len() as u64);
    for &(ns, local) in wanted {
        let Some(values) = folded.get(&(ns, local)) else { return Err(failed("an attribute written is not on its tag")) };
        for &(from, to) in values {
            let text = crate::package::unescape(part.get(from..to).unwrap_or_default());
            if !crate::read::kept::readback::reads(ns, local, &text) {
                return Err(WriteError::SelfCheck(format!("the reader does not read what the save wrote as {local}")));
            }
        }
    }
    Ok(())
}

/// Reads back the page edits in the package made: each page names the master page it should, that master page is there once and names a layout
/// that is there once, and the attributes written into the layout are on it and read by the reader.
fn check_pages(bytes: &[u8], flat: bool, pages: &splice::styles::pages::PagesPlan, limits: &Limits, work: &mut WriteWork) -> Result<(), WriteError> {
    let plans = &pages.plans;
    if plans.is_empty() && pages.new_masters.is_empty() {
        return Ok(());
    }
    let failed = |words: &str| WriteError::SelfCheck(words.to_owned());
    let mut made = Made::open(bytes, flat, limits, work)?;
    let ask = Ask { styles: true, ..Ask::default() };
    let mut scans = Vec::new();
    for (name, kind) in [("content.xml", PartKind::Content), ("styles.xml", PartKind::Styles)] {
        let part = made.part(name, work)?.ok_or_else(|| failed("a page was edited in a part the package does not hold"))?;
        let scan = scan_part_asking(&part, kind, &ask, limits, work).map_err(|e| WriteError::SelfCheck(format!("{name} does not scan: {e}")))?;
        scans.push((part.into_owned(), scan));
    }
    let (Some((styles_part, mut styles)), Some((_, content))) = (scans.pop(), scans.pop()) else { return Err(failed("a part is missing")) };
    let mut own = WriteWork { step_cap: work.step_cap, byte_cap: work.byte_cap, ..WriteWork::default() };
    // The master pages and the layouts are indexed by name once, with how many there are of each name; each plan is one look in each, charged as a
    // step (a walk of every master page and layout for each plan was quadratic in them and charged nothing).
    let mut masters: HashMap<&str, (usize, usize)> = HashMap::new();
    masters.try_reserve(styles.pages.len()).map_err(|_| too_much_memory(limits))?;
    for (i, m) in styles.pages.iter().enumerate() {
        if let Some(n) = m.name.as_deref() {
            masters.entry(n).or_insert((0, i)).0 += 1;
        }
    }
    let mut layouts: HashMap<&str, (usize, usize)> = HashMap::new();
    layouts.try_reserve(styles.layouts.len()).map_err(|_| too_much_memory(limits))?;
    for (i, l) in styles.layouts.iter().enumerate() {
        layouts.entry(l.name.as_str()).or_insert((0, i)).0 += 1;
    }
    for plan in plans {
        if !work.step() || !work.step() {
            work.check_steps()?;
        }
        let page = content.pages.get(plan.made_page).ok_or_else(|| failed("a page that was edited is not in the part made"))?;
        let master = plan.split.as_ref().map_or(plan.master.as_str(), |s| s.master.as_str());
        let layout = plan.split.as_ref().map_or(plan.layout.as_str(), |s| s.layout.as_str());
        if page.master.as_deref() != Some(master) {
            return Err(failed("a page does not name the master page it was written to"));
        }
        let Some(&(1, at)) = masters.get(master) else { return Err(failed("a master page is not there once")) };
        let found = styles.pages.get(at).ok_or_else(|| failed("a master page is not there once"))?;
        if found.layout.as_deref() != Some(layout) {
            return Err(failed("a master page does not name the layout it was written with"));
        }
        let Some(&(1, at)) = layouts.get(layout) else { return Err(failed("a page layout is not there once")) };
        let found = styles.layouts.get(at).ok_or_else(|| failed("a page layout is not there once"))?;
        let props = found.props.ok_or_else(|| failed("a page layout has no properties"))?;
        let wanted: Vec<(Ns, &'static str)> = plan.ops.iter().filter(|o| o.val != styling::stylemap::Val::Remove).map(|o| (o.ns, o.local)).collect();
        check_tag(&styles_part, &mut styles.scopes, props.open, props.scope, &wanted, limits, &mut own)?;
    }
    // A page the save added names the master page it was written with, and is where it was put.
    work.page_steps = work.page_steps.saturating_add(pages.new_masters.len() as u64);
    work.check_steps()?;
    for (made, master) in pages.new_masters.values() {
        let page = content.pages.get(*made).ok_or_else(|| failed("a page that was added is not in the part made"))?;
        if page.master.as_deref() != Some(master.as_str()) {
            return Err(failed("a page that was added does not name the master page it was written to"));
        }
        if !masters.contains_key(master.as_str()) {
            return Err(failed("a master page a new page names is not there"));
        }
    }
    // What no page names after the save is gone.
    if pages.unnamed_masters.iter().any(|(_, name)| masters.contains_key(name.as_str())) {
        return Err(failed("a master page that no page names is still there"));
    }
    work.checked_tag_bytes = work.checked_tag_bytes.saturating_add(own.attribute_bytes);
    work.checked_attributes = work.checked_attributes.saturating_add(own.checked_attributes);
    Ok(())
}

/// Reads back, **through the reader**, the paragraphs of the shapes whose text had a paragraph put in, taken out or made a list's (a paragraph
/// written where the reader does not look is lost without a word, and the scan of the part sees it as written): the file made is read again, and each
/// shape has the number of paragraphs the model has, and each paragraph the save wrote reads as the text the model has. The read is of the whole package, so that
/// a package past [`MOST_READ_BACK`] bytes is left to the checks of the scan of the part ([`paragraphs::text::check_paragraphs`], which sees a paragraph that is no list item's
/// child in a list); the bytes read are charged to the bytes a save may scan.
fn check_read_back(bytes: &[u8], outs: &[(PartKind, PartOut)], limits: &Limits, work: &mut WriteWork) -> Result<(), WriteError> {
    if !outs.iter().any(|(_, out)| out.restructured && !out.read_back.is_empty()) || bytes.len() > MOST_READ_BACK {
        return Ok(());
    }
    let failed = |words: &str| WriteError::SelfCheck(words.to_owned());
    work.charge_scan(bytes.len(), limits)?;
    work.read_back_bytes = work.read_back_bytes.saturating_add(bytes.len() as u64);
    let (doc, report) = crate::read::read(bytes, limits).map_err(|e| WriteError::SelfCheck(format!("the file made does not read again: {e}")))?;
    // The element each shape asked about has, as the id the read gave it: one pass over the ordinals of each page that is asked about.
    let mut wanted: HashMap<(usize, u32), Option<u32>> = HashMap::new();
    for (_, out) in outs.iter().filter(|(_, out)| out.restructured) {
        for rb in &out.read_back {
            wanted.try_reserve(1).map_err(|_| too_much_memory(limits))?;
            wanted.insert((rb.page_at, rb.ordinal), None);
        }
    }
    let pages: std::collections::BTreeSet<usize> = wanted.keys().map(|(page, _)| *page).collect();
    // Each page asked about is walked **once** for its shapes by `ID`: a search of the page from the top for each shape checked
    // (`Document::find_shape`) was a pass over the page for each of them, quadratic in the shapes whose text was written, and uncounted.
    let mut by_page: HashMap<usize, HashMap<u32, &diacraft_doc::Shape>> = HashMap::new();
    for page in pages {
        let shapes = report.index.page(page).ok_or_else(|| failed("a page whose text was written is not read again"))?;
        let held = shapes.ordinal_map().len();
        work.order_steps = work.order_steps.saturating_add(held as u64);
        for (id, ordinal) in shapes.ordinal_map() {
            if let Some(slot) = wanted.get_mut(&(page, *ordinal)) {
                *slot = Some(*id);
            }
        }
        let model = doc.pages.get(page).ok_or_else(|| failed("a page whose text was written is not read again"))?;
        by_page.try_reserve(1).map_err(|_| too_much_memory(limits))?;
        by_page.insert(page, shapes_by_id(model, held, work, limits)?);
    }
    for (_, out) in outs.iter().filter(|(_, out)| out.restructured) {
        for rb in &out.read_back {
            let id =
                wanted.get(&(rb.page_at, rb.ordinal)).copied().flatten().ok_or_else(|| failed("a shape whose text was written is not read again"))?;
            let shape = by_page
                .get(&rb.page_at)
                .and_then(|shapes| shapes.get(&id))
                .copied()
                .ok_or_else(|| failed("a shape whose text was written is not read again"))?;
            let text: String = shape
                .text
                .iter()
                .flat_map(|t| t.parts.iter())
                .filter_map(|p| if let diacraft_doc::TextPart::Chars(c) = p { Some(c.as_ref()) } else { None })
                .collect();
            // One for the shape, and one for each paragraph of it that is compared.
            work.order_steps = work.order_steps.saturating_add(1).saturating_add(rb.written.len() as u64);
            let read: Vec<&str> = text.split('\n').collect();
            if read.len() != rb.paragraphs {
                return Err(failed(
                    "the reader reads a shape with another number of paragraphs than the model has: a paragraph was written where it is not read",
                ));
            }
            for (index, expected) in &rb.written {
                if read.get(*index).copied() != Some(expected.as_str()) {
                    return Err(failed("the reader reads a paragraph that was written as another text than the model's"));
                }
            }
        }
    }
    Ok(())
}

/// The shapes of `page` by their `ID`, members of a group included: the first of an `ID` in document order, a group's members after the group and before the next shape,
/// as `Document::find_shape` finds one (a page may hold an `ID` twice), down to the depth it searches. One pass over the page, iterative; `held` is the number of elements
/// the file's page has, which the map is made room for, and the shapes visited are counted as steps.
fn shapes_by_id<'a>(
    page: &'a diacraft_doc::Page,
    held: usize,
    work: &mut WriteWork,
    limits: &Limits,
) -> Result<HashMap<u32, &'a diacraft_doc::Shape>, WriteError> {
    let mut by_id: HashMap<u32, &diacraft_doc::Shape> = HashMap::new();
    by_id.try_reserve(held).map_err(|_| too_much_memory(limits))?;
    // The shapes still to visit, with the level each is on, the next one to visit last.
    let mut stack: Vec<(&Arc<diacraft_doc::Shape>, usize)> = page.shapes.iter().map(|shape| (shape, 1)).collect();
    stack.reverse();
    let mut visited = 0u64;
    while let Some((shape, level)) = stack.pop() {
        visited = visited.saturating_add(1);
        by_id.entry(shape.id).or_insert(&**shape);
        if level < diacraft_doc::MAX_SHAPE_DEPTH {
            let at = stack.len();
            stack.extend(shape.children.iter().map(|child| (child, level + 1)));
            if let Some(added) = stack.get_mut(at..) {
                added.reverse();
            }
        }
    }
    work.order_steps = work.order_steps.saturating_add(visited);
    Ok(by_id)
}

/// Reads the file made again and compares each shape the save wrote with tier 2 with what it carried: the file must give back the cells, sections, text,
/// names and links to a master that tier 2 holds, and not the ones it said are gone (`ext::native::reads_back`). **This is what makes a rebuild predicted too
/// kindly a refused save and never a silent loss.** What is written natively is not compared here: the file's own markup has the checks of its own, and a read
/// adds cells and sections of its own (the layer, the text's rows) that a model that was never read does not have. A package past the most the read back reads
/// is left unchecked, as the check of the paragraphs leaves it.
fn check_tier2(bytes: &[u8], outs: &[(PartKind, PartOut)], limits: &Limits, work: &mut WriteWork) -> Result<(), WriteError> {
    if !outs.iter().any(|(_, out)| !out.tier2.is_empty()) || bytes.len() > MOST_READ_BACK {
        return Ok(());
    }
    let failed = |words: &str| WriteError::SelfCheck(words.to_owned());
    work.charge_scan(bytes.len(), limits)?;
    work.read_back_bytes = work.read_back_bytes.saturating_add(bytes.len() as u64);
    let (doc, report) = crate::read::read(bytes, limits).map_err(|e| WriteError::SelfCheck(format!("the file made does not read again: {e}")))?;
    let mut pages: HashMap<usize, PageIndex<'_>> = HashMap::new();
    let mut glue_sets: HashMap<usize, HashSet<GlueKey<'_>>> = HashMap::new();
    for (_, out) in outs {
        for (page_at, ordinal, carried) in &out.tier2 {
            work.order_steps = work.order_steps.saturating_add(1);
            if !pages.contains_key(page_at) {
                pages.insert(*page_at, save::check_tier2_phases::page_index(&doc, &report, *page_at, work)?);
            }
            let (ids, by_id) = pages.get(page_at).ok_or_else(|| failed("a page whose shape carries tier 2 is not read again"))?;
            let read = ids.get(ordinal).and_then(|id| by_id.get(id)).ok_or_else(|| failed("a shape that carries tier 2 is not read again"))?;
            // The `ID` written is the one the shape is read with: an `ID` that an earlier shape holds too reads the shape as a copy of it, with none of the data.
            if carried.id.is_some_and(|written| written != read.id) {
                return Err(failed("a shape that carries tier 2 is read with another ID than the one written: an earlier shape holds it too"));
            }
            work.cells_compared = work.cells_compared.saturating_add(1);
            if let Err(what) = crate::ext::native::reads_back(carried, read, &mut work.cells_compared) {
                return Err(failed(&format!(
                    "a shape that carries tier 2 is not read back as the model has it: {what} of the shape with ID {}",
                    read.id
                )));
            }
            // The glue of a segment the file holds as a polyline is a `Connect` row of the page, which the read makes of what the shape carries.
            if !carried.connects.is_empty() {
                if !glue_sets.contains_key(page_at) {
                    glue_sets.insert(*page_at, save::check_tier2_phases::glue_rows(&doc, *page_at, work)?);
                }
                let set = glue_sets.get(page_at).ok_or_else(|| failed("a page whose shape carries tier 2 is not read again"))?;
                for glue in &carried.connects {
                    if !set.contains(&(read.id, glue.begin, glue.to_sheet, glue.to_part, glue.from_part, glue.to_cell.as_str())) {
                        return Err(failed(&format!(
                            "a segment's glue is not read back as a connection of the page, of the shape with ID {}",
                            read.id
                        )));
                    }
                }
            }
        }
    }
    Ok(())
}

/// Reads back the styles the save made in `part` (a scan of the part made, asking for its styles): each is there once, as a style of its family,
/// and the attributes written on it are on its graphic properties, read by the reader.
fn check_styles(
    part: &[u8],
    made: &[styling::styles::Written],
    faces: &[(String, String)],
    kind: PartKind,
    limits: &Limits,
    work: &mut WriteWork,
) -> Result<(), WriteError> {
    let failed = |words: &str| WriteError::SelfCheck(words.to_owned());
    let ask = Ask { styles: true, ..Ask::default() };
    let mut scan =
        scan_part_asking(part, kind, &ask, limits, work).map_err(|e| WriteError::SelfCheck(format!("the part made does not scan: {e}")))?;
    let mut own = WriteWork { step_cap: work.step_cap, byte_cap: work.byte_cap, ..WriteWork::default() };
    // The definitions are indexed by name once, and each made style is one look in the index, charged as a step (a walk of every definition for each
    // style made was quadratic in them and uncharged). **By name and family**: the names of ODF's styles are unique within a family, and a style of another family may have the name of the
    // one the save made (a presentation style `gr1` beside a graphic style `gr1`, found by the fuzz run, and a refusal of the save as its own fault before).
    let mut by_name: HashMap<(&str, Fam), (usize, usize)> = HashMap::new();
    by_name.try_reserve(scan.defs.len()).map_err(|_| too_much_memory(limits))?;
    for (i, d) in scan.defs.iter().enumerate() {
        let slot = by_name.entry((d.name.as_str(), d.family)).or_insert((0, i));
        slot.0 += 1;
    }
    // The faces the save declared: each is there once, for the family it was made for.
    if !faces.is_empty() {
        let mut declared: HashMap<&str, (usize, &str)> = HashMap::new();
        declared.try_reserve(scan.faces.len()).map_err(|_| too_much_memory(limits))?;
        for f in &scan.faces {
            let slot = declared.entry(f.name.as_str()).or_insert((0, f.family.as_str()));
            slot.0 += 1;
        }
        for (name, family) in faces {
            if !work.step() {
                work.check_steps()?;
            }
            if declared.get(name.as_str()) != Some(&(1, family.as_str())) {
                return Err(failed("a font face the save declared is not there once, for its family"));
            }
        }
    }
    for style in made {
        if !work.step() {
            work.check_steps()?;
        }
        let Some(&(1, at)) = by_name.get(&(style.name.as_str(), style.family)) else {
            // One walk, on the way out: a style of the name that is of another family only is told so.
            let elsewhere =
                !scan.defs.iter().any(|d| d.name == style.name && d.family == style.family) && scan.defs.iter().any(|d| d.name == style.name);
            return Err(failed(if elsewhere { "a style the save made is of another family" } else { "a style the save made is not there once" }));
        };
        let def = scan.defs.get(at).ok_or_else(|| failed("a style the save made is not there once"))?;
        if style.attrs.is_empty() {
            continue;
        }
        let Some(props) = def.props.get(style.prop).copied().flatten() else {
            return Err(failed("a style the save made has none of the properties it was written with"));
        };
        check_tag(part, &mut scan.scopes, props.open, props.scope, &style.attrs, limits, &mut own)?;
    }
    work.checked_tag_bytes = work.checked_tag_bytes.saturating_add(own.attribute_bytes);
    work.checked_attributes = work.checked_attributes.saturating_add(own.checked_attributes);
    Ok(())
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/odg/src/write/tests.rs"]
mod tests;
