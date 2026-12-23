//! ODF's held values and kept data: what an `.odg` holds that no cell means exactly (`docs/design/native-format.md`, "Where a construct goes").
//!
//! **Held values** ([`Held`]) keep a construct exactly beside the stand-in cells that can only approximate it: an ODF hatch is a fill pattern in the
//! cells and the hatch's own definition here. Each value has a stamp of its own over the cells names for it ([`HeldGroup`]
//! only groups values), and a writer of ODF uses the value **while its stamp still matches**, else writes from the cells as for a new shape: a held
//! value never overrides a cell. An edit does not drop a held value, which an undo may need; it is stale until the cells come back.
//!
//! Everything here is **ODF's**: filled by the `.odg` reader, written by the `.odg` writer, and carried by the VSDX writer, which cannot say it
//! (`docs/architecture.md`, "The document model", lists what the reader keeps). The words of each slot are held as the reader gives them; the items'
//! docs say how it spells them ([`KeptStyle::family`], [`OdfStyle::unmapped`], [`OdfShape::units`]).

mod element_ids;
mod held_group;
mod text_group;

pub use element_ids::{ELEMENT_IDS, ext_without_element_ids, without_element_ids};
pub use held_group::HeldGroup;
pub use text_group::TextGroup;

use std::sync::Arc;

use crate::held::stamp::{Stamp, stamp_all, stamp_cells, stamp_sections};
use crate::parts::package::{Ext, Kept};
use crate::parts::shape::Shape;
use crate::sheet::Sheet;
use crate::sheet::raw::{Passthrough, RawAttrs, RawElement, RawNode, local_name};

/// The most held definitions of one family a document holds: 65,536. A project rule (the native format's global constraints); checked at the door by
/// [`crate::Document::check_limits`].
pub const MAX_DEFINITIONS: usize = 65_536;

/// The prefix of the names of DiaCraft's own `draw:gradient` definitions: a gradient of this name is no other program's.
pub const OWN_GRADIENT_PREFIX: &str = "DiaCraft_20_gradient_20_";

/// The cells directly under a sheet that a held `draw:fill` of a gradient or a picture rests on.
pub const FILL_STYLE_CELLS: [&str; 4] = ["FillPattern", "FillGradientEnabled", "FillGradientDir", "FillGradientAngle"];

/// The sections whose rows such a held value rests on, beside [`FILL_STYLE_CELLS`].
pub const FILL_STYLE_SECTIONS: [&str; 1] = ["FillGradient"];

/// The most levels of lists one paragraph is in: a list is an element of the file's tree, which is not deeper than the container's depth cap (an `.odg` of 200 levels has no
/// paragraph that is more than 100 lists deep).
pub const MAX_LIST_LEVELS: usize = 256;

/// The target of the instruction [`read_here`] makes.
const READ_HERE: &str = "diacraft-read";

/// A held value: the attributes (and the child elements) of one value of a group exactly as the file had them, and the stamp of the cells it stands
/// beside.
///
/// A value that rests on cells and on sections has the one stamp [`crate::stamp_all`] makes of both. A value of the Geometry group that is the kept
/// `draw:enhanced-geometry` holds nothing but its stamp, the element itself staying in the shape's `kept` markup, and a plain shape's outline is an
/// element of the shape's own name holding the outline's attributes. The `.odg` reader copies a value from the shape's own element or automatic
/// style, and never lifts it out of the kept markup.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Held {
    /// The group it belongs to: a grouping only, since each value has a stamp of its own.
    pub group: HeldGroup,
    /// The stamp of the cells this value stands beside, over the cells names for it, as the reader set them: the value is good while
    /// the cells' stamp is this. `None` for a value that is not stamped: the frame's and a circle's centre form, which are judged by the shape's pose on
    /// the page through every enclosing group, a 1-D shape's transform and a connector's route, judged by the ends on the page and the
    /// page's height, and the values R22 says are written as held on every save (a foreign dash, a tab stop, a layer, a connector's type, a corner radius).
    pub stamp: Option<Stamp>,
    /// The attributes, verbatim and in order.
    pub attrs: RawAttrs,
    /// The child nodes, each at its place.
    pub kept: Passthrough,
}

/// A family of named definitions in `office:styles`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DefFamily {
    /// `draw:marker`.
    Marker,
    /// `draw:gradient`.
    Gradient,
    /// `draw:opacity`.
    Opacity,
    /// `draw:hatch`.
    Hatch,
    /// `draw:stroke-dash`.
    StrokeDash,
    /// `draw:fill-image`.
    FillImage,
}

/// A named definition of the document, exactly as written: a marker's view box and path, a gradient's stops. At most [`MAX_DEFINITIONS`] of each family.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Definition {
    /// Its family.
    pub family: DefFamily,
    /// Its `draw:name`, by which shapes name it.
    pub name: Arc<str>,
    /// The element, kept whole: its display name and attributes as written.
    pub element: Arc<RawElement>,
    /// A fill image's bytes, which are a blob in a `.diacraft` file; `None` for every other family.
    pub bytes: Option<Arc<[u8]>>,
}

/// A style element of another family than the model's style sheets (paragraph, text, drawing-page, presentation, default and list styles, data styles),
/// kept whole by family and name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeptStyle {
    /// Its family, as the `.odg` reader writes it: `<container>:<kind>`. The container is `common` (`office:styles`), `auto` (the
    /// `office:automatic-styles` of `content.xml`), `auto-styles` (that of `styles.xml`), `unused` and `unused-styles` (the styles of the two that nothing
    /// names), `repeat` and `repeat-styles` (those that repeat a name) or `master` (a master page that holds no shape, kept whole). The kind is the `style:family` of a `style:style` or a `style:default-style`, or else the element's local name (`list-style`,
    /// `page-layout`, `master-page`, ...). A default style's name is empty.
    pub family: Arc<str>,
    /// Its `style:name`.
    pub name: Arc<str>,
    /// The element, kept whole.
    pub element: Arc<RawElement>,
}

/// The document's ODF data (`Document.ext.odf`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OdfDoc {
    /// The attributes and children of the document that no other field here holds.
    pub kept: Kept,
    /// `mimetype`, as the file had it.
    pub mimetype: Option<Arc<str>>,
    /// The attributes and namespace declarations on the roots of `content.xml`, `styles.xml`, `meta.xml`, `settings.xml` and the manifest, by file.
    pub roots: Vec<(Arc<str>, RawAttrs)>,
    /// The manifest's rows beyond the parts', by the part each names: media type and other attributes.
    pub manifest_rows: Vec<(Arc<str>, RawAttrs)>,
    /// `meta.xml`'s fields that no `DocProps` field reads, in order.
    pub meta: Passthrough,
    /// `settings.xml`, whole.
    pub settings: Option<Arc<RawElement>>,
    /// The named definitions of every family, in file order. At most [`MAX_DEFINITIONS`] of each family.
    pub definitions: Vec<Definition>,
    /// The layer set (`draw:layer-set`), each layer in order with its attributes.
    pub layers: Vec<Arc<RawElement>>,
    /// The other style families, kept whole.
    pub styles: Vec<KeptStyle>,
}

/// A page's ODF data (`Page.ext.odf`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OdfPage {
    /// What the page's markup holds that no other field here does.
    pub kept: Kept,
    /// `draw:master-page-name`.
    pub master_page: Option<Arc<str>>,
    /// The name of the page layout.
    pub layout: Option<Arc<str>>,
    /// The master page's own attributes.
    pub master_page_attrs: RawAttrs,
    /// The layout's properties that no page cell reads.
    pub layout_props: RawAttrs,
    /// The drawing-page style, whole.
    pub drawing_page_style: Option<Arc<RawElement>>,
    /// The unit each length attribute of the page was written in.
    pub units: RawAttrs,
    /// The stamp of the page's cells (size, margins, orientation) when the reader set them.
    pub stamp: Option<Stamp>,
}

/// A style sheet's ODF data (`Style.ext.odf`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OdfStyle {
    /// What the style's markup holds that no other field here does.
    pub kept: Kept,
    /// `style:name`.
    pub name: Option<Arc<str>>,
    /// `style:display-name`.
    pub display_name: Option<Arc<str>>,
    /// `style:parent-style-name`.
    pub parent: Option<Arc<str>>,
    /// `style:family`.
    pub family: Option<Arc<str>>,
    /// The properties of the style that no cell reads, exactly, keyed `<properties element>/<attribute>` as written
    /// (`style:graphic-properties/draw:fill-hatch-name`).
    pub unmapped: RawAttrs,
    /// The unit each length attribute of the style was written in.
    pub units: RawAttrs,
    /// The values the style gives that its cells only approximate (a hatch, a gradient or a picture for a fill, a dash or a marker DiaCraft did not write, a shadow, the text
    /// area's justification and padding and writing mode, a tab stop), each exactly as the file wrote it, with the stamp of the cells of the style it stands beside:
    /// **the same values, held in the same way, as a shape's own automatic style gives the shape** ([`OdfShape::held`]), for a common style a shape names.
    pub held: Vec<Held>,
    /// The values the style's paragraph and text properties give that its `Paragraph` and `Character` cells (row 0) only approximate (an alignment spelled `start`, a line
    /// spacing, an underline's colour and a style other than `solid`, a lowercase transform, a position in percent), each exactly as the file wrote it, with its own stamp:
    /// the values [`OdfTextStyle::held`] holds for a paragraph or a run that names an automatic style, for a common style.
    pub text_held: Vec<HeldStyleValue>,
}

/// A shape's ODF data (`Shape.ext.odf`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OdfShape {
    /// What the shape's markup holds that no other field here does.
    pub kept: Kept,
    /// The automatic style the shape named (`draw:style-name`).
    pub style_name: Option<Arc<str>>,
    /// The shape's held values, one for each group at the most.
    pub held: Vec<Held>,
    /// The unit each length attribute of the shape was written in (`px`, `cm`), **only where no cell spells it**, as in every other `units` list. A
    /// cell's own unit is the unit of the length it was read from, so a list holds another unit than the cell's, or `px`, which a cell has none for.
    pub units: RawAttrs,
    /// Whether the shape was read from `styles.xml`, on a master page: the automatic styles its markup and its text name are that part's, whatever page it is on now. `false` for a shape of
    /// `content.xml`, and for one no file gave.
    pub in_styles: bool,
}

/// A row's ODF data (`Row.ext.odf`): a `Connection` row's glue point, or a text row's automatic style.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OdfRow {
    /// What the row's markup holds that no other field here does.
    pub kept: Kept,
    /// The automatic style a paragraph or run named.
    pub style_name: Option<Arc<str>>,
    /// The row's held value (a glue point's).
    pub held: Option<Held>,
}

/// A held value of a paragraph's or a run's style: attributes of the style exactly as written (the table of "held in the style", say `fo:text-align`
/// spelled `start`, or an underline's colour and width), with a stamp of its own over the cells of the paragraph's or the run's row that its keeping rests
/// on. It is no member of a [`HeldGroup`]: paragraph and run styles are held by name, not in the groups; its group is a [`TextGroup`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HeldStyleValue {
    /// The group of cells the value rests on: the stamp is [`crate::held::stamp::stamp_text_group`] of the row for it.
    pub group: TextGroup,
    /// The stamp of the cells this value stands beside, as the reader set them: the value is good while the row's stamp for its group is this. `None` for a
    /// value that is not stamped.
    pub stamp: Option<Stamp>,
    /// The attributes, verbatim and in order.
    pub attrs: RawAttrs,
    /// The child nodes, each at its place.
    pub kept: Passthrough,
}

/// What an `.odg` named for **one paragraph or one run** of a text: the automatic style it names, held
/// for that paragraph or run and never for the `Paragraph` or `Character` row it reads as, since paragraphs whose styles resolve alike share one row and
/// may name different styles.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OdfTextStyle {
    /// The `style:name` the `text:p` or `text:span` names. `None` is "named none", which is held too: with a `stamp`, the paragraph or run names none
    /// while its row holds the cells it was read with.
    pub name: Option<Arc<str>>,
    /// The stamp of the paragraph's or the run's row, as read, by [`crate::held::stamp::stamp_text_row`]: the splice writer's key of the row (each cell's value text and
    /// unit verbatim, and not the row's `IX`, which the engine numbers anew when it formats part of a text). The name is written while the row is as read, and
    /// otherwise a style of the row's mapped attributes is.
    pub stamp: Option<Stamp>,
    /// The style's held values, each with a stamp of its own (the per-cell keeps inside a style).
    pub held: Vec<HeldStyleValue>,
}

/// One run of a paragraph, by where it lies in the paragraph's characters.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OdfRun {
    /// Where the run starts and ends in the paragraph's characters (the file's paragraph, as the reader found it; the unit is the character): the writer's
    /// paragraph plan compares them.
    pub from: u32,
    /// See `from`.
    pub to: u32,
    /// The style the run's `text:span` names, and its held values. Empty for a run that is not a `text:span`.
    pub style: OdfTextStyle,
    /// The element the run is made of when it is not a plain `text:span`: its name and its attributes as the file had them, **without the style name a
    /// span's `style` holds and without its children**, which are the paragraph's characters and the runs inside this one. A `text:span` with an attribute besides its style
    /// name (`text:class-names`), a hyperlink (`text:a`), a field the model has no cell for (`text:title`, a date that is fixed) and a field it has one for, any other
    /// element of the paragraph's text: **the run is the characters the element shows**, and runs nest by where they lie. `None` for a `text:span` that has no other attribute.
    /// **A page number, page count, file name, date or time that holds an element, and white space (`text:s`, `text:tab`, `text:line-break`) that says more than its characters, hold all their
    /// children**, the characters among them: no run is made of what is inside one.
    pub element: Option<Arc<RawElement>>,
}

/// The lists round a paragraph, at one depth: the `text:list` and the `text:list-item` or `text:list-header` the paragraph is in, **each held by the paragraph
/// that opens it and `None` for the paragraphs that continue it**. Each is the element's name and attributes as the file had them (`text:style-name`, `text:continue-numbering`,
/// `text:start-value`, `xml:id`), **with the children of it that hold no paragraph** (another program's element, a soft page break, an empty item), whole and in order. The children that were read
/// between two of them are said by their number ([`read_here`]); those after the last are not.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OdfListLevel {
    /// The `text:list` this paragraph opens at this depth.
    pub list: Option<Arc<RawElement>>,
    /// The `text:list-item` or `text:list-header` this paragraph opens at this depth.
    pub item: Option<Arc<RawElement>>,
}

/// One paragraph of **the file**: a `text:p` it had, in the file's order, and its runs. It is no paragraph of the text's parts (the `n`th stretch between U+000A):
/// those change with every edit, and the writer's paragraph plan matches the file's paragraphs to them by content when it saves (`Text.ext`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OdfParagraph {
    /// The style the `text:p` names, and its held values.
    pub style: OdfTextStyle,
    /// The stamp of the paragraph's characters when read: with `runs` and the rows' stamps, how the writer tells a paragraph an edit touched from one it
    /// did not (a retext adds `draw:auto-grow-height` only for a paragraph it edits).
    pub characters: Option<Stamp>,
    /// The runs the paragraph's `text:span`s and other elements gave, in the order they begin (an outer run before an inner one that begins where it does).
    pub runs: Vec<OdfRun>,
    /// The element of the paragraph when it is not a `text:p` with no attribute but its style name: a `text:h` (its `text:outline-level`), or a `text:p` with
    /// `text:class-names` or `xml:id`. Its name and attributes as the file had them, **without the style name `style` holds and without its children**.
    pub element: Option<Arc<RawElement>>,
    /// The lists the paragraph is in, outermost first: at most [`MAX_LIST_LEVELS`]. A paragraph of no list has none. **A list or an item that holds no paragraph is not one of them**: it stands beside the paragraphs, in the element round it.
    pub levels: Vec<OdfListLevel>,
}

/// A text's ODF data (`Text.ext.odf`): what the paragraphs and runs of its markup named, held **per paragraph and per run**, and what its markup held that
/// no other field here does. **It is the file's, and an edit of the text carries it forward**: the paragraphs are the file's, in its order, and the writer
/// matches them to the text's by content when it saves (`write/runs.rs`, `plan`), so an edit of one paragraph, or a newline typed before another, leaves the
/// held styles of the rest as they were. A text made new starts with none. They are held here and not on the rows, since paragraphs and runs
/// that resolve alike share one row.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OdfText {
    /// What the text's markup holds that no other field here does.
    pub kept: Kept,
    /// The file's paragraphs, in the file's order, one for each `text:p` it had: not the paragraphs of the text's parts, which the writer matches them to by
    /// content.
    pub paragraphs: Vec<OdfParagraph>,
}

impl Shape {
    /// Whether an `.odg` gave the shape, its text or its picture data that is held as ODF's: one that holds none names no automatic style.
    pub fn holds_odf(&self) -> bool {
        fn holds<T: Default + Clone + PartialEq>(ext: &Ext<T>) -> bool {
            ext.get().is_some_and(|data| data.odf != T::default())
        }
        holds(&self.ext)
            || self.text.as_deref().is_some_and(|text| holds(&text.ext))
            || self.foreign.as_deref().is_some_and(|foreign| holds(&foreign.ext))
    }
}

/// The node that stands in a held list or item for `count` children in a row that were read: the paragraphs of the text hold them. (An instruction, which no child of a list is held as.)
pub fn read_here(count: usize) -> RawNode {
    RawNode::Pi { target: Arc::from(READ_HERE), data: Arc::from(count.to_string()) }
}

/// How many children in a row `node` stands for, when it is one that [`read_here`] makes.
pub fn count_read_here(node: &RawNode) -> Option<usize> {
    match node {
        RawNode::Pi { target, data } if &**target == READ_HERE => data.parse().ok(),
        _ => None,
    }
}

/// The stamp the `.odg` reader sets beside a held fill's style, as the cells and rows of `sheet` are now: equal to the held value's while they are as read.
pub fn fill_style_stamp(sheet: &Sheet) -> Stamp {
    stamp_all(&[stamp_cells(sheet, &FILL_STYLE_CELLS), stamp_sections(sheet, &FILL_STYLE_SECTIONS)])
}

/// The first value of the fill's group in `held` (a shape's or a style's) that has an attribute of the local name `local`, and its value. The names are
/// as the file wrote them, and the reader holds only attributes of the `draw` namespace here, so the local name is enough.
pub fn held_fill_attr<'h>(held: &'h [Held], local: &str) -> Option<(&'h Held, &'h str)> {
    held.iter()
        .filter(|h| h.group == HeldGroup::Fill)
        .find_map(|h| h.attrs.iter().find(|(name, _)| local_name(name) == local).map(|(_, value)| (h, value)))
}
