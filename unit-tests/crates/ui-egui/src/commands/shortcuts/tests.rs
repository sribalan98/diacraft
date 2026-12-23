use std::sync::LazyLock;

use super::*;

const SYSTEMS: [OperatingSystem; 3] = [OperatingSystem::Mac, OperatingSystem::Windows, OperatingSystem::Nix];

/// The keys a Mac gives to something before an app or in every app: the key as the registry writes it, what the Mac does with it, and
/// the window's binding (command and parameters) that may have it because it does that very thing, or `None`. From Apple's Human Interface Guidelines
/// ("Keyboards", the table of standard keyboard shortcuts, read 2026-11-23), Apple's "Mac keyboard shortcuts" (support.apple.com/102650, read
/// 2026-11-23: the system's own keys, not the Finder's, which are the Finder's only) and winit's app menu (`platform_impl/macos/menu.rs`: Hide,
/// Hide Others and Quit). Command-Hyphen and Command-Equal ("decrease" and "increase the size of the selection") zoom the drawing out and in, as
/// in every sibling craft app (kept beside Fit to Window). The Eject key has no key in egui and is left out.
static MAC_RESERVED: LazyLock<Vec<Reserved>> = LazyLock::new(|| {
    let rows = diacraft_testkit_base::tsv::rows(include_str!("tests.tsv"));
    assert_eq!(rows.len(), 108);
    rows.into_iter()
        .map(|row| {
            let allowed = row.option("command").map(|command| (leaked(command), leaked(row.get("params"))));
            (leaked(row.get("key")), leaked(row.get("what")), allowed)
        })
        .collect()
});

/// The keys a Mac shortcut may be on, so that every common Mac layout can press it. **Measured** on a Mac (macOS 26.7) from the layouts'
/// own tables (`UCKeyTranslate` of every key with each modifier) for US, ABC, British and British-PC, German, Austrian and Swiss German, French,
/// French-PC, ABC-AZERTY, Belgian and Swiss French, Spanish, Spanish-ISO and Latin American, Portuguese, Brazilian (three), Italian and Italian-Pro,
/// Swedish and Swedish-Pro, Norwegian, Danish, Finnish, Icelandic and Dutch, on an ISO and an ANSI keyboard, through the path a key takes to this
/// window as read from the pinned winit and egui-winit: with Command held the character comes from the layout's Command table, which ignores
/// Option and, on some layouts, Shift; a letter of that table wins; a character egui has no key for falls back to the key's US position.
/// - With no Shift in the shortcut: the letters, the digits, `-`, `,` and `.`. Each reaches the window on every one of those layouts by typing the
///   character, with Shift where the layout needs it (the digits of the French layouts); `,` and `.` also by the key at the US position.
/// - With Shift in it: the letters only. With Command and Shift the US and British layouts give a digit or a sign without its Shift, while French
///   gives the Shift character, so no sign is the same everywhere; the French comma has no Shift character at all.
/// - Option may be added to either, since the Command table ignores it.
const LAYOUT_SAFE: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789-,.";
const LAYOUT_SAFE_WITH_SHIFT: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZ";

/// Two keys of one command that together reach every layout of the list, though each lacks some: `=` is Shift+0 on the Portuguese and Icelandic
/// layouts (and German and the Nordic ones), where it arrives as `0`, and there `+` is a key of its own; the US and British layouts give `=` for
/// Shift+Command+= too, so `+` never arrives there. The Swiss layouts type both with Shift on digits, which arrive as digits; there only the key at
/// the US position of `=` (`^`, which egui has no key for) reaches Command+=.
const LAYOUT_PAIRS: &[(&str, &str, &str)] = &[("view.zoomIn", "Cmd+=", "Cmd+Plus")];

/// The layouts the window's key tests cover: the Mac layouts of the measurement (the list in the notes of [`LAYOUT_SAFE`]).
const MAC_LAYOUTS: &[&str] = &[
    "US",
    "ABC",
    "British",
    "British-PC",
    "German",
    "Austrian",
    "Swiss German",
    "French",
    "French-PC",
    "ABC-AZERTY",
    "Belgian",
    "Swiss French",
    "Spanish",
    "Spanish-ISO",
    "Latin American",
    "Portuguese",
    "Brazilian",
    "Italian",
    "Italian-Pro",
    "Swedish",
    "Swedish-Pro",
    "Norwegian",
    "Danish",
    "Finnish",
    "Icelandic",
    "Dutch",
];

/// The Windows layouts whose AltGr key (Ctrl+Alt: Windows reports the right Alt key as the two) types a letter on K: **read** on kbdlayout.info (`kbdhu`, `kbdcz`
/// and `kbdsl`, 2026-11-26), whose pages show the character of K's third column, ł, on each (the page's table is flattened, so the column is inferred from its order). The list
/// names what was looked at and is no list of every layout that does.
const ALTGR_TYPES_A_LETTER_ON_K: &[&str] = &["Czech", "Hungarian", "Slovak"];

/// A key a Mac reserves: the key, what the Mac does with it, and the binding (command and parameters) that may have it.
type Reserved = (&'static str, &'static str, Option<(&'static str, &'static str)>);

fn leaked(text: &str) -> &'static str {
    Box::leak(text.to_owned().into_boxed_str())
}

/// Every command that has a shortcut on `os`, the engine's and the window's, then the keys of [`WINDOW_KEYS`], with the ones with the most
/// modifiers first, so that `Cmd+Shift+4` is taken before `Cmd+4` can claim the same press (an extra Shift on a digit or a sign stands: [`press_matches`]).
fn shortcuts(os: OperatingSystem) -> Vec<Binding> {
    super::shortcuts_for(os, false)
}

#[test]
fn registry_strings_become_shortcuts() {
    assert_eq!(parse("Cmd+Z"), Some(KeyboardShortcut::new(Modifiers::COMMAND, Key::Z)));
    assert_eq!(parse("Cmd+Shift+Z"), Some(KeyboardShortcut::new(Modifiers::COMMAND | Modifiers::SHIFT, Key::Z)));
    assert_eq!(parse("Cmd+="), Some(KeyboardShortcut::new(Modifiers::COMMAND, Key::Equals)));
    assert_eq!(parse("Cmd+-"), Some(KeyboardShortcut::new(Modifiers::COMMAND, Key::Minus)));
    assert_eq!(parse("Cmd+Nonsense"), None);
    assert_eq!(parse("Z+Cmd"), None);
    assert_eq!(parse(""), None);
}

#[test]
fn a_second_shortcut_belongs_to_a_registered_command() {
    for (id, spec) in ALSO.iter().chain(OFF_MAC_ALSO) {
        assert!(diacraft_engine::find_command(id).is_some() || crate::commands::find_ui_command(id).is_some(), "{id}");
        assert!(parse(spec).is_some(), "{spec}");
    }
}

/// Ctrl+G groups off a Mac; on a Mac Command+G stays the system's "find the next one".
#[test]
fn ctrl_g_groups_everywhere_but_on_a_mac() {
    let ctrl_g = KeyboardShortcut::new(Modifiers::COMMAND, Key::G);
    for os in SYSTEMS {
        let bound: Vec<&str> = shortcuts(os).iter().filter(|b| b.shortcut == ctrl_g).map(|b| b.id).collect();
        let want: &[&str] = if os == OperatingSystem::Mac { &[] } else { &["arrange.group"] };
        assert_eq!(bound, want, "{os:?}");
    }
}

#[test]
fn every_registered_shortcut_can_be_pressed_and_none_is_taken_twice() {
    for os in SYSTEMS {
        let all = shortcuts(os);
        let with: usize = command_specs().iter().filter(|c| c.shortcut.is_some()).count()
            + UI_COMMANDS.iter().filter(|c| c.shortcut.is_some()).count()
            + ALSO.len()
            + if os == OperatingSystem::Mac { MAC_ALSO.len() } else { OFF_MAC_ALSO.len() }
            + WINDOW_KEYS.len();
        assert_eq!(all.len(), with, "{os:?}: a registered shortcut does not parse");
        for (i, b) in all.iter().enumerate() {
            assert!(all.iter().skip(i + 1).all(|other| other.shortcut != b.shortcut), "{os:?}: {} shares its shortcut with another command", b.id);
        }
    }
}

/// A Mac key stands in for a key the command has elsewhere (so that it cannot go stale when that key moves), and only on a Mac. Fit to
/// Window is Command+0 there, and no command takes Command+Shift+W, the system's Close a file and its associated windows.
#[test]
fn a_mac_key_replaces_a_key_the_command_has_and_only_on_a_mac() {
    let everywhere: Vec<(&str, &str)> = command_specs()
        .iter()
        .filter_map(|c| c.shortcut.map(|s| (c.id, s)))
        .chain(UI_COMMANDS.iter().filter_map(|c| c.shortcut.map(|s| (c.id, s))))
        .chain(ALSO.iter().copied())
        .chain(WINDOW_KEYS.iter().map(|k| (k.command, k.shortcut)))
        .collect();
    // One entry for each key it replaces: a second would never be read.
    for (i, (id, elsewhere, _)) in MAC_KEYS.iter().enumerate() {
        assert!(MAC_KEYS.iter().skip(i + 1).all(|(other, key, _)| (other, key) != (id, elsewhere)), "{id} {elsewhere} is replaced twice");
    }
    for (id, elsewhere, mac) in MAC_KEYS {
        assert!(everywhere.contains(&(*id, *elsewhere)), "{id} has no key {elsewhere} for the Mac's {mac} to replace");
        assert!(parse(mac).is_some(), "{mac}");
        assert_eq!(key_on(OperatingSystem::Mac, id, elsewhere), *mac);
        assert_eq!(key_on(OperatingSystem::Windows, id, elsewhere), *elsewhere);
        assert_eq!(key_on(OperatingSystem::Nix, id, elsewhere), *elsewhere);
    }
    let close_file = parse("Cmd+Shift+W");
    assert!(shortcuts(OperatingSystem::Mac).iter().all(|b| Some(b.shortcut) != close_file), "Command+Shift+W is the system's on a Mac");
    let fit = |os| shortcuts(os).into_iter().filter(|b| b.id == "view.fitPage").map(|b| b.shortcut).collect::<Vec<_>>();
    assert_eq!(fit(OperatingSystem::Mac), [KeyboardShortcut::new(Modifiers::COMMAND, Key::Num0)]);
    assert_eq!(fit(OperatingSystem::Windows), [KeyboardShortcut::new(Modifiers::COMMAND | Modifiers::SHIFT, Key::W)]);
}

/// The browser version's own keys: Ctrl+W (Command+W on a Mac) closes the window, bound only where there is a page, and clashing with no other key on any system. On a Mac it
/// is the key the Mac gives to Close Window, and the command does that very thing.
#[test]
fn the_web_keys_are_bound_on_the_web_only_and_clash_with_nothing() {
    assert_eq!(MAC_RESERVED.len(), 108);
    for os in SYSTEMS {
        let desktop = shortcuts_for(os, false);
        let web = shortcuts_for(os, true);
        assert_eq!(web.len(), desktop.len() + WEB_ALSO.len(), "{os:?}");
        assert!(desktop.iter().all(|b| b.id != "app.closeWindow"), "{os:?}: the desktop window has no Ctrl+W");
        for (i, b) in web.iter().enumerate() {
            assert!(web.iter().skip(i + 1).all(|other| other.shortcut != b.shortcut), "{os:?}: {} shares its shortcut with another command", b.id);
        }
        let close: Vec<_> = web.iter().filter(|b| b.id == "app.closeWindow").map(|b| b.shortcut).collect();
        assert_eq!(close, [KeyboardShortcut::new(Modifiers::COMMAND, Key::W)], "{os:?}");
    }
    for (id, spec) in WEB_ALSO {
        assert!(crate::commands::find_ui_command(id).is_some(), "{id}");
        assert!(parse(spec).is_some(), "{spec}");
    }
    let mac_close = MAC_RESERVED.iter().find(|(key, ..)| *key == "Cmd+W").expect("the Mac's own Close Window is listed");
    assert_eq!(mac_close.1, "close the window", "the key does on the web what the Mac does with it");
}

/// Paste Special is Ctrl+Alt+V off a Mac and Shift+Command+V on one, each the one binding on its key; neither runs on Ctrl+V or Command+V,
/// and Ctrl+V or Command+V never runs Paste Special or anything but Paste.
#[test]
fn paste_special_is_its_own_key_and_never_fires_on_paste() {
    let none = Modifiers::NONE;
    for os in SYSTEMS {
        let all = shortcuts(os);
        let mine: Vec<KeyboardShortcut> = all.iter().filter(|b| b.id == "window.pasteSpecial").map(|b| b.shortcut).collect();
        let want = if os == OperatingSystem::Mac { "Cmd+Shift+V" } else { "Cmd+Alt+V" };
        assert_eq!(mine, [parse(want).unwrap()], "{os:?}");
        let on: Vec<&str> = all.iter().filter(|b| b.shortcut == mine[0]).map(|b| b.id).collect();
        assert_eq!(on, ["window.pasteSpecial"], "{os:?}: no other binding has the key");
        let paste = shortcut_of(os, "clipboard.paste", false).unwrap();
        let (plain, special) = if os == OperatingSystem::Mac {
            (Modifiers { mac_cmd: true, command: true, ..none }, Modifiers { mac_cmd: true, command: true, shift: true, ..none })
        } else {
            (Modifiers { ctrl: true, command: true, ..none }, Modifiers { ctrl: true, command: true, alt: true, ..none })
        };
        assert!(press_matches(os, &paste, Key::V, plain) && !press_matches(os, &paste, Key::V, special), "{os:?}: Paste on its key alone");
        assert!(
            press_matches(os, &mine[0], Key::V, special) && !press_matches(os, &mine[0], Key::V, plain),
            "{os:?}: Paste Special on its key alone"
        );
    }
}

/// No key of the Mac's table is one the Mac reserves, unless the key does there what the Mac does with it. Command+H (the app menu's Hide),
/// Command+Shift+4 (a screenshot) and F11 (Show Desktop) are the window's keys on the other systems, and six more by convention; each has a Mac key
/// of its own.
#[test]
fn no_mac_key_is_one_the_mac_or_the_app_menu_reserves() {
    assert_eq!(MAC_RESERVED.len(), 108);
    let mut taken = Vec::new();
    for (key, what, allowed) in MAC_RESERVED.iter() {
        let reserved = parse(key).unwrap_or_else(|| panic!("{key} does not parse"));
        for b in shortcuts(OperatingSystem::Mac).iter().filter(|b| b.shortcut == reserved) {
            if *allowed != Some((b.id, b.params)) {
                taken.push(format!("{key} ({what}): {} {}", b.id, b.params));
            }
        }
    }
    assert!(taken.is_empty(), "keys a Mac reserves:\n{}", taken.join("\n"));
    // Each binding that may have a key of the list has it on a Mac, so that the list cannot name a binding that is gone.
    let mac = shortcuts(OperatingSystem::Mac);
    for (key, _, allowed) in MAC_RESERVED.iter() {
        if let Some((id, params)) = allowed {
            let reserved = parse(key);
            assert!(mac.iter().any(|b| Some(b.shortcut) == reserved && b.id == *id && b.params == *params), "{key} is no longer {id} {params}");
        }
    }
    // Elsewhere the keys stay as they were.
    let flip = |os| shortcuts(os).into_iter().filter(|b| b.id == "arrange.flip").map(|b| (b.params, b.shortcut)).collect::<Vec<_>>();
    let (h, v) = (r#"{"axis":"horizontal"}"#, r#"{"axis":"vertical"}"#);
    let cmd = Modifiers::COMMAND;
    assert_eq!(flip(OperatingSystem::Windows), [(h, KeyboardShortcut::new(cmd, Key::H)), (v, KeyboardShortcut::new(cmd, Key::J))]);
    assert_eq!(
        flip(OperatingSystem::Mac),
        [(h, KeyboardShortcut::new(cmd | Modifiers::SHIFT, Key::H)), (v, KeyboardShortcut::new(cmd | Modifiers::ALT, Key::J))]
    );
}

/// The keys that type no character, which a layout does not move.
fn types_no_character(key: Key) -> bool {
    let name = key.name();
    let function = name.len() > 1 && name.starts_with('F') && name.bytes().skip(1).all(|b| b.is_ascii_digit());
    function
        || matches!(
            key,
            Key::ArrowDown
                | Key::ArrowLeft
                | Key::ArrowRight
                | Key::ArrowUp
                | Key::Escape
                | Key::Tab
                | Key::Backspace
                | Key::Enter
                | Key::Insert
                | Key::Delete
                | Key::Home
                | Key::End
                | Key::PageUp
                | Key::PageDown
        )
}

/// The character of a key, as the lists above write it.
fn character(key: Key) -> Option<char> {
    match key {
        Key::Minus => Some('-'),
        Key::Comma => Some(','),
        Key::Period => Some('.'),
        Key::Equals => Some('='),
        Key::Plus => Some('+'),
        Key::Pipe => Some('|'),
        other => {
            let mut chars = other.name().chars();
            chars.next().filter(|_| chars.next().is_none())
        }
    }
}

/// Every key of the Mac's table is one the common Mac layouts can press (the measured lists above): a key that types no character, or a
/// character of `LAYOUT_SAFE` (`LAYOUT_SAFE_WITH_SHIFT` when the shortcut holds Shift) pressed with Command, or one of a pair that together reach
/// every layout. Command+| was none of these: no layout of the list but Latin American can press it here.
#[test]
fn every_mac_key_is_one_the_common_mac_layouts_can_press() {
    let mac = shortcuts(OperatingSystem::Mac);
    let on_mac = |id: &str, spec: &str| mac.iter().any(|b| b.id == id && Some(b.shortcut) == parse(spec));
    let mut refused = Vec::new();
    for b in &mac {
        let (key, modifiers) = (b.shortcut.logical_key, b.shortcut.modifiers);
        if types_no_character(key) {
            continue;
        }
        let safe = if modifiers.shift { LAYOUT_SAFE_WITH_SHIFT } else { LAYOUT_SAFE };
        let in_list = character(key).is_some_and(|c| safe.contains(c));
        // Option with a letter alone types a sign there, which comes to the window as the key's US position: a character needs Command.
        let with_command = modifiers.command;
        let paired = LAYOUT_PAIRS.iter().any(|(id, one, other)| {
            *id == b.id && [(one, other), (other, one)].iter().any(|(this, partner)| parse(this) == Some(b.shortcut) && on_mac(id, partner))
        });
        if !(with_command && in_list) && !paired {
            refused.push(format!("{} {}: {:?} with {:?}", b.id, b.params, key, modifiers));
        }
    }
    assert!(refused.is_empty(), "keys some common Mac layouts cannot press:\n{}", refused.join("\n"));
    // The lists hold what they say, so that the test cannot pass on a list widened by mistake.
    assert!(LAYOUT_SAFE.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || "-,.".contains(c)));
    assert_eq!(LAYOUT_SAFE.len(), 26 + 10 + 3);
    assert!(LAYOUT_SAFE_WITH_SHIFT.chars().all(|c| c.is_ascii_uppercase()) && LAYOUT_SAFE_WITH_SHIFT.len() == 26);
    for (id, one, other) in LAYOUT_PAIRS {
        assert!(on_mac(id, one) && on_mac(id, other), "{id} has both {one} and {other} on a Mac");
    }
    // The keys moved: Center, the font sizes; and Command+| is no key of the Mac's.
    let keys_of = |id: &str, params: &str| mac.iter().filter(|b| b.id == id && b.params == params).map(|b| b.shortcut).collect::<Vec<_>>();
    let cmd = Modifiers::COMMAND;
    assert_eq!(keys_of("format.text", r#"{"align":"center"}"#), [KeyboardShortcut::new(cmd | Modifiers::SHIFT, Key::E)]);
    assert_eq!(keys_of("format.size", r#"{"step":"up"}"#), [KeyboardShortcut::new(cmd | Modifiers::ALT, Key::Period)]);
    assert_eq!(keys_of("format.size", r#"{"step":"down"}"#), [KeyboardShortcut::new(cmd | Modifiers::ALT, Key::Comma)]);
    assert!(mac.iter().all(|b| b.shortcut.logical_key != Key::Pipe), "no Mac key is on |");
}

/// Backspace is a key of the Mac's only, beside Delete. Command+Plus zooms in on every system, beside Command+=.
#[test]
fn the_macs_second_keys_are_on_a_mac_only() {
    let keys = |os, id: &str| shortcuts(os).into_iter().filter(|b| b.id == id).map(|b| b.shortcut).collect::<Vec<_>>();
    let delete = KeyboardShortcut::new(Modifiers::NONE, Key::Delete);
    let backspace = KeyboardShortcut::new(Modifiers::NONE, Key::Backspace);
    assert_eq!(keys(OperatingSystem::Mac, "shape.delete"), [delete, backspace]);
    let [zoom_in, alt_f6, plus] =
        [(Modifiers::COMMAND, Key::Equals), (Modifiers::ALT, Key::F6), (Modifiers::COMMAND, Key::Plus)].map(|(m, k)| KeyboardShortcut::new(m, k));
    assert_eq!(SYSTEMS.map(|os| keys(os, "view.zoomIn")), [[zoom_in, alt_f6, plus]; 3]);
    for os in [OperatingSystem::Windows, OperatingSystem::Nix] {
        assert_eq!(keys(os, "shape.delete"), [delete], "{os:?}");
        assert!(shortcuts(os).iter().all(|b| b.shortcut != backspace), "{os:?}");
        let keys_of = |params: &str| shortcuts(os).into_iter().filter(|b| b.params == params).map(|b| b.shortcut).collect::<Vec<_>>();
        let ctrl_shift = Modifiers::COMMAND | Modifiers::SHIFT;
        assert_eq!(keys_of(r#"{"align":"center"}"#), [KeyboardShortcut::new(ctrl_shift, Key::C)], "{os:?}");
        assert_eq!(keys_of(r#"{"step":"up"}"#), [KeyboardShortcut::new(ctrl_shift, Key::Period)], "{os:?}");
        assert_eq!(keys_of(r#"{"step":"down"}"#), [KeyboardShortcut::new(ctrl_shift, Key::Comma)], "{os:?}");
    }
    for (id, spec) in MAC_ALSO {
        assert!(diacraft_engine::find_command(id).is_some() || crate::commands::find_ui_command(id).is_some(), "{id}");
        assert!(parse(spec).is_some(), "{spec}");
    }
}

/// Shift+F5 opens the Page Setup dialog's Page Size tab on every system, and the
/// press runs nothing else. No F5 binding fires on Shift+F5, and F5 alone runs Presentation Mode only.
#[test]
fn shift_f5_opens_the_page_setup_dialog_on_page_size() {
    let setup = KeyboardShortcut::new(Modifiers::SHIFT, Key::F5);
    for os in SYSTEMS {
        let pressed: Vec<_> = shortcuts(os)
            .into_iter()
            .filter(|b| press_matches(os, &b.shortcut, Key::F5, Modifiers::SHIFT))
            .map(|b| (b.id, b.params, b.in_text_box))
            .collect();
        assert_eq!(pressed, [("window.pageSetup", r#"{"tab":"Page Size"}"#, false)], "{os:?}: Shift+F5 runs Page Setup only");
        assert!(shortcuts(os).iter().any(|b| b.shortcut == setup && b.id == "window.pageSetup"), "{os:?}");
        let present = KeyboardShortcut::new(Modifiers::NONE, Key::F5);
        assert!(
            shortcuts(os)
                .iter()
                .all(|b| b.shortcut.logical_key != Key::F5 || b.shortcut == setup || (b.shortcut == present && b.id == "window.presentation")),
            "{os:?}: only Shift+F5 and Presentation Mode's F5 are on F5"
        );
        let alone: Vec<_> = shortcuts(os).into_iter().filter(|b| press_matches(os, &b.shortcut, Key::F5, Modifiers::NONE)).map(|b| b.id).collect();
        assert_eq!(alone, ["window.presentation"], "{os:?}: F5 alone runs Presentation Mode only");
    }
}

/// Shift+F11 adds a page at the end and shows it, on every system, and
/// no other key runs on that press; F11 alone is still the Text dialog where the system gives it that key.
#[test]
fn shift_f11_adds_a_page_at_the_end_on_every_system() {
    let insert = KeyboardShortcut::new(Modifiers::SHIFT, Key::F11);
    for os in SYSTEMS {
        let keys_of = |id: &str| shortcuts(os).into_iter().filter(|b| b.id == id).map(|b| b.shortcut).collect::<Vec<_>>();
        assert_eq!(keys_of("window.insertPage"), [insert], "{os:?}: the new command is on Shift+F11");
        let pressed: Vec<_> = shortcuts(os)
            .into_iter()
            .filter(|b| press_matches(os, &b.shortcut, Key::F11, Modifiers::SHIFT))
            .map(|b| (b.id, b.params, b.in_text_box))
            .collect();
        assert_eq!(pressed, [("window.insertPage", "{}", false)], "{os:?}: Shift+F11 runs the new command only");
        if os != OperatingSystem::Mac {
            assert!(
                shortcuts(os).iter().any(|b| b.id == "window.textDialog" && press_matches(os, &b.shortcut, Key::F11, Modifiers::NONE)),
                "{os:?}: F11 alone still opens the Text dialog"
            );
        }
    }
}

/// Every engine command whose key the window runs through its own command names a window command that exists, and an engine command with a key.
#[test]
fn the_engine_keys_the_window_runs_itself_name_window_commands() {
    for (engine, window, source) in ENGINE_KEYS_FOR_THE_WINDOW {
        let spec = diacraft_engine::find_command(engine).unwrap_or_else(|| panic!("{engine} is not an engine command"));
        assert!(spec.shortcut.is_some(), "{engine} has no key of its own");
        assert!(crate::commands::find_ui_command(window).is_some(), "{window} is not a window command");
        assert!(!source.is_empty());
    }
}

/// Ctrl+Alt+K doubles the connection points and Ctrl+Alt+Shift+K halves them (Command+Option+K and Shift+Command+Option+K on a Mac), as the
/// window keys of one window command, on every system; none is a key a browser keeps or a Mac reserves.
#[test]
fn the_connection_point_keys_are_on_every_system_and_none_is_reserved() {
    assert_eq!(MAC_RESERVED.len(), 108);
    let cmd = Modifiers::COMMAND;
    let (double, halve) =
        (KeyboardShortcut::new(cmd | Modifiers::ALT, Key::K), KeyboardShortcut::new(cmd | Modifiers::ALT | Modifiers::SHIFT, Key::K));
    for os in SYSTEMS {
        let keys = |action: &str| {
            shortcuts_for(os, true)
                .into_iter()
                .filter(|b| b.id == "window.connectionPointsDo" && b.params == format!(r#"{{"action":"{action}"}}"#))
                .map(|b| (b.shortcut, b.in_text_box))
                .collect::<Vec<_>>()
        };
        assert_eq!(keys("double"), [(double, false)], "{os:?}: Double is on Ctrl+Alt+K and stands aside while text is edited");
        assert_eq!(keys("halve"), [(halve, false)], "{os:?}: Halve is on Ctrl+Alt+Shift+K");
        assert!(!kept_by_browser(os, &double) && !kept_by_browser(os, &halve), "{os:?}: no browser keeps either");
    }
    // No key the Mac reserves is either of them, and each is a letter with Command, which every common Mac layout reaches (the notes of `LAYOUT_SAFE`).
    for (key, what, _) in MAC_RESERVED.iter() {
        let reserved = parse(key).unwrap_or_else(|| panic!("{key}"));
        assert!(reserved != double && reserved != halve, "{key} is {what} on a Mac");
    }
    assert!(LAYOUT_SAFE.contains('K') && LAYOUT_SAFE_WITH_SHIFT.contains('K'));
    assert_eq!(double.logical_key, Key::K);
    assert!(double.modifiers.command && double.modifiers.alt && !double.modifiers.shift);
}

/// The layouts the window's key tests cover each reach the keys as the letter K, and the ones where AltGr+K types a letter are named. On a Mac the keys
/// are Command and Option: with Command held the layout's Command table gives the letter whatever Option does to it, on every layout of the measured list. On Windows and Linux
/// the keys are Ctrl+Alt, which Windows takes for AltGr, and on the layouts named a person who types a letter with it (ł) with a shape selected and no text box
/// open is a person the key would act for: the window leaves a press that typed a character alone (`let_typed_text_win`), and names the layouts here.
#[test]
fn the_layouts_the_key_tests_cover_reach_the_letter_k_and_those_with_altgr_k_are_named() {
    assert_eq!(MAC_LAYOUTS.len(), 26, "measured twenty-six layouts");
    let mac = shortcuts(OperatingSystem::Mac);
    let on_mac = |action: &str| {
        mac.iter().find(|b| b.id == "window.connectionPointsDo" && b.params == format!(r#"{{"action":"{action}"}}"#)).map(|b| b.shortcut)
    };
    for (action, with_shift) in [("double", false), ("halve", true)] {
        let press = on_mac(action).unwrap_or_else(|| panic!("{action} has a key on a Mac"));
        assert_eq!(press.logical_key, Key::K);
        assert!(
            press.modifiers.command && press.modifiers.alt && press.modifiers.shift == with_shift,
            "{action}: Command and Option (and Shift to halve)"
        );
        let safe = if with_shift { LAYOUT_SAFE_WITH_SHIFT } else { LAYOUT_SAFE };
        assert!(
            character(press.logical_key).is_some_and(|c| safe.contains(c)),
            "{action}: K is a letter every layout of the list reaches with Command"
        );
    }
    // Elsewhere the same keys are Ctrl+Alt: no Command key, and so AltGr where the system says so.
    for os in [OperatingSystem::Windows, OperatingSystem::Nix] {
        let keys: Vec<_> = shortcuts(os).into_iter().filter(|b| b.id == "window.connectionPointsDo").map(|b| b.shortcut).collect();
        assert_eq!(keys.len(), 2, "{os:?}");
        assert!(keys.iter().all(|k| k.logical_key == Key::K && k.modifiers.alt && k.modifiers.command), "{os:?}");
    }
    assert_eq!(ALTGR_TYPES_A_LETTER_ON_K, ["Czech", "Hungarian", "Slovak"]);
    assert!(ALTGR_TYPES_A_LETTER_ON_K.iter().all(|name| !MAC_LAYOUTS.contains(name)), "a Mac has no AltGr: those are Windows layouts");
}

/// A window key names a window command, with parameters that command takes and that are JSON.
#[test]
fn every_window_key_names_a_window_command_with_parameters_it_takes() {
    for k in WINDOW_KEYS {
        let command = crate::commands::find_ui_command(k.command)
            .unwrap_or_else(|| panic!("{} names `{}`, which is not a window command", k.shortcut, k.command));
        let params: Value = serde_json::from_str(k.params).unwrap_or_else(|e| panic!("{}: {e}", k.shortcut));
        let allowed = diacraft_engine::param_keys(command.params).unwrap();
        let object = params.as_object().unwrap_or_else(|| panic!("{}: the parameters are not an object", k.shortcut));
        assert!(
            object.keys().all(|key| allowed.contains(&key.as_str())) && (allowed.is_empty() || !object.is_empty()),
            "{}: {} does not take {:?}",
            k.shortcut,
            k.command,
            object.keys().collect::<Vec<_>>()
        );
        assert!(!k.source.is_empty());
    }
}
