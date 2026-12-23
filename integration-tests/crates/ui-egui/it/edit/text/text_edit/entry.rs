use super::*;

/// The distinct textures actually painted under active or committed text in this frame.
fn underlay_count(w: &Window) -> usize {
    let manager = w.ctx.tex_manager();
    let textures = manager.read();
    painted(w)
        .into_iter()
        .filter_map(|(clip, shape)| match shape {
            Shape::Mesh(mesh)
                if mesh.calc_bounds().intersect(clip).is_positive()
                    && textures.meta(mesh.texture_id).is_some_and(|m| m.name == "shape-text-under") =>
            {
                Some(mesh.texture_id)
            }
            _ => None,
        })
        .collect::<std::collections::HashSet<_>>()
        .len()
}

#[test]
fn switching_editors_keeps_the_committed_label_until_the_page_picture_arrives() {
    let dir = TempDir::new("inline-switch");
    let (mut w, textures, open) = gated_window(&dir);
    let within = block_rect(&w, CENTRED).shrink(9.0);
    let other = block_rect(&w, OFFSET).shrink(9.0);
    let before = paint(&w, &textures);
    let previous = displayed_page(&w);
    let revision = w.state().session().revision();
    press_f2(&mut w, CENTRED);
    type_text(&mut w, "Changed");
    let (x, y) = middle(&w, OFFSET);
    let at = crate::edit::text::editing::at(&w, x, y);
    open.store(false, Ordering::SeqCst);
    crate::support::click(&mut w, at);
    key_without_waiting(&mut w, Key::F2, Modifiers::NONE);
    assert_eq!(w.state().edited_text_shape(), Some(OFFSET));
    let while_editing = paint(&w, &textures);
    let two_editors = underlay_count(&w);
    key_without_waiting(&mut w, Key::Escape, Modifiers::NONE);
    let after_no_change = paint(&w, &textures);
    // A second change before either picture arrives, then open the first shape again.
    key_without_waiting(&mut w, Key::F2, Modifiers::NONE);
    w.input_mut().events.push(Event::Text("Next".to_owned()));
    w.step();
    assert_eq!(w.state().edited_text(), Some("Next"));
    key_without_waiting(&mut w, Key::Escape, Modifiers::NONE);
    let after_both = paint(&w, &textures);
    assert_eq!(w.state().session().revision(), revision + 2, "each changed edit commits once");
    let pending = underlay_count(&w);
    let (x, y) = middle(&w, CENTRED);
    let at = crate::edit::text::editing::at(&w, x, y);
    crate::support::click(&mut w, at);
    key_without_waiting(&mut w, Key::F2, Modifiers::NONE);
    assert_eq!(w.state().edited_text(), Some("Changed"));
    assert_eq!(w.state().edited_text_selection(), Some((0, 7)));
    let reopened = paint(&w, &textures);
    assert_eq!(displayed_page(&w), previous, "the gate holds the original picture through both changes");
    dump_entry(&w, &textures, "switch-before-picture");
    open.store(true, Ordering::SeqCst);
    let caught_up = committed_reference(&mut w, &textures, previous).expect("the two commits arrive in a new page picture");
    assert_eq!(underlay_count(&w), 1, "the active editor alone paints once the picture arrives");
    key(&mut w, Key::Escape, Modifiers::NONE);
    let arrived = paint(&w, &textures);
    assert_eq!(underlay_count(&w), 0, "both changes are in the page picture");
    assert!(mismatch(&before, &arrived, within) > 0.02, "the committed label differs from the old page picture");
    assert!(mismatch(&before, &arrived, other) > 0.02, "the second label changed too");
    for (stage, image) in
        [("during the second edit", &while_editing), ("after leaving it unchanged", &after_no_change), ("after both commits", &after_both)]
    {
        let off = mismatch(image, &arrived, within);
        assert!(off <= 0.015, "{stage}, the first label differs from its committed picture by {:.1}%", off * 100.0);
    }
    assert!(mismatch(&after_both, &arrived, other) <= 0.015, "the pending region shows the second commit too");
    assert!(mismatch(&reopened, &caught_up, other) <= 0.015, "the second label stays committed when the first reopens");
    assert!(mismatch(&reopened, &caught_up, within) <= 0.015, "the active editor paints above the pending ink");
    assert_eq!(two_editors, 2, "the pending patch and the active editor paint independently");
    assert_eq!(pending, 1, "both commits share one pending texture");
}

#[test]
fn ime_text_after_f2_shows_the_caret_while_enabling_the_input_method_keeps_it_hidden() {
    use egui::ImeEvent;

    let dir = TempDir::new("inline-ime");
    let (mut w, textures) = blocks_window(&dir, 100, |app| app);
    press_f2(&mut w, CENTRED);
    let block = block_rect(&w, CENTRED);
    #[expect(deprecated, reason = "the window can receive input-method lifecycle notifications from an older integration")]
    let idle =
        [ImeEvent::Enabled, ImeEvent::Disabled, ImeEvent::Commit(String::new()), ImeEvent::Preedit { text: String::new(), active_range_chars: None }];
    for event in idle {
        w.input_mut().events.push(Event::Ime(event));
        w.step();
        assert_eq!(w.state().edited_text(), Some("Process"));
        assert_eq!(w.state().edited_text_selection(), Some((0, 7)));
        assert_eq!(carets(&w, block), [], "idle input-method notifications keep the caret hidden");
    }
    w.input_mut().events.push(Event::Ime(ImeEvent::Commit("é".to_owned())));
    w.step();
    assert_eq!(w.state().edited_text(), Some("é"));
    assert_eq!(w.state().edited_text_selection(), Some((1, 1)));
    dump_entry(&w, &textures, "ime-commit");
    assert!(caret_at(&w, 1), "the IME-only commit shows the insertion caret after the replacement");
    assert!(blinks_at(&mut w, 1));
}
