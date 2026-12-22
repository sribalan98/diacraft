//! Convert to Group: pictures and plain shapes become groups of editable shapes.
//!
//! The rules are in `docs/commands/shapes.md`, "Convert to Group". An SVG picture is read by the
//! reader a paste uses (`diacraft_svg::read`) and its shapes are brought in as a paste brings another drawing's; a metafile is
//! converted from the display list the page draws it from (`convert_group/metafile.rs`); what reached the picture by its `ID` reaches the group, as
//! for Change Shape (`change_ids.rs`); an instance of a master is converted only with `break_master` (`crate::draw::local::unlink_master`,
//! [`breaks_a_master`]). At most [`MAX_PICTURES`] pictures and [`MAX_BYTES`] of their files go in one call, their shapes and segments held to the
//! reader's budgets for one read, and nothing is written until every picture has been read.

mod metafile;
mod object;
mod phases;
mod spent;

use std::sync::Arc;

use diacraft_calc::Changes;
use diacraft_doc::cells_of;
use diacraft_doc::standin::Original;
use diacraft_doc::{
    Cell, CellAddr, Document, Links, Resolver, Row, RowKey, Section, SectionKey, Shape, ShapeList, ShapeRef, ShapeType, Sheet, SheetRef, Source,
    Value,
};
use diacraft_svg::read::{Limits, ReadError, Selection, Stretch, read as read_svg, read_stretched};

use crate::draw::change::kept_cell;
use crate::draw::connector_split::is_connector;
use crate::draw::layers::{self, Locks};
use crate::draw::local::unlink_master;
use crate::draw::protect::{self, Lock, Passed, Why, passed_words};
use crate::draw::read::Reader;
use crate::draw::scan::Named;
use crate::draw::settle::commit;
use crate::draw::worked::Worked;
use crate::draw::{Problem, require_page, shape_mut};
use metafile::Notes;
use spent::Spent;

/// The most pictures one call converts.
pub const MAX_PICTURES: usize = 1_024;

/// The most bytes of SVG and metafiles one call reads, all its pictures together (the same picture shown twice counts twice, as it is read twice): four times the most one SVG may be.
pub const MAX_BYTES: u64 = 4 * Limits::CEILING.max_input_bytes as u64;

/// Cells of a picture's frame, which the group takes.
const FRAME: [&str; 10] = ["PinX", "PinY", "Width", "Height", "LocPinX", "LocPinY", "Angle", "FlipX", "FlipY", "ResizeMode"];

/// The other cells of a picture that the group takes: its layers, its tooltip, the block of its text and its protection cells.
const CARRIED: [&str; 38] = [
    "LayerMember",
    "Comment",
    "TxtPinX",
    "TxtPinY",
    "TxtLocPinX",
    "TxtLocPinY",
    "TxtWidth",
    "TxtHeight",
    "TxtAngle",
    "LeftMargin",
    "RightMargin",
    "TopMargin",
    "BottomMargin",
    "VerticalAlign",
    "TextBkgnd",
    "TextBkgndTrans",
    "TextDirection",
    "LockWidth",
    "LockHeight",
    "LockAspect",
    "LockMoveX",
    "LockMoveY",
    "LockRotate",
    "LockBegin",
    "LockEnd",
    "LockDelete",
    "LockSelect",
    "LockFormat",
    "LockCustProp",
    "LockTextEdit",
    "LockVtxEdit",
    "LockCrop",
    "LockGroup",
    "LockCalcWH",
    "LockReplace",
    "LockFromGroupFormat",
    "LockThemeColors",
    "LockThemeEffects",
];

/// The sections of a picture whose rows the group takes.
const ROWS: [&str; 3] = ["Property", "User", "Hyperlink"];

/// The sections that style a picture's text, which go with it.
const TEXT_SECTIONS: [&str; 4] = ["Character", "Paragraph", "Tabs", "Field"];

/// The most rows of one section that are carried.
const MAX_ROWS: usize = 1_024;

/// Closer than this to the box the picture's own crop is no crop.
const SAME: f64 = 1.0e-6;

/// The words that begin why a shape that is no picture is not turned into a group ((B)).
const PLAIN_ONLY: &str = "Convert to Group takes plain shapes drawn on the page";

/// A picture or a plain shape that became a group.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Converted {
    /// The `ID` it had.
    pub picture: u32,
    /// The `ID` of the group that takes its place: the same for a plain shape, which keeps its own.
    pub group: u32,
    /// How many shapes the group holds, at every depth: none for a plain shape.
    pub shapes: usize,
}

/// What a conversion did.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Outcome {
    pub converted: Vec<Converted>,
    /// The shapes left as they are, each with the words of why.
    pub skipped: Vec<(u32, String)>,
    /// What was drawn differently, once for each kind with a count, and what else the person should know.
    pub notes: Vec<String>,
    /// The highest `ID` given on the page.
    pub highest: u32,
}

/// What a picture is read as.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Form {
    Svg,
    /// An EMF, an EMF+ or a WMF, by its bytes.
    Metafile,
}

/// A picture to convert.
struct Wanted {
    media: Arc<diacraft_doc::Media>,
    form: Form,
    /// What the shape holds besides its picture, in a word, when it stands for something of another program.
    object: Option<&'static str>,
}

/// What a shape named is.
enum Kind {
    Picture(Wanted),
    /// A plain shape, with its name: converted when no picture is named with it ((B)).
    Plain(String),
    /// A plain shape that is an instance of a master, with its name: converted as a plain shape is when the call breaks the link.
    Instance(String),
    /// Left as it is.
    Skip(Skip),
}

/// Why a shape is left as it is.
struct Skip {
    /// The words `skipped` gives it beside a picture that is converted.
    says: String,
    /// The words it is given when no picture is named, when they say more than `says`: they name the case it is ((B)). A call that converts nothing is refused in these.
    refuses: Option<String>,
    /// Whether a Protection lock is the why (a call that is refused whole for one ends as every refusal by a lock ends: [`protect::CLEAR_LOCK`]).
    by_protection: bool,
}

/// One picture read, and where its shapes go.
struct Read {
    id: u32,
    at: ShapeRef,
    made: Made,
    /// What the picture's shape held besides it, in words, which is gone with it.
    gone: Option<String>,
    /// Where the lower-left corner of the image box is in the picture's own frame.
    offset: (f64, f64),
    cropped: bool,
}

/// The shapes a picture made, on a page the size of its image box, and what was drawn differently.
struct Made {
    document: Document,
    page: u32,
    ids: Vec<u32>,
    notes: Notes,
}

/// Where the shapes of a picture go: its image box in drawing units, and drawing units to an inch of paper.
#[derive(Clone, Copy)]
struct Place {
    image: (f64, f64),
    per_inch: f64,
}

impl Skip {
    fn new(says: String) -> Skip {
        Skip { says, refuses: None, by_protection: false }
    }

    /// A shape that is no picture and cannot be turned into a group, with the case `why`.
    fn not_picture(name: &str, why: &str) -> Skip {
        Skip { refuses: Some(format!("{PLAIN_ONLY}; {why}")), ..Skip::new(format!("{name} is not a picture")) }
    }
}

/// Why the shape at `at`, which holds no picture, is not turned into a group: `None` for a plain shape, what the reference application was read to convert.
fn not_plain(reader: &Reader<'_>, shape: &Shape, at: &ShapeRef, name: &str) -> Option<String> {
    if shape.kind == ShapeType::Group || !shape.children.is_empty() {
        Some(format!("{name} is a group already"))
    } else if shape.kind == ShapeType::Guide {
        Some(format!("{name} is a guide"))
    } else if shape.kind != ShapeType::Shape || shape.foreign.is_some() {
        Some(format!("{name} is an object, not a plain shape"))
    } else if at.path.len() > 1 {
        Some(format!("{name} is in a group"))
    } else if reader.is_one_d(&SheetRef::Shape(at.clone())) && is_connector(reader, &SheetRef::Shape(at.clone())) {
        Some(format!("{name} is a connector"))
    } else {
        None
    }
}

/// What the picture `media` is read as: `None` for one that does not convert.
fn form_of(media: &diacraft_doc::Media) -> Option<Form> {
    if Original::of_media(media) == Some(Original::Svg) {
        return Some(Form::Svg);
    }
    diacraft_metafile::sniff(&media.bytes).map(|_| Form::Metafile)
}

/// What a picture shape holds besides its picture: an object or ink of another program.
fn object_of(shape: &Shape) -> Option<&'static str> {
    let kind = shape.foreign.as_ref().and_then(|f| f.attr("ForeignType"));
    if kind == Some("Ink") {
        return Some("ink");
    }
    (crate::across::hold::is_vsdx_object(shape) || crate::across::hold::is_odf_object(shape)).then_some("object")
}

/// The word of the format of a picture that does not convert, with its article.
fn format_words(media: &diacraft_doc::Media) -> String {
    if diacraft_doc::standin::is_webp(&media.bytes) {
        return "a WebP".to_owned();
    }
    match crate::draw::pictures::inspect(&media.bytes).map(|info| info.format.word().to_ascii_uppercase()) {
        // "an EMF" is read letter by letter; the others begin with a consonant sound.
        Ok(word) if word == "EMF" => format!("an {word}"),
        Ok(word) => format!("a {word}"),
        Err(_) => "a picture of another type".to_owned(),
    }
}

fn classify(doc: &Document, reader: &Reader<'_>, worked: &Worked<'_>, locks: &mut Locks, page: u32, id: u32, at: &ShapeRef) -> Result<Kind, Problem> {
    let shape = doc.shape(at).ok_or_else(|| Problem::failed("the shape went away"))?;
    let name = protect::name_of(doc, at, id);
    // A shape on a locked layer is left as it is whatever it is, in the words of the lock, as every command that names shapes does.
    if let Some(layer) = locks.of(worked, page, shape, || SheetRef::Shape(at.clone()))? {
        return Ok(Kind::Skip(Skip::new(layers::locked_words(id, &layer))));
    }
    let Some(media) = shape.foreign.as_ref().and_then(|f| f.picture.as_ref()) else {
        return Ok(match not_plain(reader, shape, at, &name) {
            Some(why) => Kind::Skip(Skip::not_picture(&name, &why)),
            None if shape.master.is_some() || shape.master_shape.is_some() => Kind::Instance(name),
            None => Kind::Plain(name),
        });
    };
    let object = object_of(shape);
    let Some(form) = form_of(media) else {
        let word = format_words(media);
        let what = object.map_or_else(|| format!("the picture {name} is"), |object| format!("the {object} in {name} shows"));
        return Ok(Kind::Skip(Skip::new(format!("{what} {word}: Convert to Group converts only SVG, EMF and WMF pictures"))));
    };
    let sheet = SheetRef::Shape(at.clone());
    let passed = if protect::is_on(reader, &sheet, Lock::Delete) {
        // The convert takes the picture away, as a delete does: the words `shape.delete` gives.
        Some((Passed { id, name: name.clone(), why: Why::Own(Lock::Delete) }, "deleted"))
    } else {
        // A picture inside a group whose members are locked.
        protect::locked_group_above(doc, reader, at).map(|group| (Passed { id, name: name.clone(), why: Why::InGroup { group } }, "converted"))
    };
    if let Some((passed, done)) = passed {
        return Ok(Kind::Skip(Skip { by_protection: true, ..Skip::new(passed_words(&[passed], done).unwrap_or_default()) }));
    }
    Ok(Kind::Picture(Wanted { media: Arc::clone(media), form, object }))
}

/// B: turns each of the plain shapes into a group of no members: its kind changes and nothing else of it, but an instance first loses its master, keeping what it gave.
fn convert_plain(doc: &mut Document, page: u32, plain: &[(u32, ShapeRef)], outcome: &mut Outcome) -> Result<(), Problem> {
    let mut changed = Vec::new();
    for (id, at) in plain {
        if doc.shape(at).is_some_and(|shape| shape.master.is_some() || shape.master_shape.is_some()) {
            changed.extend(unlink_master(doc, page, at)?);
        }
        shape_mut(doc, page, &at.path).ok_or_else(|| Problem::failed("the shape went away"))?.kind = ShapeType::Group;
        outcome.converted.push(Converted { picture: *id, group: *id, shapes: 0 });
    }
    if !changed.is_empty() {
        commit(doc, page, &Changes { cells: changed, ..Changes::default() })?;
    }
    Ok(())
}

/// What each shape of `ids` (distinct, on `page`) is.
fn kinds_of(doc: &Document, page: u32, ids: &[u32]) -> Result<Vec<(u32, ShapeRef, Kind)>, Problem> {
    let named = Named::of(doc, page, ids.iter().copied())?;
    let reader = Reader::new(doc);
    let worked = Worked::new(doc);
    let mut locks = Locks::default();
    let mut kinds = Vec::with_capacity(ids.len());
    for id in ids {
        let at = named.require(*id)?;
        let kind = classify(doc, &reader, &worked, &mut locks, page, *id, &at)?;
        kinds.push((*id, at, kind));
    }
    Ok(kinds)
}

/// Whether Convert to Group of the shapes `ids` of `page` with `break_master` would break one of them from its master, which the window asks the person about first. Never with a
/// picture that converts among them, since the call then converts pictures; and no for shapes that cannot be looked at, which the command refuses in its own words.
pub fn breaks_a_master(doc: &Document, page: u32, ids: &[u32]) -> bool {
    let ids = crate::draw::scan::distinct(ids);
    if ids.len() > MAX_PICTURES {
        return false;
    }
    kinds_of(doc, page, &ids).is_ok_and(|kinds| {
        !kinds.iter().any(|(_, _, kind)| matches!(kind, Kind::Picture(_))) && kinds.iter().any(|(_, _, kind)| matches!(kind, Kind::Instance(_)))
    })
}

/// The words of a read that gives no shapes.
fn cannot(name: &str, why: &ReadError) -> Problem {
    let words = match why {
        ReadError::Unsupported { features } => {
            let kinds: Vec<&str> = features.iter().map(|f| f.words()).collect();
            let list = match kinds.split_last() {
                Some((last, rest)) if !rest.is_empty() => format!("{} and {last}", rest.join(", ")),
                _ => kinds.join(", "),
            };
            format!("its SVG uses {list}, which has no editable form, so it stays a picture")
        }
        ReadError::Empty => "its SVG draws nothing".to_owned(),
        why => why.to_string(),
    };
    unconverted(name, &words)
}

/// The refusal of a picture that cannot be converted, and why.
fn unconverted(name: &str, why: &str) -> Problem {
    Problem::failed(format!("the picture {name} cannot be converted: {why}"))
}

/// The number of a cell of the picture, 0 when it holds none.
fn number(reader: &Reader<'_>, at: &ShapeRef, name: &str) -> f64 {
    reader.number(&SheetRef::Shape(at.clone()), name)
}

/// Reads the picture at `at` and lays its shapes on its image box.
fn read_one(doc: &Document, page: u32, id: u32, at: ShapeRef, wanted: &Wanted, spent: &mut Spent) -> Result<Read, Problem> {
    let media = &wanted.media;
    let name = protect::name_of(doc, &at, id);
    spent.bytes = spent.bytes.saturating_add(media.bytes.len() as u64);
    if spent.bytes > MAX_BYTES {
        return Err(Problem::failed(format!(
            "the pictures hold more than {} MiB between them, and Convert to Group reads no more in one step: convert fewer at a time",
            MAX_BYTES / (1024 * 1024)
        )));
    }
    let reader = Reader::new(doc);
    let (width, height) = (number(&reader, &at, "Width"), number(&reader, &at, "Height"));
    let given = |name: &str, whole: f64| {
        let v = number(&reader, &at, name);
        if v.is_finite() && v > 0.0 { v } else { whole }
    };
    let image = (given("ImgWidth", width), given("ImgHeight", height));
    let offset = (number(&reader, &at, "ImgOffsetX"), number(&reader, &at, "ImgOffsetY"));
    if !(image.0 > 0.0 && image.1 > 0.0 && offset.0.is_finite() && offset.1.is_finite()) {
        return Err(unconverted(&name, "it has no size"));
    }
    let cropped = offset.0 < -SAME || offset.1 < -SAME || offset.0 + image.0 > width + SAME || offset.1 + image.1 > height + SAME;
    // Drawing units to a paper inch: line weights and text are on paper, and the box is in drawing units.
    let place = Place { image, per_inch: crate::draw::units_per_inch(doc, page) };
    let made = match wanted.form {
        Form::Svg => svg_shapes(media, &name, place, spent)?,
        Form::Metafile => metafile::read(&media.bytes, place, spent).map_err(|why| match why {
            metafile::Refusal::Words(why) => unconverted(&name, &why),
            metafile::Refusal::Budget(problem) => problem,
        })?,
    };
    let gone = wanted.object.map(|object| format!("the {object} in {name} is gone: its picture became shapes"));
    Ok(Read { id, at, made, gone, offset, cropped })
}

/// The shapes of an SVG laid on `place`.
fn svg_shapes(media: &diacraft_doc::Media, name: &str, place: Place, spent: &mut Spent) -> Result<Made, Problem> {
    let Place { image, per_inch: k } = place;
    let first = read_svg(&media.bytes, &Limits::default()).map_err(|why| cannot(name, &why))?;
    spent.shapes = spent.shapes.saturating_add(first.work.shapes);
    spent.segments = spent.segments.saturating_add(first.work.path_segments);
    spent.check()?;
    let (sx, sy) = (image.0 / first.size.0, image.1 / first.size.1);
    let (px, py) = (sx / k, sy / k);
    if !(sx.is_finite() && sy.is_finite() && sx > 0.0 && sy > 0.0 && px > 0.0 && py > 0.0) {
        return Err(unconverted(name, "its size is not one its SVG can be laid on"));
    }
    let close = |a: f64| (a - 1.0).abs() < 1.0e-9;
    let selection = if close(sx) && close(sy) && close(px) && close(py) {
        first
    } else {
        let stretch = Stretch { x: sx, y: sy, lengths: px.min(py), fine: px.max(py) };
        read_stretched(&media.bytes, &Limits::default(), stretch).map_err(|why| cannot(name, &why))?
    };
    let Selection { document, page, ids, notes, .. } = selection;
    Ok(Made { document, page, ids, notes: Notes::of_reader(&notes) })
}

/// A copy of the picture's cell `name` for the group: its own as it is, one it inherits as the value it has.
fn carried_cell(res: &Resolver<'_>, sheet: &SheetRef, name: &str) -> Option<Cell> {
    let found = res.resolve(sheet, &CellAddr::direct(name))?;
    if found.formula.source == Source::Local {
        return found.formula.cell.cloned();
    }
    kept_cell(&found)
}

/// The rows of `name` the picture has, each cell its own as it is and one it inherits as the value it has. `Err` with the count when the picture has more rows than are carried.
fn carried_rows(res: &Resolver<'_>, sheet: &SheetRef, name: &str) -> Result<Option<Section>, usize> {
    let key = SectionKey::new(name, None);
    let Some(rows) = res.effective_rows_within(sheet, &key, MAX_ROWS) else { return Ok(None) };
    let rows = rows?;
    if rows.is_empty() {
        return Ok(None);
    }
    let mut section = Section::new(name, None);
    for row in rows {
        let cells = cells_of(row.cells.iter().filter_map(|(n, found)| kept_cell(found).map(|c| (n.clone(), c))));
        let mut made = Row { cells, row_type: row.row_type.clone(), ..Row::default() };
        match &row.key {
            RowKey::Name(n) => made.name = Some(Arc::clone(n)),
            RowKey::Ix(ix) => made.ix = Some(*ix),
        }
        section.rows.push(Arc::new(made));
    }
    Ok(Some(section))
}

/// The group that takes the picture's place: the picture's frame, what it carried and `members`, holding the picture's `ID` until what named it is followed.
fn group_of(doc: &Document, at: &ShapeRef, id: u32, members: Vec<Arc<Shape>>) -> Result<Shape, Problem> {
    let picture = doc.shape(at).ok_or_else(|| Problem::failed("the picture went away"))?;
    let res = Resolver::new(doc);
    let of = SheetRef::Shape(at.clone());
    let mut sheet = Sheet { links: Links { line: Some(0), fill: Some(0), text: Some(0) }, ..Sheet::default() };
    for name in FRAME.iter().chain(CARRIED.iter()) {
        if let Some(cell) = carried_cell(&res, &of, name) {
            sheet.set_cell(&CellAddr::direct(name), cell)?;
        }
    }
    for section in ROWS {
        match carried_rows(&res, &of, section) {
            Ok(Some(rows)) => sheet.sections.push(Arc::new(rows)),
            Ok(None) => {}
            Err(count) => {
                let name = protect::name_of(doc, at, id);
                return Err(Problem::failed(format!(
                    "the picture {name} has {count} rows in its {section} section, and Convert to Group carries at most {MAX_ROWS} of them"
                )));
            }
        }
    }
    if picture.text.is_some() {
        sheet.sections.extend(picture.sheet.sections.iter().filter(|s| TEXT_SECTIONS.contains(&s.name.as_str())).cloned());
    }
    sheet.check_limits()?;
    Ok(Shape { kind: ShapeType::Group, sheet: Arc::new(sheet), children: ShapeList::from_vec(members), text: picture.text.clone(), ..Shape::new(id) })
}

/// How many shapes are at and below `shape`.
fn count_below(shapes: &[Arc<Shape>]) -> usize {
    let mut count = 0_usize;
    let mut stack: Vec<&Shape> = shapes.iter().map(Arc::as_ref).collect();
    while let Some(shape) = stack.pop() {
        count = count.saturating_add(1);
        stack.extend(shape.children.iter().map(Arc::as_ref));
    }
    count
}

/// Moves the shapes at the top of a read by `offset`, from the read's page into the picture's frame.
fn offset_members(members: &mut [Arc<Shape>], offset: (f64, f64)) -> Result<(), Problem> {
    for member in members {
        let member = Arc::make_mut(member);
        let sheet = Arc::make_mut(&mut member.sheet);
        for (name, by) in [("PinX", offset.0), ("PinY", offset.1)] {
            let held = sheet.cell(name).cloned().ok_or_else(|| Problem::failed("a shape of the picture has no pin"))?;
            let at = held.value.as_ref().and_then(Value::number).ok_or_else(|| Problem::failed("a shape of the picture has no pin"))?;
            let moved = crate::draw::checked(name, at + by)?;
            let mut cell = Cell::constant(Value::from_text(&crate::stencil::number_text(moved)));
            cell.unit.clone_from(&held.unit);
            sheet.set_cell(&CellAddr::direct(name), cell)?;
        }
    }
    Ok(())
}

/// The cells of the frames the groups hold, so that what reads one is worked out again.
fn frame_changes(doc: &Document, groups: &[ShapeRef]) -> Vec<(SheetRef, CellAddr)> {
    groups
        .iter()
        .filter(|at| doc.shape(at).is_some())
        .flat_map(|at| FRAME.iter().map(|name| (SheetRef::Shape(at.clone()), CellAddr::direct(name))))
        .collect()
}

/// Converts the SVG and metafile pictures among `ids` of `page` into groups. The new groups and their shapes take `ID`s above `above` and above every `ID` of the page. A
/// refusal leaves the document as it was (the caller edits a copy). `break_master` lets an instance of a master be converted, losing its link.
pub fn convert_to_group(doc: &mut Document, page: u32, ids: &[u32], above: u32, break_master: bool) -> Result<Outcome, Problem> {
    require_page(doc, page)?;
    let ids = crate::draw::scan::distinct(ids);
    if ids.is_empty() {
        return Err(Problem::bad("`ids` must name a shape at least"));
    }
    if ids.len() > MAX_PICTURES {
        return Err(Problem::bad(format!("`ids` names {} shapes, and at most {MAX_PICTURES} are converted at once", ids.len())));
    }
    let mut outcome = Outcome::default();
    let kinds = kinds_of(doc, page, &ids)?;
    let pictures = phases::pictures_named(&kinds);
    let Some(wanted) = phases::collect_wanted(doc, page, kinds, pictures, break_master, &mut outcome)? else {
        return Ok(outcome);
    };
    phases::convert_pictures(doc, page, wanted, above, &mut outcome)?;
    Ok(outcome)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/group/convert_group/tests.rs"]
mod tests;
