//! **Our own figures of the navigation wireframes**: Web Navigation and Mobile Navigation,
//! written from the words about each look (M18).
//!
//! * Our rule: a bar of buttons, tabs, steps or icons holds the most its count row allows, spread evenly over the bar as its row says, the ones past the count
//!   hidden; the current one (its row, or the first of ours) is drawn darker. A change of the row redraws the bar in the same undo step.

use super::kit::{self, Bx, Kit, Member, Span, Style, WHOLE, fill, fill_when, hide, line, noline, part, rect};
use super::look::Wf;

const SLOT_NAMES: [&str; 10] = ["Item 1", "Item 2", "Item 3", "Item 4", "Item 5", "Item 6", "Item 7", "Item 8", "Item 9", "Item 10"];
const SLOT_WORDS: [&str; 10] = ["Tab 1", "Tab 2", "Tab 3", "Tab 4", "Tab 5", "Tab 6", "Tab 7", "Tab 8", "Tab 9", "Tab 10"];

const fn s(a: f64, b: f64) -> Span {
    Span::S(a, b)
}

/// The group's `Width` and `Height` as a member reads them.
fn gw() -> String {
    kit::g("Width")
}

fn gh() -> String {
    kit::g("Height")
}

/// A slot `n` (from 0) of `count` (a formula of the group) across the bar, in the band `y` of its height: its frame, hidden past the count.
fn slot(n: usize, count: &str, (y0, y1): (f64, f64), gap: f64) -> [String; 4] {
    let (w, h) = (gw(), gh());
    let n_text = n;
    [
        format!("{w}*({n_text}+0.5)/MAX({count},1)"),
        format!("{h}*{}", crate::stencil::number_text((y0 + y1) / 2.0)),
        format!("MAX({w}/MAX({count},1)-{},0)", crate::stencil::family_general::figure::mm_member(gap)),
        format!("{h}*{}", crate::stencil::number_text(y1 - y0)),
    ]
}

/// Draws the navigation master of `wf`.
#[expect(clippy::too_many_lines, reason = "drawing table: one arm per figure")]
pub(in crate::stencil) fn draw(wf: &Wf, k: &mut Kit) {
    match wf.kind() {
        "accordion" | "accordion-1" => accordion(k),
        "accordion-2" | "vertical-navigation-bar" => column(k, wf.kind() == "vertical-navigation-bar"),
        "bread-crumb" => bread_crumb(k),
        "divider-horizontal-and-vertical" => {
            k.add(part("Line", (s(0.0, 1.0), Span::In(1.0, 1.0)), vec![line(&[(0.5, 0.0), (0.5, 1.0)])]));
            k.add(part("End 1", (s(0.0, 1.0), Span::End(0.0, 1.0)), vec![line(&[(0.0, 0.5), (1.0, 0.5)])]));
            k.add(part("End 2", (s(0.0, 1.0), Span::Start(0.0, 1.0)), vec![line(&[(0.0, 0.5), (1.0, 0.5)])]));
        }
        "double-tab-navigation-bar" => {
            let count = "(LOOKUP(Sheet.5!Prop.ButtonCount,\"1;2;3;4;5;6;7;8;9;10\")+1)";
            let mut tabs = kit::rect(0.0, 0.5, 1.0, 1.0);
            tabs.segs.clear();
            for n in 0..10 {
                // A tab past the count folds onto the bar's right end (it is hidden), never past it.
                let x0 = format!("MIN(Width*{n}/MAX({count},1),Width)");
                let x1 = format!("MIN(Width*({n}+1)/MAX({count},1),Width)");
                let f = crate::stencil::family_general::figure::f;
                let h = crate::stencil::family_general::figure::h;
                use crate::stencil::family_general::figure::Seg;
                tabs.segs.extend([
                    Seg::Move(f(x0.clone()), h(0.5)),
                    Seg::Line(f(x1.clone()), h(0.5)),
                    Seg::Line(f(x1), h(1.0)),
                    Seg::Line(f(x0.clone()), h(1.0)),
                    Seg::Line(f(x0), h(0.5)),
                ]);
            }
            k.add(part("Tabs", WHOLE, vec![tabs.open()]));
            let sub = fill(part("Sub menu", (s(0.0, 1.0), s(0.0, 0.5)), vec![rect(0.0, 0.0, 1.0, 1.0)]), kit::PAPER);
            k.worded(hide(sub, "NOT(Sheet.5!User.SubMenu)"), k.t(0, "Sub Menu 06"), 10.0, Style::LEFT);
        }
        "horizontal-navigation-bar" => horizontal(k),
        "pagination-1" => pagination_numbers(k),
        "pagination-2" => pagination_short(k),
        "scroll-bar" => {
            k.add(noline(fill(part("Track", WHOLE, vec![kit::pill()]), kit::SHADE)));
            // The thumb from its first handle (its place) to its second (its end).
            let (a, b) = ("Sheet.5!Controls.Row_1", "Sheet.5!Controls.Row_2");
            let thumb = Member {
                frame: Some([format!("({a}+{b})*0.5"), format!("{}*0.5", gh()), format!("ABS({b}-{a})"), gh()]),
                ..part("Thumb", WHOLE, vec![kit::pill()])
            };
            k.add(noline(fill(thumb, kit::DARK)));
        }
        "spinner" => {
            let one = "Sheet.5!User.Kind<>0";
            k.add(hide(noline(fill(part("Dots", WHOLE, kit::ring_of_dots(Bx::ALL, 8)), kit::DARK)), one));
            k.add(hide(
                kit::weight(part("Arc", (s(0.1, 0.9), s(0.1, 0.9)), vec![Bx::ALL.arc((0.5, 0.5), (0.5, 0.5), 0.0, 4.7)]), 2.0),
                "Sheet.5!User.Kind<>1",
            ));
        }
        "tab-bar" => tab_bar(k),
        "wizard" => wizard(k),
        "bottom-navigation-bar" => {
            k.path(rect(0.0, 0.0, 1.0, 1.0));
            let count = "(LOOKUP(Sheet.5!Prop.IconNumber,\"1;2;3;4;5;6\")+1)";
            const ICONS: [&str; 6] = ["Icon 1", "Icon 2", "Icon 3", "Icon 4", "Icon 5", "Icon 6"];
            for (n, name) in ICONS.into_iter().enumerate() {
                let [px, py, _, _] = slot(n, count, (0.25, 0.75), 0.0);
                let size = crate::stencil::family_general::figure::mm_member(6.0);
                let member = Member { frame: Some([px, py, size.clone(), size]), ..part(name, WHOLE, vec![kit::disc()]) };
                k.add(hide(
                    fill_when(member, &format!("IF({}=INT(Sheet.5!Prop.IconCurrent),RGB(112,118,132),RGB(232,234,238))", n + 1)),
                    &format!("{n}>={count}"),
                ));
            }
        }
        "section-divider" => {
            k.path(rect(0.0, 0.0, 1.0, 1.0));
            k.fill(kit::SHADE);
        }
        "status-bar" => {
            k.add(noline(fill(part("Bar", WHOLE, vec![rect(0.0, 0.0, 1.0, 1.0)]), kit::SHADE)));
            k.add(noline(fill(part("Signal", (Span::Start(2.0, 6.0), s(0.2, 0.8)), kit::signal(Bx::ALL)), kit::DARK)));
            k.text("Time", (Span::At(0.5, 20.0), s(0.0, 1.0)), k.t(0, "12:06"), 10.0, Style::BOLD);
            k.add(part("Battery", (Span::End(2.0, 9.0), s(0.25, 0.75)), kit::battery(Bx::ALL)));
            let level = Member {
                frame: Some([
                    format!("{}-{}", gw(), crate::stencil::family_general::figure::mm_member(2.0 + 9.0 * 0.95 - 4.0)),
                    format!("{}*0.5", gh()),
                    crate::stencil::family_general::figure::mm_member(6.4),
                    format!("{}*0.4", gh()),
                ]),
                ..part("Charge", WHOLE, vec![rect(0.0, 0.0, 1.0, 1.0)])
            };
            k.add(noline(fill(level, kit::DARK)));
        }
        "top-navigation-bar" => {
            k.add(noline(fill(part("Bar", WHOLE, vec![rect(0.0, 0.0, 1.0, 1.0)]), kit::SHADE)));
            k.add(part("Back", (Span::Start(3.0, 6.0), Span::At(0.5, 6.0)), vec![kit::chevron_left(Bx::ALL)]));
            k.add(part("Menu", (Span::End(3.0, 6.0), Span::At(0.5, 6.0)), kit::bars(Bx::ALL)));
            k.text("Title", (Span::In(12.0, 12.0), s(0.0, 1.0)), k.t(0, "Add Title"), 14.0, Style::BOLD);
        }
        _ => k.path(rect(0.0, 0.0, 1.0, 1.0)),
    }
}

/// The accordion: up to ten header bars stacked, the current one open with its body under it.
fn accordion(k: &mut Kit) {
    k.user("N", "LOOKUP(Prop.Itemcount,\"1;2;3;4;5;6;7;8;9;10\")+1");
    k.user("Cur", "MIN(MAX(INT(Prop.CurrentItem),1),User.N)");
    let bar = crate::stencil::family_general::figure::mm_member(8.0);
    let (w, h) = (gw(), gh());
    let body = format!("MAX({h}-Sheet.5!User.N*{bar},0)");
    for (n, name) in SLOT_NAMES.into_iter().enumerate() {
        let i = n + 1;
        let top = format!("({n}*{bar}+IF({i}>Sheet.5!User.Cur,{body},0))");
        let member = Member {
            frame: Some([format!("{w}*0.5"), format!("{h}-{top}-{bar}*0.5"), w.clone(), bar.clone()]),
            ..part(name, WHOLE, vec![rect(0.0, 0.0, 1.0, 1.0), kit::chevron_down(Bx(0.9, 0.3, 0.96, 0.7))])
        };
        k.add(hide(fill_when(member, &format!("IF({i}=Sheet.5!User.Cur,RGB(200,203,212),RGB(232,234,238))")), &format!("{i}>Sheet.5!User.N")));
    }
    let open = format!("Sheet.5!User.Cur*{bar}");
    let member = Member {
        frame: Some([format!("{w}*0.5"), format!("{h}-{open}-{body}*0.5"), w.clone(), body.clone()]),
        ..part("Body", WHOLE, vec![rect(0.0, 0.0, 1.0, 1.0)])
    };
    k.add(member);
}

/// A column of menu buttons with arrows, as many as its row says, the selected one darker; Show Sub-Menu shows the arrows.
fn column(k: &mut Kit, vertical_bar: bool) {
    k.user("N", "LOOKUP(Prop.NumberOfButtons,\"2;3;4;5;6;7;8;9;10\")+2");
    let (w, h) = (gw(), gh());
    const ARROWS: [&str; 10] = ["Arrow 1", "Arrow 2", "Arrow 3", "Arrow 4", "Arrow 5", "Arrow 6", "Arrow 7", "Arrow 8", "Arrow 9", "Arrow 10"];
    // The current button: the second of a vertical bar, and the first of an accordion whose own row names none.
    let selected = if vertical_bar { 2 } else { 1 };
    for (n, (name, arrow)) in SLOT_NAMES.into_iter().zip(ARROWS).enumerate() {
        let row = format!("{h}/MAX(Sheet.5!User.N,1)");
        let py = format!("{h}-({n}+0.5)*{row}");
        let hidden = format!("{n}>=Sheet.5!User.N");
        let member =
            Member { frame: Some([format!("{w}*0.5"), py.clone(), w.clone(), row.clone()]), ..part(name, WHOLE, vec![rect(0.0, 0.0, 1.0, 1.0)]) };
        let colour = if n + 1 == selected { "RGB(200,203,212)" } else { "RGB(240,241,245)" };
        k.add(hide(fill(member, colour), &hidden));
        let size = crate::stencil::family_general::figure::mm_member(3.0);
        let mark = Member {
            frame: Some([format!("{w}-{}", crate::stencil::family_general::figure::mm_member(4.0)), py, size.clone(), size]),
            ..part(arrow, WHOLE, vec![kit::chevron(Bx::ALL)])
        };
        let hidden = if k.has_user("SubMenu") { format!("OR({hidden},NOT(Sheet.5!User.SubMenu))") } else { hidden };
        k.add(hide(mark, &hidden));
    }
    if !vertical_bar {
        let _ = Style::TEXT;
    }
}

/// The bread crumb: the level names separated by `>`, as many levels as Add and Remove Level leave.
fn bread_crumb(k: &mut Kit) {
    const LEVELS: [(&str, &str); 6] =
        [("Level 1", "Home"), ("Level 2", "Docs"), ("Level 3", "Guide"), ("Level 4", "Page"), ("Level 5", "Part"), ("Level 6", "Item")];
    const SEPARATORS: [&str; 5] = ["Separator 1", "Separator 2", "Separator 3", "Separator 4", "Separator 5"];
    let count = "Sheet.5!User.Levels";
    let (w, h) = (gw(), gh());
    for (n, (name, words)) in LEVELS.into_iter().enumerate() {
        let frame = [format!("{w}*({n}+0.4)/MAX({count},1)"), format!("{h}*0.5"), format!("{w}*0.8/MAX({count},1)"), h.clone()];
        let style = if n == 0 { Style { colour: kit::LINK, ..Style::TEXT } } else { Style::TEXT };
        let member = hide(Member { frame: Some(frame), ..kit::label(name, WHOLE, words, 10.0) }, &format!("{n}>={count}"));
        let at = k.add(member);
        k.styles.push((at, style));
    }
    for (n, name) in SEPARATORS.into_iter().enumerate() {
        let frame = [format!("{w}*({n}+0.9)/MAX({count},1)"), format!("{h}*0.5"), format!("{w}*0.2/MAX({count},1)"), h.clone()];
        let member = hide(Member { frame: Some(frame), ..kit::label(name, WHOLE, ">", 10.0) }, &format!("{n}>={count}-1"));
        let at = k.add(member);
        k.styles.push((at, Style { colour: kit::MUTED, ..Style::TEXT }));
    }
}

/// The horizontal navigation bar: evenly spaced menu buttons, the selected one marked by a line under it (Style 1) or a fill (Style 2), and the sub-menu below it while Show
/// Sub-Menu is ticked.
fn horizontal(k: &mut Kit) {
    k.user("N", "LOOKUP(Prop.NumberOfButtons,\"2;3;4;5;6;7;8;9;10\")+2");
    let count = "Sheet.5!User.N";
    let style2 = "STRSAME(Sheet.5!Prop.Type,\"Style 2\")";
    for (n, name) in SLOT_NAMES.into_iter().enumerate() {
        let member = Member { frame: Some(slot(n, count, (0.0, 1.0), 0.0)), ..part(name, WHOLE, vec![rect(0.0, 0.0, 1.0, 1.0)]) };
        let colour = if n == 1 { format!("IF({style2},RGB(200,203,212),RGB(255,255,255))") } else { "RGB(255,255,255)".to_owned() };
        k.add(hide(fill_when(member, &colour), &format!("{n}>={count}")));
    }
    let [px, _, sw, _] = slot(1, count, (0.0, 0.08), 0.0);
    let underline = Member {
        frame: Some([px, format!("{}*0.04", gh()), sw, format!("{}*0.08", gh())]),
        ..part("Selection", WHOLE, vec![rect(0.0, 0.0, 1.0, 1.0)])
    };
    k.add(hide(noline(fill(underline, kit::DARK)), &format!("OR({style2},NOT(Sheet.5!User.Selection))")));
    // The sub-menu: three rows under the selected button, where the bar has a Show Sub-Menu row.
    if !k.has_user("SubMenu") {
        return;
    }
    let hidden = "NOT(User.SubMenu)";
    let f = crate::stencil::family_general::figure::f;
    let h = crate::stencil::family_general::figure::h;
    let x0 = "Width*1/MAX(User.N,1)";
    let x1 = "Width*2/MAX(User.N,1)";
    let mut rows = crate::stencil::family_general::figure::Path::from(f(x0), h(0.0))
        .line(f(x1), h(0.0))
        .line(f(x1), h(-3.0))
        .line(f(x0), h(-3.0))
        .line(f(x0), h(0.0));
    rows.hidden = Some(hidden.to_owned());
    k.path(rows);
    let mut lines = crate::stencil::family_general::figure::Path { segs: Vec::new(), fill: false, stroke: true, hidden: Some(hidden.to_owned()) };
    for r in 1..3 {
        use crate::stencil::family_general::figure::Seg;
        lines.segs.push(Seg::Move(f(x0), h(-f64::from(r))));
        lines.segs.push(Seg::Line(f(x1), h(-f64::from(r))));
    }
    k.path(lines);
}

/// Pagination 1: previous and next arrows round nine numbered boxes, the one its Page No row names darker.
#[expect(clippy::cast_precision_loss, reason = "the pagination has nine numbers, exact in f64")]
fn pagination_numbers(k: &mut Kit) {
    k.add(part("Previous", (Span::Start(0.0, 6.0), s(0.0, 1.0)), vec![rect(0.0, 0.0, 1.0, 1.0), kit::chevron_left(Bx(0.2, 0.2, 0.8, 0.8))]));
    k.add(part("Next", (Span::End(0.0, 6.0), s(0.0, 1.0)), vec![rect(0.0, 0.0, 1.0, 1.0), kit::chevron(Bx(0.2, 0.2, 0.8, 0.8))]));
    const NUMBERS: [(&str, &str); 9] = [
        ("Page 1", "1"),
        ("Page 2", "2"),
        ("Page 3", "3"),
        ("Page 4", "4"),
        ("Page 5", "5"),
        ("Page 6", "6"),
        ("Page 7", "7"),
        ("Page 8", "8"),
        ("Page 9", "9"),
    ];
    for (n, (name, words)) in NUMBERS.into_iter().enumerate() {
        let x0 = 0.1 + 0.8 * n as f64 / 9.0;
        let face = fill_when(
            part(name, (s(x0 + 0.005, x0 + 0.8 / 9.0 - 0.005), s(0.0, 1.0)), vec![rect(0.0, 0.0, 1.0, 1.0)]),
            &format!("IF(STRSAME(Sheet.5!Prop.Selection1,\"{words}\"),RGB(112,118,132),RGB(255,255,255))"),
        );
        k.worded(face, words, 12.0, Style::TEXT);
    }
}

/// Pagination 2: Prev, the first three numbers, a run of dots, the highest number and Next, the current one darker.
fn pagination_short(k: &mut Kit) {
    k.text("Prev", (s(0.0, 0.16), s(0.0, 1.0)), k.t(0, "Prev"), 12.0, Style { colour: kit::LINK, ..Style::TEXT });
    for (n, (name, words)) in [("Page 1", "1"), ("Page 3", "3")].into_iter().enumerate() {
        let x0 = if n == 0 { 0.18 } else { 0.42 };
        let face = fill_when(
            part(name, (s(x0, x0 + 0.1), s(0.0, 1.0)), vec![rect(0.0, 0.0, 1.0, 1.0)]),
            &format!("IF(STRSAME(Sheet.5!Prop.Selection2,\"{words}\"),RGB(200,203,212),RGB(255,255,255))"),
        );
        k.worded(face, words, 12.0, Style::TEXT);
    }
    k.text("Dots", (s(0.54, 0.64), s(0.0, 1.0)), "…", 12.0, Style::TEXT);
    let last = Member { text_height: Some(12.0 / 72.0), ..part("Highest", (s(0.64, 0.8), s(0.0, 1.0)), vec![rect(0.0, 0.0, 1.0, 1.0)]) };
    k.fields(last, vec![kit::field("Sheet.5!Prop.Highnumber", "100")], Style::TEXT);
    k.text("Next", (s(0.82, 1.0), s(0.0, 1.0)), k.t(4, "Next"), 12.0, Style { colour: kit::LINK, ..Style::TEXT });
    let face = fill_when(
        part("Page 2", (s(0.3, 0.4), s(0.0, 1.0)), vec![rect(0.0, 0.0, 1.0, 1.0)]),
        "IF(STRSAME(Sheet.5!Prop.Selection2,\"2\"),RGB(200,203,212),RGB(255,255,255))",
    );
    k.worded(face, k.t(5, "2"), 12.0, Style::TEXT);
}

/// The tab bar: a row of tabs over a content area, as many as its row says, the current one joined to the area.
fn tab_bar(k: &mut Kit) {
    k.user("N", "LOOKUP(Prop.TabCount,\"2;3;4;5;6;7;8;9;10\")+2");
    let count = "Sheet.5!User.N";
    k.add(part("Content", (s(0.0, 1.0), Span::In(0.0, 9.0)), vec![rect(0.0, 0.0, 1.0, 1.0)]));
    for (n, (name, words)) in SLOT_NAMES.into_iter().zip(SLOT_WORDS).enumerate() {
        let [px, _, sw, _] = slot(n, count, (0.0, 1.0), 0.6);
        let bar = crate::stencil::family_general::figure::mm_member(9.0);
        let frame = [px, format!("{}-{bar}*0.5", gh()), sw, bar];
        let current = format!("STRSAME(Sheet.5!Prop.CurrentTab,\"{}\")", n + 1);
        let tab = fill_when(
            Member { frame: Some(frame), ..part(name, WHOLE, vec![rect(0.0, 0.0, 1.0, 1.0)]) },
            &format!("IF({current},RGB(255,255,255),RGB(232,234,238))"),
        );
        k.worded(hide(tab, &format!("{n}>={count}")), words, 10.0, Style::TEXT);
    }
    let _ = (noline, line);
}

/// The wizard: numbered steps joined by a line, as many as its row says, the steps done and the current one darker; Type 2 draws the steps as boxes.
fn wizard(k: &mut Kit) {
    k.user("N", "LOOKUP(Prop.NumberOfStages,\"2;3;4;5;6\")+2");
    let count = "Sheet.5!User.N";
    k.add(part("Line", (Span::In(6.0, 6.0), s(0.5, 0.5)), vec![line(&[(0.0, 0.5), (1.0, 0.5)])]));
    const STEPS: [(&str, &str); 6] = [("Step 1", "1"), ("Step 2", "2"), ("Step 3", "3"), ("Step 4", "4"), ("Step 5", "5"), ("Step 6", "6")];
    let boxes = "STRSAME(Sheet.5!Prop.WizardType,\"Type 2\")";
    for (n, (name, words)) in STEPS.into_iter().enumerate() {
        let [px, py, _, _] = slot(n, count, (0.0, 1.0), 0.0);
        let size = crate::stencil::family_general::figure::mm_member(6.0);
        let paths = vec![kit::disc().hidden_when(boxes), rect(0.0, 0.0, 1.0, 1.0).hidden_when(format!("NOT({boxes})"))];
        let step = Member { frame: Some([px, py, size.clone(), size]), ..part(name, WHOLE, paths) };
        let step = fill_when(step, &format!("IF({}<=Sheet.5!Prop.CurrentStage,RGB(112,118,132),RGB(255,255,255))", n + 1));
        k.worded(hide(step, &format!("{n}>={count}")), words, 9.0, Style { colour: "RGB(64,68,78)", ..Style::TEXT });
    }
}
