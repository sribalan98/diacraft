//! The Page Setup dialog while it is open.

use diacraft_engine::draw::paper::{Orientation, SCALES, paper};
use diacraft_engine::draw::{PageSetup, length_unit};
use diacraft_engine::undo_label;
use diacraft_render::print::PrintSetup;
use diacraft_units::Unit;
use serde_json::{Value, json};

use super::dialog_tab::DialogTab;
use super::draft::Draft;
use super::scale_option::ScaleOption;
use super::size_option::SizeOption;
use super::{Fresh, NO_SCALE, alt_text, custom_unit, draft_units, in_unit, number_text, routing, unit_spelling};

/// The Page Setup dialog while it is open.
pub struct Dialog {
    pub(crate) tab: DialogTab,
    /// The page the dialog works on: the one on view when it opened. For a page not made yet, the page whose setup the new page takes (`page.add`'s `like`).
    pub(crate) page: u32,
    /// The dialog is for a page not made yet: OK makes it.
    pub(super) fresh: Option<Fresh>,
    pub(super) base: PageSetup,
    pub(super) print: Option<PrintSetup>,
    pub(super) draft: Draft,
    /// The background pages the Page Properties tab lists for the page's Background: the drawing's, but for the page itself and those that have it for a background.
    pub(super) backgrounds: Vec<(u32, String)>,
    /// Whether Type may be Background: a drawing keeps a page that is not a background, so the only such page may not be made one.
    pub(super) can_be_background: bool,
    pub(super) error: Option<String>,
    /// The tab whose lists have been scrolled to the choice they hold.
    pub(super) scrolled_for: Option<DialogTab>,
    /// The Layout and Routing tab's draft, read from `page.routing` when the dialog opened (`None`: the engine did not answer).
    pub(super) routing: Option<routing::Routing>,
    /// The Alt Text tab's draft, read from the page's alt text when the dialog opened (`alt_text.rs`).
    pub(super) alt: alt_text::Alt,
    /// Whether the page has a shape to fit to (not a guide): Size to fit drawing contents is quiet otherwise.
    pub(super) can_fit: bool,
    /// The page on paper that Size to fit drawing contents gives it, read for the revision of the drawing and the drawing units to a paper inch the draft held
    /// (`None` inside: nothing to fit to, or a fit the engine refuses), so that the Preview reads it each frame without measuring the drawing again.
    pub(super) fitted: Option<Fitted>,
}

/// The fitted page the Preview shows: the revision of the drawing and the drawing units to a paper inch it was read for, and the page's size (`None`: nothing to fit to).
type Fitted = ((u64, f64), Option<(f64, f64)>);

impl Dialog {
    /// The `page.scale` OK sends for page `page`, if the draft changes the drawing scale: a custom scale typed (refused in words when a length is not a number), or another
    /// scale of the list.
    pub(super) fn scale_change(&self, page: u32) -> std::result::Result<Option<Value>, String> {
        let (base, d) = (&self.base, &self.draft);
        let base_preset = base.scale.preset.map(|s| s.id);
        Ok(match d.scale_option {
            ScaleOption::Custom => {
                let (Some(paper), Some(drawing)) = (typed_length(&d.scale_paper), typed_length(&d.scale_drawing)) else {
                    return Err("A custom scale needs two lengths: numbers above 0.".to_owned());
                };
                let (was_paper, was_drawing) = (
                    number_text(in_unit(base.scale.paper, unit_spelling(&base.scale.paper_unit))),
                    number_text(in_unit(base.scale.drawing, unit_spelling(&base.scale.drawing_unit))),
                );
                let same = base_preset.is_none()
                    && was_paper == number_text(paper)
                    && was_drawing == number_text(drawing)
                    && unit_spelling(&base.scale.paper_unit) == d.scale_paper_unit
                    && unit_spelling(&base.scale.drawing_unit) == d.scale_drawing_unit;
                (!same).then(
                    || json!({"paper": paper, "paper_unit": d.scale_paper_unit, "drawing": drawing, "drawing_unit": d.scale_drawing_unit, "page": page}),
                )
            }
            ScaleOption::None => (base_preset != Some(NO_SCALE)).then(|| json!({"preset": NO_SCALE, "page": page})),
            ScaleOption::Predefined => (base_preset != Some(d.scale_preset)).then(|| json!({"preset": d.scale_preset, "page": page})),
        })
    }

    /// The unit the Custom size boxes take and show now: [`custom_unit`] of the units the draft measures in.
    pub(super) fn custom_unit(&self) -> Unit {
        custom_unit(draft_units(self), self.draft.metric)
    }

    /// Shows the Custom size boxes in the unit the draft's measurement units give them, for the size they hold: called each frame the dialog is drawn, whatever the tab,
    /// so that a unit chosen on the Page Properties tab, or a scale chosen on the Drawing Scale tab, has moved them by the time the Page Size tab is looked at.
    pub(super) fn keep_size_unit(&mut self) {
        let unit = self.custom_unit();
        self.draft.show_size_in(unit);
    }

    /// The units the page will have after OK when none is chosen in the list: the unit `page.scale` gives `DrawingScale` when the draft changes the scale (the custom
    /// scale's drawing unit, or the list scale's), and the page's own otherwise. A custom scale that is not a number yet changes nothing.
    pub(super) fn scale_unit(&self) -> Unit {
        let d = &self.draft;
        // The engine writes an inch fractional on a page in fractional inches.
        let paper = diacraft_engine::lengths::page_unit(&self.base.scale.paper_unit);
        let form = |unit: Unit| diacraft_engine::lengths::scale_form(unit, self.base.units, paper);
        match self.scale_change(self.page) {
            Ok(Some(_)) if d.scale_option == ScaleOption::Custom => form(length_unit(d.scale_drawing_unit).unwrap_or(Unit::Inch)),
            Ok(Some(params)) => {
                let id = params.get("preset").and_then(Value::as_str);
                SCALES.iter().find(|s| Some(s.id) == id).map_or(self.base.units, |s| form(s.drawing.1))
            }
            _ => self.base.units,
        }
    }

    /// The commands OK sends: what the person changed, in an order that lets each one meet the page the one before left. A text that is not a number
    /// is a refusal with words.
    pub(super) fn commands(&self) -> std::result::Result<Vec<(&'static str, Value)>, String> {
        let (base, d) = (&self.base, &self.draft);
        let page = self.page;
        let mut out: Vec<(&'static str, Value)> = Vec::new();
        let name = self.typed_name()?;
        if name != base.name {
            out.push(("page.rename", json!({"id": page, "name": name})));
        }
        // The Page Properties tab's Type and Background: the type first, as a page made a background may name a background of its own.
        if d.background != base.background {
            out.push(("page.type", json!({"type": if d.background { "background" } else { "foreground" }, "page": page})));
        }
        if d.back_page != base.back_page {
            out.push(("page.background", json!({"background": d.back_page, "page": page})));
        }
        self.setup_commands(page, &mut out)?;
        Ok(out)
    }

    /// Whether OK is a page tab's Insert, which is one step called "Insert Page" even when the dialog changed nothing (and so is a batch of one command).
    pub(super) fn is_tab_insert(&self) -> bool {
        self.fresh.as_ref().is_some_and(|fresh| fresh.tab_insert)
    }

    /// The name of the undo step OK makes.
    pub(super) fn step_label(&self) -> &'static str {
        match &self.fresh {
            None => "Page setup",
            Some(fresh) if fresh.tab_insert => undo_label::INSERT_PAGE,
            Some(_) if self.draft.background => "Add background page",
            Some(_) => undo_label::NEW_PAGE,
        }
    }

    /// The commands OK sends for a page not made yet: a `page.add` with the name, the Type and the setup of the page the dialog started from
    /// (`like`), then its background and what the other tabs changed, for page `id`, the one the `page.add` makes ([`next_page_id`](crate::dialogs::page_setup::next_page_id)). `now` is that page's setup as
    /// OK is pressed: where a program changed it since the dialog opened, the new page is put back to the setup the dialog showed ([`restore_commands`]).
    pub(super) fn new_page_commands(&self, id: u32, now: Option<&PageSetup>) -> std::result::Result<Vec<(&'static str, Value)>, String> {
        let name = self.typed_name()?;
        let mut add = json!({"name": name, "like": self.page, "background": self.draft.background});
        // A tab's Insert puts a foreground page right after that tab's page. A background page has no place among the pages that are not backgrounds.
        if self.is_tab_insert()
            && !self.draft.background
            && now.is_some_and(|n| !n.background)
            && let Some(map) = add.as_object_mut()
        {
            map.insert("after".to_owned(), json!(self.page));
        }
        let mut out: Vec<(&'static str, Value)> = vec![("page.add", add)];
        // `page.add` gives a new foreground page the background page of the foreground page it is like: the Background box says which it has.
        let given = now.filter(|n| !self.draft.background && !n.background).and_then(|n| n.back_page);
        if self.draft.back_page != given {
            out.push(("page.background", json!({"background": self.draft.back_page, "page": id})));
        }
        if let Some(now) = now {
            restore_commands(&self.base, now, id, &mut out);
        }
        self.setup_commands(id, &mut out)?;
        Ok(out)
    }

    /// The name in the Name box, without the spaces at its ends; a refusal in words when there is none.
    fn typed_name(&self) -> std::result::Result<&str, String> {
        let name = self.draft.name.trim();
        if name.is_empty() { Err("The page needs a name.".to_owned()) } else { Ok(name) }
    }

    /// What the Page Size, Drawing Scale, Print Setup, Layout and Routing and Alt Text tabs changed from the setup the dialog read, as commands for page `page`.
    pub(super) fn setup_commands(&self, page: u32, out: &mut Vec<(&'static str, Value)>) -> std::result::Result<(), String> {
        let (base, d) = (&self.base, &self.draft);
        // The size, and the way the page is held once it has the size. Auto Size is one of the Page Size tab's choices: choosing it turns Auto Size
        // on and leaves the size, and a size chosen turns it off (ours).
        let mut held = base.orientation;
        match d.size_option {
            SizeOption::Auto if !base.auto_size => out.push(("page.auto_size", json!({"on": true, "page": page}))),
            // Fit to Drawing turns Auto Size off itself, and is sent after the scale (below).
            SizeOption::Auto | SizeOption::Fit => {}
            SizeOption::Predefined | SizeOption::Custom | SizeOption::Paper => {
                if base.auto_size {
                    out.push(("page.auto_size", json!({"on": false, "page": page})));
                }
                let custom = match d.size_option {
                    SizeOption::Custom => {
                        let Some(size) = d.custom_size() else {
                            return Err(format!(
                                "A custom size needs a width and a height: numbers above 0 in {}, or lengths with a unit (10 in).",
                                unit_noun(d.size_unit)
                            ));
                        };
                        Some(size)
                    }
                    SizeOption::Paper => Some(self.paper_sheet()),
                    _ => None,
                };
                match custom {
                    Some((w, h)) => {
                        if (w - base.width).abs() > 1.0e-6 || (h - base.height).abs() > 1.0e-6 {
                            out.push(("page.size", json!({"width": w, "height": h, "page": page})));
                            held = Orientation::of(w, h);
                        }
                    }
                    None if base.size.map(|s| s.id) != Some(d.size_preset) => {
                        out.push(("page.size", json!({"preset": d.size_preset, "page": page})));
                    }
                    None => {}
                }
            }
        }
        // The orientation buttons are live under a listed size and a custom size only: under Auto Size, the paper and the fit the page's own decides.
        if d.orientation_chosen && d.orientation != held && matches!(d.size_option, SizeOption::Predefined | SizeOption::Custom) {
            out.push(("page.orientation", json!({"orientation": d.orientation.name(), "page": page})));
        }
        // The drawing scale (No scale (1:1), the scale of the scale box, or the custom lengths; nothing when the page has that scale already), then the units chosen:
        // `page.scale` gives the page the scale's unit, so the units the person chose are sent after it.
        if let Some(params) = self.scale_change(page)? {
            out.push(("page.scale", params));
        }
        if let Some(units) = d.units.filter(|u| *u != self.scale_unit()) {
            out.push(("page.units", json!({"units": units.code(), "page": page})));
        }
        // Size to fit drawing contents, once the page has the scale the draft chooses: the page is fitted at it.
        if d.size_option == SizeOption::Fit {
            out.push(("page.fit_to_drawing", json!({"page": page})));
        }
        // The printer paper, last: a named size sets the paper too, and a paper chosen by hand is the person's last word.
        let kind = d.paper.filter(|k| base.paper.kind != Some(*k) || base.paper.assumed);
        let way = (d.paper_way != base.paper.orientation).then_some(d.paper_way);
        if kind.is_some() || way.is_some() {
            let mut params = serde_json::Map::new();
            if let Some(kind) = kind {
                params.insert("kind".to_owned(), json!(kind));
            }
            if let Some(way) = way {
                params.insert("orientation".to_owned(), json!(way.name()));
            }
            params.insert("page".to_owned(), json!(page));
            out.push(("page.paper", Value::Object(params)));
        }
        // The Layout and Routing tab's: a `page.set_routing` and a `connector.line_jumps` with only what was changed.
        if let Some(routing) = &self.routing {
            out.extend(routing.commands(page)?);
        }
        // The Alt Text tab's: a `page.alt_text` with only the text that was changed.
        if let Some(params) = self.alt.command(page) {
            out.push(("page.alt_text", params));
        }
        Ok(())
    }

    /// One sheet of the paper the draft holds, the way the draft holds it, in inches: Same as printer paper size gives the page this size. The paper
    /// chosen on the Print Setup tab, or the page's own (Letter when it names none the table knows).
    pub(super) fn paper_sheet(&self) -> (f64, f64) {
        let kind = self.draft.paper.or(self.base.paper.kind);
        let (short, long) = kind
            .and_then(paper)
            .map_or((self.base.paper.width.min(self.base.paper.height), self.base.paper.width.max(self.base.paper.height)), |p| (p.width, p.height));
        if self.draft.paper_way == Orientation::Landscape { (long, short) } else { (short, long) }
    }
}

/// A typed number, if it is one: finite and above 0.
fn typed_length(text: &str) -> Option<f64> {
    text.trim().parse::<f64>().ok().filter(|n| n.is_finite() && *n > 0.0)
}

/// What the Custom size boxes' unit is called in a refusal: `millimeters`, `inches`.
fn unit_noun(unit: Unit) -> &'static str {
    match unit {
        Unit::Millimetre => "millimeters",
        Unit::Centimetre => "centimeters",
        Unit::Point => "points",
        Unit::Pica => "picas",
        Unit::Cicero => "ciceros",
        Unit::Didot => "didots",
        _ => "inches",
    }
}

/// The commands that put page `id`, made like a page whose setup is now `now`, back to the setup `showed` that the dialog read when it opened: the drawing scale, the size
/// on paper, the printer paper, the measurement units and Auto Size, each only where `now` differs.
fn restore_commands(showed: &PageSetup, now: &PageSetup, id: u32, out: &mut Vec<(&'static str, Value)>) {
    let near = |a: f64, b: f64| (a - b).abs() <= 1.0e-9 * a.abs().max(b.abs()).max(1.0);
    let (was, is) = (&showed.scale, &now.scale);
    let scaled = !near(was.paper, is.paper)
        || !near(was.drawing, is.drawing)
        || was.kind != is.kind
        || was.paper_unit != is.paper_unit
        || was.drawing_unit != is.drawing_unit;
    // The scale first: it keeps the size on paper, so that the size after it is the one that stays.
    if scaled {
        let params = match was.preset {
            Some(preset) => json!({"preset": preset.id, "page": id}),
            None => {
                let (paper_unit, drawing_unit) = (unit_spelling(&was.paper_unit), unit_spelling(&was.drawing_unit));
                json!({
                    "paper": in_unit(was.paper, paper_unit), "paper_unit": paper_unit,
                    "drawing": in_unit(was.drawing, drawing_unit), "drawing_unit": drawing_unit, "page": id,
                })
            }
        };
        out.push(("page.scale", params));
    }
    if !near(showed.width, now.width) || !near(showed.height, now.height) {
        out.push(("page.size", json!({"width": showed.width, "height": showed.height, "page": id})));
    }
    if showed.paper.kind != now.paper.kind || showed.paper.orientation != now.paper.orientation {
        // A page that named no paper showed the stand-in: that paper is written, since a paper cannot be taken out.
        let kind = showed.paper.kind.or(showed.paper.known.map(|p| p.kind));
        let mut params = json!({"orientation": showed.paper.orientation.name(), "page": id});
        if let Some(kind) = kind
            && let Some(map) = params.as_object_mut()
        {
            map.insert("kind".to_owned(), json!(kind));
        }
        out.push(("page.paper", params));
    }
    if scaled || showed.units != now.units {
        out.push(("page.units", json!({"units": showed.units.code(), "page": id})));
    }
    if showed.auto_size != now.auto_size {
        out.push(("page.auto_size", json!({"on": showed.auto_size, "page": id})));
    }
}
