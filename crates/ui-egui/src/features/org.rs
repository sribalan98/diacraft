//! The Organization Chart in the window: the Org Chart tab that shows while the drawing holds an org chart, and
//! the window command that sends its controls to the engine.
//!
//! The window holds no chart state of its own: what the tab shows is read with `orgchart.info` for the page on view and the shapes selected,
//! once for each revision, page and selection ([`DiacraftApp::refresh_org_view`]), and every press is an `orgchart.*` command of the engine
//! sent by `window.orgChartDo` (`docs/commands/window.md`), which adds the page on view, the position selected and the chooser a picture
//! file is picked with (Insert, Pictures uses it: `insert/picture.rs`). The Card Styles gallery is `org/style.rs`, and Change Style `org/family.rs`.
//! A position may be a group: a first click selects the group and a second the member under the pointer (`SelectMode` 1,
//! `edit/drags/gesture.rs`), and a member selected stands for its position (`orgchart.info`'s `position_id`).

pub(crate) mod family;
pub(crate) mod import;
pub(crate) mod style;

use std::path::Path;

use diacraft_engine::EngineError;
use diacraft_engine::draw::relayout::org_family;
use serde_json::{Map, Value, json};

use crate::app::DiacraftApp;
use crate::commands::optional_text;

/// The most shapes the tab asks the engine about at once.
const MAX_ASKED: usize = 1_024;

/// What the status bar says of a picture put on a position whose picture frame has no size (the Vacancy's frame is 0 by 0).
const HELD: &str = "The picture is kept and not shown: this position's picture frame has no size.";

/// What the engine says of the shape selected.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Facts {
    pub id: u32,
    pub position: bool,
    pub arrangement: String,
    pub has_picture: bool,
    pub hidden_picture: bool,
}

/// What the Org Chart tab shows.
#[derive(Debug, Default)]
pub(crate) struct OrgView {
    /// The drawing's generation and revision, the page and the selection this was read for: a session that is opened starts its revision again, so the revision alone
    /// would match what was read for the drawing it replaced.
    key: Option<(u64, u64, u32, Vec<u32>)>,
    /// Whether the drawing holds an org chart: what makes the tab show.
    pub(crate) present: bool,
    /// The layout the page holds (one of the six of `orgchart.layout`), if it holds one.
    pub(crate) layout: Option<String>,
    /// The family of the page's chart: its own choice, else the family its positions share, else Outline; and whether the page holds a choice.
    pub(crate) family: Option<String>,
    pub(crate) chosen: bool,
    /// The style family the page wears (an id of `orgchart.styles`, `default` or `mixed`).
    pub(crate) style: Option<String>,
    /// The shapes selected that are positions.
    pub(crate) selected: Vec<Facts>,
}

impl DiacraftApp {
    /// Reads what the Org Chart tab shows, if the drawing, the page or the selection has changed since it was read. Called before the ribbon is drawn.
    pub(crate) fn refresh_org_view(&mut self) {
        let Some(page) = self.current_page() else {
            self.ui.org = OrgView::default();
            return;
        };
        let selection: Vec<u32> = self.selection().iter().copied().take(MAX_ASKED).collect();
        let key = (self.ui.generation, self.session.revision(), page, selection.clone());
        if self.ui.org.key.as_ref() == Some(&key) {
            return;
        }
        let mut view = OrgView { key: Some(key), ..OrgView::default() };
        if self.session.document().is_some() {
            // `quick` stops looking for positions at the first page that holds one: the tab only needs to know there is a chart.
            match self.session.execute("orgchart.info", &json!({"page": page, "ids": selection, "quick": true})) {
                Ok(answer) => {
                    // The tab shows on a drawing that holds a position, and on one whose open built-in stencils are all org chart families' (the Organization Chart
                    // template, and a family's stencil a choice opened).
                    let open = self.session.stencils().open_builtins();
                    let org_only = !open.is_empty() && open.iter().all(|id| *id == "orgchart" || id.starts_with("orgchart-"));
                    view.present = answer["document_positions"].as_u64().unwrap_or(0) > 0 || org_only;
                    view.layout = answer["layout"].as_str().map(str::to_owned);
                    view.family = answer["family"].as_str().map(str::to_owned);
                    view.chosen = answer["chosen"].as_bool().unwrap_or(false);
                    view.style = answer["style"].as_str().map(str::to_owned);
                    for s in answer["selected"].as_array().into_iter().flatten() {
                        if s["position"].as_bool() != Some(true) {
                            continue;
                        }
                        // A member of a position that is a group answers for its position: the tab serves the position, and the group and a member of it
                        // selected together are the one position.
                        let whole = |key: &str| s[key].as_u64().and_then(|n| u32::try_from(n).ok());
                        let Some(id) = whole("position_id").or_else(|| whole("id")) else { continue };
                        if view.selected.iter().any(|f| f.id == id) {
                            continue;
                        }
                        view.selected.push(Facts {
                            id,
                            position: true,
                            arrangement: s["arrangement"].as_str().unwrap_or("inherit").to_owned(),
                            has_picture: s["picture"]["has"].as_bool().unwrap_or(false),
                            hidden_picture: s["picture"]["hidden"].as_bool().unwrap_or(false),
                        });
                    }
                }
                // A page too large to read is no chart the tab can serve; the engine says why when a control is pressed.
                Err(_) => view.present = false,
            }
        }
        self.ui.org = view;
    }

    /// What the window knows of the org chart, for the window state: whether the tab shows, the layout and the style family the page holds, and the positions selected.
    pub(crate) fn org_state(&self) -> Value {
        let selected: Vec<Value> = self
            .ui
            .org
            .selected
            .iter()
            .map(|f| json!({"id": f.id, "arrangement": f.arrangement, "picture": {"has": f.has_picture, "hidden": f.hidden_picture}}))
            .collect();
        json!({
            "present": self.ui.org.present,
            "layout": self.ui.org.layout,
            "style": self.ui.org.style,
            "autoLayout": self.ui.org_auto_layout,
            "selected": selected,
        })
    }

    /// Whether the drawing holds an org chart: what makes the Org Chart tab show.
    pub(crate) fn org_chart_present(&self) -> bool {
        self.ui.org.present
    }

    /// The position selected, when exactly one is.
    fn single_position(&self, id: &str) -> diacraft_engine::Result<u32> {
        match self.ui.org.selected.as_slice() {
            [one] => Ok(one.id),
            [] => Err(refused(id, "select a position of the org chart first")),
            _ => Err(refused(id, "select one position")),
        }
    }

    /// Whether the row of a menu that names a layout or an arrangement is the one the page holds, or the position selected has.
    pub(crate) fn org_mark_is_current(&self, mark: crate::ribbon::spec::Mark) -> bool {
        use crate::ribbon::spec::Mark;
        match mark {
            Mark::OrgLayout(word) => self.ui.org.layout.as_deref() == Some(word),
            Mark::OrgArrangement(word) => matches!(self.ui.org.selected.as_slice(), [one] if one.arrangement == word),
            _ => false,
        }
    }

    /// Whether the picture of the position selected is hidden: what Hide Picture shows pressed.
    pub(crate) fn org_picture_hidden(&self) -> bool {
        matches!(self.ui.org.selected.as_slice(), [one] if one.hidden_picture)
    }

    /// `window.orgChartDo`: what the Org Chart tab does, to the page on view and the position selected.
    pub(crate) fn org_do(&mut self, op: &str, value: Option<&str>, path: Option<&str>) -> diacraft_engine::Result<()> {
        const ID: &str = "window.orgChartDo";
        let page = self.current_page().ok_or_else(|| refused(ID, "no document open"))?;
        let named = |what: &str| value.ok_or_else(|| refused(ID, &format!("`{op}` needs a `value`: {what}")));
        match op {
            "layout" => {
                self.execute("orgchart.layout", &json!({"layout": named("one of the layouts of orgchart.layout")?, "page": page}))?;
            }
            "relayout" => {
                self.execute("orgchart.relayout", &json!({"page": page}))?;
            }
            "style" => {
                let style = named("default or one of the ids of orgchart.styles")?;
                let answer = self.execute("orgchart.change_style", &json!({"style": style, "page": page}))?;
                // A family with no portrait slot keeps a picture and shows none of it, which the status bar says once the command is done.
                self.ui.insert.note = match answer["pictures_not_shown"].as_u64().unwrap_or(0) {
                    0 => None,
                    1 => Some("1 picture is kept and not shown by this style.".to_owned()),
                    n => Some(format!("{n} pictures are kept and not shown by this style.")),
                };
            }
            "family" => {
                let family = named("one of the ids of orgchart.change_family")?;
                // Change Style's Apply Automatic Layouts to Shape Styles: checked, the chart is laid out again as a second undo step, "Layout".
                let answer = self.execute("orgchart.change_family", &json!({"family": family, "page": page, "layout": self.ui.org_auto_layout}))?;
                if let Some(why) = answer["layout_refused"].as_str() {
                    self.ui.insert.note = Some(format!("The style is applied, and the chart was not laid out again: {why}"));
                }
                // The family's stencil opens in the Shapes window, and is the one shown, as the reference opens the stencil of the style chosen (
                // provisional). The family is chosen already: a stencil that does not open is said and refuses nothing.
                if let Some(stencil) = org_family::stencil_of(family) {
                    match self.execute("stencil.open", &json!({"id": stencil})) {
                        Ok(_) => {
                            self.show_stencil(stencil);
                        }
                        Err(e) => self.ui.insert.note = Some(format!("The family's stencil did not open: {e}")),
                    }
                }
            }
            "arrange" => {
                let id = self.single_position(ID)?;
                self.execute(
                    "orgchart.arrange",
                    &json!({"id": id, "arrangement": named("horizontal, vertical_right, vertical_left or inherit")?, "page": page}),
                )?;
            }
            "picture" => {
                let id = self.single_position(ID)?;
                return self.org_picture(id, path);
            }
            "picture_delete" => {
                let id = self.single_position(ID)?;
                self.execute("orgchart.picture_delete", &json!({"id": id, "page": page}))?;
            }
            "picture_hide" => {
                let id = self.single_position(ID)?;
                let hidden = self.ui.org.selected.iter().find(|f| f.id == id).is_some_and(|f| f.hidden_picture);
                self.execute("orgchart.picture_hide", &json!({"id": id, "hidden": !hidden, "page": page}))?;
            }
            other => {
                return Err(refused(
                    ID,
                    &format!("no operation `{other}`: layout, relayout, style, family, arrange, picture, picture_delete or picture_hide"),
                ));
            }
        }
        Ok(())
    }

    /// `window.orgChartDo` from a map of parameters.
    pub(crate) fn org_window_command(&mut self, p: &Map<String, Value>) -> diacraft_engine::Result<()> {
        let op = optional_text("window.orgChartDo", p, "op")?.ok_or_else(|| {
            refused("window.orgChartDo", "missing `op`: layout, relayout, style, family, arrange, picture, picture_delete or picture_hide")
        })?;
        self.org_do(op, optional_text("window.orgChartDo", p, "value")?, optional_text("window.orgChartDo", p, "path")?)
    }

    /// Insert Picture and Change Picture on the position `id`: the file at `path` with one, else the chooser (shown by the next frame), whose answer goes to `orgchart.picture_set`.
    fn org_picture(&mut self, id: u32, path: Option<&str>) -> diacraft_engine::Result<()> {
        if let Some(path) = path {
            self.org_picture_file(id, Path::new(path))?;
            return Ok(());
        }
        self.command_insert_picture_for(Some(id), None)?;
        Ok(())
    }

    /// `orgchart.picture_set` of the file at `path` on position `id`; a format that is kept and drawn as a placeholder says so in the status bar.
    pub(crate) fn org_picture_file(&mut self, id: u32, path: &Path) -> diacraft_engine::Result<Value> {
        const ID: &str = "window.orgChartDo";
        let text = path.to_str().ok_or_else(|| refused(ID, "the name of the file is not text"))?;
        self.commit_pending_text();
        let mut params = json!({ "id": id, "path": text });
        if let (Some(page), Some(map)) = (self.current_page(), params.as_object_mut()) {
            map.insert("page".to_owned(), json!(page));
        }
        let answer = self.execute("orgchart.picture_set", &params)?;
        self.ui.insert.note = if answer.get("held").and_then(Value::as_bool) == Some(true) {
            // A frame of no size (the Vacancy's) keeps the picture and draws nothing of it. Said in the window's words, which name no shape number.
            Some(HELD.to_owned())
        } else {
            answer.get("note").and_then(Value::as_str).map(|n| {
                let mut chars = n.chars();
                chars.next().map_or_else(String::new, |first| first.to_uppercase().collect::<String>() + chars.as_str() + ".")
            })
        };
        Ok(answer)
    }
}

fn refused(cmd: &str, msg: &str) -> EngineError {
    EngineError::BadParams { cmd: cmd.to_owned(), msg: msg.to_owned() }
}
