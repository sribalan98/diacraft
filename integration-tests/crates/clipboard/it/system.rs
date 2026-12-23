//! Which clipboard a desktop's environment names. No test connects to one.

use std::ffi::OsString;

use diacraft_clipboard::system::{Choice, choose};

fn pick(vars: &[(&str, &str)]) -> Choice {
    choose(|name| vars.iter().find(|(n, _)| *n == name).map(|(_, v)| OsString::from(v)))
}

#[test]
fn a_wayland_session_uses_wayland_and_an_x11_session_x11() {
    assert_eq!(pick(&[("WAYLAND_DISPLAY", "wayland-0"), ("DISPLAY", ":0")]), Choice::Wayland);
    assert_eq!(pick(&[("WAYLAND_SOCKET", "5")]), Choice::Wayland);
    assert_eq!(pick(&[("DISPLAY", ":0")]), Choice::X11);
}

#[test]
fn a_window_told_to_use_x11_under_wayland_uses_x11() {
    // A window is told to use X11 by an empty `WAYLAND_DISPLAY`: winit reads no variable that asks for it.
    assert_eq!(pick(&[("WAYLAND_DISPLAY", ""), ("DISPLAY", ":0")]), Choice::X11);
}

#[test]
fn no_display_or_an_empty_name_is_no_clipboard() {
    assert_eq!(pick(&[]), Choice::Nothing);
    assert_eq!(pick(&[("WAYLAND_DISPLAY", ""), ("DISPLAY", "")]), Choice::Nothing);
    assert_eq!(pick(&[("WAYLAND_DISPLAY", ""), ("WAYLAND_SOCKET", "")]), Choice::Nothing);
}

#[test]
fn a_wayland_session_uses_wayland_whatever_a_variable_that_winit_does_not_read_says() {
    let session = [("WAYLAND_DISPLAY", "wayland-0"), ("DISPLAY", ":0"), ("WINIT_UNIX_BACKEND", "x11")];
    assert_eq!(pick(&session), Choice::Wayland, "the window is a Wayland window there, so the clipboard is the compositor's");
}
