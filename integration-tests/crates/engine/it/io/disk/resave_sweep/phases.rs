use super::*;

pub(super) struct Run<'a> {
    files: &'a Files,
    chain: &'a Chain,
    case: usize,
    payloads: Vec<(String, Vec<u8>, Kind)>,
    s: Session,
    after_save_as: bool,
    kept_from_the_start: Vec<String>,
    current: Option<Current>,
    deleted: bool,
    pictures: u8,
    tally: &'a mut Tally,
}

pub(super) fn start<'a>(files: &'a Files, chain: &'a Chain, case: usize, tally: &'a mut Tally) -> Result<Run<'a>, Failure> {
    let payloads = payloads();
    // Whether a Save As has written a file in this chain: the rule is about what comes after one, and a failure before it is said apart (`Failure::outside`).
    let after_save_as = false;
    let s = open_chain(files, chain, case)?;
    // What the drawing holds of what a Save As may leave out: it keeps it, whatever is saved.
    let kept_from_the_start = held_from_start(&s, &payloads);
    let current = current_file(files, &s);
    tally.chains += 1;
    Ok(Run { files, chain, case, payloads, s, after_save_as, kept_from_the_start, current, deleted: false, pictures: 0, tally })
}

fn open_chain(files: &Files, chain: &Chain, case: usize) -> Result<Session, Failure> {
    let mut s = files.open(chain.start, &format!("start-{case}")).map_err(|w| failure(0, w, false))?;
    if chain.live.any() {
        add_live(&mut s, chain.live, &files.picture).map_err(|w| failure(0, format!("before the first step: {w}"), false))?;
    }
    Ok(s)
}

fn held_from_start(s: &Session, payloads: &[(String, Vec<u8>, Kind)]) -> Vec<String> {
    held_by(s.document().unwrap(), payloads, &[Kind::Object, Kind::Macro])
}

fn current_file(files: &Files, s: &Session) -> Option<Current> {
    s.path().map(|path| {
        let name = path.file_name().unwrap().to_str().unwrap().to_owned();
        let bytes = files.dir.read(&name);
        Current { name, bytes, absent: Vec::new(), macro_free: false, ours: false }
    })
}

fn failure(at: usize, words: String, after: bool) -> Failure {
    Failure { at, words, outside: !after }
}

pub(super) fn run_steps(run: &mut Run<'_>) -> Result<(), Failure> {
    let chain = run.chain;
    for (at, step) in chain.steps.iter().enumerate() {
        run.tally.steps += 1;
        let dirty = run.s.is_dirty();
        let checked = match *step {
            Step::SaveAs { target, drop_objects, drop_macros } => {
                save_as_step(run, at, target, drop_objects, drop_macros)?;
                true
            }
            Step::Save => {
                save_step(run, at, dirty)?;
                true
            }
            Step::Edit { edit, which } => edit_step(run, at, edit, which)?,
        };
        if checked {
            // The drawing keeps what a Save As left out of a file.
            check_kept_from_start(run, at)?;
        }
    }
    Ok(())
}

fn save_as_step(run: &mut Run<'_>, at: usize, target: usize, drop_objects: bool, drop_macros: bool) -> Result<(), Failure> {
    let after = run.after_save_as;
    let extension = TARGETS[target];
    let name = format!("case-{}-step-{at}.{extension}", run.case);
    let holds_macros = !held_by(run.s.document().unwrap(), &run.payloads, &[Kind::Macro]).is_empty();
    let stencil = run.s.execute("file.status", &json!({})).is_ok_and(|status| status["kind"] == json!("stencil"));
    let params = json!({ "path": run.files.dir.path(&name), "drop_objects": drop_objects, "drop_macros": drop_macros });
    match run.s.execute("file.save_as", &params) {
        Err(e) if refused_as_asked(&e, extension, drop_macros, holds_macros, stencil) => run.tally.refused_as_asked += 1,
        Err(e) => return Err(failure(at, format!("a Save As to .{extension} was refused: {e}"), after)),
        Ok(_) => {
            run.tally.written += 1;
            run.after_save_as = true;
            if run.s.is_dirty() {
                return Err(failure(at, format!("the drawing is dirty after a Save As to .{extension}"), true));
            }
            let bytes = run.files.dir.read(&name);
            let found = counts(&bytes, &run.payloads).unwrap_or_default();
            // (`drop_objects` and `drop_macros` leave out what is of the other format, or what the type cannot hold: a VSDX file's own embedding stays in a VSDX type, and an
            // `.odg`'s own object in an `.odg`. What the Save As left out is `absent`, which every later save into the file keeps out.)
            let absent: Vec<String> = run.kept_from_the_start.iter().filter(|p| !found.contains_key(*p)).cloned().collect();
            let macro_free = matches!(extension, "vsdx" | "vstx" | "vssx");
            let made = Current { name, bytes, absent, macro_free, ours: true };
            check_written(&made, &run.payloads).map_err(|w| failure(at, format!("after a Save As to .{extension}: {w}"), true))?;
            check_properties(&run.s, &run.files.dir, &made.name).map_err(|w| failure(at, format!("after a Save As to .{extension}: {w}"), true))?;
            run.current = Some(made);
        }
    }
    Ok(())
}

fn save_step(run: &mut Run<'_>, at: usize, dirty: bool) -> Result<(), Failure> {
    let after = run.after_save_as;
    match &mut run.current {
        None => match run.s.execute("file.save", &json!({})) {
            Err(e) if e.to_string().contains("has no file yet") => {}
            other => return Err(failure(at, format!("a Save of a drawing with no file: {other:?}"), after)),
        },
        Some(file) if !dirty => {
            file.bytes = check_unedited(&mut run.s, run.files, file).map_err(|w| failure(at, w, after))?;
            file.ours = true;
            run.tally.written += 1;
            check_properties(&run.s, &run.files.dir, &file.name).map_err(|w| failure(at, format!("after a Save: {w}"), after))?;
        }
        Some(file) => {
            // The session's own additions, never saved yet: a Save writes them.
            run.s.execute("file.save", &json!({})).map_err(|e| failure(at, format!("a Save of what the session added was refused: {e}"), after))?;
            run.tally.written += 1;
            file.bytes = run.files.dir.read(&file.name);
            file.ours = true;
            check_written(file, &run.payloads).map_err(|w| failure(at, format!("after a Save of what the session added: {w}"), after))?;
            if run.s.is_dirty() {
                return Err(failure(at, "the drawing is dirty after a Save".to_owned(), after));
            }
        }
    }
    Ok(())
}

fn edit_step(run: &mut Run<'_>, at: usize, edit: Edit, which: usize) -> Result<bool, Failure> {
    let (id, text, applied) = apply_edit(run, at, edit, which);
    let after = run.after_save_as;
    let Some(file) = &mut run.current else { return Ok(false) };
    if !applied && !run.s.is_dirty() {
        file.bytes = check_unedited(&mut run.s, run.files, file).map_err(|w| failure(at, format!("(no edit applied) {w}"), after))?;
        file.ours = true;
        return Ok(false);
    }
    let saved = run
        .s
        .execute("file.save", &json!({}))
        .map_err(|e| failure(at, format!("an edit ({edit:?}) was refused by the Save after it: {e}"), after))?;
    run.tally.written += 1;
    let written = run.files.dir.read(&file.name);
    if applied && (written == file.bytes || saved.get("edited").is_some_and(|edited| *edited == json!(false))) {
        return Err(failure(at, format!("an edit ({edit:?}) was not written: edited {}", saved["edited"]), after));
    }
    if run.s.is_dirty() {
        return Err(failure(at, format!("the drawing is dirty after an edit ({edit:?}) was saved"), after));
    }
    file.bytes = written;
    file.ours = true;
    check_written(file, &run.payloads).map_err(|w| failure(at, format!("after an edit ({edit:?}): {w}"), after))?;
    check_properties(&run.s, &run.files.dir, &file.name).map_err(|w| failure(at, format!("after an edit ({edit:?}): {w}"), after))?;
    if applied {
        let back = reread(&run.files.dir, &file.name).map_err(|w| failure(at, w, after))?;
        let (now, there) = (run.s.document().unwrap(), back.document().unwrap());
        let ok = match edit {
            Edit::Move => {
                let want = id.and_then(|id| pin_of(now, id)).unwrap();
                all_shapes(there)
                    .iter()
                    .any(|shape| pin_of(there, shape.id).is_some_and(|got| (got.0 - want.0).abs() < 1e-6 && (got.1 - want.1).abs() < 1e-6))
            }
            Edit::Text => all_shapes(there).iter().any(|shape| plain(shape).contains(&text)),
            Edit::Delete => there.pages.get(0).unwrap().shapes.len() == now.pages.get(0).unwrap().shapes.len(),
            Edit::Picture => {
                let bytes = crate::io::across::across::png(EDIT_PICTURE_SHADE + run.pictures - 1);
                all_shapes(there)
                    .iter()
                    .any(|shape| shape.foreign.as_ref().and_then(|f| f.picture.as_ref()).is_some_and(|m| &*m.bytes == bytes.as_slice()))
            }
        };
        if !ok {
            return Err(failure(at, format!("the file read again does not have the edit ({edit:?})"), after));
        }
    }
    Ok(true)
}

fn apply_edit(run: &mut Run<'_>, at: usize, edit: Edit, which: usize) -> (Option<u32>, String, bool) {
    let doc = run.s.document().unwrap();
    let page = first_page(&run.s);
    // A text goes on a shape that holds one in every format: not a group, a picture or an object frame (a picture of an `.odg` may hold another program's words, an object frame has no place for any, and an `.odg`'s group's own
    // text is not written yet), and not the box whose paragraph holds a link (the word `site`: an `.odg` keeps no link in a paragraph it edits, the open question Q4). Each is
    // refused in words by the writer of an `.odg`, in any session, and is no save's to answer for.
    let top: Vec<u32> = doc
        .pages
        .get(0)
        .unwrap()
        .shapes
        .iter()
        .filter(|shape| edit != Edit::Text || (shape.children.is_empty() && shape.foreign.is_none() && !plain(shape).contains("site")))
        // A move moves a shape of two dimensions: a connector stays on what it is glued to, and the `.odg` reader places one by its glue (a connector whose other end's shape was
        // deleted is read back from an `.otg` elsewhere than the drawing has it: a question of connectors, said in the report, and no save's).
        .filter(|shape| edit != Edit::Move || shape.sheet.cell("BeginX").is_none())
        .map(|shape| shape.id)
        .collect();
    let id = top.get(which % top.len().max(1)).copied();
    let text = format!("Edited {} {at}", run.case);
    let before = id.and_then(|id| pin_of(doc, id));
    let applied = match (edit, id) {
        (Edit::Move, Some(id)) => {
            run.s.execute("shape.move", &json!({ "ids": [id], "dx": 0.25, "dy": 0.5, "page": page })).is_ok()
                // (A connector glued at both ends stays where its ends are: a move that moves nothing is no edit.)
                && pin_of(run.s.document().unwrap(), id) != before
        }
        (Edit::Text, Some(id)) => run.s.execute("shape.set_text", &json!({ "id": id, "text": text, "page": page })).is_ok(),
        (Edit::Delete, Some(id)) => run.s.execute("shape.delete", &json!({ "ids": [id], "page": page })).is_ok(),
        (Edit::Picture, _) if run.pictures < 8 => {
            let path = run.files.dir.path(&format!("edit-picture-{}.png", run.pictures));
            run.pictures += 1;
            run.s.execute("insert.picture", &json!({ "path": path, "page": page, "x": 5.0, "y": 4.0 })).is_ok()
        }
        _ => false,
    };
    if applied {
        run.tally.edits += 1;
        run.deleted |= edit == Edit::Delete;
    }
    (id, text, applied)
}

fn check_kept_from_start(run: &Run<'_>, at: usize) -> Result<(), Failure> {
    let now = held_by(run.s.document().unwrap(), &run.payloads, &[Kind::Object, Kind::Macro]);
    for name in &run.kept_from_the_start {
        if !now.contains(name) && !(run.deleted && name == "the object") {
            return Err(failure(at, format!("the drawing lost {name}"), run.after_save_as));
        }
    }
    Ok(())
}
