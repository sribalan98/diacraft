//! The phases of saving a VSDX file in one form or another: what to write, from what, the check after the write, and the session's settling.

mod room;
mod ways;
mod write;
mod writer_doc;

use std::borrow::Cow;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use diacraft_doc::Document;
use diacraft_vsdx::{OriginalBytes, Variant, WriteOptions, Written};
use serde_json::Value;

use super::{
    Form, Made, SavePath, StencilList, Target, Why, drawio, excalidraw, is_the_open_drawing, make_native, make_odg, make_odg_model, refused_save,
    save_path, save_time, settled_target, stamp_of_target, took_the_files_package_data, with_file_package_data, with_stencil_list,
};
use crate::Session;
use crate::across::{self, Options};
use crate::check;
use crate::error::{NotMade, Result, bad, changed_on_disk, failed};
use crate::file::{FileFormat, FileStamp, OpenFile};
use crate::session::SaveInputs;

pub(super) use room::{make_save, save};
use writer_doc::WriterDoc;

/// What a save is asked for: whether the name of the file says its type (a Save As), whether a file that changed on the disk is replaced, what the file is written without, and its form.
#[derive(Clone, Copy)]
pub(super) struct SaveAsk {
    pub by_extension: bool,
    pub force: bool,
    pub options: Options,
    pub form: Form,
}

/// A save as it was asked for: the drawing's file, the file it is to be written to and the writer of it.
struct SavePlan<'a> {
    s: &'a Session,
    cmd: &'a str,
    path: &'a Path,
    by_extension: bool,
    force: bool,
    options: Options,
    form: Form,
    /// Whether the drawing stands on a VSDX file and the session let go of the model that file reads as, to have the room to save ([`save`]): a save has nothing to compare the drawing with, and writes
    /// the file whole from the drawing.
    whole: bool,
    own: Option<(PathBuf, PathBuf, Option<FileStamp>)>,
    target: PathBuf,
    working: Option<FileFormat>,
    wanted: Target,
    route: SavePath,
}

/// Where a save's route led: to the file, made by the writer of another format, or to a VSDX file that is still to be made.
enum Routed<'a> {
    Made(Made),
    Vsdx(VsdxSave<'a>),
}

/// A save of a VSDX file.
struct VsdxSave<'a> {
    plan: SavePlan<'a>,
    /// The type the file is of.
    named: Variant,
    /// The type the writer is asked for; `None` leaves the file the type it has.
    variant: Option<Variant>,
    /// Whether the file is written from the model alone, and not spliced into the one the drawing has.
    from_model: bool,
}

/// What the session gave the save: the drawing, its file and baseline, and the options of the write.
struct Inputs {
    doc: Arc<Document>,
    source: Option<OpenFile>,
    baseline: Option<Arc<Document>>,
    /// The baseline as a splice compares the drawing with it: without the parts the file holds as embeddings (`natively`).
    spliced_baseline: Option<WriterDoc>,
    from_model: bool,
    natively: Arc<[Arc<str>]>,
    content_unchanged: bool,
    earlier: Options,
    asked: Options,
    macro_enabled: bool,
    write_options: WriteOptions,
    held_time: Option<Arc<str>>,
}

/// The VSDX document as its dressing phases leave it.
struct DocumentPlan {
    settled: Arc<Document>,
    to_write: WriterDoc,
    given: across::onto::Given,
    restore_from: Option<Document>,
    not_recorded: Option<&'static str>,
    listed_drawn: bool,
    adopts_what_was_settled: bool,
    names_said: Option<String>,
    stencil: bool,
    into_own_file: bool,
    /// Whether the file the drawing stands on was written whole ([`SavePlan::whole`]), which the answer says.
    whole: bool,
}

/// What the writer made and the check after it said.
struct WritePlan {
    written: Written,
    checked: check::Outcome,
    result: Value,
}

impl Inputs {
    /// The file a splice is made into, with the model it reads as when the session has it; `None` for a file written from the model, and for a drawing with no file.
    fn original(&self) -> Option<OriginalBytes<'_>> {
        let source = self.source.as_ref().filter(|_| !self.from_model)?;
        Some(OriginalBytes { bytes: source.bytes(), baseline: self.spliced_baseline.as_ref().map(WriterDoc::doc) })
    }
}

/// **The first half of the save both commands share: the file made in memory** ([`save`] commits it, and `file.check_compatibility` stops here). It is given `&Session` and changes nothing in
/// it, and writes no file. The file that would be written is settled first ([`settled_target`]: a link is refused unless it leads to the
/// drawing's own file), and for `file.save_as` the extension of that file says the kind. The file is made in memory, and the writer reads it back
/// before it is returned, so a document the writer cannot write leaves the disk untouched; then it goes to a temporary file beside the target and
/// is renamed over it, so a disk that cannot be written leaves the old file as it was. Only then is the session told the drawing is saved.
///
/// **The drawing's own file**. A path that is the drawing's own, opened or saved through a link, is written at the file the link led to
/// then, resolved once when it was opened or saved: a link pointed elsewhere since does not move the save. Before anything is written, that
/// file is compared with how it looked when the drawing was opened or last saved (its size and modified time, `FileStamp`); if something else has
/// changed it, the save is [`crate::EngineError::ChangedOnDisk`] and nothing is written, unless `force` is true. Both commands judge the extension
/// of the file that would be written; `file.save_as` takes the kind of file from it, and `file.save` keeps the kind the file had.
///
/// # Errors
/// Why it was not made: what [`save`] can still do about it is by the kind.
fn make(s: &Session, cmd: &str, path: &Path, ask: SaveAsk) -> std::result::Result<Made, NotMade> {
    let save = match route_of(plan_of(s, cmd, path, ask)?)? {
        Routed::Made(made) => return Ok(made),
        Routed::Vsdx(save) => save,
    };
    let mut inputs = inputs_of(&save)?;
    let mut document = document_of(&save, &inputs)?;
    write::dress_of(&save, &mut inputs, &mut document);
    let write = write::write_of(&save, &inputs, &mut document)?;
    Ok(write::finish(save, inputs, document, write))
}

/// Phase one: the drawing's file, the type it is to be written as and the route to it.
fn plan_of<'a>(s: &'a Session, cmd: &'a str, path: &'a Path, ask: SaveAsk) -> Result<SavePlan<'a>> {
    let SaveAsk { by_extension, force, options, form } = ask;
    if s.in_group() {
        return Err(failed(cmd, format!("`{cmd}` cannot run inside a batch or other undo group")));
    }
    // A drawing that came from a flat file (`.fodg`) is **saved in place as a flat file**: `file.save` writes the file's own form, whatever the file
    // is called. **A Save As is another matter**: it writes the drawing from the model, as a `.diacraft` file, an `.odg` package or a VSDX type, as for any
    // drawing, and the flat file is left as it is. A `.fodg` is never a Save As target (below), and a flat document is never written under another name or the name of an `.odg`.
    let flat = s.source().is_some_and(OpenFile::is_flat);
    // A new drawing, or one made from a template, has no file of its own (and keeps no template's bytes, NP10): nothing it is saved to is "its own file".
    let own = s.source().filter(|f| f.is_named()).map(|f| (f.path().to_path_buf(), f.target().to_path_buf(), f.stamp()));
    let target = settled_target(s, cmd, path, own.as_ref().map(|(own_path, resolved, _)| (own_path.as_path(), resolved.as_path())))?;
    // Save As does not offer `.fodg`: judged on the file that would be written, as the other extensions are.
    if by_extension && target.extension().and_then(|e| e.to_str()).is_some_and(|e| e.eq_ignore_ascii_case("fodg")) {
        return Err(bad(cmd, crate::odgfile::FODG_NOT_OFFERED));
    }
    // The type of file a save writes is decided by the drawing's working file and by the name it is given (`save_path`): a `.diacraft` file is written as one whatever the
    // name of the file it is saved over (the bytes decided what it is when it was opened, 1.2), and Save As goes by the extension. A refusal is in words, before anything is made.
    let working = s.source().and_then(OpenFile::format);
    let stencil = s.is_stencil();
    let wanted = match s.source().and_then(OpenFile::native) {
        Some(native) if !by_extension => Target::Diacraft(native.kind()),
        _ => Target::of_path(&target),
    };
    // **`file.save` keeps the format of the file the drawing has**, whatever the table says of another one: a name that is another format's is no name for this file, and is refused
    // with the words of the drawing's own file (use `file.save_as`). Without this, saving a VSDX package called
    // `a.odg`, or an `.odg` called `a.diacraft`, would turn the file into another format by its name. (Save As is the way to change the format, and names it.)
    let wanted = match (by_extension, working, wanted) {
        (false, Some(FileFormat::Vsdx), Target::Diacraft(_) | Target::Odg(_) | Target::Drawio | Target::DrawioImage(_) | Target::Excalidraw)
        | (false, Some(FileFormat::Odg), Target::Diacraft(_) | Target::Vsdx(_) | Target::Drawio | Target::DrawioImage(_) | Target::Excalidraw)
        | (false, Some(FileFormat::Drawio), Target::Diacraft(_) | Target::Vsdx(_) | Target::Odg(_) | Target::Excalidraw)
        | (false, Some(FileFormat::Excalidraw), Target::Diacraft(_) | Target::Vsdx(_) | Target::Odg(_) | Target::Drawio | Target::DrawioImage(_)) => {
            Target::Other
        }
        _ => wanted,
    };
    if form.page.is_some() && wanted != Target::Excalidraw {
        return Err(bad(cmd, "`page` is for an .excalidraw file, which holds one page: every other type holds every page of the drawing"));
    }
    // (A flat file is saved as it is by `file.save`, whatever it is called: its own file is not named for a type. A Save As goes by the table, but a flat file is **no package to splice into**:
    // an `.odg` or `.otg` that it is saved as is written from the model, as for a drawing that has no `.odg` of its own.)
    let route = match save_path(working, stencil, wanted) {
        _ if flat && !by_extension => SavePath::OdgSplice(diacraft_odg::Variant::Drawing),
        SavePath::OdgSplice(variant) if flat => SavePath::OdgModel(variant),
        other => other,
    };
    let whole = working == Some(FileFormat::Vsdx) && s.save_inputs().is_some_and(|inputs| inputs.baseline.is_none());
    Ok(SavePlan { s, cmd, path, by_extension, force, options, form, whole, own, target, working, wanted, route })
}

/// Phase two: the route after the .odg options, the changed-file check, and the writers that are not the VSDX one.
fn route_of(plan: SavePlan<'_>) -> std::result::Result<Routed<'_>, NotMade> {
    let (s, cmd, by_extension, options, form) = (plan.s, plan.cmd, plan.by_extension, plan.options, plan.form);
    // **A Save As from an `.odg` to another `.odg` that is asked to leave out what the file carries of another format** (a VBA project, VSDX objects that ride in it) is written from the model, as a
    // Save As of a VSDX file to an `.odg` is: a splice into the file cannot take out of it what it holds.
    let route = match plan.route {
        SavePath::OdgSplice(kind)
            if by_extension
                && !options.is_empty()
                && s.document().is_some_and(|doc| {
                    let earlier = s.source().and_then(OpenFile::odg).map(|state| state.left_out().asked).unwrap_or_default();
                    let new = Options {
                        drop_macros: options.drop_macros && !earlier.drop_macros,
                        drop_objects: options.drop_objects && !earlier.drop_objects,
                    };
                    across::dropped::odg_leaves_out(doc, new).unwrap_or(false)
                }) =>
        {
            SavePath::OdgModel(kind)
        }
        other => other,
    };
    if let SavePath::Refused(why) = route {
        return Err(refused_save(cmd, why, by_extension).into());
    }
    if let Some((_, resolved, Some(then))) = &plan.own
        && !plan.force
        && is_the_open_drawing(&plan.target, &[Some(resolved)])
        && stamp_of_target(s, &plan.target).is_some_and(|now| now != *then)
    {
        return Err(changed_on_disk(
            cmd,
            "the file on the disk has been changed by something else since this drawing was opened or last saved, so it was not replaced; \
             save again with `force` to replace it, or save as another file",
        )
        .into());
    }
    let (path, time) = (plan.path, save_time(s, by_extension));
    match (route, plan.wanted) {
        // A `.diacraft` drawing saved as a VSDX type is written from the model alone (`write_with(doc, None, ..)`): a `.diacraft` file keeps no VSDX file to write into.
        (SavePath::VsdxModel, Target::Vsdx(named)) => Ok(Routed::Vsdx(vsdx_save(plan, named, true))),
        (SavePath::VsdxSplice(named), _) => Ok(Routed::Vsdx(vsdx_save(plan, named, false))),
        (SavePath::Native(kind), _) => make_native(s, cmd, path, plan.target, kind, time).map(Routed::Made),
        // The kind a Save As names (`.odg` a drawing, `.otg` a template) is asked of the writer, and a Save keeps the kind the file has.
        (SavePath::OdgSplice(variant), _) => make_odg(s, cmd, path, plan.target, by_extension.then_some(variant), options, time).map(Routed::Made),
        // An `.odg` or `.otg` written from the model alone: the drawing's working file is a `.diacraft` file, or it has none.
        (SavePath::OdgModel(variant), _) => make_odg_model(s, cmd, path, plan.target, variant, options, time).map(Routed::Made),
        // Every page as a draw.io file, from the model: the form is the Save As's, or for a Save the one the file has.
        (SavePath::DrawioModel, _) => {
            let asked = drawio::Asked { by_extension, options, compressed: form.compressed, time };
            drawio::make(s, cmd, path, plan.target, asked).map(Routed::Made)
        }
        // One page as a scene, from the model: the page is the Save As's, or for a Save the one the file has.
        (SavePath::ExcalidrawModel, _) => {
            let asked = excalidraw::Asked { by_extension, page: form.page, options, time };
            excalidraw::make(s, cmd, path, plan.target, asked).map(Routed::Made)
        }
        (SavePath::Refused(_) | SavePath::VsdxModel, _) => Err(refused_save(cmd, Why::NoType(plan.working), by_extension).into()),
    }
}

/// A save of a file of the type `named`, spliced into the one the drawing has or written `from_model`; the drawing's own file that is to be written whole is written from the model too.
fn vsdx_save(plan: SavePlan<'_>, named: Variant, from_model: bool) -> VsdxSave<'_> {
    // A Save keeps the type its file has, which a file written whole is asked for by name.
    let kept = || plan.s.source().and_then(OpenFile::extension).and_then(Variant::from_extension);
    let variant = if plan.whole && !plan.by_extension { kept().or(Some(named)) } else { plan.by_extension.then_some(named) };
    let from_model = from_model || plan.whole;
    VsdxSave { plan, named, variant, from_model }
}

/// Phase three: the drawing and file a VSDX save works from, and the options of its writer.
fn inputs_of(save: &VsdxSave<'_>) -> Result<Inputs> {
    let VsdxSave { plan, named, variant, from_model } = save;
    let (s, cmd, by_extension, options, from_model) = (plan.s, plan.cmd, plan.by_extension, plan.options, *from_model);
    // (No content stamp is made here: a pending one keeps the document the drawing was read as, and is made when something asks for it.)
    let SaveInputs { doc, source, baseline } = s.save_inputs().ok_or_else(|| failed(cmd, "no document open"))?;
    // **From the model alone** (`SavePath::VsdxModel`), there is no file to splice into: the working file is a `.diacraft` one, whose bytes are no VSDX package. Whether the drawing is the
    // one its VSDX file was read as is the content stamp's to say (the thumbnail, `Application` and `modified` are kept when it is, and written as an edited save
    // writes them when it is not, or when there is no stamp to ask), and never the dirty flag's, which a reopen does not keep. A save into a VSDX file judges for itself.
    // **The objects the model writer writes as embeddings are left out of a splice**: the file holds each once, as an embedding, and the drawing, which still holds the part the embedding was written from,
    // is given to a splice without it, as is the baseline it is compared with. Otherwise an edit rewrites DiaCraft's part from the drawing and puts the object's file in it a second time.
    let natively: Arc<[Arc<str>]> = if from_model { Arc::default() } else { source.as_ref().map(|f| Arc::clone(f.natively())).unwrap_or_default() };
    let mut spliced_baseline = baseline.as_ref().filter(|_| !from_model).map(|held| WriterDoc::Shared(Arc::clone(held)));
    if let Some(held) = &mut spliced_baseline {
        held.change(|held| Ok(across::natively::without_parts(Cow::Borrowed(held), &natively)))?;
    }
    let content_unchanged = from_model && s.content_unchanged() == Some(true);
    // **What a Save As left out stays out of every save into the file it wrote**: `earlier` is what the file lacks already, and `asked` what it will lack when this save is
    // written. A file written from the model has no earlier, unless it is the drawing's own file written whole, and a file the drawing was read from has none.
    let earlier = if from_model && !plan.whole { Options::default() } else { source.as_ref().map(OpenFile::asked).unwrap_or_default() };
    let asked = earlier.union(options);
    // Whether the type written holds a macro project: the type a Save As names, and for a Save the type the file has.
    let macro_enabled = if by_extension {
        named.macro_enabled
    } else {
        source.as_ref().and_then(OpenFile::extension).and_then(Variant::from_extension).map_or(named.macro_enabled, |v| v.macro_enabled)
    };
    // `recalc_document` stays false: no command changes geometry without recomputing what depends on it yet (revisit when one does).
    // A drawing with no file yet (a new one, or one made from a template: it keeps no file's bytes, NP10) is written as a new document, with times of its own. (A source with no path is the
    // bytes of a template an `.odg` drawing was made from, which no command makes now.)
    // A draw.io file keeps nothing of a VSDX package: a drawing that stands on one is written as a new document, as a drawing with no file is.
    let new_copy = source.as_ref().is_none_or(|f| !f.is_named() || f.format() == Some(FileFormat::Drawio));
    // **A Save with no edit into a file this session wrote writes the bytes the last save wrote**, the program's name in its properties included: the model writer keeps the
    // name of the program a drawing was read from while its content is as read (the unedited visit), and a splice names DiaCraft on every save.
    let resave_unedited = !from_model && !by_extension && !s.is_dirty() && source.as_ref().is_some_and(OpenFile::written_here);
    let write_options = WriteOptions {
        variant: *variant,
        now: s.now(),
        recalc_document: false,
        drop_macros: asked.drop_macros,
        new_copy,
        content_unchanged,
        resave_unedited,
        save_as: by_extension,
        // (What the check of the file may hold is known once the copy that is written is made.)
        check_room: None,
    };
    // The modified time the drawing holds before the save, to see whether the file it writes holds another.
    let held_time = doc.props.modified.clone();
    Ok(Inputs {
        doc,
        source,
        baseline,
        spliced_baseline,
        from_model,
        natively,
        content_unchanged,
        earlier,
        asked,
        macro_enabled,
        write_options,
        held_time,
    })
}

/// The document as the writer is given it, for a save across or with objects left out.
fn across_input(cmd: &str, inputs: &Inputs, mut to_write: WriterDoc) -> Result<(WriterDoc, across::onto::Given, Option<Document>)> {
    let mut restore_from: Option<Document> = None;
    let given = if inputs.from_model {
        let owned = to_write.change(|given| with_file_package_data(cmd, inputs.source.as_ref(), inputs.baseline.as_deref(), Cow::Borrowed(given)))?;
        if took_the_files_package_data(inputs.source.as_ref(), owned) && !inputs.asked.is_empty() {
            restore_from = Some(Document::clone(to_write.doc()));
        }
        // The crossing refuses what the plain visit refuses, by the `.odg` writer's own rule.
        if let Some(words) = across::crossing_refusal(to_write.doc()) {
            return Err(failed(cmd, words));
        }
        let mut given = across::onto::given(to_write.doc(), diacraft_doc::Format::Vsdx, inputs.asked).map_err(|why| failed(cmd, why))?;
        if let Some(changed) = given.doc.take() {
            to_write = WriterDoc::Owned(Box::new(changed));
        }
        given
    } else if inputs.asked.is_empty() {
        across::onto::Given::default()
    } else {
        // A save into a file that lacks what a Save As left out: the writer is given the drawing as it was given then (`across::dropped`).
        let mut left = Default::default();
        to_write.change(|given| {
            let (made, gone) =
                across::dropped::given(given, inputs.asked, inputs.earlier.drop_macros && !inputs.macro_enabled).map_err(|why| failed(cmd, why))?;
            left = gone;
            Ok(made)
        })?;
        across::onto::Given { left, ..across::onto::Given::default() }
    };
    Ok((to_write, given, restore_from))
}

/// Phase four: the drawing as the writer states it, and the copy a save across gives the writer.
fn document_of(save: &VsdxSave<'_>, inputs: &Inputs) -> Result<DocumentPlan> {
    let VsdxSave { plan, named, .. } = save;
    let (s, cmd, by_extension) = (plan.s, plan.cmd, plan.by_extension);
    // Whether there is a file to splice into.
    let spliced = inputs.original().is_some();
    // **Background pages first**: a drawing with no file to splice into (a new one, and one written from the model alone) and a Save As, which writes a
    // file of its own, list every background page before every foreground one, as all 70 files of the corpus that hold both kinds do. A drawing a session makes keeps them so and is
    // not touched; the drawing of a file that has another order is put in order here, and **becomes the order the file holds** below, so that the next save compares the same order (no undo step).
    // A Save into the drawing's own file changes only what was edited, and keeps the order the file has.
    let ordered: Option<Arc<Document>> = if !spliced || by_extension { inputs.doc.pages_background_first().map(Arc::new) } else { None };
    let reordered = ordered.is_some();
    let settled: Arc<Document> = ordered.unwrap_or_else(|| Arc::clone(&inputs.doc));
    // **A whole-shape glue of plain places is given its formulas by a save that writes the file again**. The application drops a whole-shape `Connect` row whose
    // end cells hold no glue formula, and a connector pasted from a draw.io diagram or copied from an `.odg` drawing holds plain places there. A save into the file after a change, and any Save As,
    // give the ends of a connector of DiaCraft's the cells that a save across gives them (another program's own ends are kept), on every page. **A Save As also gives a connector of
    // DiaCraft's that lacks them the cells that make it one the application routes**, which a Save into the file does not give.
    // The cells **become the drawing's**, like the order above (no undo step), so that the next save compares the file with a drawing that holds them. A Save with no change writes
    // the pages as they were read. (A save from the model dresses its own copy below.)
    let dressed = if spliced {
        across::onto::for_splice(&settled, across::onto::Splice::of(by_extension, s.is_dirty())).map_err(|why| failed(cmd, why))?
    } else {
        None
    };
    let settled_glue = dressed.is_some();
    let settled: Arc<Document> = dressed.map(Arc::new).unwrap_or(settled);
    // Both VSDX writers and their read-back check use the same portable text frame. An unedited Save into the original file keeps its pages.
    let rewrite_pages = !spliced || by_extension || s.is_dirty();
    let labels = across::connector_text::for_vsdx(&settled, rewrite_pages).map_err(|why| failed(cmd, why))?;
    let mut adopts_what_was_settled = reordered || settled_glue || labels.is_some();
    let settled = labels.map(Arc::new).unwrap_or(settled);
    let (to_write, not_recorded, listed_drawn) = with_stencil_list(s, &settled, StencilList::of_vsdx(named.kind));
    adopts_what_was_settled |= listed_drawn;
    let to_write = match to_write {
        Cow::Owned(doc) => WriterDoc::Owned(Box::new(doc)),
        Cow::Borrowed(_) => WriterDoc::Shared(Arc::clone(&settled)),
    };
    // **A save across**: a drawing that stands on an `.odg` takes the package data of that file as it is now (as a save as `.diacraft` does), and the model writer is given the drawing
    // as the other format needs it: the objects left out when asked, and the picture box of a picture an `.odg` held (`across::onto`).
    // The drawing a Save As that leaves something out puts what it left out back on (`across::dropped::restore`): the drawing as the writer was given it, with the package data of the `.odg` it stands on
    // when it was given that (the session's drawing held an object's file that the `.odg` does not, its frame deleted, which the Save As did not write and `restore` put back, and the
    // next edit would write it into the file the Save As wrote without it). `None` when that is the drawing itself.
    let (mut to_write, given, restore_from) = across_input(cmd, inputs, to_write)?;
    if !inputs.from_model {
        to_write.change(|given| Ok(across::natively::without_parts(Cow::Borrowed(given), &inputs.natively)))?;
    }
    Ok(DocumentPlan {
        settled,
        to_write,
        given,
        restore_from,
        not_recorded,
        listed_drawn,
        adopts_what_was_settled,
        names_said: None,
        stencil: false,
        into_own_file: false,
        whole: plan.whole,
    })
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/cmd/file/save_plan/tests.rs"]
mod tests;
