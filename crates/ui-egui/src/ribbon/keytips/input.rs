//! The phases of reading a frame's KeyTips events.

use egui::accesskit::{ActionRequest, TreeId};
use egui::os::OperatingSystem;
use egui::{Context, Event, Key};

use super::{Reach, drop_chord_text, is_alt, is_other_modifier, is_shift};
use crate::app::DiacraftApp;

/// Clears a stale press, drops the browser chord's characters, and gives the reach, whether it is a browser, and the system.
pub(super) fn begin_input(app: &mut DiacraftApp, ctx: &Context, events: &mut Vec<Event>) -> Option<(Reach, bool, OperatingSystem)> {
    // A press a frame before that no control took (a control that stopped being drawn) is forgotten.
    app.ui.keytips.press = None;
    let os = ctx.os();
    if app.in_browser() {
        drop_chord_text(os, events);
    }
    if !app.keytips_possible() {
        app.ui.keytips.tap = None;
        app.ui.keytips.chord_held = false;
        app.ui.keytips.rows.clear();
        app.ui.keytips.asked = None;
        app.close_keytips();
        return None;
    }
    let reach = app.keytips_reach();
    let browser = matches!(reach, Reach::Browser { .. });
    Some((reach, browser, os))
}

/// Whether a modifier pressed on its own belongs to the chord or the tap to come.
pub(super) fn modifiers_wait(reach: Reach) -> bool {
    // On the Mac and in a browser, a modifier pressed on its own is part of the chord or the tap to come: Control before the period, Shift with Option.
    matches!(reach, Reach::Browser { .. } | Reach::Mac(_))
}

/// Reads the frame's events, keeping those KeyTips do not take.
pub(super) fn read_key_events(
    app: &mut DiacraftApp,
    ctx: &Context,
    os: OperatingSystem,
    reach: Reach,
    browser: bool,
    modifiers_wait: bool,
    events: &mut Vec<Event>,
) -> Vec<Event> {
    // Whether the last key pressed was taken: the character that comes with it is not typed either, though the key may have closed the boxes.
    let mut ate = false;
    let mut kept = Vec::with_capacity(events.len());
    for event in std::mem::take(events) {
        match &event {
            Event::Key { key, pressed, repeat, modifiers, .. } if is_alt(*key) => {
                if !pressed {
                    app.ui.keytips.chord_held = false;
                }
                app.alt_key(ctx, reach, *key, *pressed, *repeat, *modifiers);
            }
            Event::Key { key, physical_key, pressed: true, modifiers, .. }
                if browser && crate::commands::shortcuts::is_keytips_chord(os, *physical_key, Some(*key), *modifiers) =>
            {
                // The browser's chord. A web page is not told that a key repeats, so a second press with no release between is one.
                app.spoil_tap();
                if !std::mem::replace(&mut app.ui.keytips.chord_held, true) {
                    app.toggle_by_key(ctx);
                }
                ate = true;
                continue;
            }
            Event::Key { key, physical_key, pressed: false, .. }
                if physical_key.unwrap_or(*key) == Key::Period || matches!(key, Key::ControlLeft | Key::ControlRight) =>
            {
                app.ui.keytips.chord_held = false;
            }
            Event::Key { key, pressed: true, .. } if modifiers_wait && is_other_modifier(*key) => {
                // Shift with Option is a tap of its own: its press spoils none.
                if !(reach == Reach::Mac(super::MacKeyTips::ShiftOption) && is_shift(*key)) {
                    app.spoil_tap();
                }
            }
            Event::Key { key, pressed: true, modifiers, .. } => {
                app.spoil_tap();
                ate = app.key_pressed(ctx, *key, *modifiers);
                if ate {
                    ctx.request_repaint();
                    continue;
                }
            }
            Event::Text(_) | Event::Paste(_) | Event::Copy | Event::Cut | Event::Ime(_) => {
                // A menu a key opened may hold a box to type in (a colour): that box has them.
                let to_a_box = app.keytips_in_menu() && ctx.text_edit_focused();
                if (app.ui.keytips.open.is_some() || ate) && !to_a_box {
                    continue;
                }
            }
            Event::ModifiersChanged(modifiers) => app.tap_modifiers(reach, *modifiers),
            Event::PointerButton { pressed: true, .. } => {
                // A click closes the boxes, and does what it would do anyway.
                app.spoil_tap();
                app.close_keytips();
            }
            Event::MouseWheel { .. } => app.spoil_tap(),
            Event::WindowFocused(false) => {
                app.ui.keytips.tap = None;
                app.ui.keytips.chord_held = false;
                app.close_keytips();
            }
            _ => {}
        }
        kept.push(event);
    }
    kept
}

/// Adds the action a key asked for and clears the frame's remembered rows.
pub(super) fn finish_input(app: &mut DiacraftApp, ctx: &Context, kept: &mut Vec<Event>) {
    // A key asked for a row of an open menu or a control of a page: egui takes it as a click on it, or as the keyboard moved to it.
    if let Some((id, action)) = app.ui.keytips.asked.take() {
        let request = ActionRequest { action, target_tree: TreeId::ROOT, target_node: id.accesskit_id(), data: None };
        kept.push(Event::AccessKitActionRequest(request));
        ctx.request_repaint();
    }
    app.ui.keytips.rows.clear();
}
