//! **Our own figures of the web and mobile controls**: Web Controls and Mobile Controls,
//! written from the words about each look (M18). A control's parts read the `User` cells its menu writes and its Shape Data rows, so a state chosen or a row changed redraws it.
//!
//! * Our rule, and the Show rows of M11: what a control opens (the list of a combo box, the search terms, the month of a date picker, the chooser of a time picker, the colour
//!   palette) is drawn by the group's own outline below or beside the control, hidden until its Show row is ticked, so the parts and the group's box never change with it.
//! * Our rule, M11's Add and Remove rows: a group of check boxes or radio buttons shows as many rows as its `User.Count` (1 to 4) says, the rows past it hidden.

use super::kit::{self, Bx, Kit, Member, Span, Style, WHOLE, field, fill, fill_when, hide, line, noline, part, pill, rect, rounded};
use super::look::{Wf, Words};
use crate::stencil::family_general::figure::{Path, Seg, f, h, w};

const fn s(a: f64, b: f64) -> Span {
    Span::S(a, b)
}

/// Draws the control master of `wf`.
#[expect(clippy::too_many_lines, reason = "drawing table: one arm per figure")]
pub(in crate::stencil) fn draw(wf: &Wf, k: &mut Kit) {
    match wf.kind() {
        "button" => button(k),
        "captcha" => captcha(k, wf.mobile()),
        "check-box" => check_row(k, None),
        "checkbox-group" => {
            for n in 0..4u8 {
                check_row(k, Some(n));
            }
        }
        "color-picker" => {
            k.add(fill(part("Swatch", (s(0.0, 0.75), s(0.25, 1.0)), vec![rect(0.0, 0.0, 1.0, 1.0)]), kit::DARK));
            k.add(fill(part("Arrow", (s(0.62, 1.0), s(0.0, 0.38)), vec![kit::down(Bx::ALL)]), kit::INK));
            // The palette: a grid of swatches beside the control.
            let mut palette = Vec::new();
            for r in 0..3 {
                for c in 0..3 {
                    let (x, y) = (1.15 + 0.7 * f64::from(c), 1.0 - 0.7 * f64::from(r + 1));
                    palette.push(rect(x, y, x + 0.6, y + 0.6).hidden_when("NOT(User.Palette)"));
                }
            }
            k.path(rect(1.1, -1.15, 3.2, 0.95).hidden_when("NOT(User.Palette)"));
            k.paths(palette);
            k.set("LinePattern", "1");
        }
        "combo-box" => {
            k.add(part("Field", WHOLE, vec![rect(0.0, 0.0, 1.0, 1.0)]));
            k.add(fill(
                part("Arrow box", (Span::End(0.0, 10.0), s(0.0, 1.0)), vec![rect(0.0, 0.0, 1.0, 1.0), kit::down(Bx(0.25, 0.25, 0.75, 0.75))]),
                kit::SHADE,
            ));
            popup_rows(k, 6, "NOT(User.ShowList)", "User.Items");
            if let Words::Text(words) = k.wf.look.words {
                k.text("Chosen", (Span::In(2.0, 11.0), s(0.0, 1.0)), words, k.wf.look.text_pt, Style::LEFT);
            }
        }
        "date-picker" => date_picker(k),
        "hamburger-button" => {
            k.add(fill(part("Circle", WHOLE, vec![kit::disc()]), kit::SHADE));
            k.add(part("Bars", (s(0.28, 0.72), s(0.3, 0.7)), kit::bars(Bx::ALL)));
        }
        "hamburger-icon" => {
            k.add(part("Bars", WHOLE, kit::bars(Bx(-0.15, 0.0, 1.15, 1.0))));
        }
        "number-input" => {
            k.add(part("Field", WHOLE, vec![rect(0.0, 0.0, 1.0, 1.0)]));
            let one = "Sheet.5!User.Kind=1";
            let two = "Sheet.5!User.Kind<>1";
            k.add(hide(
                fill(
                    part("Minus", (Span::Start(0.0, 10.0), s(0.0, 1.0)), vec![rect(0.0, 0.0, 1.0, 1.0), kit::minus(Bx(0.2, 0.2, 0.8, 0.8))]),
                    kit::SHADE,
                ),
                one,
            ));
            k.add(hide(
                fill(
                    part("Plus", (Span::End(0.0, 10.0), s(0.0, 1.0)), {
                        let mut p = vec![rect(0.0, 0.0, 1.0, 1.0)];
                        p.extend(kit::plus(Bx(0.2, 0.2, 0.8, 0.8)));
                        p
                    }),
                    kit::SHADE,
                ),
                one,
            ));
            k.add(hide(
                fill(part("Up", (Span::End(0.0, 8.0), s(0.5, 1.0)), vec![rect(0.0, 0.0, 1.0, 1.0), kit::up(Bx(0.2, 0.1, 0.8, 0.9))]), kit::SHADE),
                two,
            ));
            k.add(hide(
                fill(part("Down", (Span::End(0.0, 8.0), s(0.0, 0.5)), vec![rect(0.0, 0.0, 1.0, 1.0), kit::down(Bx(0.2, 0.1, 0.8, 0.9))]), kit::SHADE),
                two,
            ));
            k.text("Value", (Span::In(12.0, 12.0), s(0.0, 1.0)), "0", 10.0, Style::TEXT);
        }
        "number-range-slider" | "percentage-range-slider" | "slider" => slider(k, wf.kind() != "slider"),
        "progress-bar" => {
            let round = "STRSAME(Sheet.5!Prop.UserStyle,\"2\")";
            k.add(fill(
                part(
                    "Track",
                    (s(0.0, 1.0), s(0.25, 0.75)),
                    vec![rect(0.0, 0.0, 1.0, 1.0).hidden_when(round), pill().hidden_when(format!("NOT({round})"))],
                ),
                kit::SHADE,
            ));
            let share = "MIN(MAX(Sheet.5!Prop.ProgressPP,0),100)/100";
            let done = Member {
                frame: Some([
                    format!("{}*{share}*0.5", kit::g("Width")),
                    kit::g("Height*0.5"),
                    format!("{}*{share}", kit::g("Width")),
                    kit::g("Height*0.5"),
                ]),
                ..part("Progress", WHOLE, vec![rect(0.0, 0.0, 1.0, 1.0).hidden_when(round), pill().hidden_when(format!("NOT({round})"))])
            };
            k.add(noline(fill(done, kit::DARK)));
        }
        "radio-button" => radio_row(k, None),
        "radio-button-group" => {
            for n in 0..4u8 {
                radio_row(k, Some(n));
            }
        }
        "search-bar" => {
            k.add(part("Field", WHOLE, vec![rect(0.0, 0.0, 1.0, 1.0)]));
            k.add(fill(
                part("Search button", (Span::End(0.0, 10.0), s(0.0, 1.0)), {
                    let mut p = vec![rect(0.0, 0.0, 1.0, 1.0)];
                    p.extend(kit::magnifier(Bx(0.2, 0.2, 0.8, 0.8)));
                    p
                }),
                kit::SHADE,
            ));
            popup_rows(k, 5, "NOT(User.ShowTerms)", "User.Items");
            if let Words::Text(words) = k.wf.look.words {
                k.text("Hint", (Span::In(2.0, 11.0), s(0.0, 1.0)), words, k.wf.look.text_pt, Style::HINT);
            }
        }
        "time-picker" => time_picker(k),
        "toggle" => {
            let on = "Sheet.5!User.On=1";
            k.add(fill_when(part("Track", WHOLE, vec![pill()]), &format!("IF({on},RGB(112,118,132),RGB(232,234,238))")));
            let knob = Member {
                frame: Some([
                    format!("IF({on},{w}-{h}*0.5,{h}*0.5)", w = kit::g("Width"), h = kit::g("Height")),
                    kit::g("Height*0.5"),
                    kit::g("Height*0.8"),
                    kit::g("Height*0.8"),
                ]),
                ..part("Knob", WHOLE, vec![kit::disc()])
            };
            k.add(fill(knob, kit::PAPER));
            let label = Member {
                frame: Some([
                    format!("IF({on},{w}*0.35,{w}*0.65)", w = kit::g("Width")),
                    kit::g("Height*0.5"),
                    kit::g("Width*0.5"),
                    kit::g("Height"),
                ]),
                ..kit::label("Label", WHOLE, "", 9.0)
            };
            k.fields(
                label,
                vec![field("IF(Sheet.5!User.On=1,\"On\",\"Off\")", "On")],
                Style { colour: "IF(Sheet.5!User.On=1,RGB(255,255,255),RGB(64,68,78))", ..Style::TEXT },
            );
        }
        "tree-list" => tree_list(k),
        "on-screen-keyboard" => keyboard(k),
        _ => k.path(rect(0.0, 0.0, 1.0, 1.0)),
    }
}

/// The button: square or rounded, tinted by its state, its label in white.
fn button(k: &mut Kit) {
    let state = "IF(Sheet.5!User.State=1,RGB(200,203,212),IF(Sheet.5!User.State=2,RGB(140,146,160),IF(Sheet.5!User.State=3,RGB(84,90,104),RGB(112,118,132))))";
    let face = part(
        "Face",
        WHOLE,
        vec![rect(0.0, 0.0, 1.0, 1.0).hidden_when("Sheet.5!User.Rounded=1"), rounded(2.5, true).hidden_when("Sheet.5!User.Rounded<>1")],
    );
    k.add(noline(fill_when(face, state)));
    if let Words::Text(words) = k.wf.look.words {
        k.text("Label", WHOLE, words, k.wf.look.text_pt, Style::WHITE);
    }
}

/// The captcha: a box with a panel of distorted text, a reload mark, an answer field and a submit button; Big, Medium and Small size the panel's text.
fn captcha(k: &mut Kit, mobile: bool) {
    k.path(rect(0.0, 0.0, 1.0, 1.0));
    let panel = || {
        let panel = fill(part("Panel", (s(0.05, 0.8), s(0.5, 0.95)), vec![rect(0.0, 0.0, 1.0, 1.0)]), kit::SHADE);
        Member { text_height: Some(18.0 / 72.0), ..panel }
    };
    if mobile {
        k.worded(panel(), k.t(0, "?"), 18.0, Style::BOLD);
    } else {
        k.fields(panel(), vec![field("\"x7Kq2\"", "x7Kq2")], Style::BOLD);
    }
    k.add(part(
        "Reload",
        (s(0.84, 0.95), s(0.62, 0.83)),
        vec![Bx::ALL.arc((0.5, 0.5), (0.4, 0.4), 0.5, 5.8), kit::poly(&[(0.85, 0.55), (0.95, 0.85), (0.7, 0.8)])],
    ));
    k.input("Answer", (s(0.05, 0.95), s(0.28, 0.42)), "Type the text", 10.0);
    if mobile {
        k.button("Submit", (s(0.05, 0.95), s(0.05, 0.2)), k.t(1, "Submit"), 12.0);
    } else {
        k.button("Submit", (s(0.6, 0.95), s(0.05, 0.2)), "Submit", 10.0);
    }
}

/// A row of a check box, or row `n` of a group of four, hidden past the group's count.
fn check_row(k: &mut Kit, n: Option<u8>) {
    const BOXES: [&str; 4] = ["Box 1", "Box 2", "Box 3", "Box 4"];
    const LABELS: [&str; 4] = ["Option 1", "Option 2", "Option 3", "Option 4"];
    let (y, hidden, name, label) = match n {
        None => (s(0.0, 1.0), None, "Box", "Label"),
        Some(n) => {
            let top = 1.0 - 0.25 * f64::from(n);
            (s(top - 0.25, top), Some(format!("{n}>=Sheet.5!User.Count")), BOXES[usize::from(n)], LABELS[usize::from(n)])
        }
    };
    let centre = match y {
        Span::S(a, b) => (a + b) / 2.0,
        _ => 0.5,
    };
    let (check, disabled) = if n.is_none() { ("Sheet.5!User.Check", "Sheet.5!User.Disabled") } else { ("(1)", "(0)") };
    let mut paths = vec![rect(0.0, 0.0, 1.0, 1.0), kit::tick(Bx::ALL).hidden_when(format!("{check}<>1"))];
    paths.push(kit::minus(Bx::ALL).hidden_when(format!("{check}<>2")));
    let box_part =
        fill_when(part(name, (Span::Start(0.5, 3.5), Span::At(centre, 3.5)), paths), &format!("IF({disabled},RGB(232,234,238),RGB(255,255,255))"));
    let box_part = match &hidden {
        Some(h) => hide(box_part, h),
        None => box_part,
    };
    k.add(box_part);
    let words = match n {
        None => "Option",
        Some(n) => ["Option 1", "Option 2", "Option 3", "Option 4"][usize::from(n)],
    };
    let colour = if n.is_none() { "IF(Sheet.5!User.Disabled,RGB(150,154,164),RGB(64,68,78))" } else { kit::INK };
    let at = (Span::In(5.5, 0.0), y);
    match &hidden {
        Some(h) => k.text_when(label, at, words, 10.0, Style { colour, ..Style::LEFT }, h),
        None => k.text(label, at, words, 10.0, Style { colour, ..Style::LEFT }),
    };
}

/// A row of a radio button, or row `n` of a group of four, hidden past the group's count.
fn radio_row(k: &mut Kit, n: Option<u8>) {
    const CIRCLES: [&str; 4] = ["Circle 1", "Circle 2", "Circle 3", "Circle 4"];
    const LABELS: [&str; 4] = ["Option 1", "Option 2", "Option 3", "Option 4"];
    let (y, hidden, name, label) = match n {
        None => (s(0.0, 1.0), None, "Circle", "Label"),
        Some(n) => {
            let top = 1.0 - 0.25 * f64::from(n);
            (s(top - 0.25, top), Some(format!("{n}>=Sheet.5!User.Count")), CIRCLES[usize::from(n)], LABELS[usize::from(n)])
        }
    };
    let centre = match y {
        Span::S(a, b) => (a + b) / 2.0,
        _ => 0.5,
    };
    let selected = match n {
        None => "Sheet.5!User.Check<>1".to_owned(),
        Some(0) => "FALSE".to_owned(),
        Some(_) => "TRUE".to_owned(),
    };
    let paths = vec![kit::disc(), kit::oval(0.5, 0.5, 0.25, 0.25).hidden_when(selected)];
    let disabled = if n.is_none() { "Sheet.5!User.Disabled" } else { "(0)" };
    let circle =
        fill_when(part(name, (Span::Start(0.5, 3.5), Span::At(centre, 3.5)), paths), &format!("IF({disabled},RGB(232,234,238),RGB(255,255,255))"));
    let circle = match &hidden {
        Some(h) => hide(circle, h),
        None => circle,
    };
    k.add(circle);
    let words = match n {
        None => "Option",
        Some(n) => ["Option 1", "Option 2", "Option 3", "Option 4"][usize::from(n)],
    };
    let at = (Span::In(5.5, 0.0), y);
    match &hidden {
        Some(h) => k.text_when(label, at, words, 10.0, Style::LEFT, h),
        None => k.text(label, at, words, 10.0, Style::LEFT),
    };
}

/// `n` rows below the control, drawn by the group's own outline and hidden while `hidden` is true; the rows past `count` (a cell) are not drawn.
fn popup_rows(k: &mut Kit, n: u8, hidden: &str, count: &str) {
    let rows = format!("MIN(MAX({count},1),{n})");
    k.path(
        Path::from(w(0.0), h(0.0))
            .line(w(1.0), h(0.0))
            .line(w(1.0), f(format!("-Height*{rows}")))
            .line(w(0.0), f(format!("-Height*{rows}")))
            .line(w(0.0), h(0.0))
            .hidden_when(hidden),
    );
    let mut lines = Path { segs: Vec::new(), fill: false, stroke: true, hidden: Some(hidden.to_owned()) };
    for r in 1..n {
        let y = f(format!("-Height*MIN({r},{rows})"));
        lines.segs.push(Seg::Move(w(0.0), y.clone()));
        lines.segs.push(Seg::Line(w(1.0), y));
    }
    k.path(lines);
}

/// The date picker: a field that shows the date its rows give, a calendar mark, and the month's grid below it while Show Calendar is ticked.
fn date_picker(k: &mut Kit) {
    super::dates::rows(k);
    k.add(part("Field", WHOLE, vec![rect(0.0, 0.0, 1.0, 1.0)]));
    k.add(part("Calendar", (Span::End(2.0, 7.0), Span::At(0.5, 7.0)), kit::calendar(Bx::ALL)));
    let date = format!(
        "INDEX(Sheet.5!User.MonthN-1+12*Sheet.5!User.Lang,\"{}\")&\" \"&INT(Sheet.5!Prop.Date)&\", \"&Sheet.5!User.YearN",
        super::dates::month_names_list()
    );
    let text =
        Member { text_height: Some(k.wf.look.text_pt / 72.0), ..kit::label("Date", (Span::In(2.0, 11.0), s(0.0, 1.0)), "", k.wf.look.text_pt) };
    k.fields(text, vec![field(date, "November 28, 2026")], Style::LEFT);
    // The month's grid: seven columns and six weeks under a header.
    let hidden = "NOT(User.ShowCalendar)";
    k.path(Path::from(w(0.0), h(0.0)).line(w(0.6), h(0.0)).line(w(0.6), h(-7.0)).line(w(0.0), h(-7.0)).line(w(0.0), h(0.0)).hidden_when(hidden));
    let mut grid = Path { segs: Vec::new(), fill: false, stroke: true, hidden: Some(hidden.to_owned()) };
    for r in 1..7 {
        let y = h(-f64::from(r));
        grid.segs.push(Seg::Move(w(0.0), y.clone()));
        grid.segs.push(Seg::Line(w(0.6), y));
    }
    for c in 1..7 {
        let x = w(0.6 * f64::from(c) / 7.0);
        grid.segs.push(Seg::Move(x.clone(), h(-1.0)));
        grid.segs.push(Seg::Line(x, h(-7.0)));
    }
    k.path(grid);
}

/// The time picker: a field that shows the time its row holds, 12 or 24 hours, a clock mark, and a chooser of hours and minutes below it while Show Time Picker is ticked.
fn time_picker(k: &mut Kit) {
    k.add(part("Field", WHOLE, vec![rect(0.0, 0.0, 1.0, 1.0)]));
    k.add(part("Clock", (Span::End(2.0, 7.0), Span::At(0.5, 7.0)), kit::clock(Bx::ALL)));
    let time = "IF(Sheet.5!User.H24,FORMAT(Sheet.5!Prop.Format1,\"HH:mm:ss\"),FORMAT(Sheet.5!Prop.Format1,\"h:mm:ss AM/PM\"))";
    let text = kit::label("Time", (Span::In(2.0, 11.0), s(0.0, 1.0)), "", k.wf.look.text_pt);
    k.fields(text, vec![field(time, "10:10:10 AM")], Style::LEFT);
    let hidden = "NOT(User.ShowPicker)";
    k.path(Path::from(w(0.0), h(0.0)).line(w(0.5), h(0.0)).line(w(0.5), h(-4.0)).line(w(0.0), h(-4.0)).line(w(0.0), h(0.0)).hidden_when(hidden));
    let mut cols = Path { segs: Vec::new(), fill: false, stroke: true, hidden: Some(hidden.to_owned()) };
    for c in 1..3 {
        let x = w(0.5 * f64::from(c) / 3.0);
        cols.segs.push(Seg::Move(x.clone(), h(0.0)));
        cols.segs.push(Seg::Line(x, h(-4.0)));
    }
    cols.segs.push(Seg::Move(w(0.0), h(-2.0)));
    cols.segs.push(Seg::Line(w(0.5), h(-2.0)));
    k.path(cols);
}

/// A slider, or a range slider of two thumbs and the part between them filled: each thumb stands at its "Change Position" handle, and the
/// track is filled up to it (or between the two).
fn slider(k: &mut Kit, range: bool) {
    k.add(noline(fill(part("Track", (Span::In(3.0, 3.0), s(0.42, 0.58)), vec![pill()]), kit::SHADE)));
    let (w, h) = (kit::g("Width"), kit::g("Height"));
    let at = |row: &str| format!("MIN(MAX(Sheet.5!Controls.{row},0),{w})");
    let (from, to) = if range {
        (format!("MIN({},{})", at("Row_1"), at("Row_2")), format!("MAX({},{})", at("Row_1"), at("Row_2")))
    } else {
        ("0".to_owned(), at("Row_1"))
    };
    let filled = Member {
        frame: Some([format!("({from}+{to})*0.5"), format!("{h}*0.5"), format!("{to}-{from}"), format!("{h}*0.16")]),
        ..part("Filled", WHOLE, vec![rect(0.0, 0.0, 1.0, 1.0)])
    };
    k.add(noline(fill(filled, kit::DARK)));
    let size = crate::stencil::family_general::figure::mm_member(4.5);
    let thumb = |name: &'static str, row: &str| {
        fill(Member { frame: Some([at(row), format!("{h}*0.5"), size.clone(), size.clone()]), ..part(name, WHOLE, vec![kit::disc()]) }, kit::PAPER)
    };
    if range {
        k.add(thumb("Thumb 1", "Row_1"));
        k.add(thumb("Thumb 2", "Row_2"));
    } else {
        k.add(thumb("Thumb", "Row_1"));
    }
}

/// The tree list: a parent, a child and its sub children, indented by level with expand marks; Add and Remove Item show one more or one fewer sub child, and the collapsed list
/// shows the parent alone.
#[expect(clippy::cast_precision_loss, reason = "the tree has six rows, exact in f64")]
fn tree_list(k: &mut Kit) {
    const ROWS: [(&str, &str, u8); 6] = [
        ("Parent", "Parent", 0),
        ("Child", "Child", 1),
        ("Sub Child 1", "Sub Child 1", 2),
        ("Sub Child 2", "Sub Child 2", 2),
        ("Sub Child 3", "Sub Child 3", 2),
        ("Sub Child 4", "Sub Child 4", 2),
    ];
    for (n, (name, words, level)) in ROWS.into_iter().enumerate() {
        let top = 1.0 - n as f64 / 6.0;
        let hidden = if n == 0 { "FALSE".to_owned() } else { format!("OR(NOT(Sheet.5!User.Expanded),{}>Sheet.5!User.Items+1)", n) };
        if level < 2 {
            const MARKS: [&str; 2] = ["Mark 1", "Mark 2"];
            let mark = part(
                MARKS[usize::from(level)],
                (Span::Start(1.0 + 2.5 * f64::from(level), 2.5), s(top - 1.0 / 6.0, top)),
                vec![kit::chevron_down(Bx(0.0, 0.2, 1.0, 0.8))],
            );
            k.add(hide(mark, &hidden));
        }
        let at = (Span::In(4.0 + 2.5 * f64::from(level), 0.0), s(top - 1.0 / 6.0, top));
        let points = k.wf.look.text_pt;
        k.text_when(name, at, words, points, if level == 2 { Style { colour: kit::MUTED, ..Style::LEFT } } else { Style::LEFT }, &hidden);
    }
}

/// The on-screen keyboard: a panel of three rows of keys and a space bar.
#[expect(clippy::cast_precision_loss, reason = "the keyboard has three rows, exact in f64")]
fn keyboard(k: &mut Kit) {
    k.add(noline(fill(part("Panel", WHOLE, vec![rect(0.0, 0.0, 1.0, 1.0)]), kit::SHADE)));
    const ROWS: [(&str, u8, f64); 3] = [("Keys 1", 10, 0.0), ("Keys 2", 9, 0.05), ("Keys 3", 7, 0.15)];
    for (r, (name, count, inset)) in ROWS.into_iter().enumerate() {
        let top = 0.95 - 0.22 * r as f64;
        // The keys are outlines over the panel: an open path of many runs (a filled path is one run).
        let mut keys = Path { segs: Vec::new(), fill: false, stroke: true, hidden: None };
        let step = (1.0 - 2.0 * (0.02 + inset)) / f64::from(count);
        for c in 0..count {
            let x0 = 0.02 + inset + step * f64::from(c) + step * 0.08;
            let x1 = x0 + step * 0.84;
            keys.segs.extend([
                Seg::Move(w(x0 / 1.0), h(0.0)),
                Seg::Line(w(x1), h(0.0)),
                Seg::Line(w(x1), h(1.0)),
                Seg::Line(w(x0), h(1.0)),
                Seg::Line(w(x0), h(0.0)),
            ]);
        }
        k.add(part(name, (s(0.0, 1.0), s(top - 0.18, top)), vec![keys]));
    }
    k.add(fill(part("Space", (s(0.25, 0.75), s(0.05, 0.23)), vec![rounded(1.0, true)]), kit::PAPER));
    let _ = line;
}
