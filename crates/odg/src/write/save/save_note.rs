//! What a save said.

use std::fmt;

/// What a save said. A `page` is the page's place in the file, from 0; the words count the pages from 1.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SaveNote {
    /// The package holds a signature file and the save changed the drawing: the signature no longer matches it. The file is kept as it was.
    SignatureStale,
    /// A shape's `draw:transform` held a shear, a scale or a matrix, which the save dropped by writing the transform whole.
    ShearDropped { page: usize, shape: u32 },
    /// A connector's route in the model could not be written as a path: its path is the file's own.
    RouteNotWritten { page: usize, shape: u32 },
    /// The same for a connector the file holds no path (`svg:d`) of: there is none to keep, and another program draws its own between the ends.
    RouteNotWrittenNoPath { page: usize, shape: u32 },
    /// A connector was routed anew in a part of ODF 1.0 or 1.1 (or one that declares no version), which has no place for a connector's path (`svg:d`, `svg:viewBox`) or
    /// its skew: the save wrote the connector's ends and left those out, and one the file had is taken out, so the file's reader draws the route its own way
    /// (the connector rows are for 1.2 and later).
    RouteDroppedForVersion { page: usize, shape: u32 },
    /// A new connector draws no line, or more than one (a gap in it, two sections, a line that is not shown), which the one path of a `draw:connector` cannot say: the file has the connector's ends, its
    /// glue and its look with no path, and what it draws rides in DiaCraft's data, which DiaCraft reads and another program does not.
    PathNotWritten { page: usize, shape: u32 },
    /// `meta.xml` could not be changed (it is too large, or is not a part the writer edits): it is the file's own, with its old generator.
    MetaNotUpdated,
    /// A new shape held what a new shape of this writer cannot: the model keeps it, and the file has none of it. A copy of a shape the
    /// reader read carries attributes and child elements of the file's own that the model has no field for, and a shape can hold the text of
    /// `Data1` to `Data3` and data of a kind of its own (`foreign`). The counts are of what the shape held beside what this save writes: the
    /// attributes and the elements it writes itself (the style, the layer, the ends, the geometry) and the ids it never copies are not among them.
    NewShapeUnwritten { page: usize, shape: u32, attributes: usize, elements: usize, data: bool, foreign: bool },
    /// A new shape's outline is not one the writer writes as a path: the file holds a rectangle on its frame as the native outline, and the shape's own
    /// outline as tier 2, which DiaCraft reads and another program does not.
    OutlineApproximated { page: usize, shape: u32 },
    /// **A shape of a kind the file has an element of its own for** (a callout, a dimension line, a 3-D scene, a form control) **is written as a custom shape in its place** (
    /// bullet on objects written again, item 4): its element cannot say what the drawing holds now (a text added to it, an outline drawn on it, a change of its dimension), or none is
    /// held, or it is a form control, which is never written again. The custom shape keeps what the element held in DiaCraft's data, and LibreOffice draws a plain shape in its place.
    ObjectStandIn { page: usize, shape: u32 },
    /// **A turned 3-D scene whose fit LibreOffice makes is not predicted** (a perspective scene with no `dr3d:vrp`, an extrusion with a back scale, a scene in a scene, a solid or an outline the writer
    /// cannot read) **is written with its turn in the upright box of the turned frame** (the bullet on objects written again, item 5): LibreOffice may draw it stretched.
    SceneTurnApproximate { page: usize, shape: u32 },
    /// Outlines of new shapes were written as rectangles because a file that held them all as paths could not be read back: a reader keeps at most [`Limits::max_items`](crate::limits::Limits::max_items) items, and each point of a
    /// path is a row and two cells of its model. The shapes get their real outlines in the order of the pages until the room is used, and the ones after it are written as rectangles
    /// with their outlines in DiaCraft's data; each has its [`SaveNote::OutlineApproximated`], and this one note says how many they are.
    OutlinesOverBudget { shapes: usize },
    /// **The memory a save may hold did not hold the read that tells where the file puts the parts of the groups this save wrote**, so the file has no record of their places (`member-positions`). A part
    /// that another program moves inside the box of its group is then not told from one it left alone, and DiaCraft's formula puts it back. One note for the save.
    MemberPlacesNotRecorded,
    /// A new shape's line is drawn with a master as its pattern (`LinePattern` 254): the file holds a solid line in the line's colour for programs other than
    /// DiaCraft, and the pattern rides in DiaCraft's data, which DiaCraft reads.
    LinePatternSolid { page: usize, shape: u32 },
    /// Shapes of a page whose own style carries a DiaCraft id that an earlier shape carries too, which is what a LibreOffice copy and paste, or a
    /// conversion to curves, makes: they are read from their native markup alone and hold none of DiaCraft's data.
    DuplicateIds { page: usize, shapes: Vec<u32>, count: usize },
    /// A text field of a paragraph written whole had its characters changed, so the paragraph holds them as plain text and the field's element is not in the file
    /// (item 4). `element` is the field's name in the text namespace, as the standard names it (`author-name`). **One note for each kind of
    /// field in a shape, however many of that kind changed** (a text can hold a million of them): a shape has at most as many
    /// notes as the standard has names for a field.
    FieldWritten { page: usize, shape: u32, element: &'static str },
    /// A group's own frame is not kept: it is not the box of its members (a size it was held to by `LockCalcWH` after a member moved out or turned, a margin, or a pin set
    /// away from the middle), and a `draw:g` has no frame of its own, so the save wrote the group as its members and the file reads the group back as their box.
    /// **One note for each such group, new or already in the file** (a group of the file that a save changed something under, whose frame the model
    /// has held to a size), in the order the page holds them. `glued` are the connectors glued to the group itself (the first [`MOST_GLUED_NAMED`](crate::write::MOST_GLUED_NAMED), in the order of their
    /// `ID`s) and `glued_total` how many there are: a connection point of the group moves to the box, and a connector's end stays where it was in the file.
    GroupFrameNotKept { page: usize, shape: u32, glued: Vec<u32>, glued_total: usize },
    /// New groups of the page are one-dimensional shapes (a line or a connector that holds shapes: a block arrow, a bus). A `draw:g` has members and no ends, so another program shows what each draws, and
    /// neither its ends nor what they are glued to; DiaCraft reads both from the group's entry in its document file. One note for a page, with how many there are and how many
    /// of their ends are glued.
    LineGroups { page: usize, groups: usize, glued: usize },
    /// Connections of the page that no element of an `.odg` says (a line glued to a guide, a shape glued to a guide, a second place for one end): the file has each shape where it is, and the connection
    /// rides in DiaCraft's data, which DiaCraft reads and another program does not. One note for a page, with how many the save put there.
    GlueByData { page: usize, rows: usize },
    /// The same connections in a flat drawing, which has no place for them: the file has each shape where it is, and no connection. One note for a page, with how many.
    GlueLeftOut { page: usize, rows: usize },
    /// The model holds ODF data of the document that a save from the model alone does not write yet: fill images (a package entry the definition's bytes make, which has no manifest row here),
    /// the automatic styles of the shapes' own families that no shape written takes up, and pieces of the document's containers a part made has no place for. The model keeps them; the file
    /// has none of them. **The named definitions but fill images, the layer set, the other style families and the pages' master pages are written.** `layers` counts the layers left out
    /// because their kept markup uses a prefix that nothing binds.
    /// The model keeps what is not written, and a save says it and never leaves it out without a word.
    DocumentDataUnwritten { definitions: usize, layers: usize, styles: usize, containers: usize },
    /// A new object frame (a chart, a table, an embedded file) has a text with words. A frame round an object has no place for them, so another program does not show them; DiaCraft reads them from its
    /// own data in the file.
    ObjectWords { page: usize, shape: u32 },
    /// A field of a shape's text that the `.odg` has no element for the reader would read back as a field (a page name, a shape data field, a field that shows a cell's value, a date or time
    /// the document calculates): the save wrote **the characters it shows now, as plain text**. The field itself rides in DiaCraft's extension, which DiaCraft
    /// reads and another program does not. One note for each shape that has any, with how many.
    FieldAsText { page: usize, shape: u32, fields: usize },
    /// Elements round the runs of a shape's text that the file held (a link, a span with an attribute of its own) were **not written**: each crosses another element of its
    /// paragraph (a file's elements nest), or is nested deeper than the files DiaCraft reads allow, or is in a paragraph with more runs than is matched. Their characters are written, with the
    /// runs' formatting, and the elements are in the model only. One note for each shape that has any, with how many.
    TextElementsNotWritten { page: usize, shape: u32, elements: usize },
    /// Elements of the text of a shape that the file held (a link, a field, a span or paragraph with an attribute of its own, a mark) use a namespace prefix that nothing binds where they are
    /// written, so the model writer **could not write them as they were**: an element that is a run of the text is left out, and one that is a paragraph, a span, a list or
    /// a field is written without its attributes. The characters are written all the same, and the elements are in the model only. One note for each shape that has any, with how many.
    /// (A prefix an element above declared on its own start tag is declared again on each element that uses it when the file is read, so this is for a prefix nothing binds: one
    /// the file itself left unbound, or one the drawing holds without its declaration.)
    TextMarkupUnbound { page: usize, shape: u32, elements: usize },
    /// The properties of an automatic text or paragraph style of the file held attributes that no cell reads and that the model writer **could not write**: a name that is no
    /// qualified name, a value XML cannot hold, a prefix nothing binds, or one the writer has for another namespace. The rest of what such a style kept is written, each attribute where it was.
    /// One note for the save, with how many.
    StyleAttributesNotWritten { attributes: usize },
    /// The drawing holds data of the VSDX format that an `.odg` has no place for, and the file carries it: on the shapes' own styles, in DiaCraft's document
    /// file and in the entries of its own folder. `classes` are the kinds of it, in plain words; `document_level` says that some of it is in the document file and the folder, which a program that
    /// edits the drawing may keep or drop **whole** (the manifest's row of the folder keeps it through a LibreOffice save, but what is kept is judged against the drawing it now sits in, and an item
    /// that no longer matches is dropped); `macros` and `objects` say that a macro project or embedded objects ride as bytes.
    Carried { classes: Vec<&'static str>, document_level: bool, macros: bool, objects: bool },
    /// The caller chose to leave out the macro project of the other format ([`WriteOptions::drop_macros`](crate::write::WriteOptions::drop_macros)): the number of its parts that were left out of the file.
    MacroProjectLeftOut { parts: usize },
}

impl SaveNote {
    /// A word for a harness to compare.
    pub fn class(&self) -> &'static str {
        match self {
            SaveNote::SignatureStale => "signature_stale",
            SaveNote::ShearDropped { .. } => "shear_dropped",
            SaveNote::RouteNotWritten { .. } | SaveNote::RouteNotWrittenNoPath { .. } => "route_not_written",
            SaveNote::RouteDroppedForVersion { .. } => "route_dropped_for_version",
            SaveNote::PathNotWritten { .. } => "path_not_written",
            SaveNote::MetaNotUpdated => "meta_not_updated",
            SaveNote::NewShapeUnwritten { .. } => "new_shape_unwritten",
            SaveNote::OutlineApproximated { .. } => "outline_approximated",
            SaveNote::ObjectStandIn { .. } => "object_stand_in",
            SaveNote::SceneTurnApproximate { .. } => "scene_turn_approximate",
            SaveNote::OutlinesOverBudget { .. } => "outlines_over_budget",
            SaveNote::MemberPlacesNotRecorded => "member_places_not_recorded",
            SaveNote::LinePatternSolid { .. } => "line_pattern_solid",
            SaveNote::DuplicateIds { .. } => "duplicate_ids",
            SaveNote::FieldWritten { .. } => "field_written",
            SaveNote::GroupFrameNotKept { .. } => "group_frame_not_kept",
            SaveNote::LineGroups { .. } => "line_groups",
            SaveNote::GlueByData { .. } => "glue_by_data",
            SaveNote::GlueLeftOut { .. } => "glue_left_out",
            SaveNote::DocumentDataUnwritten { .. } => "document_data_unwritten",
            SaveNote::ObjectWords { .. } => "object_words",
            SaveNote::FieldAsText { .. } => "field_as_text",
            SaveNote::TextElementsNotWritten { .. } => "text_elements_not_written",
            SaveNote::TextMarkupUnbound { .. } => "text_markup_unbound",
            SaveNote::StyleAttributesNotWritten { .. } => "style_attributes_not_written",
            SaveNote::Carried { .. } => "carried",
            SaveNote::MacroProjectLeftOut { .. } => "macro_project_left_out",
        }
    }
}

impl SaveNote {
    /// The page the note names, when it names one. The match names every note, so that a new note says whether it has a page.
    fn page_mut(&mut self) -> Option<&mut usize> {
        match self {
            SaveNote::ShearDropped { page, .. }
            | SaveNote::RouteNotWritten { page, .. }
            | SaveNote::RouteNotWrittenNoPath { page, .. }
            | SaveNote::RouteDroppedForVersion { page, .. }
            | SaveNote::PathNotWritten { page, .. }
            | SaveNote::ObjectWords { page, .. }
            | SaveNote::DuplicateIds { page, .. }
            | SaveNote::NewShapeUnwritten { page, .. }
            | SaveNote::LineGroups { page, .. }
            | SaveNote::GlueByData { page, .. }
            | SaveNote::GlueLeftOut { page, .. }
            | SaveNote::GroupFrameNotKept { page, .. }
            | SaveNote::OutlineApproximated { page, .. }
            | SaveNote::ObjectStandIn { page, .. }
            | SaveNote::SceneTurnApproximate { page, .. }
            | SaveNote::LinePatternSolid { page, .. }
            | SaveNote::FieldWritten { page, .. }
            | SaveNote::TextElementsNotWritten { page, .. }
            | SaveNote::TextMarkupUnbound { page, .. }
            | SaveNote::FieldAsText { page, .. } => Some(page),
            SaveNote::SignatureStale
            | SaveNote::MetaNotUpdated
            | SaveNote::DocumentDataUnwritten { .. }
            | SaveNote::Carried { .. }
            | SaveNote::OutlinesOverBudget { .. }
            | SaveNote::MemberPlacesNotRecorded
            | SaveNote::MacroProjectLeftOut { .. }
            | SaveNote::StyleAttributesNotWritten { .. } => None,
        }
    }
}

impl fmt::Display for SaveNote {
    /// Words and numbers, never a name from the file.
    #[expect(clippy::too_many_lines, reason = "message table: one arm per message")]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // A person counts the pages from 1, as the engine's own notes of the same save do.
        let mut counted = self.clone();
        if let Some(page) = counted.page_mut() {
            *page = page.saturating_add(1);
        }
        match &counted {
            SaveNote::SignatureStale => write!(f, "the drawing is signed and was changed, so the signature no longer matches it"),
            SaveNote::ShearDropped { page, shape } => {
                write!(f, "shape {shape} on page {page} was sheared or scaled by its transform, which the save wrote without")
            }
            SaveNote::RouteNotWritten { page, shape } => {
                write!(f, "the route of connector {shape} on page {page} could not be written, and the file's own is kept")
            }
            SaveNote::RouteNotWrittenNoPath { page, shape } => write!(
                f,
                "the route of connector {shape} on page {page} could not be written: the file holds no path for it, so another program draws its own between the ends"
            ),
            SaveNote::RouteDroppedForVersion { page, shape } => write!(
                f,
                "the route of connector {shape} on page {page} was not written: the part is ODF 1.0 or 1.1 (or declares no version), which has no place for a connector's path, so the save wrote the connector's ends and left its path and skew out"
            ),
            SaveNote::PathNotWritten { page, shape } => write!(
                f,
                "connector {shape} on page {page} does not draw one line, so the file has no path for it: other programs draw a line of their own between its ends, and DiaCraft reads what it draws from the data kept with it"
            ),
            SaveNote::ObjectWords { page, shape } => write!(
                f,
                "the words on the embedded object of shape {shape} on page {page} are not shown by other programs, which have no place for them; DiaCraft reads them from its own data in the file"
            ),
            SaveNote::MetaNotUpdated => write!(f, "the document's meta part could not be changed, and keeps its generator"),
            SaveNote::DocumentDataUnwritten { definitions, layers, styles, containers } => {
                unwritten_data(f, [*definitions, *layers, *styles, *containers])
            }
            SaveNote::DuplicateIds { page, shapes, count } => duplicate_ids(f, *page, shapes, *count),
            SaveNote::NewShapeUnwritten { page, shape, attributes, elements, data, foreign } => {
                unwritten_of_shape(f, (*page, *shape), (*attributes, *elements), (*data, *foreign))
            }
            SaveNote::LineGroups { page, groups, glued } => line_groups(f, *page, *groups, *glued),
            SaveNote::GlueByData { page, rows } => no_place_for_glue(
                f,
                (*page, *rows),
                "an OpenDocument drawing: other programs show each shape where it is and do not hold it there, and DiaCraft reads what holds it from its own data in the file",
            ),
            SaveNote::GlueLeftOut { page, rows } => no_place_for_glue(
                f,
                (*page, *rows),
                "a flat drawing (.fodg): each shape is where it was, and nothing holds it there when the file is opened again (save the drawing as .odg to keep what holds it)",
            ),
            SaveNote::GroupFrameNotKept { page, shape, glued, glued_total } => frame_not_kept(f, (*page, *shape), glued, *glued_total),
            SaveNote::Carried { classes, document_level, macros, objects } => carried(f, classes, *document_level, *macros || *objects),
            SaveNote::OutlineApproximated { page, shape } => write!(
                f,
                "new shape {shape} on page {page} has an outline that is written as a rectangle for programs other than DiaCraft, which read its own outline from the data kept with it"
            ),
            SaveNote::ObjectStandIn { page, shape } => write!(
                f,
                "shape {shape} on page {page} is written as a custom shape in place of its own element (a callout, a dimension line, a 3-D scene or a form control): LibreOffice draws a plain shape in its place, and DiaCraft reads what the element held from the data kept with it"
            ),
            SaveNote::SceneTurnApproximate { page, shape } => {
                write!(f, "shape {shape} on page {page}: LibreOffice may draw this turned 3-D scene stretched (its box could not be worked out)")
            }
            SaveNote::OutlinesOverBudget { shapes } => write!(
                f,
                "{shapes} {} written as {} for programs other than DiaCraft, which keeps its own outlines: with every outline as a path, the file takes more memory than DiaCraft gives to a save or to an open",
                if *shapes == 1 { "outline is" } else { "outlines are" },
                if *shapes == 1 { "a rectangle" } else { "rectangles" }
            ),
            SaveNote::MemberPlacesNotRecorded => write!(
                f,
                "the places of the parts of grouped shapes were not recorded, because checking them takes more memory than a save may hold: the drawing is saved whole, but if another program moves a part inside its group, DiaCraft may put the part back"
            ),
            SaveNote::LinePatternSolid { page, shape } => write!(
                f,
                "new shape {shape} on page {page} has a line drawn with a pattern from a stencil: other programs show it as a solid line, and DiaCraft reads the pattern from the data kept with it"
            ),
            SaveNote::FieldWritten { page, shape, element } => write!(
                f,
                "the characters of a text:{element} field in shape {shape} on page {page} changed (and those of every other field of that kind that changed there), so the save wrote them as plain text, and the field's element is not in the file"
            ),
            SaveNote::MacroProjectLeftOut { parts } => {
                write!(
                    f,
                    "the macro project of the other format was left out of the file at your choice: {parts} part{} not written",
                    if *parts == 1 { " was" } else { "s were" }
                )
            }
            SaveNote::TextElementsNotWritten { page, shape, elements } => write!(
                f,
                "{elements} element{} round runs of the text of shape {shape} on page {page} {} not written: each crosses another element of its paragraph, is nested deeper than the files DiaCraft reads allow, or is in a paragraph with too many runs to match, so the save wrote the characters with the runs' formatting and left {} out",
                if *elements == 1 { "" } else { "s" },
                if *elements == 1 { "was" } else { "were" },
                if *elements == 1 { "it" } else { "them" }
            ),
            SaveNote::TextMarkupUnbound { page, shape, elements } => {
                let (noun, uses, they, them, were) =
                    if *elements == 1 { ("element", "uses", "it is", "it", "it was") } else { ("elements", "use", "they are", "them", "they were") };
                write!(
                    f,
                    "{elements} {noun} of the text of shape {shape} on page {page} {uses} a namespace prefix that nothing binds where {they} written, so the save could not write {them} as {were}: a link, a field or a mark is left out, a paragraph, span or list is written without its attributes, and the characters are written all the same"
                )
            }
            SaveNote::StyleAttributesNotWritten { attributes } => write!(
                f,
                "{attributes} attribute{} of the formatting of the text styles of the drawing could not be written as the file had {}: a name that is no qualified name, a value XML cannot hold, or a prefix that nothing binds or that this part has for another namespace, so the save wrote the rest of each style and left {} out",
                if *attributes == 1 { "" } else { "s" },
                if *attributes == 1 { "it" } else { "them" },
                if *attributes == 1 { "it" } else { "them" }
            ),
            SaveNote::FieldAsText { page, shape, fields } => {
                let (noun, have, show, the_field_is) = if *fields == 1 {
                    ("field", "has", "it shows", "the field itself is")
                } else {
                    ("fields", "have", "they show", "the fields themselves are")
                };
                write!(
                    f,
                    "{fields} {noun} of shape {shape} on page {page} {have} no element in an .odg that is read back as a field, so the save wrote the characters {show} now as plain text: {the_field_is} in DiaCraft's data, which another program does not read"
                )
            }
        }
    }
}

/// What the document holds that the save does not write, each kind with its count.
fn unwritten_data(f: &mut fmt::Formatter<'_>, [definitions, layers, styles, containers]: [usize; 4]) -> fmt::Result {
    let held: Vec<String> = [
        (definitions, "named definition", "named definitions"),
        (layers, "layer of the layer set", "layers of the layer set"),
        (styles, "style element of another family", "style elements of other families"),
        (containers, "piece of the containers' markup", "pieces of the containers' markup"),
    ]
    .into_iter()
    .filter(|(n, _, _)| *n > 0)
    .map(|(n, one, many)| format!("{n} {}", if n == 1 { one } else { many }))
    .collect();
    write!(f, "the document holds {} that this save does not write: the drawing keeps them, and the file does not", held.join(", "))
}

/// The shapes read without DiaCraft's data because an earlier one has their id.
fn duplicate_ids(f: &mut fmt::Formatter<'_>, page: usize, shapes: &[u32], count: usize) -> fmt::Result {
    let named: Vec<String> = shapes.iter().map(u32::to_string).collect();
    let more = count.saturating_sub(shapes.len());
    write!(
        f,
        "{count} shape{} on page {page} (shapes {}{}) hold{} a DiaCraft id that an earlier shape holds, as a copy made by another program does, and are read without DiaCraft's data",
        if count == 1 { "" } else { "s" },
        named.join(", "),
        if more > 0 { format!(" and {more} more") } else { String::new() },
        if count == 1 { "s" } else { "" }
    )
}

/// What a new shape held that the save does not write: its attributes and elements, its data and data of a kind of its own.
fn unwritten_of_shape(
    f: &mut fmt::Formatter<'_>,
    (page, shape): (usize, u32),
    (attributes, elements): (usize, usize),
    (data, foreign): (bool, bool),
) -> fmt::Result {
    let plural = |n: usize, one: &str, many: &str| format!("{n} {}", if n == 1 { one } else { many });
    let mut held: Vec<String> = Vec::new();
    if attributes > 0 {
        held.push(plural(attributes, "attribute", "attributes"));
    }
    if elements > 0 {
        held.push(plural(elements, "element", "elements"));
    }
    if data {
        held.push("shape data (Data1 to Data3)".to_owned());
    }
    if foreign {
        held.push("foreign data".to_owned());
    }
    write!(
        f,
        "new shape {shape} on page {page} held {} that this save does not write: the drawing keeps them, and the file does not",
        held.join(", ")
    )
}

/// The lines and connectors that the file has as groups.
fn line_groups(f: &mut fmt::Formatter<'_>, page: usize, groups: usize, glued: usize) -> fmt::Result {
    let one = groups == 1;
    write!(
        f,
        "{groups} {} of page {page} {}: other programs show what {} and not {}",
        if one { "line or connector" } else { "lines or connectors" },
        if one { "holds shapes of its own, so the file has it as a group" } else { "hold shapes of their own, so the file has each as a group" },
        if one { "it draws" } else { "they draw" },
        if one { "its two ends" } else { "their two ends" },
    )?;
    if glued > 0 {
        write!(f, ", nor the shapes {glued} of the ends {} joined to", if glued == 1 { "is" } else { "are" })?;
    }
    write!(f, "; DiaCraft reads them from its own data in the file")
}

/// The connections of a page that a drawing of this form has no element for, with what `form` says of it.
fn no_place_for_glue(f: &mut fmt::Formatter<'_>, (page, rows): (usize, usize), form: &str) -> fmt::Result {
    let (noun, has) = if rows == 1 { ("connection", "has") } else { ("connections", "have") };
    write!(f, "{rows} {noun} of page {page} (a shape or an end held by a guide, or an end glued in a second place) {has} no place in {form}")
}

/// The group whose frame the file reads back as the box of its members, with the connectors glued to it.
fn frame_not_kept(f: &mut fmt::Formatter<'_>, (page, shape): (usize, u32), glued: &[u32], glued_total: usize) -> fmt::Result {
    write!(
        f,
        "the frame of group {shape} on page {page} is not kept: it is not the box of the group's members (a size it was held to, a margin, or a pin set away from the middle), and a drawing file has no place for a group's frame, so the file holds the group as its members and reads it back as their box"
    )?;
    if glued_total > 0 {
        let named: Vec<String> = glued.iter().map(u32::to_string).collect();
        let more = glued_total.saturating_sub(glued.len());
        let (name, end) = if glued_total == 1 {
            ("the connector glued", "keeps its end where it was")
        } else {
            ("the connectors glued", "keep their ends where they were")
        };
        write!(
            f,
            "; {name} to the group itself ({}{}) {end} in the file, and the group's connection points are on the box",
            named.join(", "),
            if more > 0 { format!(" and {more} more") } else { String::new() }
        )?;
    }
    Ok(())
}

/// The kinds of data of the other format that ride in the file; `bytes` says that a macro project or embedded objects are among them.
fn carried(f: &mut fmt::Formatter<'_>, classes: &[&'static str], document_level: bool, bytes: bool) -> fmt::Result {
    write!(
        f,
        "this drawing has data an OpenDocument drawing has no place for ({}): DiaCraft keeps it inside the file and reads it back",
        classes.join(", ")
    )?;
    // What a LibreOffice save does with it was measured (26.8.2.2): it kept the data on shapes, and DiaCraft's folder and document file byte for
    // byte in 129 of 145 null saves, because the manifest lists the folder with a media type; another program may keep it or not. What that program changes wins where DiaCraft can tell.
    write!(
        f,
        "; another program that saves the file may keep this data or leave it out, and what that program changes in the drawing wins where DiaCraft can tell"
    )?;
    if document_level {
        write!(f, " (DiaCraft reads each piece of its own folder of document data back only while it still matches the drawing)")?;
    }
    if bytes {
        write!(f, "; the macro project and the embedded objects are kept as bytes and are never run or opened")?;
    }
    Ok(())
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/write/save/save_note/tests.rs"]
mod tests;
