//! Page Setup from the window: the Design tab's Page Setup group for the page on view, and the Page Setup dialog.
//!
//! The group's Orientation, Size and Auto Size send `page.orientation`, `page.size` and `page.auto_size`, and are marked from `page.setup`,
//! read once for each revision of the drawing ([`DiacraftApp::refresh_page_view`]). The dialog has the documented tabs and works
//! on a draft: OK sends what changed as one command or one `command.batch`, one undo step; Apply (`apply.rs`) sends the same and
//! stays open; Cancel and Escape send nothing. For a page not made yet (Background Page...; a page tab's Insert) OK makes
//! the page in that same step. The tabs follow the dialog's specification. On the Page
//! Size tab a custom size, the orientation buttons and a family have rules of their own, and
//! Size to fit turns Auto Size off. The tabs' parts are in `size_option.rs`, `size_choice.rs`, `scale_option.rs`, `properties.rs`,
//! `routing.rs`, `alt_text.rs` and `preview.rs`. The rules are in `docs/commands/page.md`: "The Page Setup dialog and the Design tab", and "Pages from the window".

mod alt_text;
mod apply;
mod dialog;
mod dialog_phases;
mod dialog_tab;
mod draft;
mod new_page;
mod page_dialogs;
mod preview;
mod properties;
mod routing;
mod routing_preview;
mod routing_spacing;
mod scale_option;
mod size_choice;
mod size_option;

pub use dialog::Dialog;
pub use new_page::NewPage;

use diacraft_engine::draw::paper::{Orientation, SCALES, SIZES, ScalePreset, SizePreset, listed_papers, scale_family};
use diacraft_engine::draw::{PageSetup, length_unit, read_setup};
use diacraft_engine::lengths::{measure_unit, short_name};
use diacraft_engine::stencil::Units;
use diacraft_engine::{Result, shown};
use diacraft_render::print::PrintSetup;
use diacraft_units::Unit;
pub(crate) use dialog_tab::DialogTab;
use egui::{Context, Id, Key, Modifiers, RichText, Ui};
use serde_json::{Value, json};

use crate::app::DiacraftApp;
use crate::commands::bad;
use crate::help::ScreenTips as _;
use crate::panes::measure::{length_text, parse_length};
use crate::window::theme::{self, Tokens, size};
use dialog_phases::{Pressed, page_setup_buttons, page_setup_content, page_setup_error, page_setup_header, page_setup_keys};
use draft::{Draft, size_text, typed_size};
use properties::{properties_background, properties_measure_units, properties_name, properties_new_page, properties_type};

use scale_option::ScaleOption;
use size_option::SizeOption;

/// The window command whose parameter failures these are.
const PAGE_SETUP_ID: &str = "window.pageSetup";

/// The units a custom drawing scale is given in (the engine's `length_unit`), as the dialog's lists spell them.
const UNITS: [&str; 8] = ["in", "ft", "yd", "mi", "mm", "cm", "m", "km"];

/// The most characters a typed number takes in the dialog.
const FIELD_CHARS: usize = 64;

/// The most characters a page's name takes in the dialog: a page name has at most 31 characters (the engine refuses a longer one).
const NAME_CHARS: usize = diacraft_engine::doc::MAX_PAGE_NAME_CHARS;

/// The tallest the Measurement units list opens, in points: room for its twenty rows, so none is behind a scroll.
const UNITS_LIST_HEIGHT: f32 = 520.0;

/// The most background pages the Background box lists.
const MAX_BACKGROUNDS_LISTED: usize = 500;

/// The scale of no family: `No scale (1:1)`, a choice of its own on the Drawing Scale tab.
const NO_SCALE: &str = "none";

/// How far the family box and the scale box sit in from the left, under their choice; how wide they are; the most a list of them shows before it
/// scrolls.
const SCALE_INDENT: f32 = 22.0;
const SCALE_BOX_W: f32 = 220.0;
const SCALE_LIST_H: f32 = 240.0;

/// How wide a Page size (in measurement units) box is: room for `3 ft. 6.25 in.` and `10500 mm`.
const REAL_BOX_W: f32 = 96.0;

// ------------------------------------------------------------------------------------------------------------------ Auto Size

/// The commands that put shapes on a page or move them, and so can make the page grow when it has Auto Size on (`docs/commands/page.md`,
/// "Auto Size").
const GROWS: [&str; 11] = [
    "shape.drop",
    "shape.move",
    "shape.align",
    "shape.resize",
    "shape.rotate",
    "shape.flip",
    "edit.paste",
    "shape.duplicate",
    "text.box",
    "shape.array",
    "shape.move_by",
];

/// The most shapes whose places are remembered to find out how far a growth carried the drawing.
const MAX_REFERENCES: usize = 16;

/// What a dialog for a page not made yet holds besides the draft.
#[derive(Clone, Debug)]
struct Fresh {
    /// The kind of page asked for: it decides the name the dialog offers when it opens (`Background-N` or `Page-N`) and which Type the draft starts with. The name is
    /// not changed when the Type is switched.
    asked: NewPage,
    /// A page tab's **Insert**: OK makes the page in a step called "Insert Page", right after the tab's page when both are not background pages.
    tab_insert: bool,
}

/// The Reorder Pages dialog while it is open.
pub struct Reorder {
    /// The page chosen in the list.
    pub(crate) selected: Option<u32>,
    /// Rename the pages with a default name for the places they take (`page.move`'s `renumber`).
    pub(crate) renumber: bool,
    error: Option<String>,
}

/// What the window remembers for page setup.
#[derive(Default)]
pub(crate) struct PageSetupState {
    /// `page.setup` of the page on view, for the revision and the page it was read for. `None` inside: the page has no setup to read.
    view: Option<((u64, u32), Option<PageSetup>)>,
    pub(crate) dialog: Option<Dialog>,
    pub(crate) reorder: Option<Reorder>,
}

/// What a command that may grow the page needs to remember: the page's size and where a few shapes it does not touch were.
pub(crate) struct Watch {
    page: u32,
    size: (f64, f64),
    references: Vec<(u32, (f64, f64))>,
}

impl DiacraftApp {
    /// Reads `page.setup` of the page on view if the drawing or the page has changed since it was read. Called before the ribbon is drawn.
    pub(crate) fn refresh_page_view(&mut self) {
        let Some(page) = self.current_page() else {
            self.ui.page_setup.view = None;
            return;
        };
        let key = (self.session.revision(), page);
        if self.ui.page_setup.view.as_ref().is_some_and(|(known, _)| *known == key) {
            return;
        }
        let setup = self.session.document().and_then(|doc| read_setup(doc, page).ok());
        self.ui.page_setup.view = Some((key, setup));
    }

    /// What the page on view says of its setup, as the last frame read it.
    pub fn page_view(&self) -> Option<&PageSetup> {
        self.ui.page_setup.view.as_ref().and_then(|(_, setup)| setup.as_ref())
    }

    /// Whether the page on view has Auto Size on.
    pub(crate) fn auto_size_on(&self) -> bool {
        self.page_view().is_some_and(|s| s.auto_size)
    }

    /// Whether the row `mark` of a menu stands for the state the page on view is in.
    pub(crate) fn mark_is_current(&self, mark: crate::ribbon::spec::Mark) -> bool {
        use crate::ribbon::spec::Mark;
        match mark {
            Mark::None => false,
            Mark::Orientation(word) => self.page_view().is_some_and(|s| s.orientation.name() == word),
            Mark::ConnectorStyle(_) | Mark::NoTheme | Mark::Embellishment(_) => self.design_mark_is_current(mark),
            // The case the letters of the selection show, and the bullet of its paragraphs: the row of the one they all have is marked.
            Mark::Case(word) => matches!(self.case_mix(), crate::features::format::Mix::One(case) if case.word() == word),
            Mark::Bullet(n) => matches!(self.bullet_mix(), crate::features::format::Mix::One(bullet) if bullet == n),
            // The setting the containers selected all have (`features/container.rs`).
            Mark::ContainerResize(_) | Mark::ContainerHeading(_) | Mark::ContainerMargin(_) => self.container_mark_is_current(mark),
            // The orientation and the direction the structure of lanes has (`features/swimlane.rs`).
            Mark::SwimlaneOrientation(_) | Mark::SwimlaneDirection(_) => self.swimlane_mark_is_current(mark),
            // The layout the page holds and the arrangement of the position selected (`features/org.rs`).
            Mark::OrgLayout(_) | Mark::OrgArrangement(_) => self.org_mark_is_current(mark),
        }
    }

    /// Whether the Page Setup dialog is open, and on which tab.
    pub(crate) fn page_setup_tab(&self) -> Option<&'static str> {
        self.ui.page_setup.dialog.as_ref().map(|d| d.tab.name())
    }

    /// Whether the Reorder Pages dialog is open.
    pub(crate) fn reorder_pages_open(&self) -> bool {
        self.ui.page_setup.reorder.is_some()
    }

    /// Opens the Page Setup dialog on `tab`, for page `page` or the page on view. A dialog that is open changes tab (and keeps what was typed).
    pub(crate) fn open_page_setup(&mut self, tab: DialogTab, page: Option<u32>) -> Result<()> {
        if let Some(dialog) = self.ui.page_setup.dialog.as_mut()
            && dialog.fresh.is_none()
            && page.is_none_or(|p| p == dialog.page)
        {
            dialog.tab = tab;
            return Ok(());
        }
        let page = match page {
            Some(page) => page,
            None => self.current_page().ok_or_else(|| bad(PAGE_SETUP_ID, "no document open"))?,
        };
        let dialog = self.page_setup_for(tab, page, None)?;
        self.ui.page_setup.dialog = Some(dialog);
        Ok(())
    }

    /// A page tab's **Insert**: the Page Setup dialog on Page Properties for a page like the one of tab `like`, not made yet. OK makes it, in one
    /// step called "Insert Page"; Cancel makes none. Any Page Setup dialog that is open is replaced.
    pub(crate) fn open_insert_page_setup(&mut self, like: u32) -> Result<()> {
        let mut dialog = self.page_setup_for(DialogTab::PageProperties, like, Some(NewPage::Foreground))?;
        if let Some(fresh) = dialog.fresh.as_mut() {
            fresh.tab_insert = true;
        }
        self.ui.page_setup.dialog = Some(dialog);
        Ok(())
    }

    /// Opens the Page Setup dialog on `tab` for a page **not made yet**, of the kind `kind`, that takes the setup of page `like` or of the page on view
    /// nothing is made until OK. A dialog open for a new page of that kind changes tab (and keeps what was typed); any other is replaced.
    pub(crate) fn open_new_page_setup(&mut self, tab: DialogTab, like: Option<u32>, kind: NewPage) -> Result<()> {
        if let Some(dialog) = self.ui.page_setup.dialog.as_mut()
            && dialog.fresh.as_ref().is_some_and(|fresh| fresh.asked == kind)
            && like.is_none_or(|p| p == dialog.page)
        {
            dialog.tab = tab;
            return Ok(());
        }
        let like = match like {
            Some(page) => page,
            None => self.current_page().ok_or_else(|| bad(PAGE_SETUP_ID, "no document open"))?,
        };
        let dialog = self.page_setup_for(tab, like, Some(kind))?;
        self.ui.page_setup.dialog = Some(dialog);
        Ok(())
    }

    /// The dialog on `tab` for page `page`, or, with `new`, for a page not made yet that takes the setup of page `page`.
    fn page_setup_for(&mut self, tab: DialogTab, page: u32, new: Option<NewPage>) -> Result<Dialog> {
        let doc = self.session.document().ok_or_else(|| bad(PAGE_SETUP_ID, "no document open"))?;
        let base = read_setup(doc, page).map_err(|p| bad(PAGE_SETUP_ID, p.message))?;
        let routing = routing::Routing::read(&mut self.session, page, &base.scale.paper_unit);
        let doc = self.session.document().ok_or_else(|| bad(PAGE_SETUP_ID, "no document open"))?;
        let print = PrintSetup::of(doc, page);
        // Whether the page is measured in a metric unit, as a drop sizes a master for it: the family box opens on Metric there.
        let mut draft = Draft::of(&base, Units::of_page(doc, page) == Units::Metric);
        let alt = alt_text::Alt::read(doc, page);
        // A page not made yet starts as the kind asked for, with the name the dialog gives that kind and no background of its own. The name
        // stays what the dialog offered here, whatever the Type is switched to.
        let fresh = new.map(|asked| Fresh { asked, tab_insert: false });
        if let Some(fresh) = &fresh {
            draft.background = fresh.asked == NewPage::Background;
            draft.name = match fresh.asked {
                NewPage::Background => background_name(doc),
                NewPage::Foreground => next_page_id(doc).map_or_else(|| "Page".to_owned(), |id| doc.default_page_name(id)),
            };
            // A foreground page starts with the background page of the foreground page it is made like, as `page.add` gives it one.
            draft.back_page = base.back_page.filter(|_| fresh.asked == NewPage::Foreground && !base.background);
        }
        // The pages the Background box lists: the background pages, but the page itself and those that would make a loop (a background that has this page for its own).
        // A page not made yet is none of them, and no page has it for a background.
        let listed = |p: &diacraft_engine::doc::Page| {
            p.background && (fresh.is_some() || (p.id != page && !doc.background_chain(p.id).iter().any(|farther| farther.id == page)))
        };
        let backgrounds: Vec<(u32, String)> =
            doc.pages.iter().filter(|p| listed(p)).take(MAX_BACKGROUNDS_LISTED).map(|p| (p.id, shown(&p.name, 40))).collect();
        // A new page leaves the drawing its pages that are not backgrounds, so it may be either.
        let can_be_background = fresh.is_some() || base.background || doc.pages.iter().any(|p| p.id != page && !p.background);
        // A page not made yet has no shapes; a page has something to fit to when one of its shapes is not a guide (the engine's rule, also leaves out the
        // shapes of hidden layers, and then answers in words that there is nothing to fit to).
        let can_fit =
            fresh.is_none() && doc.page(page).is_some_and(|p| p.shapes.iter().any(|s| !s.del && s.kind != diacraft_engine::doc::ShapeType::Guide));
        Ok(Dialog {
            tab,
            page,
            fresh,
            base,
            print,
            draft,
            backgrounds,
            can_be_background,
            error: None,
            scrolled_for: None,
            routing,
            alt,
            can_fit,
            fitted: None,
        })
    }

    /// What the window reports of the Page Setup dialog's draft while it is open (`null` otherwise): the page it works on (or takes the setup of), `new` (the kind of
    /// page it makes on OK, or `null` for a page that exists), the name, the Type, the background page chosen (`null` for None), the measurement units and, for a page
    /// not made yet, the quiet "Open page in new window" box (`false`).
    pub(crate) fn page_setup_draft_state(&self) -> Value {
        self.ui.page_setup.dialog.as_ref().map_or(Value::Null, |d| {
            json!({
                "page": d.page,
                "new": d.fresh.as_ref().map(|fresh| fresh.asked.word()),
                "name": d.draft.name,
                "type": if d.draft.background { "background" } else { "foreground" },
                "background": d.draft.back_page,
                "units": units_words(draft_units(d)),
                "newWindow": d.fresh.as_ref().map(|_| false),
            })
        })
    }

    /// Edit Alt Text for a page: the Title box of the dialog's Alt Text tab takes the keyboard.
    pub(crate) fn page_setup_focus_alt_title(&mut self) {
        if let Some(dialog) = self.ui.page_setup.dialog.as_mut() {
            dialog.alt.focus_title = true;
        }
    }

    /// Closes the Page Setup dialog without sending anything.
    pub(crate) fn close_page_setup(&mut self) {
        self.ui.page_setup.dialog = None;
    }

    /// Sends what the dialog changed (OK, which closes the dialog, or Apply, which keeps it open on the page as it now is: `close` is false). On a refusal the dialog stays open
    /// and says why.
    fn apply_page_setup(&mut self, close: bool) {
        let Some(dialog) = self.ui.page_setup.dialog.as_ref() else { return };
        // A page not made yet: the `ID` it will get is read now, from the drawing as it is when OK is pressed, and not when the dialog opened (a page added since would have it).
        let made = dialog.fresh.as_ref().map(|_| self.session.document().and_then(next_page_id));
        let now = made.as_ref().and_then(|_| self.session.document().and_then(|doc| read_setup(doc, dialog.page).ok()));
        let (page, commands) = match made {
            None => (dialog.page, dialog.commands()),
            Some(Some(id)) => (dialog.page, dialog.new_page_commands(id, now.as_ref())),
            Some(None) => (dialog.page, Err("The drawing has no page number left for a new page.".to_owned())),
        };
        let (label, insert) = (dialog.step_label(), dialog.is_tab_insert());
        let commands = match commands {
            Ok(commands) => commands,
            Err(words) => {
                if let Some(dialog) = self.ui.page_setup.dialog.as_mut() {
                    dialog.error = Some(words);
                }
                return;
            }
        };
        let refit = commands.iter().any(|(id, _)| matches!(*id, "page.size" | "page.orientation" | "page.fit_to_drawing"));
        // A routing command goes in the batch whatever else is sent, and so does a tab's Insert: the dialog's one undo step is labelled by `step_label`.
        let routing = commands.iter().any(|(id, _)| matches!(*id, "page.set_routing" | "connector.line_jumps"));
        let result = match commands.as_slice() {
            [] => Ok(vec![]),
            [(id, params)] if !routing && !insert => self.execute(id, params).map(|answer| vec![answer]),
            many => {
                let steps: Vec<Value> = many.iter().map(|(id, params)| json!({"command": id, "params": params})).collect();
                self.execute("command.batch", &json!({"commands": steps, "label": label}))
                    .map(|answer| answer.get("results").and_then(Value::as_array).cloned().unwrap_or_default())
            }
        };
        match result {
            Ok(answers) => {
                // The page `page.add` made is the first step's answer.
                let answer = answers.first().cloned().unwrap_or(Value::Null);
                if close {
                    self.ui.page_setup.dialog = None;
                } else {
                    self.reread_page_setup();
                }
                // A fit that found nothing to fit to (the shapes are on hidden layers) changed nothing of the size: the engine's words say why.
                if let Some(says) = answers.iter().find(|a| a["fitted"] == json!(false)).and_then(|a| a["says"].as_str()) {
                    self.set_notice(says);
                }
                if made.is_some() {
                    // The new page is shown, so that what is drawn next is drawn on it (as Background Page did when it made the page at once).
                    if let Some(id) = answer.get("id").cloned()
                        && let Err(e) = self.execute("page.select", &json!({ "id": id }))
                    {
                        self.set_notice(&e.to_string());
                    }
                } else if refit && self.ui.page == Some(page) {
                    self.fit_page_to_window();
                }
            }
            Err(e) => {
                if let Some(dialog) = self.ui.page_setup.dialog.as_mut() {
                    dialog.error = Some(e.to_string());
                }
            }
        }
    }

    /// Fits the page on view to the drawing area: after a size or an orientation chosen by hand, so that the whole page is in view.
    pub(crate) fn fit_page_to_window(&mut self) {
        self.fit(false);
    }

    /// The dialogs of page setup over the window: Page Setup and Reorder Pages.
    pub(crate) fn page_dialogs(&mut self, ctx: &Context, t: Tokens) {
        self.print_and_page_dialogs(ctx, t);
        self.data_and_pane_dialogs(ctx, t);
        self.theme_colour_dialogs(ctx, t);
        self.graphic_and_shape_dialogs(ctx, t);
        self.floating_find_dialog(ctx, t);
        self.proof_and_options_dialogs(ctx, t);
        self.insert_and_shape_dialogs(ctx, t);
        self.sheet_and_licence_windows(ctx, t);
    }

    /// The dialogs of the Insert tab over the window: Hyperlinks, ScreenTip, Field and Symbol (one function, so that `page_dialogs` stays within the lint's complexity).
    fn insert_dialogs(&mut self, ctx: &Context, t: Tokens) {
        if self.ui.insert.links.is_some() {
            self.links_dialog(ctx, t);
        }
        if self.ui.insert.screen_tip.is_some() {
            self.screen_tip_dialog(ctx, t);
        }
        if self.ui.insert.field.is_some() {
            self.field_dialog(ctx, t);
        }
        if self.ui.insert.symbol.is_some() {
            self.symbol_dialog(ctx, t);
        }
    }

    fn page_setup_dialog(&mut self, ctx: &Context, t: Tokens) {
        let screen = ctx.content_rect();
        let width = (screen.width() - 60.0).clamp(280.0, 580.0);
        let content_h = (screen.height() - 200.0).clamp(110.0, 380.0);
        // Enter is OK, but not while a box has the keyboard: there Enter ends the typing.
        let typing = ctx.text_edit_focused();
        let Some(mut dialog) = self.ui.page_setup.dialog.take() else { return };
        dialog.keep_size_unit();
        self.read_page_setup_fit(&mut dialog);
        // The Custom size boxes show the size the choice gives the page, now that the fitted page is read.
        dialog.follow_size();
        // While the Spacing dialog is open over this one it takes the keys, and so does a list that is open: Escape closes it, in the frame it is pressed, before the dialog could see
        // it, so whether one was open is asked first.
        let spacing_open = dialog.routing.as_ref().is_some_and(|r| r.dialog.is_some());
        let list_open = egui::Popup::is_any_open(ctx);
        let mut press = Pressed::default();
        let mut seen: Vec<(String, egui::Rect, bool)> = Vec::new();
        let modal = egui::Modal::new(Id::unique("page_setup_dialog")).backdrop_color(t.scrim).frame(Self::card_frame(&t)).show(ctx, |ui| {
            ui.set_width(width);
            page_setup_header(ui, &t, &mut dialog, &mut seen);
            page_setup_content(ui, &t, &mut dialog, &mut seen, width, content_h);
            page_setup_error(ui, &t, &dialog);
            page_setup_buttons(ui, &dialog, &mut seen, &mut press);
        });
        crate::dialogs::ask::keep_centred(ctx, modal.response.rect);
        self.note_page_setup_seen(seen);
        page_setup_keys(ctx, typing, list_open, spacing_open, &mut press);
        self.finish_page_setup(ctx, t, dialog, press);
    }

    /// What the window reports of the Layout and Routing tab's draft, its Spacing dialog and its preview while the Page Setup dialog is open; `null` otherwise.
    pub(crate) fn page_setup_routing_state(&self) -> Value {
        self.ui.page_setup.dialog.as_ref().and_then(|d| d.routing.as_ref()).map_or(Value::Null, routing::Routing::state_json)
    }

    /// What the window reports of the Drawing Scale tab's draft while the Page Setup dialog is open (`null` otherwise): the choice made, the family
    /// and the scale the two boxes show, and the custom scale's boxes as typed.
    pub(crate) fn page_setup_scale_state(&self) -> Value {
        self.ui.page_setup.dialog.as_ref().map_or(Value::Null, |dialog| {
            let d = &dialog.draft;
            json!({
                "choice": d.scale_option.word(),
                "family": scale_family(d.scale_family),
                "preset": d.scale_preset,
                "custom": {"paper": d.scale_paper, "paper_unit": d.scale_paper_unit, "drawing": d.scale_drawing, "drawing_unit": d.scale_drawing_unit},
                "pageSize": {"width": d.real_width, "height": d.real_height, "unit": draft_units(dialog).code()},
            })
        })
    }

    /// What the window reports of the Page Size tab's draft while the Page Setup dialog is open (`null` otherwise): the choice made, the family the
    /// family box shows and the size chosen, the custom size as typed, and the way the page is held.
    pub(crate) fn page_setup_size_state(&self) -> Value {
        self.ui.page_setup.dialog.as_ref().map_or(Value::Null, |dialog| {
            let d = &dialog.draft;
            json!({
                "choice": d.size_option.word(),
                "family": d.size_family,
                "preset": d.size_preset,
                "custom": {"width": d.width, "height": d.height},
                "unit": short_name(d.size_unit),
                "orientation": d.orientation.name(),
            })
        })
    }

    /// What the window reports of the Preview while the Page Setup dialog is open (`null` otherwise; `page_setup/preview.rs`).
    pub(crate) fn page_setup_preview_state(&self) -> Value {
        self.ui.page_setup.dialog.as_ref().map_or(Value::Null, preview::state_json)
    }
}

// ------------------------------------------------------------------------------------------------------------------ Reorder Pages

impl DiacraftApp {
    /// Opens the Reorder Pages dialog (`page.move`).
    pub(crate) fn open_reorder_pages(&mut self) {
        if self.ui.page_setup.reorder.is_none() {
            let selected = self.current_page();
            self.ui.page_setup.reorder = Some(Reorder { selected, renumber: false, error: None });
        }
    }

    /// The pages the tabs show in order, without the backgrounds: what `page.move` counts places in.
    fn foreground_pages(&self) -> Vec<(u32, String)> {
        self.session.document().map_or_else(Vec::new, |doc| doc.pages.iter().filter(|p| !p.background).map(|p| (p.id, shown(&p.name, 40))).collect())
    }

    fn reorder_dialog(&mut self, ctx: &Context, t: Tokens) {
        let screen = ctx.content_rect();
        let width = (screen.width() - 60.0).clamp(260.0, 380.0);
        let pages = self.foreground_pages();
        if pages.len() < 2 {
            // A page was deleted under the dialog (undo, the control channel): nothing is left to put in order.
            self.ui.page_setup.reorder = None;
            return;
        }
        let Some(mut state) = self.ui.page_setup.reorder.take() else { return };
        if !state.selected.is_some_and(|s| pages.iter().any(|(id, _)| *id == s)) {
            state.selected = pages.first().map(|(id, _)| *id);
        }
        let place = pages.iter().position(|(id, _)| Some(*id) == state.selected).unwrap_or(0);
        let mut seen: Vec<(String, egui::Rect, bool)> = Vec::new();
        let mut moves: Option<usize> = None;
        let mut close = false;
        let modal = egui::Modal::new(Id::unique("reorder_pages_dialog")).backdrop_color(t.scrim).frame(Self::card_frame(&t)).show(ctx, |ui| {
            ui.set_width(width);
            ui.label(RichText::new("Reorder Pages").font(theme::font(size::TAB + 1.0)).color(t.text));
            ui.add_space(6.0);
            heading(ui, &t, "Pages, in the order of the tabs");
            egui::ScrollArea::vertical().id_salt("reorder_list").min_scrolled_height(180.0).max_height(180.0).auto_shrink([false, false]).show(
                ui,
                |ui| {
                    for (id, name) in &pages {
                        let r = ui.selectable_label(state.selected == Some(*id), RichText::new(name).font(theme::font(size::LABEL)).color(t.text));
                        seen.push((format!("reorder.page.{id}"), r.rect, true));
                        if r.clicked() {
                            state.selected = Some(*id);
                        }
                    }
                },
            );
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                let up = ui.add_enabled(
                    place > 0,
                    egui::Button::new(RichText::new("Move Up").font(theme::font(size::LABEL))).min_size(egui::vec2(84.0, 26.0)),
                );
                seen.push(("reorder.up".to_owned(), up.rect, place > 0));
                if up.clicked() {
                    moves = Some(place.saturating_sub(1));
                }
                let can_down = place + 1 < pages.len();
                let down = ui.add_enabled(
                    can_down,
                    egui::Button::new(RichText::new("Move Down").font(theme::font(size::LABEL))).min_size(egui::vec2(84.0, 26.0)),
                );
                seen.push(("reorder.down".to_owned(), down.rect, can_down));
                if down.clicked() {
                    moves = Some(place + 1);
                }
            });
            let renumber = ui.checkbox(&mut state.renumber, RichText::new("Update page names").font(theme::font(size::LABEL)).color(t.text));
            seen.push(("reorder.renumber".to_owned(), renumber.rect, true));
            if let Some(error) = &state.error {
                ui.add(egui::Label::new(RichText::new(error).font(theme::font(size::LABEL)).color(t.notice_text)).wrap());
            }
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                crate::window::widgets::dialog_help(ui, "reorder_pages", None);
                let button = ui.add(egui::Button::new(RichText::new("Close").font(theme::font(size::LABEL))).min_size(egui::vec2(84.0, 26.0)));
                seen.push(("reorder.close".to_owned(), button.rect, true));
                if button.clicked() {
                    close = true;
                }
            });
        });
        crate::dialogs::ask::keep_centred(ctx, modal.response.rect);
        for (name, rect, enabled) in seen {
            self.note(name, rect, enabled);
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) || crate::window::widgets::take_default_enter(ctx) {
            close = true;
        }
        if let (Some(to), Some(id)) = (moves, state.selected) {
            state.error = self.execute("page.move", &json!({"id": id, "to": to, "renumber": state.renumber})).err().map(|e| e.to_string());
        }
        if !close {
            self.ui.page_setup.reorder = Some(state);
        }
    }
}

impl DiacraftApp {
    /// Before a command that may make the page grow. **Only a page that grows by itself (Auto Size) and is looked at by a view of its own**
    /// (not one that follows Fit, which shows the whole page whatever it grows to) needs it: `None` for any other command or page. Any of the drawing's views
    /// may be the one, and the shapes the measure is taken from are read from the drawing, so that no view's scene or selection is touched.
    pub(crate) fn watch_growth(&mut self, id: &str, params: &Value) -> Option<Watch> {
        if !GROWS.contains(&id) {
            return None;
        }
        let page = params.get("page").and_then(Value::as_u64).and_then(|n| u32::try_from(n).ok()).or(self.ui.page)?;
        if !self.ui.views.get(&page).is_some_and(|view| !view.fitted) && !self.ui.drawing_views.holds_view_of(page) {
            return None;
        }
        let setup = self.session.document().and_then(|doc| read_setup(doc, page).ok()).filter(|setup| setup.auto_size)?;
        let named: Vec<u64> = params
            .get("ids")
            .and_then(Value::as_array)
            .map(|list| list.iter().filter_map(Value::as_u64).collect())
            .or_else(|| params.get("id").and_then(Value::as_u64).map(|id| vec![id]))
            .unwrap_or_default();
        let references = self.measured_on(page, |scene| {
            scene
                .items
                .iter()
                .filter(|item| item.kind != crate::edit::scene::Kind::Connector && !named.contains(&u64::from(item.id)))
                .take(MAX_REFERENCES)
                .map(|item| (item.id, item.pin))
                .collect::<Vec<_>>()
        })?;
        Some(Watch { page, size: (setup.width, setup.height), references })
    }

    /// Runs `f` on the scene of `page` as the drawing is now. **The page in front has its scene made and kept in the view in front**, which the frame reads next. Any other page
    /// has one made for the measure alone and let go, so that the selection and the scene of the view in front are not touched: a command that adds shapes to a page that no
    /// view in front shows leaves what is selected where it was.
    fn measured_on<T>(&mut self, page: u32, f: impl FnOnce(&crate::edit::scene::Scene) -> T) -> Option<T> {
        if self.ui.page == Some(page) {
            return if self.ensure_scene(page) { self.ui.edit.scene().map(f) } else { None };
        }
        let scene = crate::edit::scene::Scene::build(self.session.document()?, page, self.session.revision())?;
        Some(f(&scene))
    }

    /// After the command: the drawing is read again (the scene and the picture follow the revision), and **when the page grew on its left or its
    /// bottom every view that has a view of the page follows the drawing**: the engine carried every shape, so a shape the command did not touch is the measure of how far, and the
    /// middle of each view moves by as much, so that nothing jumps on the screen in any of them. A page that grew right or up has carried nothing.
    pub(crate) fn settle_growth(&mut self, watch: Watch) {
        let Some(now) = self.session.document().and_then(|doc| read_setup(doc, watch.page).ok()) else { return };
        if (now.width - watch.size.0).abs() < 1e-9 && (now.height - watch.size.1).abs() < 1e-9 {
            return;
        }
        let carried = self
            .measured_on(watch.page, |scene| {
                watch.references.iter().find_map(|(id, was)| scene.get(*id).map(|item| (item.pin.0 - was.0, item.pin.1 - was.1)))
            })
            .flatten();
        if let Some((dx, dy)) = carried
            && dx.is_finite()
            && dy.is_finite()
        {
            if let Some(view) = self.ui.views.get_mut(&watch.page) {
                view.center = (view.center.0 + dx, view.center.1 + dy);
            }
            self.ui.drawing_views.carry_views_of(watch.page, (dx, dy));
        }
    }
}

/// The `ID` the next page added to `doc` gets: the document gives a page the `ID` after the highest (`Document::add_page`). No page has it, so a command
/// that names it in the batch that makes the page meets only that page; were the document to give another, the command would be refused, and the batch with it.
/// `None` when no `ID` is left.
fn next_page_id(doc: &diacraft_engine::doc::Document) -> Option<u32> {
    doc.pages.iter().map(|p| p.id).max().map_or(Some(1), |highest| highest.checked_add(1))
}

/// The name a new background page is given in the dialog: `Background-N` for the first N from 1 that no page is called by, its name or its universal name, without
/// regard to case. A page holds two names, so among twice as many numbers as there are pages, and one more, one is free.
fn background_name(doc: &diacraft_engine::doc::Document) -> String {
    let taken: std::collections::HashSet<String> = doc
        .pages
        .iter()
        .flat_map(|p| std::iter::once(&p.name).chain(p.name_u.as_ref()))
        .map(|name| diacraft_engine::doc::page_name_key(name))
        .collect();
    let tries = doc.pages.len().saturating_mul(2).saturating_add(1);
    (1..=tries)
        .map(|n| format!("Background-{n}"))
        .find(|name| doc.check_free_page_name(name, None).is_ok() && !taken.contains(&diacraft_engine::doc::page_name_key(name)))
        .unwrap_or_else(|| "Background".to_owned())
}

/// The families of the Page Size tab's family box: each group of the size table, in the order the table lists them (`paper.rs` files the
/// DiaCraft-only sizes in them: Executive and Statement in Standard, A6 in Metric (ISO), 36 x 48 in in ANSI Architectural, and B4 and B5 in JIS).
fn size_families() -> Vec<&'static str> {
    let mut groups: Vec<&'static str> = Vec::new();
    for preset in SIZES {
        if !groups.contains(&preset.group) {
            groups.push(preset.group);
        }
    }
    groups
}

/// A family's name in `ui.elements`: its words in lower case, joined by `_` (`Metric (ISO)` is `metric_iso`).
fn family_slug(group: &str) -> String {
    group.split(|c: char| !c.is_ascii_alphanumeric()).filter(|w| !w.is_empty()).map(str::to_ascii_lowercase).collect::<Vec<String>>().join("_")
}

/// The families of the family box: each `DrawingScaleType` of the scale table but that of no scale, in the order the table lists them.
fn scale_families() -> Vec<u8> {
    let mut kinds: Vec<u8> = Vec::new();
    for preset in SCALES {
        if preset.kind != 0 && !kinds.contains(&preset.kind) {
            kinds.push(preset.kind);
        }
    }
    kinds
}

/// The first scale of family `kind`: the one choosing the family puts in the scale box.
fn first_scale(kind: u8) -> Option<&'static ScalePreset> {
    SCALES.iter().find(|s| s.kind == kind)
}

/// A family's name in the family box: the engine's word with a capital on each word ("Civil Engineering").
fn family_words(kind: u8) -> String {
    scale_family(kind)
        .split(' ')
        .map(|word| {
            let mut chars = word.chars();
            chars.next().map_or_else(String::new, |first| first.to_uppercase().collect::<String>() + chars.as_str())
        })
        .collect::<Vec<String>>()
        .join(" ")
}

/// A number the way a text box shows it: whole numbers without a fraction, no more than six places.
pub(crate) fn number_text(n: f64) -> String {
    let rounded = (n * 1.0e6).round() / 1.0e6;
    if rounded.fract() == 0.0 { format!("{}", rounded as i64) } else { format!("{rounded}") }
}

/// The unit the Custom size boxes take and show for a page that measures in `measure`: the measurement unit when it is a unit of paper, inches,
/// millimetres, centimetres, points, picas, ciceros or didots, and otherwise inches for a unit of the US kind and millimetres for a metric one, since the boxes are lengths
/// on paper. Feet, yards and miles are the US kind, meters and kilometres the metric kind, and a unit that says nothing of paper (a unit of time) goes by `metric`, the
/// page as the dialog opened on it.
pub(crate) fn custom_unit(measure: Unit, metric: bool) -> Unit {
    match measure {
        Unit::Inch | Unit::InchFine | Unit::Millimetre | Unit::Centimetre | Unit::Point | Unit::Pica | Unit::Cicero | Unit::Didot => measure,
        Unit::Foot | Unit::Yard | Unit::Mile | Unit::MileFine | Unit::FeetInches => Unit::Inch,
        Unit::Metre | Unit::Kilometre => Unit::Millimetre,
        _ if metric => Unit::Millimetre,
        _ => Unit::Inch,
    }
}

/// The unit's spelling in the dialog's lists for an engine unit code (`IN`, `FT`...); inches when the code is no length the engine takes.
fn unit_spelling(code: &str) -> &'static str {
    spelling_of(length_unit(code).unwrap_or(Unit::Inch))
}

/// The spelling of `unit` in the dialog's lists; inches for a unit they do not hold.
fn spelling_of(unit: Unit) -> &'static str {
    UNITS.iter().copied().find(|u| u.eq_ignore_ascii_case(unit.code())).unwrap_or("in")
}

/// The words the Measurement units list shows for `unit`: its entry's, or the unit's code for one that is not in the list (a page read from a file may hold another).
fn units_words(unit: Unit) -> &'static str {
    measure_unit(unit).map_or_else(|| unit.code(), |m| m.name)
}

/// The units the page's measurements show in, as the draft has them: those chosen in the list, else the ones the page will have after OK,
/// which are the drawing scale's when the draft changes the scale ([`Dialog::scale_unit`]) and the page's own otherwise.
fn draft_units(dialog: &Dialog) -> Unit {
    dialog.draft.units.unwrap_or_else(|| dialog.scale_unit())
}

/// A length stored in inches, as it shows in the unit `spelling`.
fn in_unit(inches: f64, spelling: &str) -> f64 {
    length_unit(spelling).unwrap_or(Unit::Inch).from_internal(inches)
}

/// The row of tabs.
fn tab_strip(ui: &mut Ui, t: &Tokens, dialog: &mut Dialog, seen: &mut Vec<(String, egui::Rect, bool)>) {
    ui.horizontal_wrapped(|ui| {
        for tab in DialogTab::ALL {
            let selected = dialog.tab == tab;
            let button = ui.add(egui::Button::selectable(selected, RichText::new(tab.name()).font(theme::font(size::LABEL)).color(t.text)));
            seen.push((format!("pagesetup.tab.{}", tab.name()), button.rect, true));
            if button.clicked() {
                dialog.tab = tab;
            }
        }
    });
}

fn heading(ui: &mut Ui, t: &Tokens, words: &str) {
    let response = ui.label(RichText::new(words).font(theme::font(size::LABEL)).color(t.text_dim));
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, words));
}

/// What a list box tells a screen reader: its name and the choice it shows.
fn combo_info(enabled: bool, name: &str, choice: &str) -> egui::WidgetInfo {
    egui::WidgetInfo { current_text_value: Some(choice.to_owned()), ..egui::WidgetInfo::labeled(egui::Role::ComboBox, enabled, name) }
}

fn label(ui: &mut Ui, t: &Tokens, words: impl Into<String>) {
    ui.label(RichText::new(words.into()).font(theme::font(size::LABEL)).color(t.text));
}

/// A small box for a typed number.
fn field(ui: &mut Ui, text: &mut String, id: &str, enabled: bool, seen: &mut Vec<(String, egui::Rect, bool)>) -> egui::Response {
    field_of_width(ui, text, id, enabled, 64.0, seen)
}

/// A box for a typed number or length, `width` points wide.
fn field_of_width(ui: &mut Ui, text: &mut String, id: &str, enabled: bool, width: f32, seen: &mut Vec<(String, egui::Rect, bool)>) -> egui::Response {
    let response =
        ui.add_enabled(enabled, egui::TextEdit::singleline(text).desired_width(width).char_limit(FIELD_CHARS).font(theme::font(size::LABEL)));
    response.widget_info(|| {
        let mut info = egui::WidgetInfo::labeled(egui::Role::TextInput, enabled, id);
        info.current_text_value = Some(text.clone());
        info
    });
    seen.push((id.to_owned(), response.rect, enabled));
    response
}

/// The two radio buttons of a way the page or the paper is held, greyed unless `enabled`.
fn orientation_choice(
    ui: &mut Ui,
    t: &Tokens,
    way: &mut Orientation,
    prefix: &str,
    enabled: bool,
    seen: &mut Vec<(String, egui::Rect, bool)>,
) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        for (choice, words) in [(Orientation::Portrait, "Portrait"), (Orientation::Landscape, "Landscape")] {
            let colour = if enabled { t.text } else { t.text_disabled };
            let r =
                ui.add_enabled(enabled, egui::RadioButton::new(*way == choice, RichText::new(words).font(theme::font(size::LABEL)).color(colour)));
            seen.push((format!("{prefix}.{}", choice.name()), r.rect, enabled));
            if r.clicked() && *way != choice {
                *way = choice;
                changed = true;
            }
        }
    });
    changed
}

/// A size on paper as the reference's lists write it: inches, or millimetres for a metric group, with the unit on each length.
fn size_words(width: f64, height: f64, metric: bool) -> String {
    if metric {
        format!("{} mm x {} mm", number_text((width * 25.4).round()), number_text((height * 25.4).round()))
    } else {
        format!("{} in x {} in", number_text(width), number_text(height))
    }
}

/// A list row that fills the list's width and keeps its text at the left: the row of the choice made is marked.
fn list_row(ui: &mut Ui, t: &Tokens, selected: bool, words: &str) -> egui::Response {
    let row = egui::Button::selectable(selected, RichText::new(words).font(theme::font(size::LABEL)).color(t.text))
        .min_size(egui::vec2(ui.available_width(), 22.0));
    ui.add(row)
}

/// A box that shows a number the page's cells hold and takes none: the engine has no command that writes it.
fn quiet_box(ui: &mut Ui, text: &str, words: &str) -> egui::Response {
    let mut shown = text.to_owned();
    let response = ui.add(egui::TextEdit::singleline(&mut shown).desired_width(44.0).font(theme::font(size::LABEL)));
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, false, words));
    response
}

/// The Print Setup tab: the printer paper and the way it is held. Print zoom (`ScaleX`, `OnPage`, `PagesX`, `PagesY`), the four margins, centring and
/// the grid are drawn quiet with the values the page's cells hold, as no engine command writes them and printing only reads them.
fn print_tab(ui: &mut Ui, t: &Tokens, dialog: &mut Dialog, list_h: f32, seen: &mut Vec<(String, egui::Rect, bool)>) {
    heading(ui, t, "Printer paper");
    let scroll_now = dialog.scrolled_for != Some(DialogTab::PrintSetup);
    let current = dialog.draft.paper.or(if dialog.base.paper.assumed { None } else { dialog.base.paper.kind });
    let list_h = (list_h * 0.8).max(60.0);
    let list =
        egui::ScrollArea::vertical().id_salt("page_setup_papers").min_scrolled_height(list_h).max_height(list_h).auto_shrink([false, false]).show(
            ui,
            |ui| {
                ui.with_layout(egui::Layout::top_down_justified(egui::Align::LEFT), |ui| {
                    for paper in listed_papers() {
                        let selected = current == Some(paper.kind);
                        let metric = paper.name.starts_with('A') || paper.name.contains("JIS");
                        let words = format!("{}   {}", paper.name, size_words(paper.width, paper.height, metric));
                        let r = list_row(ui, t, selected, &words);
                        seen.push((format!("pagesetup.paper.{}", paper.kind), r.rect, true));
                        if selected && scroll_now {
                            r.scroll_to_me(Some(egui::Align::Center));
                        }
                        if r.clicked() {
                            dialog.draft.paper = Some(paper.kind);
                        }
                    }
                });
            },
        );
    seen.push(("pagesetup.paper.list".to_owned(), list.inner_rect, true));
    if dialog.base.paper.assumed && dialog.draft.paper.is_none() {
        ui.label(RichText::new("This page names no paper, so Letter is assumed.").font(theme::font(size::LABEL)).color(t.text_dim));
    }
    dialog.scrolled_for = Some(DialogTab::PrintSetup);
    ui.add_space(2.0);
    ui.horizontal(|ui| {
        label(ui, t, "Paper is held");
        orientation_choice(ui, t, &mut dialog.draft.paper_way, "pagesetup.paper_orientation", true, seen);
    });
    ui.add_space(4.0);
    // What the page's cells say about printing, drawn quiet: the engine has no command that writes them yet.
    heading(ui, t, "Print zoom, margins and centring: the page's own cells, which no command changes yet");
    let print = dialog.print;
    ui.add_enabled_ui(false, |ui| {
        ui.horizontal_wrapped(|ui| {
            let r = ui.radio(print.is_some_and(|p| !p.fit), "Adjust to");
            seen.push(("pagesetup.print.zoom".to_owned(), r.rect, false));
            quiet_box(ui, &number_text(print.map_or(100.0, |p| p.scale_x * 100.0)), "Print zoom in percent");
            ui.label("% of normal size");
        });
        ui.horizontal_wrapped(|ui| {
            let r = ui.radio(print.is_some_and(|p| p.fit), "Fit to");
            seen.push(("pagesetup.print.fit".to_owned(), r.rect, false));
            quiet_box(ui, &print.map_or(1, |p| p.pages_x).to_string(), "Sheets across");
            ui.label("sheets across by");
            quiet_box(ui, &print.map_or(1, |p| p.pages_y).to_string(), "Sheets down");
            ui.label("down");
        });
        let (left, right, top, bottom) = print.map_or((0.25, 0.25, 0.25, 0.25), |p| (p.left, p.right, p.top, p.bottom));
        let margins = ui.horizontal_wrapped(|ui| {
            ui.label("Margins in inches: left");
            quiet_box(ui, &number_text(left), "Left margin");
            ui.label("right");
            quiet_box(ui, &number_text(right), "Right margin");
            ui.label("top");
            quiet_box(ui, &number_text(top), "Top margin");
            ui.label("bottom");
            quiet_box(ui, &number_text(bottom), "Bottom margin");
        });
        seen.push(("pagesetup.print.margins".to_owned(), margins.response.rect, false));
        ui.horizontal_wrapped(|ui| {
            for (name, words, on) in [
                ("centre_x", "Center horizontally", print.is_some_and(|p| p.centre_x)),
                ("centre_y", "Center vertically", print.is_some_and(|p| p.centre_y)),
                ("grid", "Print grid lines", print.is_some_and(|p| p.print_grid)),
            ] {
                let mut on = on;
                let r = ui.checkbox(&mut on, words);
                seen.push((format!("pagesetup.print.{name}"), r.rect, false));
            }
        });
    });
}

/// The Page Size tab: Let DiaCraft expand the page as needed, Pre-defined size with a family
/// box over a size box of that family's sizes (two boxes, as the Drawing Scale tab has, so that the tab fits the dialog), Custom size with its two boxes, Same as printer paper size and Size to fit drawing contents
/// (quiet on a page with no shape to fit to), one under the other; then the page's orientation. The two boxes of Custom size show the size the choice gives the page, greyed
/// until Custom size is chosen, and the orientation buttons are live under a listed size and a custom size only.
fn size_tab(ui: &mut Ui, t: &Tokens, dialog: &mut Dialog, seen: &mut Vec<(String, egui::Rect, bool)>) {
    let can_fit = dialog.can_fit;
    let shown_way = dialog.followed_orientation();
    let d = &mut dialog.draft;
    size_choice(ui, t, d, SizeOption::Auto, ("Let DiaCraft expand the page as needed", "pagesetup.size.auto"), seen);
    size_choice(ui, t, d, SizeOption::Predefined, ("Pre-defined size", "pagesetup.size.predefined"), seen);
    let predefined = d.size_option == SizeOption::Predefined;
    ui.horizontal(|ui| {
        ui.add_space(SCALE_INDENT);
        ui.vertical(|ui| {
            size_family_box(ui, d, predefined, seen);
            ui.add_space(2.0);
            size_box(ui, d, predefined, seen);
        });
    });
    ui.add_space(4.0);
    size_choice(ui, t, d, SizeOption::Custom, ("Custom size", "pagesetup.size.custom"), seen);
    let custom = d.size_option == SizeOption::Custom;
    ui.horizontal(|ui| {
        ui.add_space(SCALE_INDENT);
        ui.horizontal_wrapped(|ui| {
            label(ui, t, "Width");
            let width = field_of_width(ui, &mut d.width, "pagesetup.size.width", custom, REAL_BOX_W, seen).changed();
            label(ui, t, "Height");
            let height = field_of_width(ui, &mut d.height, "pagesetup.size.height", custom, REAL_BOX_W, seen).changed();
            if width || height {
                d.follow_typed_orientation();
            }
        });
    });
    ui.add_space(4.0);
    size_choice(ui, t, d, SizeOption::Paper, ("Same as printer paper size", "pagesetup.size.same_as_paper"), seen);
    if can_fit {
        size_choice(ui, t, d, SizeOption::Fit, ("Size to fit drawing contents", "pagesetup.size.fit"), seen);
    } else {
        quiet_choice(
            ui,
            t,
            d.size_option == SizeOption::Fit,
            ("Size to fit drawing contents", "pagesetup.size.fit"),
            "The page has no shapes to fit it to.",
            seen,
        );
    }
    ui.add_space(6.0);
    heading(ui, t, "Page orientation");
    let live = matches!(dialog.draft.size_option, SizeOption::Predefined | SizeOption::Custom);
    let mut way = if live { dialog.draft.orientation } else { shown_way };
    if orientation_choice(ui, t, &mut way, "pagesetup.orientation", live, seen) && live {
        dialog.draft.orientation = way;
        // The page turns with the sizes typed: the width and the height change places.
        std::mem::swap(&mut dialog.draft.width, &mut dialog.draft.height);
        dialog.draft.exact = dialog.draft.exact.map(|(w, h)| (h, w));
        dialog.draft.orientation_chosen = true;
    }
}

/// One of the Page Size tab's choices: a radio button named `name` with `words`.
fn size_choice(ui: &mut Ui, t: &Tokens, d: &mut Draft, option: SizeOption, (words, name): (&str, &str), seen: &mut Vec<(String, egui::Rect, bool)>) {
    let r = ui.radio(d.size_option == option, RichText::new(words).font(theme::font(size::LABEL)).color(t.text));
    seen.push((name.to_owned(), r.rect, true));
    if r.clicked() {
        d.size_option = option;
    }
    ui.add_space(2.0);
}

/// A choice drawn quiet, with the words `why` on hover.
fn quiet_choice(ui: &mut Ui, t: &Tokens, chosen: bool, (words, name): (&str, &str), why: &str, seen: &mut Vec<(String, egui::Rect, bool)>) {
    let r = ui.add_enabled(false, egui::RadioButton::new(chosen, RichText::new(words).font(theme::font(size::LABEL)).color(t.text_disabled)));
    seen.push((name.to_owned(), r.rect, false));
    r.disabled_screen_tip(why);
    ui.add_space(2.0);
}

/// The Page Size tab's family box: the groups of the size table, in its order. Choosing a family fills the size box with the smallest size the family lists.
fn size_family_box(ui: &mut Ui, d: &mut Draft, enabled: bool, seen: &mut Vec<(String, egui::Rect, bool)>) {
    let shown = d.size_family;
    let combo = ui.add_enabled_ui(enabled, |ui| {
        egui::ComboBox::from_id_salt("pagesetup.size.family")
            .width(SCALE_BOX_W)
            .height(SCALE_LIST_H)
            .selected_text(RichText::new(shown).font(theme::font(size::LABEL)))
            .show_ui(ui, |ui| {
                for group in size_families() {
                    let item = ui.selectable_label(shown == group, RichText::new(group).font(theme::font(size::LABEL)));
                    seen.push((format!("pagesetup.size.family.{}", family_slug(group)), item.rect, true));
                    if item.clicked() {
                        d.choose_family(group);
                    }
                }
            })
    });
    let response = combo.inner.response;
    response.widget_info(|| {
        let mut info = egui::WidgetInfo::labeled(egui::Role::ComboBox, enabled, "Page size family");
        info.current_text_value = Some(shown.to_owned());
        info
    });
    seen.push(("pagesetup.size.family".to_owned(), response.rect, enabled));
}

/// A named size as the size box writes it (the name, a colon and two spaces, then the size with a unit on each length; an architectural size
/// alone), width first while the page is upright and height first while it is on its side.
fn size_entry(preset: &SizePreset, landscape: bool) -> String {
    let metric = preset.group == "Metric (ISO)" || preset.group == "JIS";
    let (width, height) = if landscape { (preset.height, preset.width) } else { (preset.width, preset.height) };
    if preset.group == "ANSI Architectural" {
        // An architectural entry is its size alone: the family has no names in the reference's list.
        size_words(width, height, metric)
    } else {
        format!("{}:  {}", preset.name, size_words(width, height, metric))
    }
}

/// The Page Size tab's size box: the sizes of the family the family box shows, in the table's order. Choosing one sets the draft's size. While the
/// draft's size is of another family the box shows no size. Its rows are `pagesetup.size.<id>` while it is open. Greyed unless Pre-defined size is
/// chosen.
fn size_box(ui: &mut Ui, d: &mut Draft, enabled: bool, seen: &mut Vec<(String, egui::Rect, bool)>) {
    let (landscape, family, before) = (d.orientation == Orientation::Landscape, d.size_family, d.size_preset);
    let shown = SIZES.iter().find(|s| s.id == before && s.group == family).map_or_else(String::new, |s| size_entry(s, landscape));
    let combo = ui.add_enabled_ui(enabled, |ui| {
        egui::ComboBox::from_id_salt("pagesetup.size.preset")
            .width(SCALE_BOX_W)
            .height(SCALE_LIST_H)
            .selected_text(RichText::new(shown.as_str()).font(theme::font(size::LABEL)))
            .show_ui(ui, |ui| {
                for preset in SIZES.iter().filter(|s| s.group == family) {
                    let item = ui.selectable_label(before == preset.id, RichText::new(size_entry(preset, landscape)).font(theme::font(size::LABEL)));
                    seen.push((format!("pagesetup.size.{}", preset.id), item.rect, true));
                    if item.clicked() {
                        d.size_preset = preset.id;
                    }
                }
            })
    });
    let response = combo.inner.response;
    response.widget_info(|| {
        let mut info = egui::WidgetInfo::labeled(egui::Role::ComboBox, enabled, "Pre-defined page size");
        info.current_text_value = Some(shown.clone());
        info
    });
    seen.push(("pagesetup.size.preset".to_owned(), response.rect, enabled));
}

/// The Drawing Scale tab: No scale (1:1), Pre-defined scale with a family box over a scale
/// box, Custom scale with its two lengths and their units, one under the other. The boxes of a choice that is not made are greyed.
fn scale_tab(ui: &mut Ui, t: &Tokens, dialog: &mut Dialog, seen: &mut Vec<(String, egui::Rect, bool)>) {
    let d = &mut dialog.draft;
    let none_words = SCALES.iter().find(|s| s.id == NO_SCALE).map_or("No scale (1:1)", |s| s.name);
    for (option, words, name) in
        [(ScaleOption::None, none_words, "pagesetup.scale.none"), (ScaleOption::Predefined, "Pre-defined scale", "pagesetup.scale.predefined")]
    {
        let r = ui.radio(d.scale_option == option, RichText::new(words).font(theme::font(size::LABEL)).color(t.text));
        seen.push((name.to_owned(), r.rect, true));
        if r.clicked() {
            d.scale_option = option;
        }
        ui.add_space(2.0);
    }
    let predefined = d.scale_option == ScaleOption::Predefined;
    ui.horizontal(|ui| {
        ui.add_space(SCALE_INDENT);
        ui.vertical(|ui| {
            family_box(ui, d, predefined, seen);
            ui.add_space(2.0);
            scale_box(ui, d, predefined, seen);
        });
    });
    ui.add_space(4.0);
    let r = ui.radio(d.scale_option == ScaleOption::Custom, RichText::new("Custom scale").font(theme::font(size::LABEL)).color(t.text));
    seen.push(("pagesetup.scale.custom".to_owned(), r.rect, true));
    if r.clicked() {
        d.scale_option = ScaleOption::Custom;
    }
    d.show_preset_in_custom();
    let custom = d.scale_option == ScaleOption::Custom;
    let words = if custom { t.text } else { t.text_disabled };
    // (A row that wraps in a narrow window keeps its second line under the first, indented.)
    ui.horizontal(|ui| {
        ui.add_space(SCALE_INDENT);
        ui.horizontal_wrapped(|ui| {
            field(ui, &mut d.scale_paper, "pagesetup.scale.paper", custom, seen);
            unit_choice(ui, &mut d.scale_paper_unit, "pagesetup.scale.paper_unit", custom, seen);
            ui.label(RichText::new("on paper =").font(theme::font(size::LABEL)).color(words));
            field(ui, &mut d.scale_drawing, "pagesetup.scale.drawing", custom, seen);
            unit_choice(ui, &mut d.scale_drawing_unit, "pagesetup.scale.drawing_unit", custom, seen);
            ui.label(RichText::new("in the drawing").font(theme::font(size::LABEL)).color(words));
        });
    });
    ui.add_space(8.0);
    real_size_group(ui, t, dialog, seen);
    ui.add_space(6.0);
    ui.add(
        egui::Label::new(
            RichText::new("A new scale keeps the page's size on paper. The shapes stay as they are.")
                .font(theme::font(size::LABEL))
                .color(t.text_dim),
        )
        .wrap(),
    );
}

/// The Drawing Scale tab's **Page size (in measurement units)** group: the page's size in the
/// drawing, a width box and a height box in the units the page will measure in after OK. Typing a length makes the page that length at the draft's scale
/// on paper, a custom size (144 ft by 96 ft at 1/4" = 1' 0" is a page of 36 by 24 inches); a scale or a size chosen on the other tabs shows here at
/// once. A box keeps what is typed while it has the keyboard, and shows the page's size again once it is left, so a length it cannot read goes back (ours).
fn real_size_group(ui: &mut Ui, t: &Tokens, dialog: &mut Dialog, seen: &mut Vec<(String, egui::Rect, bool)>) {
    let outcome = preview::Outcome::of(dialog);
    let k = preview::units_per_inch(dialog);
    let unit = draft_units(dialog);
    let custom = dialog.custom_unit();
    heading(ui, t, "Page size (in measurement units)");
    let d = &mut dialog.draft;
    // The page's size in the drawing is the page's own under No scale (1:1): the boxes are for a scale that is chosen.
    let live = d.scale_option != ScaleOption::None;
    ui.horizontal(|ui| {
        ui.add_space(SCALE_INDENT);
        ui.horizontal_wrapped(|ui| {
            for (axis, words, name, described) in [
                (0, "Width", "pagesetup.scale.page_width", "Page width in measurement units"),
                (1, "Height", "pagesetup.scale.page_height", "Page height in measurement units"),
            ] {
                label(ui, t, words);
                let id = Id::unique(name);
                let on_paper = if axis == 0 { outcome.page.0 } else { outcome.page.1 };
                let text = if axis == 0 { &mut d.real_width } else { &mut d.real_height };
                if !ui.memory(|m| m.has_focus(id)) {
                    *text = length_text(on_paper * k, unit);
                }
                let edit = egui::TextEdit::singleline(text).id(id).desired_width(REAL_BOX_W).char_limit(FIELD_CHARS).font(theme::font(size::LABEL));
                let r = ui.add_enabled(live, edit);
                let now = text.clone();
                r.widget_info(|| {
                    let mut info = egui::WidgetInfo::labeled(egui::Role::TextInput, live, described);
                    info.current_text_value = Some(now.clone());
                    info
                });
                seen.push((name.to_owned(), r.rect, live));
                let typed = parse_length(text, unit).ok().map(|inches| inches / k).filter(|n| n.is_finite() && *n > 0.0);
                if let Some(length) = typed.filter(|_| r.changed()) {
                    let size = if axis == 0 { (length, outcome.page.1) } else { (outcome.page.0, length) };
                    d.set_typed_size(size, custom);
                }
            }
        });
    });
}

/// The family box: the families of the scale table, in its order. Choosing another family puts its first scale in the scale box.
fn family_box(ui: &mut Ui, d: &mut Draft, enabled: bool, seen: &mut Vec<(String, egui::Rect, bool)>) {
    let shown = family_words(d.scale_family);
    let before = d.scale_family;
    let combo = ui.add_enabled_ui(enabled, |ui| {
        egui::ComboBox::from_id_salt("pagesetup.scale.family")
            .width(SCALE_BOX_W)
            .height(SCALE_LIST_H)
            .selected_text(RichText::new(shown.as_str()).font(theme::font(size::LABEL)))
            .show_ui(ui, |ui| {
                for kind in scale_families() {
                    let item = ui.selectable_label(before == kind, RichText::new(family_words(kind)).font(theme::font(size::LABEL)));
                    seen.push((format!("pagesetup.scale.family.{}", scale_family(kind)), item.rect, true));
                    if item.clicked() && kind != before {
                        d.scale_family = kind;
                        if let Some(first) = first_scale(kind) {
                            d.scale_preset = first.id;
                        }
                    }
                }
            })
    });
    let response = combo.inner.response;
    response.widget_info(|| {
        let mut info = egui::WidgetInfo::labeled(egui::Role::ComboBox, enabled, "Drawing scale family");
        info.current_text_value = Some(shown.clone());
        info
    });
    seen.push(("pagesetup.scale.family".to_owned(), response.rect, enabled));
}

/// The scale box: the scales of the family the family box shows, in the table's order. Its rows are `pagesetup.scale.<id>` while it is open.
fn scale_box(ui: &mut Ui, d: &mut Draft, enabled: bool, seen: &mut Vec<(String, egui::Rect, bool)>) {
    let shown = SCALES.iter().find(|s| s.id == d.scale_preset).map_or("", |s| s.name);
    let (kind, before) = (d.scale_family, d.scale_preset);
    let combo = ui.add_enabled_ui(enabled, |ui| {
        egui::ComboBox::from_id_salt("pagesetup.scale.preset")
            .width(SCALE_BOX_W)
            .height(SCALE_LIST_H)
            .selected_text(RichText::new(shown).font(theme::font(size::LABEL)))
            .show_ui(ui, |ui| {
                for preset in SCALES.iter().filter(|s| s.kind == kind) {
                    let item = ui.selectable_label(before == preset.id, RichText::new(preset.name).font(theme::font(size::LABEL)));
                    seen.push((format!("pagesetup.scale.{}", preset.id), item.rect, true));
                    if item.clicked() {
                        d.scale_preset = preset.id;
                    }
                }
            })
    });
    let response = combo.inner.response;
    response.widget_info(|| {
        let mut info = egui::WidgetInfo::labeled(egui::Role::ComboBox, enabled, "Pre-defined drawing scale");
        info.current_text_value = Some(shown.to_owned());
        info
    });
    seen.push(("pagesetup.scale.preset".to_owned(), response.rect, enabled));
}

/// A list of the units a custom scale is given in, greyed unless `enabled`.
fn unit_choice(ui: &mut Ui, unit: &mut &'static str, id: &str, enabled: bool, seen: &mut Vec<(String, egui::Rect, bool)>) {
    let combo = ui.add_enabled_ui(enabled, |ui| {
        egui::ComboBox::from_id_salt(id).width(52.0).selected_text(*unit).show_ui(ui, |ui| {
            for choice in UNITS {
                ui.selectable_value(unit, choice, choice);
            }
        })
    });
    let response = combo.inner.response;
    let words = if id.ends_with("paper_unit") { "Unit of the length on paper" } else { "Unit of the length in the drawing" };
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, enabled, words));
    seen.push((id.to_owned(), response.rect, enabled));
}

fn properties_tab(ui: &mut Ui, t: &Tokens, dialog: &mut Dialog, seen: &mut Vec<(String, egui::Rect, bool)>) {
    properties_name(ui, t, dialog, seen);
    properties_type(ui, t, dialog, seen);
    properties_background(ui, t, dialog, seen);
    properties_measure_units(ui, t, dialog, seen);
    properties_new_page(ui, t, dialog, seen);
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/dialogs/page_setup/tests.rs"]
mod tests;
