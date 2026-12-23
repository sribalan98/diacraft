//! **Our own figures of the text and annotation wireframes**: Web Text and Annotations and Mobile Text and Annotations,
//! written from the words about each look (M18). A text master of one piece is
//! its words in an unpainted box; the others are groups of named parts.

use diacraft_doc::Cell;

use super::kit::{self, Bx, Kit, Member, Span, Style, WHOLE, fill, fill_when, hide, line, noline, part, rect, rounded};
use super::look::{Wf, Words};

/// A word of the tag cloud: its part's name, its word, its size in points and its box in shares of the cloud.
type Tag = (&'static str, &'static str, f64, (f64, f64, f64, f64));

impl super::look::Look {
    /// The words the master shows on drop, if they are a text.
    pub(in crate::stencil) fn words_text(&self) -> Option<&'static str> {
        match self.words {
            Words::Text(words) => Some(words),
            _ => None,
        }
    }
}

const fn s(a: f64, b: f64) -> Span {
    Span::S(a, b)
}

/// Draws the text or annotation master of `wf`.
#[expect(clippy::cast_precision_loss, reason = "the size row has four entries, the marks four and the menu three, exact in f64")]
#[expect(clippy::too_many_lines, reason = "drawing table: one arm per figure")]
pub(in crate::stencil) fn draw(wf: &Wf, k: &mut Kit) {
    match wf.kind() {
        "bullet-list" => {
            k.path(rect(0.0, 0.0, 1.0, 1.0).open().unlined());
            k.bullet = true;
        }
        "font-size-selector" => {
            k.text("Label", (s(0.0, 0.45), s(0.0, 1.0)), k.t(0, "Font size: "), 10.0, Style::LEFT);
            const SIZES: [(&str, f64); 4] = [("Size 1", 8.0), ("Size 2", 10.0), ("Size 3", 12.0), ("Size 4", 14.0)];
            for (n, (name, points)) in SIZES.into_iter().enumerate() {
                let x0 = 0.46 + 0.135 * n as f64;
                let face = fill_when(
                    part(name, (s(x0, x0 + 0.12), s(0.0, 1.0)), vec![rect(0.0, 0.0, 1.0, 1.0)]),
                    if n == 1 { "RGB(200,203,212)" } else { "RGB(255,255,255)" },
                );
                k.worded(noline(face), "A", points, Style::TEXT);
            }
        }
        "form-entry" | "password" => form_entry(k, wf.kind() == "password"),
        "logo" | "text-box" => k.path(rect(0.0, 0.0, 1.0, 1.0)),
        "note" => {
            let paths =
                vec![kit::poly(&[(0.0, 0.0), (0.0, 1.0), (1.0, 1.0), (1.0, 0.18), (0.82, 0.0)]), line(&[(0.82, 0.0), (0.82, 0.18), (1.0, 0.18)])];
            k.add(fill(part("Note", WHOLE, paths), kit::NOTE));
            k.text("Words", (Span::In(2.0, 2.0), Span::In(2.0, 6.0)), k.t(0, "Add note"), 12.0, Style { valign: 0, ..Style::LEFT });
        }
        "paragraph-text" | "subtitle" | "text" | "title" | "text-hyperlink" => {
            k.path(rect(0.0, 0.0, 1.0, 1.0).open().unlined());
        }
        "rating" => {
            // The stars are filled up to the handle that changes the rating.
            let mut filled = Vec::new();
            let mut open = Vec::new();
            for n in 0..5 {
                let b = Bx(0.2 * f64::from(n), 0.0, 0.2 * f64::from(n) + 0.2, 1.0);
                filled.push(
                    kit::star(b)
                        .hidden_when(format!("Sheet.5!Controls.Row_1<Sheet.5!Width*{}", crate::stencil::number_text(0.2 * f64::from(n) + 0.1))),
                );
                open.push(kit::star(b).open());
            }
            k.add(fill(part("Stars", WHOLE, filled), kit::DARK));
            k.add(part("Outline", WHOLE, open));
        }
        "right-click-menu" => {
            k.add(noline(fill(part("Shadow", (s(0.04, 1.0), s(-0.03, 0.97)), vec![rect(0.0, 0.0, 1.0, 1.0)]), kit::SHADE)));
            k.add(part("Box", (s(0.0, 0.96), s(0.0, 1.0)), vec![rect(0.0, 0.0, 1.0, 1.0)]));
            const ROWS: [(&str, &str); 9] = [
                ("Option 1", "Cut"),
                ("Option 2", "Copy"),
                ("Option 3", "Paste"),
                ("Option 4", "Delete"),
                ("Option 5", "Select all"),
                ("Option 6", "Option"),
                ("Option 7", "Option"),
                ("Option 8", "Option"),
                ("Option 9", "Option"),
            ];
            let count = "(5+Sheet.5!User.Options)";
            let (w, h) = (kit::g("Width"), kit::g("Height"));
            for (n, (name, words)) in ROWS.into_iter().enumerate() {
                let row = format!("{h}/{count}");
                let frame = [format!("{w}*0.48"), format!("{h}-({n}+0.5)*{row}"), format!("{w}*0.9"), row];
                let member = hide(Member { frame: Some(frame), ..kit::label(name, WHOLE, words, 10.0) }, &format!("{n}>={count}"));
                let at = k.add(member);
                k.styles.push((at, Style::LEFT));
            }
        }
        "separator" => k.path(line(&[(0.0, 0.0), (1.0, 0.0)])),
        "tag-cloud" => {
            const TAGS: [Tag; 12] = [
                ("Tag 1", "Design", 16.0, (0.0, 0.62, 0.32, 1.0)),
                ("Tag 2", "Web", 10.0, (0.33, 0.66, 0.5, 1.0)),
                ("Tag 3", "Mobile", 12.0, (0.52, 0.64, 0.78, 1.0)),
                ("Tag 4", "Cloud", 9.0, (0.8, 0.66, 1.0, 1.0)),
                ("Tag 5", "Data", 14.0, (0.0, 0.32, 0.22, 0.62)),
                ("Tag 6", "Code", 9.0, (0.23, 0.34, 0.4, 0.62)),
                ("Tag 7", "Search", 11.0, (0.62, 0.34, 0.84, 0.62)),
                ("Tag 8", "News", 9.0, (0.85, 0.34, 1.0, 0.62)),
                ("Tag 9", "Video", 10.0, (0.0, 0.0, 0.2, 0.32)),
                ("Tag 10", "Music", 13.0, (0.21, 0.0, 0.46, 0.32)),
                ("Tag 11", "Games", 9.0, (0.78, 0.0, 1.0, 0.32)),
                ("Tag 12", "Software", 12.0, (0.42, 0.34, 0.62, 0.62)),
            ];
            for (name, words, points, (x0, y0, x1, y1)) in TAGS {
                let _ = words;
                k.text(
                    name,
                    (s(x0, x1), s(y0, y1)),
                    if name == "Tag 12" { k.wf.look.words_text().unwrap_or(words) } else { words },
                    points,
                    Style::TEXT,
                );
            }
        }
        "text-editor" => {
            k.path(rect(0.0, 0.0, 1.0, 1.0));
            k.add(noline(fill(part("Toolbar", (s(0.0, 1.0), Span::End(0.0, 9.0)), vec![rect(0.0, 0.0, 1.0, 1.0)]), kit::SHADE)));
            const MARKS: [(&str, &str); 4] = [("Bold", "B"), ("Italic", "I"), ("Underline", "U"), ("List", "≡")];
            for (n, (name, words)) in MARKS.into_iter().enumerate() {
                k.worded(
                    part(name, (Span::Start(2.0 + 8.0 * n as f64, 6.0), Span::End(1.5, 6.0)), vec![rect(0.0, 0.0, 1.0, 1.0)]),
                    words,
                    10.0,
                    Style::BOLD,
                );
            }
            k.text(
                "Text",
                (Span::In(3.0, 3.0), Span::In(16.0, 12.0)),
                k.t(0, "Add text"),
                12.0,
                Style { valign: 0, colour: kit::MUTED, ..Style::LEFT },
            );
            k.button("OK", (Span::End(32.0, 24.0), Span::Start(3.0, 8.0)), k.t(1, "OK"), 10.0);
            k.plain_button("Cancel", (Span::End(4.0, 24.0), Span::Start(3.0, 8.0)), k.t(2, "Cancel"), 10.0);
        }
        "tool-tip" => {
            let two = "Sheet.5!User.Style=1";
            let below = kit::poly(&[(0.0, 0.25), (0.08, 0.25), (0.14, 0.0), (0.2, 0.25), (1.0, 0.25), (1.0, 1.0), (0.0, 1.0)]);
            let left = kit::poly(&[(0.06, 0.0), (1.0, 0.0), (1.0, 1.0), (0.06, 1.0), (0.06, 0.65), (0.0, 0.5), (0.06, 0.35)]);
            let shape = vec![below.hidden_when(two), left.hidden_when(format!("NOT({two})"))];
            k.add(fill(part("Bubble", WHOLE, shape), kit::DARK));
            if let Words::Text(words) = k.wf.look.words {
                k.text("Tip", (s(0.08, 1.0), s(0.25, 1.0)), words, k.wf.look.text_pt, Style::WHITE);
            }
        }
        "contextual-menu" => {
            k.add(noline(fill(part("Bar", WHOLE, vec![rounded(1.5, true)]), kit::DARK)));
            for (n, name) in ["Cut", "Copy", "Paste"].into_iter().enumerate() {
                let x0 = n as f64 / 3.0;
                k.text(name, (s(x0, x0 + 1.0 / 3.0), s(0.0, 1.0)), k.t(n, name), 12.0, Style::WHITE);
            }
        }
        _ => k.path(rect(0.0, 0.0, 1.0, 1.0)),
    }
}

/// A form entry or a password field: a label and a field, Style 1 the label above the field, Style 2 beside it, Style 3 inside it.
fn form_entry(k: &mut Kit, password: bool) {
    let (beside, inside) = ("Sheet.5!User.Style=1", "Sheet.5!User.Style=2");
    let (w, h) = (kit::g("Width"), kit::g("Height"));
    let label_frame = [
        format!("IF({beside},{w}*0.15,IF({inside},{w}*0.2,{w}*0.5))"),
        format!("IF(OR({beside},{inside}),{h}*0.3,{h}*0.8)"),
        format!("IF({beside},{w}*0.3,IF({inside},{w}*0.36,{w}))"),
        format!("IF(OR({beside},{inside}),{h}*0.6,{h}*0.4)"),
    ];
    let field_frame = [format!("IF({beside},{w}*0.65,{w}*0.5)"), format!("{h}*0.3"), format!("IF({beside},{w}*0.7,{w})"), format!("{h}*0.6")];
    let field = Member { frame: Some(field_frame), ..part("Field", WHOLE, vec![rect(0.0, 0.0, 1.0, 1.0)]) };
    let words = match k.wf.look.words {
        Words::Text(words) => words,
        _ => "Value",
    };
    let label_words = k.t(0, "Label:");
    let label = Member { frame: Some(label_frame), ..kit::label("Label", WHOLE, label_words, 10.0) };
    let at = k.add(label);
    k.styles.push((at, Style::LEFT));
    // Inside the field the value starts past the label (the label's frame ends at 0.38 of the width), 5 pt from the field's edge otherwise. The field holds the group's words, so it is
    // painted after the label: inside it, the field has no paper that would hide the label.
    let inset = format!("IF({inside},{w}*0.38,5 pt)");
    let field = field
        .cell("LeftMargin", Cell::with_formula(&inset, None).with_unit("PT"))
        .cell("FillPattern", Cell::with_formula(&format!("IF({inside},0,1)"), None));
    let style = if password { Style::LEFT } else { Style { colour: kit::MUTED, ..Style::LEFT } };
    let field = Member { paths: vec![rect(0.0, 0.0, 1.0, 1.0)], ..field };
    k.worded(field, words, k.wf.look.text_pt, style);
}
