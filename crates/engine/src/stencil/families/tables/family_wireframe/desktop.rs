//! **Our own figures of the desktop window parts**: Dialogs, Toolbars and Controls, written from the words
//! about each look (M18) in DiaCraft's neutral wireframe style, like no one system's window chrome.
//!
//! * Our rule: a toolbar icon and a message icon draw their glyph in lines of the wireframe's ink over light fills, where the reference reads no line,
//!   so that a glyph of strokes shows.
//! * Our rule: the Calendar draws the month its rows name: a header of the month and the year, a column for each day of the week from the row Begin week on, and the
//!   dates in a grid, each worked out by a formula from the rows (no date is stored), in the language of its Language row, one of DiaCraft's own seven (English on drop).

use super::kit::{
    self, Bx, Kit, Span, Style, WHOLE, chevron, cross, disc, down, fill, fill_when, hide, line, noline, oval, part, poly, rect, rounded, tick, up,
};
use super::look::Wf;
use crate::stencil::family_general::figure::Path;

/// The height of a title bar, in millimetres (the observed 0.372 in).
const TITLE_MM: f64 = 9.45;

/// A title-bar button's glyph.
#[derive(Clone, Copy)]
enum Glyph {
    Close,
    Maximize,
    Minimize,
}

/// Draws the desktop master of `wf`.
#[expect(clippy::too_many_lines, reason = "drawing table: one arm per figure")]
pub(in crate::stencil) fn draw(wf: &Wf, k: &mut Kit) {
    match wf.kind() {
        "dialog-form" => window(k, &[Glyph::Close]),
        "application-form" => window(k, &[Glyph::Minimize, Glyph::Maximize, Glyph::Close]),
        "panel" => {
            k.path(rect(0.0, 0.0, 1.0, 1.0));
            k.path(rect(0.015, 0.04, 0.985, 0.96).open());
        }
        "dialog-button" => dialog_button(k),
        "status-bar" | "menu-bar" => {
            k.path(rect(0.0, 0.0, 1.0, 1.0));
            k.fill(kit::SHADE);
        }
        "status-bar-item" | "status-bar-icon" => {
            k.path(rect(0.0, 0.0, 1.0, 1.0));
            k.path(line(&[(0.0, 0.0), (0.0, 1.0), (1.0, 1.0)]));
            k.fill(kit::SHADE);
        }
        "status-bar-splitter" => {
            k.add(part("Groove", WHOLE, vec![line(&[(0.35, 0.1), (0.35, 0.9)]), line(&[(0.65, 0.1), (0.65, 0.9)])]));
        }
        "tab-bar" => {
            k.path(rect(0.0, 0.0, 1.0, 1.0).open().unlined());
            k.path(line(&[(0.0, 0.0), (1.0, 0.0)]));
        }
        "upper-tab-item" => tab(k, false),
        "bottom-tab-item" => tab(k, true),
        "scroll-bar" => scroll_bar(k),
        "resize-grabber" => {
            let grip = (1..=3).map(|n| {
                let a = 0.25 * f64::from(n);
                line(&[(1.0 - a, 0.05), (0.95, a - 0.0)])
            });
            let mut paths: Vec<Path> = vec![rect(0.0, 0.0, 1.0, 1.0).hidden_when("STRSAME(Sheet.5!Prop.Type,\"Status bar\")")];
            paths.extend(grip);
            k.add(fill(part("Grip", WHOLE, paths), kit::SHADE));
        }
        "notification-bubble" => {
            k.path(poly(&[(0.0, 0.18), (0.08, 0.18), (0.12, 0.0), (0.2, 0.18), (1.0, 0.18), (1.0, 1.0), (0.0, 1.0)]));
            k.text("Heading", (Span::In(1.5, 1.5), Span::End(0.5, 6.5)), "Heading", 9.0, Style::BOLD_LEFT);
        }
        "error-icon" => {
            k.path(disc());
            k.paths(cross(Bx(0.18, 0.18, 0.82, 0.82)));
        }
        "warning-icon" => {
            k.path(poly(&[(0.5, 0.95), (0.03, 0.08), (0.97, 0.08)]));
            k.path(line(&[(0.5, 0.68), (0.5, 0.36)]));
            k.path(oval(0.5, 0.23, 0.035, 0.035));
        }
        "information-icon" => {
            k.path(disc());
            k.path(line(&[(0.5, 0.2), (0.5, 0.55)]));
            k.path(oval(0.5, 0.72, 0.045, 0.045));
        }
        "question-icon" => {
            k.path(disc());
            k.path(Bx(0.0, 0.0, 1.0, 1.0).arc((0.5, 0.62), (0.14, 0.14), -std::f64::consts::FRAC_PI_2, std::f64::consts::PI));
            k.path(line(&[(0.5, 0.48), (0.5, 0.36)]));
            k.path(oval(0.5, 0.23, 0.04, 0.04));
        }
        "menu-bar-item" => menu_bar_item(k),
        "drop-down-menu" => {
            k.path(rect(0.03, -0.03, 1.03, 0.97).unlined());
            k.path(rect(0.0, 0.0, 1.0, 1.0));
        }
        "menu-item" => menu_item(k),
        "menu-item-separator" => {
            k.add(part("Gutter", (Span::Start(0.0, 6.0), Span::S(0.0, 1.0)), vec![rect(0.0, 0.0, 1.0, 1.0).open().unlined()]));
            k.add(part("Line", (Span::In(7.0, 1.0), Span::S(0.0, 1.0)), vec![line(&[(0.0, 0.5), (1.0, 0.5)])]));
        }
        "cut" => k.paths(kit::scissors(Bx::ALL)),
        "copy" => {
            k.add(part("Pages", WHOLE, kit::pages(Bx::ALL)));
        }
        "paste" => k.paths(kit::clipboard(Bx::ALL)),
        "delete" => k.paths(cross(Bx(-0.1, -0.1, 1.1, 1.1))),
        "new" => k.paths(kit::page(Bx::ALL)),
        "open" => k.paths(kit::folder(Bx::ALL)),
        "edit" => k.paths(kit::pencil(Bx::ALL)),
        "save" => k.paths(kit::disk(Bx::ALL)),
        "print" => k.paths(kit::printer(Bx::ALL)),
        "print-preview" => {
            k.paths(kit::page(Bx(0.0, 0.0, 0.8, 1.0)));
            k.paths(kit::magnifier(Bx(0.35, 0.0, 1.0, 0.65)));
        }
        "undo" => k.paths(kit::turn(Bx::ALL, true)),
        "redo" => k.paths(kit::turn(Bx::ALL, false)),
        "move" => k.paths(kit::four_ways(Bx::ALL)),
        "view-options" => {
            for (u, v) in [(0.0, 0.55), (0.35, 0.55), (0.0, 0.2), (0.35, 0.2)] {
                k.path(rect(u, v, u + 0.28, v + 0.28));
            }
            k.path(down(Bx(0.62, 0.2, 1.0, 0.6)));
        }
        "label" | "hyperlink" => k.path(rect(0.0, 0.0, 1.0, 1.0).open().unlined()),
        "text-box" => {
            k.path(rect(0.0, 0.0, 1.0, 1.0));
            k.path(line(&[(0.0, 0.0), (0.0, 1.0), (1.0, 1.0)]));
        }
        "button" => desktop_button(k),
        "list-box" => list_box(k),
        "list-box-item" => list_box_item(k),
        "drop-down" => arrow_button(k, &[(Span::S(0.0, 1.0), true)]),
        "spinner" => arrow_button(k, &[(Span::S(0.5, 1.0), false), (Span::S(0.0, 0.5), true)]),
        "checkbox" => checkbox(k),
        "radio-button" => radio(k),
        "tree-control" => {
            k.path(rect(0.0, 0.0, 1.0, 1.0));
            k.path(line(&[(0.0, 0.0), (0.0, 1.0), (1.0, 1.0)]));
        }
        "tree-control-item" => tree_item(k),
        "slider" => slider(k),
        "progress-bar" => progress(k),
        "calendar" => super::dates::month(k),
        "chevron" => {
            k.add(part("Back", WHOLE, vec![rect(0.0, 0.0, 1.0, 1.0).open().unlined()]));
            k.add(part("Arrow 1", (Span::S(0.15, 0.55), Span::S(0.2, 0.8)), vec![chevron(Bx::ALL)]));
            k.add(part("Arrow 2", (Span::S(0.45, 0.85), Span::S(0.2, 0.8)), vec![chevron(Bx::ALL)]));
        }
        _ => k.path(rect(0.0, 0.0, 1.0, 1.0)),
    }
}

fn glyph(g: Glyph) -> Vec<Path> {
    match g {
        Glyph::Close => cross(Bx(0.15, 0.15, 0.85, 0.85)),
        Glyph::Maximize => vec![rect(0.25, 0.25, 0.75, 0.75).open()],
        Glyph::Minimize => vec![line(&[(0.25, 0.3), (0.75, 0.3)])],
    }
}

/// A window: the frame (the group's own outline), a title bar with the title at its left, and the title-bar buttons at its right.
#[expect(clippy::cast_precision_loss, reason = "a window has at most three title buttons, exact in f64")]
fn window(k: &mut Kit, buttons: &[Glyph]) {
    k.path(rounded(k.wf.look.rounding_in * 25.4, false));
    k.add(noline(fill(part("Title bar", (Span::S(0.0, 1.0), Span::End(0.0, TITLE_MM)), vec![rect(0.0, 0.0, 1.0, 1.0)]), kit::SHADE)));
    let size = 6.0;
    for (n, g) in buttons.iter().rev().enumerate() {
        let name = match g {
            Glyph::Close => "Close",
            Glyph::Maximize => "Maximize",
            Glyph::Minimize => "Minimize",
        };
        let at = (Span::End(1.5 + (size + 1.0) * n as f64, size), Span::End((TITLE_MM - size) / 2.0, size));
        k.add(part(name, at, glyph(*g)));
    }
    let words = k.wf.look.words;
    if let super::look::Words::Text(title) = words {
        let room = 2.0 + (size + 1.0) * buttons.len() as f64;
        k.text("Title", (Span::In(2.5, room), Span::End(0.0, TITLE_MM)), title, k.wf.look.text_pt, Style::LEFT);
    }
}

/// The title-bar button whose Type row chooses its glyph.
fn dialog_button(k: &mut Kit) {
    k.add(fill_when(part("Button", WHOLE, vec![rect(0.0, 0.0, 1.0, 1.0)]), "IF(Sheet.5!User.Active,RGB(200,204,212),RGB(240,241,244))"));
    for (name, g) in [("Close", "Close"), ("Maximize", "Maximize"), ("Minimize", "Minimize")] {
        let glyph = match g {
            "Close" => glyph(Glyph::Close),
            "Maximize" => glyph(Glyph::Maximize),
            _ => glyph(Glyph::Minimize),
        };
        k.add(hide(part(name, (Span::S(0.2, 0.8), Span::S(0.1, 0.9)), glyph), &format!("NOT(STRSAME(Sheet.5!Prop.Type,\"{g}\"))")));
    }
    let restore = vec![rect(0.15, 0.15, 0.65, 0.65), rect(0.35, 0.35, 0.85, 0.85)];
    k.add(hide(part("Restore", (Span::S(0.2, 0.8), Span::S(0.1, 0.9)), restore), "NOT(STRSAME(Sheet.5!Prop.Type,\"Restore\"))"));
}

/// A tab: rounded corners at its top (or its bottom), lighter when it is the active one.
fn tab(k: &mut Kit, bottom: bool) {
    let shape: &[(f64, f64)] = if bottom {
        &[(0.0, 1.0), (0.0, 0.2), (0.06, 0.0), (0.94, 0.0), (1.0, 0.2), (1.0, 1.0)]
    } else {
        &[(0.0, 0.0), (0.0, 0.8), (0.06, 1.0), (0.94, 1.0), (1.0, 0.8), (1.0, 0.0)]
    };
    k.add(fill_when(part("Tab", WHOLE, vec![poly(shape)]), "IF(Sheet.5!User.Active,RGB(255,255,255),RGB(232,234,238))"));
}

/// The scroll bar: a trough, an arrow button at each end, and a thumb as long as its row says; Vertical lays it along the height.
fn scroll_bar(k: &mut Kit) {
    let v = "Sheet.5!User.Vertical=1";
    let (gw, gh) = (kit::g("Width"), kit::g("Height"));
    k.add(fill(part("Trough", WHOLE, vec![rect(0.0, 0.0, 1.0, 1.0)]), kit::SHADE));
    // The arrow buttons are squares of the bar's thickness at its two ends.
    let side = format!("IF({v},{gw},{gh})");
    let ends = [
        ("Arrow 1", format!("IF({v},{gw}*0.5,{side}*0.5)"), format!("IF({v},{gh}-{side}*0.5,{gh}*0.5)"), false),
        ("Arrow 2", format!("IF({v},{gw}*0.5,{gw}-{side}*0.5)"), format!("IF({v},{side}*0.5,{gh}*0.5)"), true),
    ];
    for (name, px, py, far) in ends {
        let arrow = |vertical: bool| -> Path {
            let b = Bx(0.15, 0.15, 0.85, 0.85);
            match (vertical, far) {
                (true, false) => up(b),
                (true, true) => down(b),
                (false, false) => kit::left(b),
                (false, true) => kit::play(b),
            }
        };
        let paths = vec![rect(0.0, 0.0, 1.0, 1.0), arrow(true).hidden_when(format!("NOT({v})")), arrow(false).hidden_when(v)];
        let member = crate::stencil::family_general::figure::Member { frame: Some([px, py, side.clone(), side.clone()]), ..part(name, WHOLE, paths) };
        k.add(fill(member, kit::PAPER));
    }
    // The thumb: its length the row's share of the room between the arrows, from just after the first arrow.
    let share = "MIN(MAX(Sheet.5!Prop.ThumbLength,1),100)/100";
    let run = format!("IF({v},{gh},{gw})-2*{side}");
    let len = format!("({run})*{share}");
    let px = format!("IF({v},{gw}*0.5,{side}+{len}*0.5)");
    let py = format!("IF({v},{gh}-{side}-{len}*0.5,{gh}*0.5)");
    let (tw, th) = (format!("IF({v},{side}*0.7,{len})"), format!("IF({v},{len},{side}*0.7)"));
    let thumb =
        crate::stencil::family_general::figure::Member { frame: Some([px, py, tw, th]), ..part("Thumb", WHOLE, vec![rect(0.0, 0.0, 1.0, 1.0)]) };
    k.add(fill_when(thumb, "IF(Sheet.5!User.State=2,RGB(214,216,222),IF(Sheet.5!User.State=1,RGB(90,96,110),RGB(150,154,164)))"));
}

/// A menu bar item: a highlight when hovered or selected, an icon and a drop arrow its rows show, and its name.
fn menu_bar_item(k: &mut Kit) {
    k.add(hide(fill(part("Highlight", WHOLE, vec![rect(0.0, 0.0, 1.0, 1.0)]), "RGB(214,218,226)"), "OR(Sheet.5!User.State=0,Sheet.5!User.State=3)"));
    k.add(hide(dashed_box(part("Icon", (Span::Start(1.0, 4.0), Span::At(0.5, 4.0)), vec![rect(0.0, 0.0, 1.0, 1.0)])), "NOT(Sheet.5!User.ShowIcon)"));
    k.add(hide(fill(part("Arrow", (Span::End(0.5, 3.0), Span::At(0.5, 3.0)), vec![down(Bx::ALL)]), kit::INK), "NOT(Sheet.5!User.ShowDropDown)"));
}

fn dashed_box(member: crate::stencil::family_general::figure::Member) -> crate::stencil::family_general::figure::Member {
    kit::dashed(member)
}

/// A menu item: a highlight when selected, an icon box, a tick or a dot for the Checked and Radio types, a submenu arrow for Cascading, and its label.
fn menu_item(k: &mut Kit) {
    k.add(hide(noline(fill(part("Highlight", WHOLE, vec![rect(0.0, 0.0, 1.0, 1.0)]), "RGB(214,218,226)")), "Sheet.5!User.State<>1"));
    k.add(kit::dashed(part("Icon", (Span::Start(1.0, 4.0), Span::At(0.5, 4.0)), vec![rect(0.0, 0.0, 1.0, 1.0).open()])));
    k.add(hide(part("Check", (Span::Start(1.0, 4.0), Span::At(0.5, 4.0)), vec![tick(Bx::ALL)]), "Sheet.5!User.Kind<>2"));
    k.add(hide(fill(part("Radio", (Span::Start(2.0, 2.0), Span::At(0.5, 2.0)), vec![disc()]), kit::INK), "Sheet.5!User.Kind<>1"));
    k.add(hide(part("Arrow", (Span::End(1.0, 3.0), Span::At(0.5, 3.0)), vec![chevron(Bx::ALL)]), "Sheet.5!User.Kind<>3"));
    let at = k.text("Label", (Span::In(7.0, 6.0), Span::S(0.0, 1.0)), "", 8.0, Style::LEFT);
    let _ = at;
}

/// The desktop button: a raised rectangle, sunken when selected, greyed when disabled.
fn desktop_button(k: &mut Kit) {
    k.add(fill_when(
        part("Face", WHOLE, vec![rounded(0.6, true)]),
        "IF(Sheet.5!User.State=4,RGB(244,245,247),IF(Sheet.5!User.State=1,RGB(214,218,226),IF(Sheet.5!User.State=2,RGB(226,232,242),RGB(236,237,240))))",
    ));
    k.add(hide(part("Light", (Span::In(0.4, 0.4), Span::In(0.4, 0.4)), vec![line(&[(0.0, 0.0), (0.0, 1.0), (1.0, 1.0)])]), "Sheet.5!User.State=1"));
    k.add(hide(part("Shadow", (Span::In(0.4, 0.4), Span::In(0.4, 0.4)), vec![line(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0)])]), "Sheet.5!User.State<>1"));
}

/// The list box: a sunken box, its column header and a scroll bar at its right.
fn list_box(k: &mut Kit) {
    k.path(rect(0.0, 0.0, 1.0, 1.0));
    k.add(fill(part("Header", (Span::S(0.0, 1.0), Span::End(0.0, 7.34)), vec![rect(0.0, 0.0, 1.0, 1.0)]), kit::SHADE));
    k.add(fill(part("Scroll bar", (Span::End(0.0, 5.0), Span::In(0.0, 7.34)), vec![rect(0.0, 0.0, 1.0, 1.0)]), kit::SHADE));
    k.text("Column", (Span::In(1.0, 1.0), Span::End(0.0, 7.34)), "Column 1", 9.0, Style::LEFT);
}

/// A list box item: a row highlighted when selected, room for the placeholders its row asks for, and its text.
fn list_box_item(k: &mut Kit) {
    k.add(hide(noline(fill(part("Highlight", WHOLE, vec![rect(0.0, 0.0, 1.0, 1.0)]), "RGB(214,218,226)")), "Sheet.5!User.State<>1"));
    for n in 0..2u8 {
        let at = (Span::Start(1.0 + 5.0 * f64::from(n), 4.0), Span::At(0.5, 4.0));
        k.add(hide(
            kit::dashed(part(if n == 0 { "Placeholder 1" } else { "Placeholder 2" }, at, vec![rect(0.0, 0.0, 1.0, 1.0).open()])),
            &format!("Sheet.5!User.Placeholders<{}", n + 1),
        ));
    }
}

/// Small arrow buttons (Drop down, Spinner): a raised square with an arrow, one per place.
fn arrow_button(k: &mut Kit, places: &[(Span, bool)]) {
    k.add(part("Frame", WHOLE, vec![rect(0.0, 0.0, 1.0, 1.0)]));
    for (n, (at, pointing_down)) in places.iter().enumerate() {
        let name = if n == 0 { "Button 1" } else { "Button 2" };
        let arrow = if *pointing_down { down(Bx(0.1, 0.1, 0.9, 0.9)) } else { up(Bx(0.1, 0.1, 0.9, 0.9)) };
        k.add(fill(part(name, (Span::S(0.0, 1.0), *at), vec![rect(0.0, 0.0, 1.0, 1.0).unlined(), arrow]), kit::SHADE));
    }
}

/// The checkbox: a square, with a tick when selected and a bar when mixed; greyed when disabled.
fn checkbox(k: &mut Kit) {
    k.add(fill_when(
        part("Box", WHOLE, vec![rect(0.0, 0.0, 1.0, 1.0)]),
        "IF(Sheet.5!User.State=2,RGB(232,234,238),IF(Sheet.5!User.State=1,RGB(226,232,242),RGB(255,255,255)))",
    ));
    k.add(hide(part("Tick", WHOLE, vec![tick(Bx::ALL)]), "Sheet.5!User.Check<>0"));
    k.add(hide(fill(part("Mixed", (Span::S(0.25, 0.75), Span::S(0.4, 0.6)), vec![rect(0.0, 0.0, 1.0, 1.0)]), kit::INK), "Sheet.5!User.Check<>2"));
}

/// The radio button: a circle, with a dot when selected.
fn radio(k: &mut Kit) {
    k.add(fill_when(
        part("Circle", WHOLE, vec![disc()]),
        "IF(Sheet.5!User.State=2,RGB(232,234,238),IF(Sheet.5!User.State=1,RGB(226,232,242),RGB(255,255,255)))",
    ));
    k.add(hide(noline(fill(part("Dot", (Span::S(0.3, 0.7), Span::S(0.3, 0.7)), vec![disc()]), kit::INK)), "NOT(Sheet.5!User.Selected)"));
}

/// A tree control item: indented by its level, a plus or minus box, the placeholders its row asks for, and its text.
fn tree_item(k: &mut Kit) {
    let indent = "Sheet.5!User.Level*IF(Sheet.5!DropOnPageScale>0,Sheet.5!DropOnPageScale,1)*0.15";
    let at = |o: f64| [format!("{}+{indent}", kit_mm(o + 2.0)), kit::g("Height*0.5"), kit_mm(4.0), kit_mm(4.0)];
    let expander =
        vec![rect(0.0, 0.0, 1.0, 1.0), line(&[(0.2, 0.5), (0.8, 0.5)]), line(&[(0.5, 0.2), (0.5, 0.8)]).hidden_when("Sheet.5!User.Expanded")];
    k.add(crate::stencil::family_general::figure::Member { frame: Some(at(0.0)), ..part("Expander", WHOLE, expander) });
    let holder = vec![rect(0.0, 0.0, 1.0, 1.0).open()];
    k.add(hide(
        kit::dashed(crate::stencil::family_general::figure::Member { frame: Some(at(5.0)), ..part("Placeholder", WHOLE, holder) }),
        "Sheet.5!User.Placeholders=0",
    ));
}

fn kit_mm(mm: f64) -> String {
    crate::stencil::family_general::figure::mm_member(mm)
}

/// The slider: a track, a thumb at its middle, and as many ticks as its row says on the sides its Tick Marks row chooses; Vertical lays it along the height.
fn slider(k: &mut Kit) {
    let v = "Sheet.5!User.Vertical=1";
    k.add(hide(noline(fill(part("Track", (Span::S(0.04, 0.96), Span::S(0.44, 0.56)), vec![rect(0.0, 0.0, 1.0, 1.0)]), kit::SHADE)), v));
    k.add(hide(
        noline(fill(part("Track vertical", (Span::S(0.44, 0.56), Span::S(0.04, 0.96)), vec![rect(0.0, 0.0, 1.0, 1.0)]), kit::SHADE)),
        &format!("NOT({v})"),
    ));
    // The thumb stands at the handle, along the track the slider lies on.
    let (hx, hy) = ("Sheet.5!Controls.Row_1", "Sheet.5!Controls.Row_1.Y");
    let (w, h) = (kit::g("Width"), kit::g("Height"));
    let size = crate::stencil::family_general::figure::mm_member(3.0);
    let thumb = crate::stencil::family_general::figure::Member {
        frame: Some([format!("IF({v},{w}*0.5,MIN(MAX({hx},0),{w}))"), format!("IF({v},MIN(MAX({hy},0),{h}),{h}*0.5)"), size.clone(), size]),
        ..part("Thumb", WHOLE, vec![rect(0.0, 0.0, 1.0, 1.0)])
    };
    k.add(fill_when(thumb, "IF(Sheet.5!User.Enabled,RGB(150,154,164),RGB(214,216,222))"));
    // The ticks: up to 15, spread evenly along the track, on the sides the Tick Marks row chooses.
    let count = "(LOOKUP(Sheet.5!Prop.Ticks,\"2;3;4;5;6;7;8;9;10;11;12;13;14;15\")+2)";
    let top = format!("OR({v},NOT(OR(Sheet.5!User.TickMarks=0,Sheet.5!User.TickMarks=1)))");
    let bottom = format!("OR({v},NOT(OR(Sheet.5!User.TickMarks=0,Sheet.5!User.TickMarks=2)))");
    let left = format!("OR(NOT({v}),NOT(OR(Sheet.5!User.TickMarks=3,Sheet.5!User.TickMarks=4)))");
    let right = format!("OR(NOT({v}),NOT(OR(Sheet.5!User.TickMarks=3,Sheet.5!User.TickMarks=5)))");
    let across = kit::ticks(count, 15, (0.04, 0.96), (0.75, 0.95), &top);
    let below = kit::ticks(count, 15, (0.04, 0.96), (0.05, 0.25), &bottom);
    k.add(part("Ticks", WHOLE, vec![across, below]));
    let side = |hidden: &str, x: (f64, f64)| {
        let mut path = kit::ticks(count, 15, (0.04, 0.96), x, hidden);
        // Along the height: the same ticks with their places turned a quarter.
        for seg in &mut path.segs {
            if let crate::stencil::family_general::figure::Seg::Move(px, py) | crate::stencil::family_general::figure::Seg::Line(px, py) = seg {
                let (tx, ty) = (px.text().replace("Width", "Height"), py.text().replace("Height", "Width"));
                *px = crate::stencil::family_general::figure::f(ty);
                *py = crate::stencil::family_general::figure::f(tx);
            }
        }
        path
    };
    k.add(part("Ticks vertical", WHOLE, vec![side(&left, (0.05, 0.25)), side(&right, (0.75, 0.95))]));
}

/// The progress bar: a sunken trough, filled from its left to its handle.
fn progress(k: &mut Kit) {
    k.add(fill(part("Trough", WHOLE, vec![rect(0.0, 0.0, 1.0, 1.0)]), kit::SHADE));
    let handle = "Sheet.5!Controls.Row_1";
    let filled = crate::stencil::family_general::figure::Member {
        frame: Some([
            format!("MIN(MAX({handle},0),{w})*0.5", w = kit::g("Width")),
            kit::g("Height*0.5"),
            format!("MIN(MAX({handle},0),{w})", w = kit::g("Width")),
            kit::g("Height*0.8"),
        ]),
        ..part("Progress", WHOLE, vec![rect(0.0, 0.0, 1.0, 1.0)])
    };
    k.add(noline(fill(filled, "RGB(150,154,164)")));
    k.add(part("Edge", WHOLE, vec![line(&[(0.0, 0.0), (0.0, 1.0), (1.0, 1.0)])]));
}
