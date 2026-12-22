//! The phases of saving a VSDX file in one form or another: what to write, from what, the check after the write, and the session's settling.

mod write;

use std::borrow::Cow;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use diacraft_doc::Document;
use diacraft_vsdx::{OriginalBytes, Variant, WriteOptions, Written};
use serde_json::Value;

use super::{
    Form, SavePath, StencilList, Target, drawio, excalidraw, is_the_open_drawing, make_native, make_odg, make_odg_model, refused_save, save_path,
    save_time, settled_target, stamp_of_target, took_the_files_package_data, with_file_package_data, with_stencil_list,
};
use crate::Session;
use crate::across::{self, Options};
use crate::check;
use crate::error::{Result, bad, changed_on_disk, failed, internal};
use crate::file::{FileFormat, FileStamp, OpenFile};
use crate::session::SaveInputs;

/// The state a save carries through its phases.
struct SavePlan<'a> {
    s: &'a Session,
    cmd: &'a str,
    path: &'a Path,
    by_extension: bool,
    force: bool,
    options: Options,
    form: Form,
    own: Option<(PathBuf, PathBuf, Option<FileStamp>)>,
    target: PathBuf,
    working: Option<FileFormat>,
    wanted: Target,
    route: SavePath,
    variant: Option<Variant>,
    named: Option<Variant>,
    inputs: Option<Inputs>,
    document: Option<DocumentPlan>,
    write: Option<WritePlan>,
}

/// What the session gave the save: the drawing, its file and baseline, and the options of the write.
struct Inputs {
    doc: Arc<Document>,
    source: Option<OpenFile>,
    baseline: Option<Arc<Document>>,
    from_model: bool,
    natively: Arc<[Arc<str>]>,
    content_unchanged: bool,
    earlier: Options,
    asked: Options,
    macro_enabled: bool,
    write_options: WriteOptions,
    held_time: Option<Arc<str>>,
}

/// The drawing the writer is given, kept either shared with the settled drawing or owned by the copy a step made.
enum WriterDoc {
    Shared(Arc<Document>),
    Owned(Box<Document>),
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
}

/// What the writer made and the check after it said.
struct WritePlan {
    written: Written,
    checked: check::Outcome,
    result: Value,
}

/// [`make_save`](super::make_save) with the form a Save As asks for; a Save keeps the form of the file.
pub(super) fn make_save_in_form(
    s: &Session,
    cmd: &str,
    path: &Path,
    by_extension: bool,
    force: bool,
    options: Options,
    form: Form,
) -> Result<super::Made> {
    let mut plan = plan_of(s, cmd, path, by_extension, force, options, form)?;
    if let Some(made) = route_of(&mut plan)? {
        return Ok(made);
    }
    inputs_of(&mut plan)?;
    document_of(&mut plan)?;
    write::dress_of(&mut plan)?;
    write::write_of(&mut plan)?;
    write::finish(plan)
}

/// Phase one: the drawing's file, the type it is to be written as and the route to it.
fn plan_of<'a>(s: &'a Session, cmd: &'a str, path: &'a Path, by_extension: bool, force: bool, options: Options, form: Form) -> Result<SavePlan<'a>> {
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
    Ok(SavePlan {
        s,
        cmd,
        path,
        by_extension,
        force,
        options,
        form,
        own,
        target,
        working,
        wanted,
        route,
        variant: None,
        named: None,
        inputs: None,
        document: None,
        write: None,
    })
}

/// Phase two: the route after the .odg options, the changed-file check, and the writers that are not the VSDX one.
fn route_of(plan: &mut SavePlan<'_>) -> Result<Option<super::Made>> {
    let s = plan.s;
    let cmd = plan.cmd;
    let by_extension = plan.by_extension;
    let options = plan.options;
    let form = plan.form;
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
    plan.route = route;
    let named = match route {
        SavePath::Refused(why) => return Err(refused_save(cmd, why, by_extension)),
        // A `.diacraft` drawing saved as a VSDX type is written from the model alone (`write_with(doc, None, ..)`): a `.diacraft` file keeps no VSDX file to write into.
        SavePath::VsdxModel => match plan.wanted {
            Target::Vsdx(named) => Some(named),
            _ => return Err(internal(cmd, "a save from the model to a type that is no VSDX type")),
        },
        SavePath::VsdxSplice(named) => Some(named),
        SavePath::Native(_) | SavePath::OdgSplice(_) | SavePath::OdgModel(_) | SavePath::DrawioModel | SavePath::ExcalidrawModel => None,
    };
    plan.variant = named.filter(|_| by_extension);
    if let Some((_, resolved, Some(then))) = &plan.own
        && !plan.force
        && is_the_open_drawing(&plan.target, Some(resolved))
        && stamp_of_target(s, &plan.target).is_some_and(|now| now != *then)
    {
        return Err(changed_on_disk(
            cmd,
            "the file on the disk has been changed by something else since this drawing was opened or last saved, so it was not replaced; \
             save again with `force` to replace it, or save as another file",
        ));
    }
    let time = save_time(s, by_extension);
    let named = match route {
        SavePath::Native(kind) => return make_native(s, cmd, plan.path, std::mem::take(&mut plan.target), kind, time).map(Some),
        // The kind a Save As names (`.odg` a drawing, `.otg` a template) is asked of the writer, and a Save keeps the kind the file has.
        SavePath::OdgSplice(variant) => {
            return make_odg(s, cmd, plan.path, std::mem::take(&mut plan.target), by_extension.then_some(variant), options, time).map(Some);
        }
        // An `.odg` or `.otg` written from the model alone: the drawing's working file is a `.diacraft` file, or it has none.
        SavePath::OdgModel(variant) => {
            return make_odg_model(s, cmd, plan.path, std::mem::take(&mut plan.target), variant, options, time).map(Some);
        }
        // Every page as a draw.io file, from the model: the form is the Save As's, or for a Save the one the file has.
        SavePath::DrawioModel => {
            let asked = drawio::Asked { by_extension, options, compressed: form.compressed, time };
            return drawio::make(s, cmd, plan.path, std::mem::take(&mut plan.target), asked).map(Some);
        }
        // One page as a scene, from the model: the page is the Save As's, or for a Save the one the file has.
        SavePath::ExcalidrawModel => {
            let asked = excalidraw::Asked { by_extension, page: form.page, options, time };
            return excalidraw::make(s, cmd, plan.path, std::mem::take(&mut plan.target), asked).map(Some);
        }
        _ => named.ok_or_else(|| internal(cmd, "a save of a VSDX file with no type"))?,
    };
    plan.named = Some(named);
    Ok(None)
}

/// Phase three: the drawing and file a VSDX save works from, and the options of its writer.
fn inputs_of(plan: &mut SavePlan<'_>) -> Result<()> {
    let s = plan.s;
    let cmd = plan.cmd;
    let by_extension = plan.by_extension;
    let options = plan.options;
    let Some(named) = plan.named else {
        return Err(internal(cmd, "a save of a VSDX file with no type"));
    };
    // (No content stamp is made here: a pending one keeps the document the drawing was read as, and is made when something asks for it.)
    let SaveInputs { doc, source, baseline } = s.save_inputs().ok_or_else(|| failed(cmd, "no document open"))?;
    // **From the model alone** (`SavePath::VsdxModel`), there is no file to splice into: the working file is a `.diacraft` one, whose bytes are no VSDX package. Whether the drawing is the
    // one its VSDX file was read as is the content stamp's to say (the thumbnail, `Application` and `modified` are kept when it is, and written as an edited save
    // writes them when it is not, or when there is no stamp to ask), and never the dirty flag's, which a reopen does not keep. A save into a VSDX file judges for itself.
    let from_model = plan.route == SavePath::VsdxModel;
    // **The objects the model writer writes as embeddings are left out of a splice**: the file holds each once, as an embedding, and the drawing, which still holds the part the embedding was written from,
    // is given to a splice without it, as is the baseline it is compared with. Otherwise an edit rewrites DiaCraft's part from the drawing and puts the object's file in it a second time.
    let natively: Arc<[Arc<str>]> = if from_model { Arc::default() } else { source.as_ref().map(|f| Arc::clone(f.natively())).unwrap_or_default() };
    let content_unchanged = from_model && s.content_unchanged() == Some(true);
    // **What a Save As left out stays out of every save into the file it wrote**: `earlier` is what the file lacks already, and `asked` what it will lack when this save is
    // written. A file written from the model has no earlier, and a file the drawing was read from has none.
    let earlier = if from_model { Options::default() } else { source.as_ref().map(OpenFile::asked).unwrap_or_default() };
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
        variant: plan.variant,
        now: s.now(),
        recalc_document: false,
        drop_macros: asked.drop_macros,
        new_copy,
        content_unchanged,
        resave_unedited,
        save_as: by_extension,
    };
    // The modified time the drawing holds before the save, to see whether the file it writes holds another.
    let held_time = doc.props.modified.clone();
    plan.inputs =
        Some(Inputs { doc, source, baseline, from_model, natively, content_unchanged, earlier, asked, macro_enabled, write_options, held_time });
    Ok(())
}

/// The document as the writer is given it, for a save across or with objects left out.
fn across_input(cmd: &str, options: Options, inputs: &Inputs, mut to_write: WriterDoc) -> Result<(WriterDoc, across::onto::Given, Option<Document>)> {
    let mut restore_from: Option<Document> = None;
    let given = if inputs.from_model {
        let owned = change_writer_result(&mut to_write, |given| {
            let made = with_file_package_data(cmd, inputs.source.as_ref(), Cow::Borrowed(given))?;
            Ok(match made {
                Cow::Owned(changed) => Some(changed),
                Cow::Borrowed(_) => None,
            })
        })?;
        if took_the_files_package_data(inputs.source.as_ref(), owned) && !inputs.asked.is_empty() {
            restore_from = Some(Document::clone(doc_of(&to_write)));
        }
        // The crossing refuses what the plain visit refuses, by the `.odg` writer's own rule.
        if let Some(words) = across::crossing_refusal(doc_of(&to_write)) {
            return Err(failed(cmd, words));
        }
        let mut given = across::onto::given(doc_of(&to_write), diacraft_doc::Format::Vsdx, options).map_err(|why| failed(cmd, why))?;
        if let Some(changed) = given.doc.take() {
            to_write = WriterDoc::Owned(Box::new(changed));
        }
        given
    } else if inputs.asked.is_empty() {
        across::onto::Given::default()
    } else {
        // A save into a file that lacks what a Save As left out: the writer is given the drawing as it was given then (`across::dropped`).
        let (made, left) = across::dropped::given(doc_of(&to_write), inputs.asked, inputs.earlier.drop_macros && !inputs.macro_enabled)
            .map_err(|why| failed(cmd, why))?;
        let changed = match made {
            Cow::Owned(changed) => Some(changed),
            Cow::Borrowed(_) => None,
        };
        if let Some(changed) = changed {
            to_write = WriterDoc::Owned(Box::new(changed));
        }
        across::onto::Given { doc: None, left, boxed: 0, dressed: 0, routable: 0, fielded: 0, texts: 0, unlinked: 0, stringed: 0 }
    };
    Ok((to_write, given, restore_from))
}

/// Phase four: the drawing as the writer states it, and the copy a save across gives the writer.
fn document_of(plan: &mut SavePlan<'_>) -> Result<()> {
    let s = plan.s;
    let cmd = plan.cmd;
    let by_extension = plan.by_extension;
    let options = plan.options;
    let Some(named) = plan.named else {
        return Err(internal(cmd, "a save of a VSDX file with no type"));
    };
    let Some(inputs) = plan.inputs.as_ref() else {
        return Err(internal(cmd, "the save has no drawing"));
    };
    let baseline_given = inputs.baseline.as_deref().map(|held| across::natively::without_parts(Cow::Borrowed(held), &inputs.natively));
    let original =
        inputs.source.as_ref().filter(|_| !inputs.from_model).map(|f| OriginalBytes { bytes: f.bytes(), baseline: baseline_given.as_deref() });
    // **Background pages first**: a drawing with no file to splice into (a new one, and one written from the model alone) and a Save As, which writes a
    // file of its own, list every background page before every foreground one, as all 70 files of the corpus that hold both kinds do. A drawing a session makes keeps them so and is
    // not touched; the drawing of a file that has another order is put in order here, and **becomes the order the file holds** below, so that the next save compares the same order (no undo step).
    // A Save into the drawing's own file changes only what was edited, and keeps the order the file has.
    let ordered: Option<Arc<Document>> = if original.is_none() || by_extension { inputs.doc.pages_background_first().map(Arc::new) } else { None };
    let reordered = ordered.is_some();
    let settled: Arc<Document> = ordered.unwrap_or_else(|| Arc::clone(&inputs.doc));
    // **A whole-shape glue of plain places is given its formulas by a save that writes the file again**. The application drops a whole-shape `Connect` row whose
    // end cells hold no glue formula, and a connector pasted from a draw.io diagram or copied from an `.odg` drawing holds plain places there. A save into the file after a change, and any Save As,
    // give the ends of a connector of DiaCraft's the cells that a save across gives them (another program's own ends are kept), on every page. **A Save As also gives a connector of
    // DiaCraft's that lacks them the cells that make it one the application routes**, which a Save into the file does not give.
    // The cells **become the drawing's**, like the order above (no undo step), so that the next save compares the file with a drawing that holds them. A Save with no change writes
    // the pages as they were read. (A save from the model dresses its own copy below.)
    let dressed = if original.is_some() {
        across::onto::for_splice(&settled, across::onto::Splice::of(by_extension, s.is_dirty())).map_err(|why| failed(cmd, why))?
    } else {
        None
    };
    let settled_glue = dressed.is_some();
    let settled: Arc<Document> = dressed.map(Arc::new).unwrap_or(settled);
    // Both VSDX writers and their read-back check use the same portable text frame. An unedited Save into the original file keeps its pages.
    let rewrite_pages = original.is_none() || by_extension || s.is_dirty();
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
    let (mut to_write, given, restore_from) = across_input(cmd, options, inputs, to_write)?;
    if !inputs.from_model {
        change_writer(&mut to_write, |given| match across::natively::without_parts(Cow::Borrowed(given), &inputs.natively) {
            Cow::Owned(changed) => Some(changed),
            Cow::Borrowed(_) => None,
        });
    }
    plan.document = Some(DocumentPlan {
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
    });
    Ok(())
}

/// The document a writer copy holds.
fn doc_of(doc: &WriterDoc) -> &Document {
    match doc {
        WriterDoc::Shared(doc) => doc.as_ref(),
        WriterDoc::Owned(doc) => doc.as_ref(),
    }
}

/// Gives a writer copy the result of a change when it made a new document, and keeps the copy's ownership otherwise.
fn change_writer(doc: &mut WriterDoc, change: impl FnOnce(&Document) -> Option<Document>) -> bool {
    let changed = change(doc_of(doc));
    if let Some(changed) = changed {
        *doc = WriterDoc::Owned(Box::new(changed));
        true
    } else {
        matches!(doc, WriterDoc::Owned(_))
    }
}

/// Gives a writer copy the result of a fallible change when it made a new document.
fn change_writer_result(doc: &mut WriterDoc, change: impl FnOnce(&Document) -> Result<Option<Document>>) -> Result<bool> {
    let changed = change(doc_of(doc))?;
    Ok(if let Some(changed) = changed {
        *doc = WriterDoc::Owned(Box::new(changed));
        true
    } else {
        matches!(doc, WriterDoc::Owned(_))
    })
}
