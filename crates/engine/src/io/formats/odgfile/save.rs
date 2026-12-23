//! The save of a drawing that came from an `.odg`: the copy the writer is given, the thumbnail, the writer, and the words.
//!
//! The file that is written, the check of the path, the comparison of the file with what it was and the swap of a temporary file are
//! `cmd/file.rs`'s, as for a VSDX file; this makes the bytes. It writes no file and changes no session.

mod steps;

use std::sync::Arc;

use diacraft_color::Rgba;
use diacraft_doc::Document;
use diacraft_odg::{OriginalPackage, Variant, WriteError, WriteOptions, write_with};
use diacraft_render::export::{encode_png, unpremultiply};
use diacraft_render::{Clock, Limits, Parallel, Renderer, View, default_threads, page_paper_size};

use super::OdgState;
use super::fit_pages::fit_pages;
use super::flatten::{Flat, Flattened, flatten, flatten_model};
use super::hold::held_beside;
use super::note;
use crate::Session;
use crate::across::{self, Carried, Options};
use crate::error::{NotMade, failed};
use crate::file::OpenFile;
use crate::history::History;
use steps::{ModelBase, SaveBase, effects_before, model_base, model_checked, model_notes, model_thumbnail, save_base, save_checked, save_thumbnail};

/// The most fill pattern masters whose tiles a save draws (the writer takes as many, `diacraft_odg::write::tiles::MOST_TILES`).
const MOST_PATTERN_TILES: usize = 256;

/// The most pixels a tile's picture has on its long side.
const TILE_PX: u32 = 256;

/// The most pixels the thumbnail has on its long side (`WriteOptions::thumbnail`: a PNG of at most 256 pixels on its long side).
const THUMBNAIL_PIXELS: f64 = 256.0;

/// The longest message of the writer's the save repeats, in characters: its refusals are a sentence or two, with numbers, and no name from the file.
const MOST_SHOWN: usize = 600;

/// What a refusal tells a person to do, after the cause: take the change back, or **save the drawing as a `.diacraft` file**, which holds all the
/// drawing does (Save As writes a drawing of an `.odg` as `.diacraft` and as a VSDX type, so the words name it). Save into the file is still an
/// `.odg`.
const WAY_OUT: &str = " Undo the change (edit.undo) to save, or use Save As to save the drawing as a .diacraft file, which holds it: a drawing opened from an .odg is saved only as an .odg by Save.";

/// The way out of a refusal when the drawing came from a flat file: the same words, for a flat file's own form, and the other
/// way, which a flat drawing has: Save As writes it as a `.diacraft` file, which holds all the drawing does, so what the flat writer refuses is written there.
const FLAT_WAY_OUT: &str = " Undo the change (edit.undo) to save, or use Save As to save the drawing as a .diacraft file, which holds it: a drawing opened from a flat file is saved only as a flat file by Save.";

/// The way out of a refusal whose cause is an undo, for a flat file: a redo gives the drawing the file has.
const FLAT_WAY_OUT_REDO: &str = " Redo the change you took back (edit.redo) to save, or delete the shape or the page again, or use Save As to save the drawing as a .diacraft file, which holds it: a drawing opened from a flat file is saved only as a flat file by Save.";

/// The way out of a refusal whose cause is an undo of a style sheet the file holds and the save cannot take out of it, for a flat file.
const FLAT_WAY_OUT_REDO_STYLE: &str = " Redo the change you took back (edit.redo) to save, or use Save As to save the drawing as a .diacraft file, which holds it: a drawing opened from a flat file is saved only as a flat file by Save.";

/// The way out of a refusal whose cause is an undo: a shape of the file that an undo put back, with a connector of the file glued to it. The change to take back
/// is the undo, and undoing once more does not save (it goes round: the refusal is the same), so the words name a redo, which gives the drawing the file has, and
/// the other way out, to delete the shape (or the page) again.
const WAY_OUT_REDO: &str = " Redo the change you took back (edit.redo) to save, or delete the shape or the page again, or use Save As to save the drawing as a .diacraft file, which holds it: a drawing opened from an .odg is saved only as an .odg by Save.";

/// What a refusal to save as another kind of document (the writer's `write_media_type`: the file has no place to say it) tells a person to do. The change
/// is not what the save cannot write, so taking it back (`WAY_OUT`) is no way out of it.
const KIND_WAY_OUT: &str = " Nothing was written, and undoing a change does not help: the file this drawing was made from cannot say it is another kind of document. \
     Save it as the kind it is, or start again from another file.";

/// The way out of a refusal whose cause is an undo of a style sheet the file holds and the save cannot take out of it (the writer's words say "taken back by an undo"): a
/// redo gives the drawing the file has: the undo of a saved `theme.apply` is taken out of the file, and this is for what cannot be.
const WAY_OUT_REDO_STYLE: &str = " Redo the change you took back (edit.redo) to save, or use Save As to save the drawing as a .diacraft file, which holds it: a drawing opened from an .odg is saved only as an .odg by Save.";

/// What the writer says of a style sheet an undo took back that it cannot take out of the file.
const STYLE_TAKEN_BACK: &str = "taken back by an undo";

/// The way out a refusal of a save from the model alone tells a person: nothing was written, and a `.diacraft` file holds all that the drawing does (a VSDX type is the other way out: the model
/// writer of it writes a drawing made here). A change is not taken back to save: the drawing is not the file's, and the cause is what it holds, not what was last done to it.
const MODEL_WAY_OUT: &str = " Nothing was written. A .diacraft file holds everything the drawing does: save it as .diacraft, or as a VSDX type (.vsdx), or take out what an .odg cannot say.";

/// What a refusal of a save for another limit of size says after the cause: nothing was written, and, into a file, to undo the change when there is one.
const NOTHING_WRITTEN: &str = " Nothing was written.";
const UNDO_TO_SAVE: &str = " Nothing was written. Undo the change (edit.undo) to save into this file.";

/// The way out of a refusal for the work or memory a save would take, whatever the drawing came from. The command takes it out and names the types that take the drawing first.
pub(crate) const MEMORY_WAY_OUT: &str = " Use Save As to save the drawing as a .diacraft file, which holds it.";

/// What part of the memory a save from the model alone may hold the flattened copies of the engine's shapes may take: a third (see [`save_model`]).
const COPY_SHARE: u64 = 3;

/// The classes a route the save kept or wrote no path for leaves alone: the connector's geometry, its connection points and the formulas that follow from them.
const ROUTE: u32 = crate::check::Class::Geometry.bit() | crate::check::Class::Connections.bit() | crate::check::Class::Formulas.bit();

/// The most characters of a page's name a refusal repeats: the name is a file's, and as long as the file made it.
const MOST_PAGE_NAME: usize = 40;

/// What the engine holds beside the drawing a save is given: the undo history, whose earlier versions of the drawing the writer's gate cannot see, the drawing as the file was last read or saved
/// (the check after the save asks it which shapes the save rewrote), and the time of the save, which an edited save and every Save As (`save_as`) write as the drawing's modified time
/// (`None` writes none).
#[derive(Clone, Copy, Default)]
pub(crate) struct Beside<'a> {
    pub history: Option<&'a History>,
    pub baseline: Option<&'a Document>,
    pub modified: Option<&'a Arc<str>>,
    pub save_as: bool,
}

/// What a save made.
pub(crate) struct Saved {
    /// The package.
    pub bytes: Vec<u8>,
    /// Where each shape of the model is in `bytes`: what the next save maps the model by.
    pub state: OdgState,
    /// What the save said, in words: what a new shape had that is not written, what the writer noted.
    pub warnings: Vec<String>,
    /// The notes of the save, each `{class, words, ..}` (`note.rs`): what a LibreOffice save would drop of what the drawing holds. Empty when
    /// there is none. They are not warnings.
    pub notes: Vec<serde_json::Value>,
    /// Whether the model had changed since the file was read or saved. An unchanged one is the original, copied.
    pub edited: bool,
    /// What the file carries of the other format's data, and the digital signatures that do not match it: a structured field, never a warning. Empty for a save into
    /// a file the drawing stands on, whose notes are unchanged.
    pub carried: Carried,
    /// How many parts of the macro project the caller chose to leave out (`drop_macros`): none for a save into a file.
    pub macros_dropped: usize,
    /// What the check after the save found: the file read back and compared with the drawing, for a save from the model and for a save into the file the drawing
    /// stands on. `None` for no save that is made here.
    pub checked: Option<crate::check::Outcome>,
}

/// The memory a save may hold: the writer's.
fn save_memory(options: &WriteOptions) -> u64 {
    if let Some(less) = crate::tally::io::memory_override() {
        return less;
    }
    options.limits.max_write_memory
}

/// The tiles of the drawing's fill pattern masters: each master whose `PatternFlags` make it a fill pattern, drawn by the renderer as a picture, under its `NameU` and its
/// `UniqueID` (the names a `USE` finds it by). A master that cannot be drawn has none, and a fill that names it keeps its cells in DiaCraft's data alone.
pub(crate) fn pattern_tiles(doc: &Document) -> Vec<diacraft_odg::PatternTile> {
    let mut out = Vec::new();
    for master in doc.masters.iter().filter(|m| m.pattern_flags.is_some_and(|f| f & 4 != 0)).take(MOST_PATTERN_TILES) {
        let names: Vec<&str> = [master.name_u.as_deref(), master.unique_id.as_deref()].into_iter().flatten().collect();
        let Some(first) = names.first() else { continue };
        crate::tally::io::pattern_tile_drawn();
        let Some(picture) = diacraft_render::fill_tile_picture(doc, first, TILE_PX) else { continue };
        let png: Arc<[u8]> = Arc::from(picture.png);
        let repeat = match picture.repeat {
            diacraft_render::TileRepeat::Repeat => diacraft_odg::TileRepeat::Repeat,
            diacraft_render::TileRepeat::Centre => diacraft_odg::TileRepeat::Centre,
            diacraft_render::TileRepeat::Stretch => diacraft_odg::TileRepeat::Stretch,
        };
        for name in names {
            out.push(diacraft_odg::PatternTile {
                name: name.to_owned(),
                png: Arc::clone(&png),
                repeat,
                width: picture.width,
                height: picture.height,
            });
        }
    }
    out
}

/// The cause of a refusal, cut to leave room for the way out, which is never cut.
fn with_way_out(cause: &str, way_out: &str) -> String {
    let mut words =
        crate::shown(&format!("the drawing could not be saved: {}.", cause.trim_end_matches('.')), MOST_SHOWN.saturating_sub(way_out.len()));
    words.push_str(way_out);
    words
}

/// The words of a refusal of a save: the cause, cut to leave room for the way out, which is never cut.
pub(crate) fn refused_words(cause: &str, flat: bool) -> String {
    let way_out = match (cause.contains(super::flatten::PUT_BACK), cause.contains(STYLE_TAKEN_BACK), flat) {
        (true, _, false) => WAY_OUT_REDO,
        (true, _, true) => FLAT_WAY_OUT_REDO,
        (false, true, false) => WAY_OUT_REDO_STYLE,
        (false, true, true) => FLAT_WAY_OUT_REDO_STYLE,
        (false, false, false) => WAY_OUT,
        (false, false, true) => FLAT_WAY_OUT,
    };
    with_way_out(cause, way_out)
}

/// The bytes of `doc` as an `.odg`, spliced into `source`'s. `dirty` says whether the drawing has changes that are not saved: only then is a
/// thumbnail rendered, since an unedited save keeps the package's own. `history` is the session's, whose earlier versions of the drawing the writer's gate
/// cannot see: what the engine holds beside `doc` (those versions, the pages the last save gave the writer and the shapes it flattened) is measured and taken
/// from the memory the save may hold (`hold.rs`). A change the writer cannot write is `Err` with its words, and nothing is made.
///
/// `beside` is what the engine holds beside the drawing. `ask` is the kind of document the save is to write when it is not the kind the package says
/// it is (an `.otg` saved as a drawing is `Some(Variant::Drawing)`, and a drawing saved as a template is `Some(Variant::Template)`): the writer
/// changes the media type in the two places it is stated, and nothing else of the package. `None` keeps the kind the package has.
pub(crate) fn save(
    cmd: &str,
    doc: &Arc<Document>,
    source: &OpenFile,
    dirty: bool,
    beside: Beside<'_>,
    ask: Option<Variant>,
    choice: Options,
) -> Result<Saved, NotMade> {
    let Beside { history, baseline, modified, save_as } = beside;
    // A drawing that came from a flat file is saved as one: the writer keeps the form of the original (`WriteOptions::form: None`), a flat
    // file has no thumbnail to write, and a refusal says the way out of a flat file.
    let flat_file = source.is_flat();
    let state = source
        .odg()
        .ok_or_else(|| failed(cmd, "this drawing was not opened from an .odg, and an .odg is written from the file it was opened from"))?;
    // What the engine holds beside the drawing is memory the save may not use: the writer's gate counts the model and the file, and not that.
    let max = save_memory(&WriteOptions::default());
    let changed = has_a_change(history);
    let sources = state.flattened().sources();
    // Before the copy is made: what the engine holds beside the model, which bounds what the copy may take (it does not know yet which of the shapes the last save
    // flattened the copy will give again, so it counts them all: a bound, and not the figure the writer's gate is lowered by).
    let before = memory_gate(cmd, doc, history, state.saved_pages(), &sources, max)?;
    // What a save of this file costs on its own, which the copies must leave room for.
    let room = max.saturating_sub(before).saturating_sub(state.index().read_cost().save_bytes());
    let left_out = super::LeftOut { asked: state.left_out().asked.union(choice), ..state.left_out() };
    let fit = fit_pages(doc);
    let paged: &Document = fit.as_ref().map_or(&**doc, |fit| &fit.doc);
    let SaveBase { bare, without, carried } = save_base(cmd, paged, left_out, flat_file)?;
    let base: &Document = carried.as_ref().or(without.as_ref()).or(bare.as_ref()).unwrap_or(paged);
    let copied = fit.is_some() || bare.is_some() || without.is_some() || carried.is_some();
    // The flattening goes through the index by the place of each page of the model: after pages were added, taken away or put in another order, the entry of a page is
    // found by the page's `ID`, and a page the file lacks has an entry that holds no shape (every shape of it is new).
    let page_ids: Vec<u32> = base.pages.iter().map(|p| p.id).collect();
    let aligned = state.index().aligned_to(&page_ids);
    let mut flat = flatten(base, aligned.as_ref().unwrap_or(state.index()), state.flattened(), room, flat_file)
        .map_err(|why| splice_refusal(cmd, &why, flat_file, is_of_a_size(&why), changed))?;
    // After it: what the engine holds beside the drawing the writer is given, which the writer's gate does not see: the shapes of the model that the copy replaced,
    // the versions undo keeps, the pages the last save was given and its shapes, **each shape counted once** wherever it is held (the writer counts the copy).
    let to_write = flat.doc.as_ref().unwrap_or(base);
    // The PNG that stands for each SVG and WebP picture, which the writer writes beside it.
    let drawn = crate::picture_standin::for_writer(to_write);
    let to_write = drawn.as_ref().map_or(to_write, |(drawn, _)| drawn);
    // (When no shape needed flattening and nothing was left out, the drawing given is the model, and what was counted before is what is held.)
    let mut walked = 0;
    let held =
        if flat.doc.is_none() && !copied { before } else { held_beside(to_write, doc, history, state.saved_pages(), &sources, max, &mut walked) };
    // And what the shapes show of the effect cells, which the writer is given beside the drawing.
    let held = held.saturating_add(flat.shown_effects_held);
    if held >= max {
        return Err(NotMade::TooLarge(failed(cmd, size_words(changed))));
    }
    // The tiles are drawn once the save has room to hold what it must: a save refused for memory draws none.
    let tiles = pattern_tiles(doc);
    let mut warnings = fit.as_ref().map(|fit| fit.words.clone()).unwrap_or_default();
    warnings.append(&mut flat.notes);
    warnings.extend(drawn.iter().flat_map(|(_, failed)| crate::picture_standin::odg_words(failed)));
    let first_save = !source.is_named();
    let thumbnail = save_thumbnail(paged, dirty, first_save, flat_file, &mut warnings);
    let (shown_before, bytes) =
        effects_before(baseline, held, max).map_err(|why| splice_refusal(cmd, &why, flat_file, is_of_a_size(&why), changed))?;
    let held = held.saturating_add(bytes);
    let original = OriginalPackage { bytes: source.bytes(), index: state.index() };
    let mut options = writer_options(tiles, thumbnail, ask, left_out.asked.drop_macros, &flat, shown_before, max.saturating_sub(held));
    options.first_save = first_save;
    options.save_as = save_as;
    options.modified = modified.cloned();
    let written = write_with(to_write, Some(&original), &options).map_err(|e| refusal(cmd, &e, flat_file, changed))?;
    // The drawing as it was last read or saved is looked at with the pages its file holds, as this one is.
    let fit_baseline = baseline.and_then(fit_pages);
    let baseline = fit_baseline.as_ref().map(|fit| &fit.doc).or(baseline);
    let (checked, rewritten) = save_checked(base, baseline, state, left_out, to_write, &written, &options);
    let checked = Some(checked);
    warnings.extend(written.notes.iter().map(ToString::to_string));
    let pages: Vec<Arc<diacraft_doc::Page>> = to_write.pages.iter().cloned().collect();
    // What a LibreOffice save would drop of the drawing as the file holds it (the copy the writer was given), which a person is told once and a program is told always.
    let notes: Vec<serde_json::Value> = note::note(&note::find(to_write)).into_iter().collect();
    Ok(Saved {
        bytes: written.bytes,
        state: OdgState::saved(written.index, flat.made, pages, left_out, rewritten).with_read_whole(state.read_whole()),
        warnings,
        notes,
        edited: written.edited,
        carried: Carried::none(),
        macros_dropped: 0,
        checked,
    })
}

/// The words of a refusal of a save from the model alone: the cause, cut to leave room for the way out, which is never cut.
pub(crate) fn model_refused_words(cause: &str) -> String {
    with_way_out(cause, MODEL_WAY_OUT)
}

/// The error of a save from the model alone that the writer refused: one for the work or memory the save would take has the words of every such limit ([`size_words`]), and any
/// other is in the writer's words with the way out.
fn model_refusal(cmd: &str, e: &WriteError, changed: bool) -> NotMade {
    if e.is_past_room() {
        return NotMade::TooLarge(failed(cmd, size_words(changed)));
    }
    model_refusal_of(cmd, &e.to_string(), e.is_too_large(), changed)
}

/// Whether `cause`, why there is no copy of the drawing for the writer (`flatten`), is a size: every cause but an object the file does not hold is.
fn is_of_a_size(cause: &str) -> bool {
    cause != super::flatten::OBJECT_NOT_IN_FILE
}

/// The refusal of a save from the model alone for `cause`. One of a size names no other type: the caller does, which knows the ones that take the drawing.
fn model_refusal_of(cmd: &str, cause: &str, too_large: bool, changed: bool) -> NotMade {
    let words = if cause == super::flatten::TOO_MUCH {
        size_words(changed)
    } else if too_large {
        with_way_out(cause, NOTHING_WRITTEN)
    } else {
        model_refused_words(cause)
    };
    NotMade::of(failed(cmd, words), too_large)
}

/// The refusal of a save into a file for `cause`, as [`model_refusal_of`] gives one of a save from the model.
fn splice_refusal(cmd: &str, cause: &str, flat: bool, too_large: bool, changed: bool) -> NotMade {
    let words = if cause == super::flatten::TOO_MUCH {
        size_words(changed)
    } else if too_large {
        with_way_out(cause, if changed { UNDO_TO_SAVE } else { NOTHING_WRITTEN })
    } else {
        refused_words(cause, flat)
    };
    NotMade::of(failed(cmd, words), too_large)
}

/// The bytes of `doc` as an `.odg` (`Variant::Drawing`) or `.otg` (`Variant::Template`) **written from the model alone**: the drawing's working file is a
/// `.diacraft` file or none (a new drawing), so there is no package to splice into, and `diacraft_odg::write_with(doc, None, ..)` makes one from the model, with what it holds of the file
/// the drawing came from in its place. **The kind is asked for always**: a drawing made from a template file is a drawing, and one saved as `.otg` is a template.
///
/// **The bookkeeping follows the content stamp, and never the dirty flag** (a reopen does not keep the flag): while the model is what it was when it was read from a foreign
/// file (`Session::content_unchanged`) the writer writes the generator and the thumbnail as the model holds them and no picture is rendered; otherwise, and for a drawing that was never read
/// from a file (it has no stamp), the generator is DiaCraft's and the first page is rendered for the thumbnail.
///
/// **The shapes are handed to the writer as a save into a file hands its new ones**: the engine's own shapes flattened to what a shape of an `.odg` is (`flatten_model`: a shape that holds
/// ODF data is in the file's form already, and is left as it is), which the writer's gate and this one count beside what the engine holds. Nothing the engine changes is the model's.
pub(crate) fn save_model(cmd: &str, s: &Session, doc: &Arc<Document>, variant: Variant, choice: Options) -> Result<Saved, NotMade> {
    let content_unchanged = s.content_unchanged() == Some(true);
    let max = save_memory(&WriteOptions::default());
    let history = s.history();
    let changed = has_a_change(history);
    // What the engine holds beside the drawing (the undo and redo steps): memory the save may not use, as for a save into a file. No earlier save of this drawing as an `.odg` stands behind
    // it (its working file is no `.odg`), so no page was given to a writer and no shape was flattened.
    let before = memory_gate(cmd, doc, history, &[], &[], max)?;
    let fit = fit_pages(doc);
    let paged: &Document = fit.as_ref().map_or(&**doc, |fit| &fit.doc);
    let ModelBase { bare, without, given, carried_objects } = model_base(cmd, paged, choice)?;
    let base: &Document = without.as_ref().or(bare.as_ref()).unwrap_or(paged);
    // The copies are held beside the shapes of the model they replace, and the writer holds its package and the file read again beside both (its gate counts the model more than once): so the
    // copies may take a third of what a save may hold, and a drawing whose shapes would pass that is refused in words with nothing made past it (a drawing that shares what its shapes hold, as
    // a pasted freeform of a thousand rows ten thousand times does, is a model of a few megabytes and copies to gigabytes).
    let room = max.saturating_sub(before) / COPY_SHARE;
    let mut flat = flatten_model(base, &Flattened::default(), room).map_err(|why| model_refusal_of(cmd, &why, is_of_a_size(&why), changed))?;
    let to_write = flat.doc.as_ref().unwrap_or(base);
    // The PNG that stands for each SVG and WebP picture, which the writer writes beside it.
    let drawn = crate::picture_standin::for_writer(to_write);
    let to_write = drawn.as_ref().map_or(to_write, |(drawn, _)| drawn);
    let mut walked = 0;
    let held = if flat.doc.is_none() && fit.is_none() && bare.is_none() && without.is_none() {
        before
    } else {
        held_beside(to_write, doc, history, &[], &[], max, &mut walked)
    };
    // And what the shapes show of the effect cells, as for a save into a file.
    let held = held.saturating_add(flat.shown_effects_held);
    if held >= max {
        return Err(NotMade::TooLarge(failed(cmd, size_words(changed))));
    }
    let tiles = pattern_tiles(doc);
    let mut warnings = fit.as_ref().map(|fit| fit.words.clone()).unwrap_or_default();
    warnings.append(&mut flat.notes);
    warnings.extend(drawn.iter().flat_map(|(_, failed)| crate::picture_standin::odg_words(failed)));
    warnings.extend(across::onto::left_out_words(&given));
    warnings.extend(across::style_link_words(base).map_err(|why| failed(cmd, why))?);
    let thumbnail = model_thumbnail(paged, content_unchanged, s.picture_clock, &mut warnings);
    let read_as = s.save_inputs().and_then(|inputs| inputs.baseline);
    let (shown_before, bytes) =
        effects_before(read_as.as_deref(), held, max).map_err(|why| model_refusal_of(cmd, &why, is_of_a_size(&why), changed))?;
    let held = held.saturating_add(bytes);
    let mut options = writer_options(tiles, thumbnail, Some(variant), choice.drop_macros, &flat, shown_before, max.saturating_sub(held));
    options.content_unchanged = content_unchanged;
    let written = write_with(to_write, None, &options).map_err(|e| model_refusal(cmd, &e, changed))?;
    let (words, carried, macros_dropped) = model_notes(to_write, &written.notes);
    warnings.extend(words);
    let checked = Some(model_checked(base, to_write, &written, choice.drop_macros, &options));
    let pages: Vec<Arc<diacraft_doc::Page>> = to_write.pages.iter().cloned().collect();
    let notes: Vec<serde_json::Value> = note::note(&note::find(to_write)).into_iter().collect();
    Ok(Saved {
        bytes: written.bytes,
        // What the file was written without, which every save into it leaves out too (`save`): DiaCraft's own skeleton when the drawing held it, and what the Save As was asked to leave out.
        state: OdgState::saved(
            written.index,
            flat.made,
            pages,
            super::LeftOut { skeleton: bare.is_some(), asked: choice, carried_objects, from_model: true },
            crate::check::Rewritten::default(),
        ),
        warnings,
        notes,
        edited: !content_unchanged,
        carried,
        macros_dropped,
        checked,
    })
}

/// The memory gate before a save tells the writer anything: what the engine holds beside the drawing, refused when it is the whole of what a save may hold.
fn memory_gate(
    cmd: &str,
    doc: &Arc<Document>,
    history: Option<&History>,
    saved: &[Arc<diacraft_doc::Page>],
    kept: &[Arc<diacraft_doc::Shape>],
    max: u64,
) -> Result<u64, NotMade> {
    let mut walked = 0;
    let held = held_beside(doc, doc, history, saved, kept, max, &mut walked);
    if held >= max {
        return Err(NotMade::TooLarge(failed(cmd, size_words(has_a_change(history)))));
    }
    Ok(held)
}

/// The limits both saves give the writer: its own, with the memory the save may still hold.
fn writer_limits(max_write_memory: u64) -> diacraft_odg::Limits {
    let own = diacraft_odg::Limits::default();
    let max_items = crate::tally::io::items_override().unwrap_or(own.max_items);
    diacraft_odg::Limits { max_write_memory, max_items, ..own }
}

/// The options both saves give the writer, in the order they set them: the pattern tiles, the thumbnail, the kind, the macros and the drawing's group
/// figures, hidden text, group sides and shown effects, the effects the file's shapes showed before, and the memory left.
fn writer_options(
    pattern_tiles: Vec<diacraft_odg::PatternTile>,
    thumbnail: Option<Vec<u8>>,
    variant: Option<Variant>,
    drop_macros: bool,
    flat: &Flat,
    shown_before: diacraft_odg::ShownEffects,
    max_write_memory: u64,
) -> WriteOptions {
    WriteOptions {
        pattern_tiles,
        thumbnail,
        variant,
        drop_macros,
        group_figures: Arc::clone(&flat.figures),
        hidden_text: Arc::clone(&flat.hidden_text),
        group_sides: Arc::clone(&flat.group_sides),
        group_drawn: Arc::clone(&flat.group_drawn),
        shown_effects: Arc::clone(&flat.shown_effects),
        shown_effects_before: shown_before,
        limits: writer_limits(max_write_memory),
        ..WriteOptions::default()
    }
}

/// What the save said of its file that the check after it does not name again (`check::Said`): the connectors whose route it kept as the file has it (the index holds them, said by the save that kept them
/// or an earlier one) or wrote no path for, the groups whose frame it did not keep, the shapes whose outline it approximated, whose shear it dropped, whose fields and text elements it wrote as plain text
/// and whose line pattern it wrote solid, and the new shapes whose markup it did not write: each with the classes its words leave alone (`SaveNote`).
fn what_the_save_said(written: &diacraft_odg::Written, given: &Document) -> crate::check::Said {
    use crate::check::Class;
    use diacraft_odg::SaveNote;
    let mut said = crate::check::Said::default();
    let page_id = |at: usize| given.pages.get(at).map(|page| page.id);
    for at in 0..written.index.pages() {
        if let (Some(id), Some(page)) = (page_id(at), written.index.page(at)) {
            for shape in page.kept_route_ids() {
                *said.muted.entry((id, shape)).or_default() |= ROUTE;
            }
        }
    }
    let mute = |said: &mut crate::check::Said, page: usize, shape: u32, bits: u32| {
        if let Some(id) = page_id(page) {
            *said.muted.entry((id, shape)).or_default() |= bits;
        }
    };
    for note in &written.notes {
        match note {
            SaveNote::RouteNotWritten { page, shape }
            | SaveNote::RouteNotWrittenNoPath { page, shape }
            | SaveNote::RouteDroppedForVersion { page, shape } => mute(&mut said, *page, *shape, ROUTE),
            SaveNote::GroupFrameNotKept { page, shape, .. } => mute(&mut said, *page, *shape, Class::Connections.bit() | Class::Geometry.bit()),
            SaveNote::OutlineApproximated { page, shape } | SaveNote::ShearDropped { page, shape } => {
                mute(&mut said, *page, *shape, Class::Geometry.bit())
            }
            SaveNote::LinePatternSolid { page, shape } => mute(&mut said, *page, *shape, Class::StyleContent.bit()),
            SaveNote::FieldWritten { page, shape, .. }
            | SaveNote::FieldAsText { page, shape, .. }
            | SaveNote::TextElementsNotWritten { page, shape, .. }
            | SaveNote::TextMarkupUnbound { page, shape, .. } => {
                mute(&mut said, *page, *shape, Class::Fields.bit() | Class::Pictures.bit() | Class::KeptData.bit() | Class::Hyperlinks.bit());
            }
            SaveNote::NewShapeUnwritten { page, shape, .. } => {
                said.unwritten.extend(page_id(*page).map(|id| (id, *shape)));
            }
            _ => {}
        }
    }
    said
}

/// Whether a save renders the picture of the first page: an edited save does, and the first save of a drawing with no file yet does, and **a flat file has no
/// thumbnail to write**, so none is rendered for it, whatever else is true.
fn wants_thumbnail(dirty: bool, first_save: bool, flat_file: bool) -> bool {
    (dirty || first_save) && !flat_file
}

/// What the save says when the picture of the first page cannot be made. A first save has nothing of its own to renew (the package may have a thumbnail of its
/// own, which it keeps, or none): what is true of it is that none was written. Any other save keeps the picture the file has.
fn thumbnail_words(first_save: bool, why: &str) -> String {
    if first_save {
        format!("the picture of the first page could not be made, so no thumbnail was written: {why}")
    } else {
        format!("the picture of the first page in the file was not renewed: {why}")
    }
}

/// The words of a refusal of a save of an `.odg` for the work or memory it would take, the same for the steps of the copy, for the memory and for the reader's own items:
/// **one reason**, with no count in it, and the undo only when the drawing has a change to take back. The way out ([`MEMORY_WAY_OUT`]) is taken out by the command, which names
/// the types that take the drawing.
fn size_words(changed: bool) -> String {
    let undo = if changed { "; undo the change (edit.undo) to save as an .odg" } else { "" };
    format!("the drawing could not be saved: {}{undo}.{MEMORY_WAY_OUT}", super::flatten::TOO_MUCH)
}

/// Whether the drawing has a change to take back: one made since it was opened, as the undo steps say.
fn has_a_change(history: Option<&History>) -> bool {
    history.is_some_and(|history| history.undo_len() > 0)
}

/// The words of the refusal of a group with no name that has data of DiaCraft's or a link to a master: **which group needs a name, and what a person can do**, and nothing
/// to take back. The file finds a group's data by the group's name (`diacraft_odg`'s `WriteError::Group` says why in its own words, which the command line and the library keep), so a group
/// with no name that has data cannot be saved into the file as it is. The cause is the group's, not the last change: a second save, a save after another shape is moved and an undo of that
/// move all leave it as it is, so the way out of every other refusal, "Undo the change (edit.undo) to save", would send a person to take back what they had not done. The words say what the
/// group is, and three ways out that hold whatever was done last: name it, put its data on a shape beside it, or Save As a `.diacraft` file, which holds it. The first words of the message
/// are what the window shows (it cuts a refusal at 300 characters), so the group comes first and the whole is 296 characters for a page called `Page-1`. A flat file has no such words: its writer raises `WriteError::FlatGroup` for a group's data (the arm of [`refusal`] below), never `Group`.
fn group_refused_words(page: &str, page_nth: u32, nth: u32) -> String {
    let place = if page_nth > 1 { format!(" (the page numbered {page_nth} of that name)") } else { String::new() };
    format!(
        "the drawing could not be saved: the group with no name numbered {nth} on the page \"{}\"{place} has data of its own or a link to a master, which an .odg keeps only under the group's \
         name. Name it, put its data on a shape beside it, or use Save As for a .diacraft file, which holds it. Nothing was written.",
        crate::shown(page, MOST_PAGE_NAME)
    )
}

/// The error of a save the writer refused, in the writer's words. One for the work or memory the save would take has the words of every such limit ([`size_words`]: the
/// writer's own figures say nothing to a person). A group with no name that holds data has words of its own ([`group_refused_words`]).
fn refusal(cmd: &str, e: &WriteError, flat: bool, changed: bool) -> NotMade {
    let refusal = match e {
        _ if e.is_past_room() => return NotMade::TooLarge(failed(cmd, size_words(changed))),
        WriteError::Group { page, page_nth, nth, .. } => failed(cmd, group_refused_words(page, *page_nth, *nth)),
        WriteError::MediaType(_) => {
            let mut words = crate::shown(
                &format!("the drawing could not be saved: {}.", e.to_string().trim_end_matches('.')),
                MOST_SHOWN.saturating_sub(KIND_WAY_OUT.len()),
            );
            words.push_str(KIND_WAY_OUT);
            failed(cmd, words)
        }
        // A group of a flat drawing that holds data of its own: a flat file has no place for it. The group first (the window shows the first 300 characters of a message), what to do
        // with the data, and nothing to take back: the cause is the group's data, which a later change does not undo, so the way out of the other refusals of a flat file ("Undo the change") is not said.
        WriteError::FlatGroup { .. } => failed(cmd, crate::shown(&format!("the drawing could not be saved: {e}. Nothing was written."), MOST_SHOWN)),
        other => return splice_refusal(cmd, &other.to_string(), flat, other.is_too_large(), changed),
    };
    NotMade::Refused(refusal)
}

/// The first page as a PNG of at most [`THUMBNAIL_PIXELS`] pixels on its long side, on white paper, as the window draws it, **within the limits of a picture that goes into a
/// file** (`Limits::preview`): counts of work and no time, so that the same drawing gives the same bytes however loaded the machine is. A drawing past them has a
/// picture of what the counts drew, cut at a point the drawing sets. `clock` is where a frame would read the time, which these limits hold none of (`Session::picture_clock`).
pub(crate) fn thumbnail(doc: &Document, clock: Clock) -> Result<Vec<u8>, String> {
    thumbnail_with(doc, Limits::preview(), clock)
}

/// [`thumbnail`] drawn within `limits`, reading the time from `clock`.
fn thumbnail_with(doc: &Document, limits: Limits, clock: Clock) -> Result<Vec<u8>, String> {
    let (rendered, _) = render_thumbnail(doc, limits, clock)?;
    encode_png(rendered.width, rendered.height, &unpremultiply(&rendered.rgba_premul), None).map_err(|e| e.to_string())
}

/// The frame of [`thumbnail_with`], and the work it was charged (`Renderer::work_done`).
pub(super) fn render_thumbnail(doc: &Document, limits: Limits, clock: Clock) -> Result<(diacraft_render::Rendered, u64), String> {
    let page = doc.first_foreground_page().ok_or("the drawing has no page")?;
    let (w, h) = page_paper_size(doc, page.id).ok_or("the page has no size")?;
    // A little under the bound, so that rounding the page's size up never passes it.
    let ppi = (THUMBNAIL_PIXELS - 1.0) / w.max(h);
    let view = View::fit_page(doc, page.id, ppi).ok_or("the page cannot be drawn at that size")?;
    let mut renderer = Renderer::with_shared_fonts(crate::measure::renderer_fonts());
    renderer.set_paper(Some(Rgba::WHITE));
    renderer.set_limits(limits);
    renderer.set_clock(clock);
    // The walk of a big page costs more than its few pixels: it is shared out over the machine's cores less one (`DIACRAFT_THREADS` says otherwise).
    renderer.set_parallel(Parallel::with_threads(default_threads()));
    let rendered = renderer.render(doc, page.id, &view);
    if rendered.rgba_premul.is_empty() {
        return Err("the page could not be drawn".to_owned());
    }
    Ok((rendered, renderer.work_done()))
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/io/formats/odgfile/save/tests.rs"]
mod tests;
