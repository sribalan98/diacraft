//! The Layout and Routing tab of the Page Setup dialog.
//!
//! It reads `page.routing` when the dialog opens and works on the dialog's draft: OK adds one `page.set_routing` and one `connector.line_jumps`,
//! each with only what the person changed, to the dialog's one `command.batch`, and Cancel and Escape send nothing. Its groups are Routing,
//! Line jumps and Other. Network is no entry of the Style list, and a new Style routes again the connectors that follow the page.
//! Spacing... opens the Spacing dialog (`routing_spacing.rs`), whose OK puts its four groups in the draft, and the preview
//! (`routing_preview.rs`) is routed with the draft's choices. Lengths are lengths on paper, shown in millimetres on a page whose
//! scale is given in a metric unit and in inches otherwise. `docs/commands/connectors.md`, "The Layout and Routing tab", gives the rules.

mod base;
mod shown;

pub(super) use shown::Shown;

use base::Base;

use diacraft_engine::draw::RouteStyle;
use egui::{Align, Layout, RichText, Ui, vec2};
use serde_json::{Map, Value, json};

use super::routing_preview::{Inputs, Look, Preview, paint};
use super::routing_spacing::Spacing;
use super::{Dialog, heading, label};
use crate::help::ScreenTips as _;
use crate::panes::measure::{number_text, parse_length};
use crate::window::theme::{self, Tokens, size};

/// How many groups of two lengths the Spacing dialog has.
pub(super) const GROUPS: usize = 4;

/// The keys of the four groups in `page.routing` and `page.set_routing`, and their captions in the Spacing dialog.
pub(super) const GROUP_KEYS: [&str; GROUPS] = ["between_shapes", "connector_to_connector", "shape_size", "connector_to_shape"];
pub(super) const GROUP_NAMES: [&str; GROUPS] = ["Space between shapes", "Connector to connector", "Average shape size", "Connector to shape"];

/// The widths of the tab's columns and parts, in points.
const LABEL_W: f32 = 112.0;
const ROW_H: f32 = 24.0;
const MIN_CONTROL: f32 = 96.0;
const MAX_CONTROL: f32 = 150.0;
/// The tallest an open list is: tall enough for the nine rows of the jump styles, so that none is rolled out of reach.
const LIST_H: f32 = 300.0;
const BOX_W: f32 = 58.0;
const COLUMN_W: f32 = LABEL_W + 8.0 + MAX_CONTROL;
const COLUMN_GAP: f32 = 14.0;
/// The width from which the tab is two columns (the groups at the left, the preview and the Other group at the right).
const WIDE_MIN: f32 = COLUMN_W + COLUMN_GAP + 190.0;
const PREVIEW_MAX_W: f32 = 300.0;

/// The most a jump's size is (`LineJumpFactorX` and `Y`: 0 to 10).
const MOST_SIZE: f64 = 10.0;

/// The tip of the Direction list while it is greyed: which styles take one.
const DIRECTION_TIP: &str = "A direction is for the Organization Chart, Flowchart, Tree and Simple styles.";

/// The words under the Other group and in the tip of each box: DiaCraft keeps `PlowCode` and does nothing with it yet, and splits connectors by `PageShapeSplit`.
const OTHER_NOTE: &str = "DiaCraft does not move shapes away on a drop yet; it keeps that setting with the page.";
const PLOW_TIP: &str = "Kept as the page's setting. DiaCraft does not move shapes aside when one is dropped, moved or resized, so this box changes nothing on the page yet.";
const SPLIT_TIP: &str = "A shape dropped or moved onto a connector of this page splits it in two and goes between the two parts. Clear the box to keep the page's connectors whole.";

const STYLES: [Row; 9] = [
    row("right_angle", "Right Angle"),
    row("straight", "Straight"),
    row("centre_to_centre", "Center to Center"),
    row("flowchart", "Flowchart"),
    row("tree", "Tree"),
    row("org_chart", "Organization Chart"),
    row("simple", "Simple"),
    row("simple_horizontal_vertical", "Simple Horizontal-Vertical"),
    row("simple_vertical_horizontal", "Simple Vertical-Horizontal"),
];

const FLOWS: [Row; 4] = [
    row("top_to_bottom", "Top to Bottom"),
    row("bottom_to_top", "Bottom to Top"),
    row("left_to_right", "Left to Right"),
    row("right_to_left", "Right to Left"),
];

const SIMPLE_WAYS: [Row; 4] = [
    row("top_to_bottom", "Top to Bottom"),
    row("bottom_to_top", "Bottom to Top"),
    row("left_to_right", "Left to Right"),
    row("right_to_left", "Right to Left"),
];

const SEPARATE: [Row; 4] =
    [row("unrelated", "Unrelated lines"), row("all", "All lines"), row("none", "No lines"), row("by_style", "Using routing style")];

const OVERLAP: [Row; 4] = [row("related", "Related lines"), row("all", "All lines"), row("none", "No lines"), row("by_style", "Using routing style")];
const APPEARANCE: [Row; 2] = [row("straight", "Straight"), row("curved", "Curved")];

const JUMP_TO: [Row; 6] = [
    coded("0", "None", 0),
    coded("1", "Horizontal Lines", 1),
    coded("2", "Vertical Lines", 2),
    coded("3", "Last Routed Line", 3),
    coded("4", "Last Displayed Line", 4),
    coded("5", "First Displayed Line", 5),
];

const JUMP_STYLES: [Row; 9] = [
    coded("arc", "Arc", 0),
    coded("gap", "Gap", 2),
    coded("square", "Square", 3),
    coded("sides2", "2 Sides", 4),
    coded("sides3", "3 Sides", 5),
    coded("sides4", "4 Sides", 6),
    coded("sides5", "5 Sides", 7),
    coded("sides6", "6 Sides", 8),
    coded("sides7", "7 Sides", 9),
];

/// A row of a list: the word the commands take, the words the list shows and, for the jump lists, the cell's code.
#[derive(Clone, Copy)]
struct Row {
    word: &'static str,
    label: &'static str,
    code: u32,
}

/// The Layout and Routing tab's draft, over what the page said when the dialog opened.
pub(super) struct Routing {
    base: Base,
    pub(super) shown: Shown,
    style: &'static str,
    direction: &'static str,
    separate: &'static str,
    overlap: &'static str,
    appearance: &'static str,
    jump_to: &'static str,
    jump_style: &'static str,
    /// The two size boxes, as typed: Vertical (`LineJumpFactorY`) and Horizontal (`LineJumpFactorX`), and what each held when the dialog opened.
    vertical: String,
    horizontal: String,
    /// The last number each box held that was one: the slider shows it while the text is not.
    sliders: (f64, f64),
    sizes_at_open: (String, String),
    plow: bool,
    split: bool,
    /// The four groups as typed, and as they were when the dialog opened (a box that still says what it said is not looked at again).
    pub(super) spacing: [(String, String); GROUPS],
    spacing_at_open: [(String, String); GROUPS],
    /// The Spacing dialog, while it is open.
    pub(super) dialog: Option<Spacing>,
    preview: Preview,
}

pub(super) type Seen = Vec<(String, egui::Rect, bool)>;

impl Routing {
    /// What page `page` says of its routing, as a draft; `paper_unit` is the unit of the page's scale on paper. `None` when the engine does not answer.
    pub(super) fn read(session: &mut diacraft_engine::Session, page: u32, paper_unit: &str) -> Option<Routing> {
        let answer = session.execute("page.routing", &json!({"page": page})).ok()?;
        Some(Routing::from_base(Base::of(&answer)?, Shown::of(paper_unit)))
    }

    /// The draft of a page that says `base`. **A page whose `RouteStyle` is 9 shows no style**: the list has no Network, so the Style field is blank with nothing marked
    /// and Direction is blank and greyed, while the first row of the list stands for every other word it does not have, **in the draft and in what it is compared with**, so
    /// that a list the person did not touch never sends a word of its own.
    fn from_base(mut base: Base, shown: Shown) -> Routing {
        // The two Simple variants were the Simple style's Level First and Upright First: a page that holds one shows the style it is now.
        let variant = match (base.style.as_str(), base.direction.as_deref()) {
            ("simple", Some("level_first")) => Some("simple_horizontal_vertical"),
            ("simple", Some("upright_first")) => Some("simple_vertical_horizontal"),
            _ => None,
        };
        if let Some(variant) = variant {
            base.style = variant.to_owned();
        }
        // The Network style is no entry of the list: its page keeps the engine's word, so that the draft and the page agree and OK without touching Style sends nothing.
        let network = base.style == "network";
        if !network {
            base.style = known(&STYLES, &base.style, "right_angle").to_owned();
        }
        base.separate = known(&SEPARATE, &base.separate, "unrelated").to_owned();
        base.overlap = known(&OVERLAP, &base.overlap, "by_style").to_owned();
        base.appearance = known(&APPEARANCE, &base.appearance, "straight").to_owned();
        let ways = directions(&base.style);
        let direction = base.direction.as_deref().and_then(|d| find(ways, d)).map_or("top_to_bottom", |r| r.word);
        base.direction = (!ways.is_empty()).then(|| direction.to_owned());
        let spacing = base.spacing.map(|(x, y)| (shown.text(x), shown.text(y)));
        let (vertical, horizontal) = (number_text(base.factor_y), number_text(base.factor_x));
        Routing {
            style: if network { "network" } else { known(&STYLES, &base.style, "right_angle") },
            direction,
            separate: known(&SEPARATE, &base.separate, "unrelated"),
            overlap: known(&OVERLAP, &base.overlap, "by_style"),
            appearance: known(&APPEARANCE, &base.appearance, "straight"),
            jump_to: JUMP_TO.get(usize::try_from(base.jump_to()).unwrap_or(0)).map_or("0", |r| r.word),
            jump_style: JUMP_STYLES.iter().find(|r| r.code == base.jump_style()).map_or("arc", |r| r.word),
            sliders: (base.factor_y, base.factor_x),
            sizes_at_open: (vertical.clone(), horizontal.clone()),
            vertical,
            horizontal,
            plow: base.plow,
            split: base.split,
            spacing_at_open: spacing.clone(),
            spacing,
            dialog: None,
            preview: Preview::default(),
            shown,
            base,
        }
    }

    /// The direction the draft's style has, if it takes one.
    fn direction_now(&self) -> Option<&'static str> {
        (!directions(self.style).is_empty()).then_some(self.direction)
    }

    /// After the style was changed: a direction the new style does not take starts over from the top.
    fn restyled(&mut self) {
        if !directions(self.style).iter().any(|r| r.word == self.direction) {
            self.direction = "top_to_bottom";
        }
    }

    /// The style the draft says, as the engine reads it.
    fn route_style(&self) -> RouteStyle {
        let (style, direction) = engine_words(self.style, self.direction_now());
        RouteStyle::choose(Some(style), direction, RouteStyle::RightAngle).unwrap_or(RouteStyle::RightAngle)
    }

    /// A length typed in a box, in inches, if it is one: more than 0.
    pub(super) fn length(&self, text: &str) -> Option<f64> {
        parse_length(text, self.shown.unit()).ok().filter(|n| n.is_finite() && *n > 0.0)
    }

    /// What the preview shows: the draft's choices, and its lengths (the page's own for a box that does not say a length now).
    fn inputs(&self) -> Inputs {
        let pair = |group: usize| -> (f64, f64) {
            let held = self.base.spacing.get(group).copied().unwrap_or((0.125, 0.125));
            let typed = self.spacing.get(group);
            (typed.and_then(|(x, _)| self.length(x)).unwrap_or(held.0), typed.and_then(|(_, y)| self.length(y)).unwrap_or(held.1))
        };
        let size_of = |text: &str, last: f64| jump_size(text).unwrap_or(last);
        Inputs {
            style: self.route_style(),
            curved: self.appearance == "curved",
            clearance: pair(group("connector_to_shape")),
            between: pair(group("between_shapes")),
            spacing: pair(group("connector_to_connector")),
            jump_to: find(&JUMP_TO, self.jump_to).map_or(0, |r| r.code),
            look: Look::of_code(find(&JUMP_STYLES, self.jump_style).map_or(0, |r| r.code)),
            sizes: (size_of(&self.horizontal, self.sliders.1), size_of(&self.vertical, self.sliders.0)),
        }
    }

    /// The commands OK adds: a `page.set_routing` and a `connector.line_jumps`, each only with what the person changed. A box that is no good is a refusal with words.
    pub(super) fn commands(&self, page: u32) -> Result<Vec<(&'static str, Value)>, String> {
        let mut out: Vec<(&'static str, Value)> = Vec::new();
        let routing = self.routing_params()?;
        if !routing.is_empty() {
            let mut params = routing;
            params.insert("page".to_owned(), json!(page));
            out.push(("page.set_routing", Value::Object(params)));
        }
        let jumps = self.jump_params()?;
        if !jumps.is_empty() {
            let mut params = jumps;
            params.insert("page".to_owned(), json!(page));
            out.push(("connector.line_jumps", Value::Object(params)));
        }
        Ok(out)
    }

    fn routing_params(&self) -> Result<Map<String, Value>, String> {
        let mut params = Map::new();
        let now = self.direction_now();
        if self.base.style != self.style || self.base.direction.as_deref() != now {
            let (style, direction) = engine_words(self.style, now);
            params.insert("style".to_owned(), json!(style));
            if let Some(direction) = direction {
                params.insert("direction".to_owned(), json!(direction));
            }
        }
        for (key, now, was) in [
            ("separate", self.separate, self.base.separate.as_str()),
            ("overlap", self.overlap, self.base.overlap.as_str()),
            ("appearance", self.appearance, self.base.appearance.as_str()),
        ] {
            if now != was {
                params.insert(key.to_owned(), json!(now));
            }
        }
        for (key, now, was) in [("plow", self.plow, self.base.plow), ("split", self.split, self.base.split)] {
            if now != was {
                params.insert(key.to_owned(), json!(now));
            }
        }
        for (group, key) in GROUP_KEYS.iter().enumerate() {
            let mut pair = Map::new();
            for (axis, name) in ["x", "y"].into_iter().enumerate() {
                if let Some(inches) = self.changed_length(group, axis)? {
                    pair.insert(name.to_owned(), json!(inches));
                }
            }
            if !pair.is_empty() {
                params.insert((*key).to_owned(), Value::Object(pair));
            }
        }
        Ok(params)
    }

    /// The length of box `axis` (0 across, 1 up) of group `group`, in paper inches, if the person changed it: a box that says what it said is not looked at, and one that was changed and
    /// is no length more than 0 is a refusal.
    fn changed_length(&self, group: usize, axis: usize) -> Result<Option<f64>, String> {
        let (Some(typed), Some(opened), Some(held)) = (self.spacing.get(group), self.spacing_at_open.get(group), self.base.spacing.get(group)) else {
            return Ok(None);
        };
        let (text, was, base) = if axis == 0 { (&typed.0, &opened.0, held.0) } else { (&typed.1, &opened.1, held.1) };
        if text.trim() == was.trim() {
            return Ok(None);
        }
        let inches = self.length(text).ok_or_else(|| length_words(group, axis))?;
        Ok(((inches - base).abs() > 1.0e-9).then_some(inches))
    }

    fn jump_params(&self) -> Result<Map<String, Value>, String> {
        let mut params = Map::new();
        let code = find(&JUMP_TO, self.jump_to).map_or(0, |r| r.code);
        if code != self.base.jump_to() {
            params.insert("code".to_owned(), json!(code));
        }
        let style = find(&JUMP_STYLES, self.jump_style).map_or(0, |r| r.code);
        if style != self.base.jump_style() {
            params.insert("style".to_owned(), json!(style));
        }
        for (key, text, was, base) in [
            ("factor_y", &self.vertical, &self.sizes_at_open.0, self.base.factor_y),
            ("factor_x", &self.horizontal, &self.sizes_at_open.1, self.base.factor_x),
        ] {
            if text.trim() == was.trim() {
                continue;
            }
            let value = jump_size(text).ok_or_else(|| format!("Vertical size and Horizontal size are numbers from 0 to {MOST_SIZE}."))?;
            if (value - base).abs() > 1.0e-9 {
                params.insert(key.to_owned(), json!(value));
            }
        }
        Ok(params)
    }

    /// What the window reports of the tab: the draft, the Spacing dialog if it is open, and the preview.
    pub(super) fn state_json(&self) -> Value {
        let groups = |spacing: &[(String, String); GROUPS]| -> Value {
            let mut map = Map::new();
            for (key, (x, y)) in GROUP_KEYS.iter().zip(spacing) {
                map.insert((*key).to_owned(), json!([x, y]));
            }
            Value::Object(map)
        };
        json!({
            "style": find(&STYLES, self.style).map(|r| r.word),
            "direction": self.direction_now(),
            "directionEnabled": !directions(self.style).is_empty(),
            "separate": self.separate,
            "overlap": self.overlap,
            "appearance": self.appearance,
            "jumps": {"to": self.jump_to.parse::<u32>().unwrap_or(0), "style": self.jump_style, "vertical": self.vertical, "horizontal": self.horizontal},
            "other": {"plow": self.plow, "split": self.split},
            "unit": self.shown.word(),
            "spacing": groups(&self.spacing),
            "spacingDialog": self.dialog.as_ref().map(|d| groups(&d.boxes)),
            "preview": self.preview.state_json(),
        })
    }
}

/// The place of group `key` in the order above, so that a reader names a group instead of counting it.
fn group(key: &str) -> usize {
    GROUP_KEYS.iter().position(|k| *k == key).unwrap_or(GROUPS)
}

const fn row(word: &'static str, label: &'static str) -> Row {
    Row { word, label, code: 0 }
}

const fn coded(word: &'static str, label: &'static str, code: u32) -> Row {
    Row { word, label, code }
}

/// The row of `rows` that says `word`.
fn find(rows: &'static [Row], word: &str) -> Option<&'static Row> {
    rows.iter().find(|r| r.word == word)
}

/// The word of `rows` that `word` is, or `otherwise` when the engine says one the list does not have.
fn known(rows: &'static [Row], word: &str, otherwise: &'static str) -> &'static str {
    find(rows, word).map_or(otherwise, |r| r.word)
}

/// The directions a style takes: none for Right Angle, Straight, Network, Center to Center and the two Simple variants.
fn directions(style: &str) -> &'static [Row] {
    match style {
        "simple" => &SIMPLE_WAYS,
        "org_chart" | "flowchart" | "tree" => &FLOWS,
        _ => &[],
    }
}

/// The words `page.set_routing` takes for a style of the list: the two Simple variants write what Level First and Upright First wrote
/// before they became styles of their own (codes 21 and 22).
fn engine_words(style: &'static str, direction: Option<&'static str>) -> (&'static str, Option<&'static str>) {
    match style {
        "simple_horizontal_vertical" => ("simple", Some("level_first")),
        "simple_vertical_horizontal" => ("simple", Some("upright_first")),
        other => (other, direction),
    }
}

/// The words of a refusal of a box of the spacing groups.
pub(super) fn length_words(group: usize, axis: usize) -> String {
    format!(
        "{}, {}: type a length more than 0, such as {} (a number takes the unit of the box, or give one: 1 cm).",
        GROUP_NAMES.get(group).copied().unwrap_or("Spacing"),
        if axis == 0 { "Horizontal" } else { "Vertical" },
        "0.25 in"
    )
}

/// A jump size typed in a box: a number from 0 to 10.
fn jump_size(text: &str) -> Option<f64> {
    text.trim().parse::<f64>().ok().filter(|v| v.is_finite() && (0.0..=MOST_SIZE).contains(v))
}

// ---- the tab ---------------------------------------------------------------------------------------------------------------------------------

/// A list of `rows` in a combo box `width` wide: the row of `current` is shown, and the rows are named `{id}.{word}` while the list is open. Whether `current` changed, and the box's response.
fn list(
    ui: &mut Ui,
    (id, words, width): (&str, &str, f32),
    enabled: bool,
    rows: &'static [Row],
    current: &mut &'static str,
    seen: &mut Seen,
) -> (bool, egui::Response) {
    let shown = find(rows, current).map_or("", |r| r.label);
    let before = *current;
    let combo = ui.add_enabled_ui(enabled, |ui| {
        egui::ComboBox::from_id_salt(id).width(width).height(LIST_H).selected_text(RichText::new(shown).font(theme::font(size::LABEL))).show_ui(
            ui,
            |ui| {
                for r in rows {
                    let item = ui.selectable_label(before == r.word, RichText::new(r.label).font(theme::font(size::LABEL)));
                    seen.push((format!("{id}.{}", r.word), item.rect, true));
                    if item.clicked() {
                        *current = r.word;
                    }
                }
            },
        )
    });
    let response = combo.inner.response;
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, enabled, words));
    seen.push((id.to_owned(), response.rect, enabled));
    (*current != before, response)
}

/// A row of a group: its caption in a column of its own and then what `content` puts, given the width a control may have.
fn row_of<R>(ui: &mut Ui, t: &Tokens, words: &str, content: impl FnOnce(&mut Ui, f32) -> R) -> R {
    ui.horizontal(|ui| {
        let gap = ui.spacing().item_spacing.x;
        let control = (ui.available_width() - LABEL_W - gap).clamp(MIN_CONTROL, MAX_CONTROL);
        // (An allocated child takes the room it used, so the column's width is asked for.)
        ui.allocate_ui_with_layout(vec2(LABEL_W, ROW_H), Layout::left_to_right(Align::Center), |ui| {
            ui.set_min_size(vec2(LABEL_W, ROW_H));
            label(ui, t, words);
        });
        content(ui, control)
    })
    .inner
}

/// The Routing group: Style, Direction, Separate, Overlap and Appearance.
fn routing_group(ui: &mut Ui, t: &Tokens, r: &mut Routing, seen: &mut Seen) {
    heading(ui, t, "Routing");
    row_of(ui, t, "Style", |ui, width| {
        if list(ui, ("pagesetup.routing.style", "Style", width), true, &STYLES, &mut r.style, seen).0 {
            r.restyled();
        }
    });
    let takes = !directions(r.style).is_empty();
    row_of(ui, t, "Direction", |ui, width| {
        // A style that takes none shows nothing in the box: it is greyed.
        let mut shown = if takes { r.direction } else { "" };
        let (_, response) = list(ui, ("pagesetup.routing.direction", "Direction", width), takes, directions(r.style), &mut shown, seen);
        if !takes {
            response.disabled_screen_tip(DIRECTION_TIP);
        }
        if takes {
            r.direction = known(directions(r.style), shown, "top_to_bottom");
        }
    });
    row_of(ui, t, "Separate", |ui, width| {
        list(ui, ("pagesetup.routing.separate", "Separate", width), true, &SEPARATE, &mut r.separate, seen);
    });
    row_of(ui, t, "Overlap", |ui, width| {
        list(ui, ("pagesetup.routing.overlap", "Overlap", width), true, &OVERLAP, &mut r.overlap, seen);
    });
    row_of(ui, t, "Appearance", |ui, width| {
        list(ui, ("pagesetup.routing.appearance", "Appearance", width), true, &APPEARANCE, &mut r.appearance, seen);
    });
}

/// One size row of the Line jumps group: a slider and a box that hold one number from 0 to 10.
fn size_row(ui: &mut Ui, t: &Tokens, words: &str, id: &str, (text, last): (&mut String, &mut f64), seen: &mut Seen) {
    row_of(ui, t, words, |ui, width| {
        let gap = ui.spacing().item_spacing.x;
        let slider_w = (width - BOX_W - gap).max(48.0);
        ui.spacing_mut().slider_width = slider_w;
        let mut value = jump_size(text).unwrap_or(*last);
        let slider = ui.add_sized([slider_w, ROW_H], egui::Slider::new(&mut value, 0.0..=MOST_SIZE).show_value(false).trailing_fill(true));
        slider.widget_info(|| egui::WidgetInfo::slider(true, value, words.to_owned()));
        seen.push((format!("pagesetup.routing.{id}"), slider.rect, true));
        if slider.changed() {
            *text = number_text(value);
            *last = value;
        }
        let edit = ui.add_sized([BOX_W, ROW_H], egui::TextEdit::singleline(text).char_limit(12).font(theme::font(size::LABEL)));
        edit.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, format!("{words}, 0 to {MOST_SIZE}")));
        seen.push((format!("pagesetup.routing.{id}.box"), edit.rect, true));
        if let Some(typed) = jump_size(text)
            && edit.changed()
        {
            *last = typed;
        }
    });
}

/// The Line jumps group: Add line jumps to, Line jump style, Vertical size and Horizontal size.
fn jumps_group(ui: &mut Ui, t: &Tokens, r: &mut Routing, seen: &mut Seen) {
    heading(ui, t, "Line jumps");
    row_of(ui, t, "Add line jumps to", |ui, width| {
        list(ui, ("pagesetup.routing.jump_to", "Add line jumps to", width), true, &JUMP_TO, &mut r.jump_to, seen);
    });
    row_of(ui, t, "Line jump style", |ui, width| {
        list(ui, ("pagesetup.routing.jump_style", "Line jump style", width), true, &JUMP_STYLES, &mut r.jump_style, seen);
    });
    size_row(ui, t, "Vertical size", "vertical_size", (&mut r.vertical, &mut r.sliders.0), seen);
    size_row(ui, t, "Horizontal size", "horizontal_size", (&mut r.horizontal, &mut r.sliders.1), seen);
}

/// The Other group: the two boxes, the line that says DiaCraft does not move shapes away on a drop yet, and Spacing....
fn other_group(ui: &mut Ui, t: &Tokens, r: &mut Routing, seen: &mut Seen) {
    heading(ui, t, "Other");
    for (id, words, tip, on) in
        [("plow", "Move other shapes away on drop", PLOW_TIP, &mut r.plow), ("split", "Enable connector splitting", SPLIT_TIP, &mut r.split)]
    {
        let boxed = ui.checkbox(on, RichText::new(words).font(theme::font(size::LABEL)).color(t.text)).screen_tip(tip);
        seen.push((format!("pagesetup.routing.{id}"), boxed.rect, true));
    }
    ui.add(egui::Label::new(RichText::new(OTHER_NOTE).font(theme::font(size::LABEL)).color(t.text_dim)).wrap());
    ui.add_space(2.0);
    let spacing = ui.add(egui::Button::new(RichText::new("Spacing...").font(theme::font(size::LABEL))).min_size(vec2(96.0, 26.0)));
    seen.push(("pagesetup.routing.spacing".to_owned(), spacing.rect, true));
    if spacing.clicked() {
        r.dialog = Some(Spacing::open(r));
    }
}

/// Where the preview goes, `width` wide at most, under the Routing group or beside it.
fn preview_slot(ui: &mut Ui, width: f32) -> egui::Rect {
    let w = width.clamp(120.0, PREVIEW_MAX_W);
    let h = (w * 0.55).clamp(84.0, 150.0);
    let (rect, response) = ui.allocate_exact_size(vec2(w, h), egui::Sense::hover());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Image, true, "Preview of a connector routed round a shape"));
    rect
}

/// Draws the preview in its slot. **It is drawn after the groups**, whatever its place: the controls under it change the draft as they are drawn, and a preview that was drawn first would
/// show the frame before.
fn preview_paint(ui: &mut Ui, t: &Tokens, r: &mut Routing, rect: egui::Rect, seen: &mut Seen) {
    let style = r.route_style();
    let inputs = r.inputs();
    paint(&ui.painter_at(rect), rect, t, r.preview.scene(inputs), style);
    seen.push(("pagesetup.routing.preview".to_owned(), rect, true));
}

/// The tab: two columns when the dialog is wide enough (the Routing group over the Line jumps at the left, the preview over the Other group at the right), one column otherwise.
pub(super) fn tab(ui: &mut Ui, t: &Tokens, dialog: &mut Dialog, seen: &mut Seen) {
    let Some(r) = dialog.routing.as_mut() else {
        label(ui, t, "The routing settings of this page could not be read.");
        return;
    };
    let slot = if ui.available_width() >= WIDE_MIN {
        let beside = ui.available_width() - COLUMN_W - COLUMN_GAP;
        let slot = ui
            .horizontal_top(|ui| {
                ui.vertical(|ui| {
                    ui.set_width(COLUMN_W);
                    routing_group(ui, t, r, seen);
                });
                ui.add_space(COLUMN_GAP);
                ui.vertical(|ui| {
                    ui.add_space(18.0);
                    preview_slot(ui, beside)
                })
                .inner
            })
            .inner;
        ui.add_space(8.0);
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                ui.set_width(COLUMN_W);
                jumps_group(ui, t, r, seen);
            });
            ui.add_space(COLUMN_GAP);
            ui.vertical(|ui| other_group(ui, t, r, seen));
        });
        slot
    } else {
        routing_group(ui, t, r, seen);
        ui.add_space(6.0);
        let width = ui.available_width();
        let slot = preview_slot(ui, width);
        ui.add_space(8.0);
        jumps_group(ui, t, r, seen);
        ui.add_space(8.0);
        other_group(ui, t, r, seen);
        slot
    };
    preview_paint(ui, t, r, slot, seen);
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/dialogs/page_setup/routing/tests.rs"]
mod tests;
