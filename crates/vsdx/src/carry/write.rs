//! Making the items of a model: the part of the carrier that writes. See the module documentation of `carry`.
//!
//! [`build`] walks the model once and makes an item for the document and for each page, master, style and shape that holds something that rides (`shell.rs`), each with the stamp of
//! the native outputs it sits beside (`stamp.rs`). It makes no part and no relationship: [`Built`] says what the writers (`write/from_model/model.rs` and `write/beside_pages/diacraft.rs`) must make, the
//! bytes by their number, and [`Built::name_blobs`] puts the `Id` of each relationship in the document item once the writer has made them.
//!
//! **Cost.** One walk of the model: each shape once, each distinct sheet once (`Sheets`, `SheetStamps`), each part, custom property and face once; the shapes of a page that has
//! items are walked a second time to find a key that two shapes share, counting only the keys that have an item. An item's bytes are counted as it is made
//! (`diacraft_sheetxml::model::written_len`), and the walk ends in words when they pass what a part of the file may hold: **a drawing of a million shapes is never turned into a
//! tree of a million items before it is refused**.

mod built;
mod no_blobs;

pub(crate) use built::Built;
use no_blobs::NoBlobs;

use std::collections::{HashMap, HashSet};
use std::hash::Hash;
use std::sync::Arc;

use diacraft_doc::data_sets::SourceKind;
use diacraft_doc::standin::Original;
use diacraft_doc::{Document, Format, MAX_SHAPE_DEPTH, Master, Page, Part, RawElement, RawNode, Shape, ShapeList, is_macro_part, is_object_part};
use diacraft_opc::xml::{El, Node};
use diacraft_sheetxml::model::{BlobId, CodecError, MemBlobs, encode, encode_master, encode_page, encode_shape, encode_style};

use super::shell::{self, Sheets};
use super::stamp::{self, SheetStamps};
use super::{Kind, Natively, put_text};
use crate::write::WriteError;

/// The most bytes one part of DiaCraft's may have: the package's cap for a part.
const MAX_PART_BYTES: u64 = diacraft_container::limits::MAX_PART_BYTES;

/// The longest name a style is keyed by; a style with a longer one is keyed by its `ID`.
const MAX_KEY_NAME_BYTES: usize = 4096;

/// A byte string that rides in a part of its own.
pub(crate) struct Blob {
    pub media_type: String,
    pub bytes: Arc<[u8]>,
}

/// A picture item: its place among the items, the shape it names, the picture it stands for and the number of its original among the blobs.
struct PictureItem {
    item: usize,
    place: PicturePlace,
    media: Arc<diacraft_doc::Media>,
    blob: usize,
}

/// What happens to a macro project of the other format: it rides into a type that allows one, the caller chose to leave it out, or the type cannot hold one.
#[derive(Clone, Copy)]
pub(crate) enum MacroRule {
    /// The type written allows macro projects: they ride.
    Carry,
    /// The caller chose to leave them out where the type does not allow them.
    Drop,
    /// The type does not allow them and the caller did not choose to leave them out.
    NotAllowed,
}

/// A page or a master whose carried item is made.
enum PageOrMaster<'a> {
    Page(&'a Page),
    Master(&'a Master),
}

type R<T> = Result<T, WriteError>;

/// The shape a picture item names: whether it is a master's, the page or master's `ID` and the shape's `ID`.
pub(crate) type PicturePlace = (bool, u32, u32);

/// A shape that holds something that rides: the shape, the places of its text's parts that ride, and its shell.
type Found<'a> = (&'a Shape, Vec<(u32, u32)>, Shape);

impl MacroRule {
    /// The rule of a type that allows macros when `carry`, and of a caller that chose `drop` where it does not.
    pub(crate) fn of(carry: bool, drop: bool) -> MacroRule {
        if carry {
            MacroRule::Carry
        } else if drop {
            MacroRule::Drop
        } else {
            MacroRule::NotAllowed
        }
    }
}

/// Whether a part of `len` bytes is past the package's cap for one: **one byte over is over**.
fn too_large(len: usize) -> bool {
    u64::try_from(len).unwrap_or(u64::MAX) > MAX_PART_BYTES
}

/// How many times each key appears.
fn uses<K: Hash + Eq>(keys: impl Iterator<Item = K>) -> HashMap<K, u32> {
    let mut out = HashMap::new();
    for key in keys {
        *out.entry(key).or_insert(0) += 1;
    }
    out
}

/// Whether `key` appears once.
fn once<K: Hash + Eq>(map: &HashMap<K, u32>, key: &K) -> bool {
    map.get(key).is_some_and(|&count| count == 1)
}

/// Whether `key` appears more than once.
fn many<K: Hash + Eq>(map: &HashMap<K, u32>, key: &K) -> bool {
    map.get(key).is_some_and(|&count| count > 1)
}

/// Why a model's data cannot be carried: the codec's refusal, in the writer's words.
fn refused(e: CodecError) -> WriteError {
    match e {
        CodecError::Limit { .. } => WriteError::Limit("the data of the other format that this drawing carries is past a limit of the file format"),
        CodecError::Malformed { .. } => {
            WriteError::Unsupported("the data of the other format that this drawing carries cannot be written into the file")
        }
        CodecError::Xml(error) => WriteError::Xml { part: "the DiaCraft part".to_owned(), error },
    }
}

/// An item: its wrapper, with its kind and stamp, and the fragment in it.
fn wrap(kind: Kind, keys: &[(&str, String)], fp: Option<diacraft_doc::stamp::Stamp>, fragment: El, places: &[(u32, u32)]) -> El {
    let mut attrs = vec![("kind".to_owned(), kind.word().to_owned())];
    attrs.extend(keys.iter().map(|(k, v)| ((*k).to_owned(), v.clone())));
    if let Some(fp) = fp {
        attrs.push(("fp".to_owned(), fp.text()));
    }
    let mut children = vec![Node::El(fragment)];
    for (n, k) in places {
        children.push(Node::El(El {
            name: "at".to_owned(),
            attrs: vec![("n".to_owned(), n.to_string()), ("k".to_owned(), k.to_string())],
            children: Vec::new(),
        }));
    }
    El { name: super::ITEM.to_owned(), attrs, children }
}

/// Whether the part is a macro project of the other format, by its role or by its name.
fn is_macro(part: &Part) -> bool {
    part.format != Format::Vsdx && is_macro_part(part)
}

/// The parts of the other formats that ride, judged: a macro project only into a type that allows macros, a name that no package can hold refused, a name that differs from an earlier
/// one only by case, and a part past the cap of a part. → the parts that ride.
fn parts_that_ride(doc: &Document, rule: MacroRule, natively: &Natively, b: &mut Built) -> R<Vec<Arc<Part>>> {
    let mut out: Vec<Arc<Part>> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    for part in doc.parts.iter().filter(|p| p.format != Format::Vsdx) {
        crate::work::carry_walked(1);
        // An object the save wrote as an embedding is the embedding, and rides nowhere else.
        if natively.parts.contains(&Arc::as_ptr(part).addr()) {
            continue;
        }
        if is_macro(part) {
            match rule {
                MacroRule::Carry => {}
                MacroRule::Drop => {
                    b.macros_dropped.push(part.name.to_string());
                    continue;
                }
                MacroRule::NotAllowed => return Err(WriteError::MacroProject),
            }
        }
        let ok = match part.format {
            Format::Odf => super::odf_entry_name_ok(&part.name),
            _ => super::native_entry_name_ok(&part.name),
        };
        if !ok {
            return Err(WriteError::Carried {
                part: part.name.to_string(),
                why: "its name is not one a package can hold (it reaches outside the package, is empty or is one the package makes itself)",
            });
        }
        if too_large(part.bytes.len()) {
            return Err(WriteError::Carried {
                part: part.name.to_string(),
                why: "it is larger than the 256 MiB a part of a file may be; save the drawing as a .diacraft file to keep it",
            });
        }
        if !seen.insert(part.name.to_ascii_lowercase()) {
            b.warnings.push("a part of the other format was left out: another part has its name, which differs from it at most in case".to_owned());
            continue;
        }
        b.macros |= is_macro(part);
        b.objects |= is_object_part(part);
        out.push(Arc::clone(part));
    }
    if !b.macros_dropped.is_empty() {
        let n = b.macros_dropped.len();
        b.warnings.push(format!(
            "the macro project of the other format was left out of the new file, because a file of the type chosen cannot hold one: {n} {} removed",
            if n == 1 { "part" } else { "parts" }
        ));
    }
    Ok(out)
}

/// **The pictures a stand-in shows**: an item for each shape of a page or master whose `ID` is its own there and that shows an SVG or WebP
/// picture the drawing holds a PNG stand-in for, with the original in a part of DiaCraft's own, one for each byte string. A drawing with no stand-in is not walked.
fn picture_items(doc: &Document, page_uses: &HashMap<u32, u32>, master_uses: &HashMap<u32, u32>, b: &mut Built) -> R<()> {
    if doc.stand_ins.is_empty() {
        return Ok(());
    }
    // The blobs that hold an original already, by the allocation and the length of the bytes.
    let mut held: HashMap<(usize, usize), usize> = HashMap::new();
    // The stamp of each PNG, by the allocation and the length of its bytes: shapes that share a picture share its PNG, and it is hashed once for all of them.
    let mut stamps: HashMap<(usize, usize), diacraft_doc::stamp::Stamp> = HashMap::new();
    let pages = doc.pages.iter().filter(|p| once(page_uses, &p.id)).map(|p| (Kind::Picture, p.id, &p.shapes));
    let masters = doc.masters.iter().filter(|m| once(master_uses, &m.id)).map(|m| (Kind::MasterPicture, m.id, &m.shapes));
    let mut shared = 0usize;
    for (kind, of, list) in pages.chain(masters) {
        shared += picture_items_of(doc, kind, of, list, &mut held, &mut stamps, b)?;
    }
    if shared > 0 {
        b.warnings.push(format!(
            "{shared} SVG or WebP pictures are kept as their PNG alone: another shape of the same page or master has the ID of theirs"
        ));
    }
    Ok(())
}

/// The picture items of one page or master whose `ID` is its own: its shapes walked list by list, one item for each shape that shows a stand-in with an original. → how many
/// shapes shared an `ID` with another and were left out.
fn picture_items_of(
    doc: &Document,
    kind: Kind,
    of: u32,
    list: &ShapeList,
    held: &mut HashMap<(usize, usize), usize>,
    stamps: &mut HashMap<(usize, usize), diacraft_doc::stamp::Stamp>,
    b: &mut Built,
) -> R<usize> {
    let mut shared = 0usize;
    let mut found: Vec<&Shape> = Vec::new();
    let mut uses: HashMap<u32, u32> = HashMap::new();
    // List by list, as the items and the parts of the pictures are numbered.
    for (shape, _) in list.walk().list_by_list().to_depth(MAX_SHAPE_DEPTH) {
        *uses.entry(shape.id).or_insert(0) += 1;
        if shape.foreign.as_ref().and_then(|f| f.picture.as_ref()).is_some_and(|m| doc.stand_ins.png(m).is_some()) {
            crate::work::carry_walked(1);
            found.push(shape);
        }
    }
    for shape in found {
        if many(&uses, &shape.id) {
            shared += 1;
            continue;
        }
        let Some(media) = shape.foreign.as_ref().and_then(|f| f.picture.as_ref()) else { continue };
        let (Some(original), Some(png)) = (Original::of_media(media), doc.stand_ins.png(media)) else { continue };
        let blob = match held.get(&(media.bytes.as_ptr() as usize, media.bytes.len())) {
            Some(&blob) => blob,
            None => {
                if too_large(media.bytes.len()) {
                    return Err(WriteError::Limit(
                        "an SVG or WebP picture is larger than the 256 MiB a part of a file may be; save the drawing as a .diacraft file to keep it",
                    ));
                }
                let same = b.blobs.iter().position(|x| x.media_type == original.media_type() && x.bytes == media.bytes);
                let blob = match same {
                    Some(blob) => blob,
                    None => {
                        if b.blobs.len() >= super::MAX_CARRIED_PARTS {
                            return Err(WriteError::Limit(
                                "the drawing carries more SVG and WebP originals and other byte strings than one file can name (30,000); save it as a .diacraft file to keep them",
                            ));
                        }
                        b.blobs.push(Blob { media_type: original.media_type().to_owned(), bytes: Arc::clone(&media.bytes) });
                        b.blobs.len().saturating_sub(1)
                    }
                };
                held.insert((media.bytes.as_ptr() as usize, media.bytes.len()), blob);
                blob
            }
        };
        let fragment = El {
            name: "picture".to_owned(),
            attrs: vec![
                ("part".to_owned(), media.part.to_string()),
                ("type".to_owned(), original.media_type().to_owned()),
                ("size".to_owned(), media.bytes.len().to_string()),
            ],
            children: Vec::new(),
        };
        let fp = *stamps.entry((png.bytes.as_ptr() as usize, png.bytes.len())).or_insert_with(|| {
            crate::work::carry_png_stamped(png.bytes.len());
            diacraft_sheetxml::model::stamp_of_bytes(&png.bytes)
        });
        let item = wrap(kind, &[("of", of.to_string()), ("id", shape.id.to_string())], Some(fp), fragment, &[]);
        let place = (kind == Kind::MasterPicture, of, shape.id);
        b.pictures.push(PictureItem { item: b.items.len(), place, media: Arc::clone(media), blob });
        b.add(item)?;
    }
    Ok(shared)
}

/// The key of a style in an item: **its name, when no other style of the drawing has it**, else its `id` when no other style has that (two styles of a
/// file may share a `Name`, and the `ID` is what the file keys a style by). `None` when both are another's too: the item would name no style, and the style's data is left out.
fn style_keys(style: &diacraft_doc::Style, names: &HashMap<&str, u32>, ids: &HashMap<u32, u32>) -> Option<Vec<(&'static str, String)>> {
    match style.name.as_deref() {
        Some(name) if name.len() <= MAX_KEY_NAME_BYTES && once(names, &name) => {
            let mut holder = El { name: String::new(), attrs: Vec::new(), children: Vec::new() };
            put_text(&mut holder, "name", name);
            Some(holder.attrs.into_iter().map(|(k, v)| (if k == "name" { "name" } else { "name-b64" }, v)).collect())
        }
        _ if once(ids, &style.id) => Some(vec![("id", style.id.to_string())]),
        _ => None,
    }
}

/// How many shapes of a list hold something that rides, members too: the shapes of a page or master whose `ID` another has, whose data is left out with theirs. One walk to the
/// model's depth.
fn shapes_with_data(list: &ShapeList, sheets: &mut Sheets, natively: &Natively) -> usize {
    let mut count = 0usize;
    for (shape, _) in list.walk().to_depth(MAX_SHAPE_DEPTH) {
        crate::work::carry_walked(1);
        if shell::shape_shell(shape, sheets, natively.shapes.contains(&std::ptr::from_ref::<Shape>(shape).addr())).is_some() {
            count = count.saturating_add(1);
        }
    }
    count
}

/// The items of the shapes of one page or master: each shape that holds something that rides, keyed by its `ID`. A shape whose `ID` another shape of the part has is left out and said.
fn shape_items(list: &ShapeList, kind: Kind, of: u32, sheets: &mut Sheets, stamps: &mut SheetStamps, natively: &Natively, b: &mut Built) -> R<()> {
    // The depth is the model's own cap, and a model built in memory may pass it.
    let mut found: Vec<Found<'_>> = Vec::new();
    let mut deeper = false;
    for (shape, depth) in list.walk().to_depth(MAX_SHAPE_DEPTH) {
        crate::work::carry_walked(1);
        if let Some((shell, places)) = shell::shape_shell(shape, sheets, natively.shapes.contains(&std::ptr::from_ref::<Shape>(shape).addr())) {
            found.push((shape, places, shell));
        }
        deeper |= depth.saturating_add(1) == MAX_SHAPE_DEPTH && !shape.children.is_empty();
    }
    if deeper {
        b.warnings.push("shapes nested deeper than a drawing holds them were not carried".to_owned());
    }
    if found.is_empty() {
        return Ok(());
    }
    // A key two shapes share names neither: the items are for the shapes whose `ID` is theirs alone in the part.
    let wanted: HashSet<u32> = found.iter().map(|(s, _, _)| s.id).collect();
    let mut uses: HashMap<u32, u32> = HashMap::with_capacity(wanted.len());
    for (shape, _) in list.walk().to_depth(MAX_SHAPE_DEPTH) {
        crate::work::carry_walked(1);
        if wanted.contains(&shape.id) {
            *uses.entry(shape.id).or_insert(0) += 1;
        }
    }
    let mut shared = 0usize;
    for (shape, places, shell) in found {
        if many(&uses, &shape.id) {
            shared += 1;
            continue;
        }
        let fragment = encode_shape(&shell, &mut NoBlobs).map_err(refused)?;
        let fp = stamp::shape_stamp(shape, stamps);
        let item = wrap(kind, &[("of", of.to_string()), ("id", shape.id.to_string())], Some(fp), fragment, &places);
        b.add(item)?;
    }
    if shared > 0 {
        b.warnings.push(format!("the data of {shared} shapes was left out: another shape of the same page or master has the same ID"));
    }
    Ok(())
}

/// What a VSDX file cannot say of where a data set's rows came from: a text file's delimiter, encoding and full path, and what an import kept.
/// Refresh Data's "show on file open" is the drawing's, and the file has no place for it either: every item says it when it is on.
fn data_source_items(doc: &Document, b: &mut Built) -> R<()> {
    let on_open = doc.data_sets.window().refresh_on_open;
    for set in doc.data_sets.iter() {
        let Some(source) = set.source() else { continue };
        let says_more = on_open || source.kind == SourceKind::Csv || source.columns_kept.is_some() || !source.rows_left_out.is_empty();
        let Some(texts) = crate::parts::data_parts::connection_texts(set).filter(|_| says_more) else { continue };
        let fragment = diacraft_sheetxml::model::encode_data_source(source).map_err(refused)?;
        let mut keys = vec![("id", set.id().to_string())];
        if on_open {
            keys.push(("refresh-on-open", "1".to_owned()));
        }
        b.add(wrap(Kind::DataSource, &keys, Some(stamp::data_source_stamp(&texts)), fragment, &[]))?;
    }
    Ok(())
}

/// The document's item, the item of its parts, the comment threads' item and the items of the data sources, with the blobs they share copied into `b`.
fn document_items(doc: &Document, parts: &[Arc<Part>], sheets: &mut Sheets, b: &mut Built) -> R<()> {
    let mut blobs = MemBlobs::new();
    if let Some(shell) = shell::document_shell(doc, sheets) {
        let encoded = encode(&shell, &mut blobs).map_err(refused)?;
        let item = wrap(Kind::Document, &[], Some(stamp::document_stamp(doc)), encoded.document, &[]);
        b.add(item)?;
    }
    if let Some(shell) = shell::parts_shell(doc, parts) {
        let encoded = encode(&shell, &mut blobs).map_err(refused)?;
        let item = wrap(Kind::Parts, &[], None, encoded.document, &[]);
        b.add(item)?;
    }
    if crate::parts::comments::needs_record(&doc.comments) {
        let mut fragment = El { name: Kind::Comments.fragment().to_owned(), attrs: Vec::new(), children: Vec::new() };
        for (c, _, _) in crate::parts::comments::written(&doc.comments) {
            crate::work::carry_walked(1);
            if let Some(parent) = c.parent {
                fragment.children.push(Node::El(El {
                    name: "link".to_owned(),
                    attrs: vec![("id".to_owned(), c.id.to_string()), ("parent".to_owned(), parent.to_string())],
                    children: Vec::new(),
                }));
            }
        }
        let item = wrap(Kind::Comments, &[], Some(stamp::comments_stamp(&doc.comments)), fragment, &[]);
        b.add(item)?;
    }
    data_source_items(doc, b)?;
    if blobs.len() > super::MAX_CARRIED_PARTS {
        return Err(WriteError::Limit(
            "the drawing carries more byte strings of the other format than one file can name (30,000); save it as a .diacraft file to keep them",
        ));
    }
    for n in 0..blobs.len() {
        let id = BlobId(u32::try_from(n).unwrap_or(u32::MAX));
        if let Some((bytes, media)) = blobs.entry(id) {
            b.blobs.push(Blob { media_type: media.to_owned(), bytes: Arc::clone(bytes) });
        }
    }
    Ok(())
}

/// One page's or master's item, or its data left out when another has its `ID`: → how many items and shapes were left out.
fn page_or_master_items(
    which: PageOrMaster<'_>,
    uses: &HashMap<u32, u32>,
    sheets: &mut Sheets,
    stamps: &mut SheetStamps,
    natively: &Natively,
    b: &mut Built,
) -> R<(usize, usize)> {
    match which {
        PageOrMaster::Page(page) => {
            let shell = shell::page_shell(page, sheets);
            if many(uses, &page.id) {
                return Ok((usize::from(shell.is_some()), shapes_with_data(&page.shapes, sheets, natively)));
            }
            if let Some(shell) = shell {
                let fragment = encode_page(&shell, &mut NoBlobs).map_err(refused)?;
                let item = wrap(Kind::Page, &[("id", page.id.to_string())], Some(stamp::page_stamp(page, stamps)), fragment, &[]);
                b.add(item)?;
            }
            Ok((0, 0))
        }
        PageOrMaster::Master(master) => {
            let shell = shell::master_shell(master, sheets);
            if many(uses, &master.id) {
                return Ok((usize::from(shell.is_some()), shapes_with_data(&master.shapes, sheets, natively)));
            }
            if let Some(shell) = shell {
                let fragment = encode_master(&shell, &mut NoBlobs).map_err(refused)?;
                let item = wrap(Kind::Master, &[("id", master.id.to_string())], Some(stamp::master_stamp(master, stamps)), fragment, &[]);
                b.add(item)?;
            }
            Ok((0, 0))
        }
    }
}

/// The items of the styles, keyed by name or by `ID`: → how many styles that hold data were left out because another has their name or `ID`.
fn style_items(doc: &Document, sheets: &mut Sheets, stamps: &mut SheetStamps, b: &mut Built) -> R<usize> {
    let name_uses: HashMap<&str, u32> = uses(doc.styles.iter().filter_map(|style| style.name.as_deref()));
    let id_uses = uses(doc.styles.iter().map(|style| style.id));
    let mut skipped = 0usize;
    for style in doc.styles.iter() {
        let Some(shell) = shell::style_shell(style, sheets) else { continue };
        let Some(keys) = style_keys(style, &name_uses, &id_uses) else {
            skipped += 1;
            continue;
        };
        let fragment = encode_style(&shell, &mut NoBlobs).map_err(refused)?;
        let item = wrap(Kind::Style, &keys, Some(stamp::style_stamp(style, stamps)), fragment, &[]);
        b.add(item)?;
    }
    Ok(skipped)
}

/// Everything the model carries. `rule` says what a macro project of the other format does: it rides into a type that allows one, is left out at the caller's choice, or refuses the save.
pub(crate) fn build(doc: &Document, rule: MacroRule, natively: &Natively) -> R<Built> {
    let mut b = Built::default();
    let mut sheets = Sheets::default();
    let mut stamps = SheetStamps::default();
    let parts = parts_that_ride(doc, rule, natively, &mut b)?;
    if parts.len() > super::MAX_CARRIED_PARTS {
        return Err(WriteError::Limit(
            "the drawing carries more parts of the other format than one file can name (30,000); save it as a .diacraft file to keep them",
        ));
    }
    // The document, and the parts and custom properties of the other formats, which are their own item: they have no stamp. The two share the numbering of the blobs.
    // The threads of the comments: the replies, which VSDX's comments part has no place for. An item with no link says that the drawing's threads are its comments alone.
    document_items(doc, &parts, &mut sheets, &mut b)?;
    // The pages and the masters, each keyed by its `ID`; an `ID` the document has twice names neither. **What is left out, and said, is only the data such a page or master and its
    // shapes hold**: two that share an `ID` and hold nothing that rides lose nothing, and a save that said they did was a false word.
    let page_uses = uses(doc.pages.iter().map(|page| page.id));
    let master_uses = uses(doc.masters.iter().map(|master| master.id));
    let mut skipped = 0usize;
    let mut shapes_skipped = 0usize;
    for page in doc.pages.iter() {
        let (here, shapes) = page_or_master_items(PageOrMaster::Page(page), &page_uses, &mut sheets, &mut stamps, natively, &mut b)?;
        skipped += here;
        shapes_skipped = shapes_skipped.saturating_add(shapes);
    }
    for master in doc.masters.iter() {
        let (here, shapes) = page_or_master_items(PageOrMaster::Master(master), &master_uses, &mut sheets, &mut stamps, natively, &mut b)?;
        skipped += here;
        shapes_skipped = shapes_skipped.saturating_add(shapes);
    }
    // The styles, keyed by name, or by `ID` where the name is not the style's alone (`style_keys`); a style whose name and `ID` another has too names nothing, and only one that holds data
    // is left out and said.
    skipped += style_items(doc, &mut sheets, &mut stamps, &mut b)?;
    // The shapes.
    for page in doc.pages.iter().filter(|p| once(&page_uses, &p.id)) {
        shape_items(&page.shapes, Kind::Shape, page.id, &mut sheets, &mut stamps, natively, &mut b)?;
    }
    for master in doc.masters.iter().filter(|m| once(&master_uses, &m.id)) {
        shape_items(&master.shapes, Kind::MasterShape, master.id, &mut sheets, &mut stamps, natively, &mut b)?;
    }
    if skipped > 0 {
        b.warnings.push(format!("the data of {skipped} pages, masters or styles was left out: another has the same ID or name"));
    }
    if shapes_skipped > 0 {
        b.warnings.push(format!("the data of {shapes_skipped} shapes was left out: another page or master has the ID of theirs"));
    }
    picture_items(doc, &page_uses, &master_uses, &mut b)?;
    Ok(b)
}

/// Whether two builds carry the same: the same items, and the same bytes in the same parts.
pub(crate) fn same(a: &Built, b: &Built) -> bool {
    a.items == b.items
        && a.blobs.len() == b.blobs.len()
        && a.blobs.iter().zip(&b.blobs).all(|(x, y)| x.media_type == y.media_type && (Arc::ptr_eq(&x.bytes, &y.bytes) || x.bytes == y.bytes))
}

/// The `version` DiaCraft's data states: the attribute called `version` in the prefix of the element's own name.
pub(crate) fn data_version(data: &RawElement) -> Option<&str> {
    let prefix = data.name.split_once(':').map(|(p, _)| p);
    data.attrs.iter().find(|(name, _)| name.split_once(':').map(|(p, _)| p) == prefix && name.rsplit(':').next() == Some("version")).map(|(_, v)| v)
}

/// The `Data` element to write: DiaCraft's own settings as the model holds them (`base`) and the items after them, each named in the prefix of the data. `None` when the model has
/// neither. **The items are written only into data of the version this build writes**; data of another version is kept as it is and `false` says the items were not written.
pub(crate) fn data_element(base: Option<&RawElement>, built: &Built) -> R<(Option<El>, bool)> {
    let items = !built.items.is_empty();
    let writable = base.is_none_or(|b| data_version(b) == Some(diacraft_doc::DIACRAFT_VERSION));
    let mut data = match base {
        Some(base) => match diacraft_sheetxml::passthrough::node_to_tree(&RawNode::Element(base.clone())) {
            Node::El(el) => el,
            _ => return Err(WriteError::Mismatch("the DiaCraft data is not an element")),
        },
        None if items => {
            let mut fresh = El { name: "dc:Data".to_owned(), attrs: Vec::new(), children: Vec::new() };
            fresh.attrs.push(("xmlns:dc".to_owned(), diacraft_doc::DIACRAFT_URN.to_owned()));
            fresh.attrs.push(("dc:version".to_owned(), diacraft_doc::DIACRAFT_VERSION.to_owned()));
            fresh
        }
        None => return Ok((None, false)),
    };
    if items && writable {
        let prefix = data.prefix().to_owned();
        for item in &built.items {
            let mut item = item.clone();
            item.name = super::item_name(&prefix);
            for child in item.children.iter_mut() {
                if let Node::El(e) = child
                    && matches!(e.name.as_str(), "at" | "picture")
                {
                    e.name = if prefix.is_empty() { e.name.clone() } else { format!("{prefix}:{}", e.name) };
                }
            }
            data.children.push(Node::El(item));
        }
    }
    Ok((Some(data), items && writable))
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/vsdx/src/carry/write/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../kani-tests/crates/vsdx/src/carry/write/kani_proofs.rs"]
mod kani_proofs;
