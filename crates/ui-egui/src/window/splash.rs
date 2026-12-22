//! The splash popup and About DiaCraft: the cover as a popup in the middle of the window, with the version, the git release, the year and the
//! licence painted over its lower left corner.
//!
//! `docs/architecture.md` ("The start-up splash and the build line") and `docs/branding.md` give its timer, its size, its two pictures and its
//! inks. The panel is a modal (`ask.rs`, [`DiacraftApp::is_modal_open`]), so the click or the Escape that dismisses it is used up: the drawing,
//! the ribbon and the shortcuts never see it. A link opens its page through the window's one way to open an address (`link_open.rs`), for a
//! person's click only, and leaves the panel up. Only the scrim, the edge and the shadow follow the theme. About alone adds the GitHub link and
//! the notice ([`TRADEMARK`], in [`LEGAL_ZONE`]), and the third-party licences link of both runs `app.licenses` (`licenses.rs`).

mod splash_kind;

pub use splash_kind::SplashKind;

use std::time::Duration;

use egui::{
    Align, Color32, Context, CornerRadius, CursorIcon, FontId, Frame, Id, Key, Label, Layout, Margin, Modal, Modifiers, Pos2, Rect, Response,
    RichText, Role, Sense, Stroke, TextureHandle, Ui, UiBuilder, Vec2, WidgetInfo, pos2, vec2,
};
use serde_json::json;

use diacraft_engine::build_info::BuildInfo;

use crate::app::DiacraftApp;
use crate::help::ScreenTips as _;
use crate::window::branding::{Picture, SPLASH_HEIGHT, SPLASH_WIDTH};
use crate::window::theme::{self, Tokens};

/// How long the start splash stays, by the window's clock, while the pointer is not over it.
pub const SHOWN_FOR: Duration = Duration::from_secs(4);

/// The page of the MIT License, where its name links to.
pub const MIT_URL: &str = "https://opensource.org/license/mit";

/// The page of the Apache License 2.0, where its name links to.
pub const APACHE_URL: &str = "https://www.apache.org/licenses/LICENSE-2.0";

/// The page of the project's public repository, where About's GitHub link goes: the help's own address of it (the third of its sites, `diacraft_help::host`), which the
/// help home's "DiaCraft on GitHub" link opens too, so that the two links cannot name different places.
const PROJECT_URL: &str = diacraft_help::host::WEB_PREFIXES[2];

/// What the link to the third-party licences says when the pointer rests on it.
pub const LICENSES_HINT: &str = if cfg!(target_arch = "wasm32") {
    "THIRD-PARTY-LICENSES-WEB.txt: the libraries the web version of DiaCraft is built from and the licences they are under"
} else {
    "THIRD-PARTY-LICENSES.txt: the libraries DiaCraft is built from and the licences they are under"
};

/// The picture's size in its own pixels.
pub const ART_SIZE: Vec2 = Vec2::new(SPLASH_WIDTH as f32, SPLASH_HEIGHT as f32);

/// Where the text goes on the picture, in the picture's pixels (left, top, right, bottom): below the small flowchart (whose boxes end at y 328 and whose diamond's tip at
/// y 333), left of the lone diamond and the line down to it (x 289 and 313), and clear of the tentacle at the bottom (which comes to x 239 at the last row). Its bottom is
/// as far above the picture's bottom edge (470) as its left is from the left edge, so that the last row does not sit on the edge. A test holds the picture clear of art here.
pub const TEXT_ZONE: [f32; 4] = [24.0, 336.0, 232.0, 446.0];

/// The notice About DiaCraft says (in NOTICE, the About box and the site's footer, the same words in each): the trademark line, that OpenDocument Format is an
/// OASIS Standard, the marks of LibreOffice and OpenOffice, those of ArchiMate, UML and BPMN (the site names them), draw.io's (the public text says
/// the files DiaCraft writes are being tested by opening them in draw.io, and its owner's trademark guidelines ask whose mark it is to be said), and that DiaCraft is not
/// affiliated with or endorsed by their owners. Its first sentence is the one the notice began with.
pub const TRADEMARK: &str = "Visio is a trademark of the Microsoft group of companies. OpenDocument Format (ODF) is an OASIS Standard. LibreOffice is a registered trademark of The Document Foundation. OpenOffice and Apache OpenOffice are registered trademarks of The Apache Software Foundation. ArchiMate is a registered trademark of The Open Group. UML and BPMN are trademarks of the Object Management Group. draw.io is a registered trademark of draw.io Ltd. DiaCraft is not affiliated with or endorsed by Microsoft, OASIS, The Document Foundation, The Apache Software Foundation, The Open Group, the Object Management Group or draw.io Ltd.";

/// The notice of the Excalidraw mark, the words of NOTICE's line and of every page's footer (Excalidraw is named as the other programs are). About says
/// it after [`TRADEMARK`] in the same paragraph.
const EXCALIDRAW_NOTICE: &str = "Excalidraw is a trademark of Excalidraw s.r.o.; DiaCraft is not affiliated with or endorsed by Excalidraw s.r.o.";

/// Where the notice goes on the picture, in the picture's pixels (left, top, right, bottom): the clear corner over the title, as far from the picture's top and left
/// edges as the text zone is from its left edge, and 8 pixels short of the flowchart's line (x 376) and box. A test holds the picture clear of art here.
pub const LEGAL_ZONE: [f32; 4] = [24.0, 24.0, 368.0, 136.0];

/// The room kept round the panel when the window is too small for it, in points.
const MARGIN: f32 = 16.0;

/// Text sizes in the picture's pixels: the version line, the other lines and the notice. They scale with the picture.
const TITLE_SIZE: f32 = 16.0;
const LINE_SIZE: f32 = 12.0;
const LEGAL_SIZE: f32 = 11.0;

/// The least size the notice shrinks to, in the picture's pixels, when the interface font is so wide that it would not fit its corner at [`LEGAL_SIZE`].
const LEGAL_LEAST_SIZE: f32 = 7.0;

/// The most steps [`fit_size`] takes, each a twentieth smaller than the one before.
const FIT_STEPS: usize = 40;

/// The space between two rows, the space between the two rows of the licence, and the more space before the © line, before the licence and before the link, in the
/// picture's pixels: what lets the block fit the zone with the desktop's own fonts (108 of its 110 pixels).
const ROW_GAP: f32 = 2.0;
const LICENCE_ROW_GAP: f32 = 1.0;
const GROUP_GAPS: [f32; 3] = [2.0, 2.0, 1.0];

/// The space between the link to the third-party licences and About's GitHub link, which share the last row, in the picture's pixels.
const LINK_GAP: f32 = 12.0;

/// What the panel says in the place of its picture while the picture is on its way (the web build fetches it).
pub(crate) const PICTURE_WAIT: &str = "Loading the picture\u{2026}";

/// The panel while it is up.
#[derive(Debug)]
pub struct Splash {
    kind: SplashKind,
    /// The time left, for a start splash.
    left: Duration,
    /// The window's clock at the last frame that counted the time.
    seen: Option<Duration>,
    /// Whether the pointer was over the panel at that frame: the time since then is counted by what it was **then**, because a pointer that rested on the panel for a minute and
    /// then left has held the timer for that minute.
    held: bool,
    /// Where the panel was at the last frame, for the next frame to ask whether the pointer is over it.
    panel: Option<Rect>,
}

/// What a frame of the panel drew and heard: for the notes of `ui.elements`, and for what the frame does after the modal is drawn.
#[derive(Default)]
struct Shown {
    /// The picture was not there: the panel is the paper and the words.
    waiting: bool,
    panel: Option<Rect>,
    zone: Option<Rect>,
    rects: Vec<(&'static str, Rect)>,
    /// A press on the picture or on the text that is no link.
    on_panel: bool,
    /// The page of the link that was pressed.
    opened: Option<&'static str>,
    /// The link to the third-party licences was pressed.
    licenses: bool,
}

impl Splash {
    /// The splash of a start: it has [`SHOWN_FOR`].
    pub fn start() -> Splash {
        Splash { kind: SplashKind::Start, left: SHOWN_FOR, seen: None, held: false, panel: None }
    }

    /// The About panel: no timer.
    pub fn about() -> Splash {
        Splash { kind: SplashKind::About, left: Duration::MAX, seen: None, held: false, panel: None }
    }

    /// How it came.
    pub fn kind(&self) -> SplashKind {
        self.kind
    }

    /// Whether it has a timer.
    pub fn timed(&self) -> bool {
        self.kind == SplashKind::Start
    }

    /// The time left, for one that is timed.
    pub fn left(&self) -> Duration {
        self.left
    }

    /// A frame at `now` of the window's clock, with the pointer `over` the panel or not: the time since the last frame is counted if the pointer was not over the panel then.
    pub fn tick(&mut self, now: Duration, over: bool) {
        if let Some(seen) = self.seen
            && self.timed()
            && !self.held
        {
            self.left = self.left.saturating_sub(now.saturating_sub(seen));
        }
        self.seen = Some(now);
        self.held = over;
    }

    /// Whether its time is up.
    pub fn ended(&self) -> bool {
        self.timed() && self.left.is_zero()
    }

    fn over(&self, pointer: Option<Pos2>) -> bool {
        self.panel.zip(pointer).is_some_and(|(panel, at)| panel.contains(at))
    }
}

impl DiacraftApp {
    /// The window starts with the splash: it shows over the first frame and goes after [`SHOWN_FOR`], on a click outside its links or on Escape. The desktop app and the web
    /// page ask for it; a window made with `new` has none, so a test keeps its clicks.
    pub fn with_start_splash(mut self) -> DiacraftApp {
        self.ui.splash = Some(Splash::start());
        self
    }

    /// The git release and the year the window says.
    pub fn build_info(&self) -> &BuildInfo {
        &self.build
    }

    /// How the splash or About panel came, while it is up.
    pub fn splash_kind(&self) -> Option<SplashKind> {
        self.ui.splash.as_ref().map(Splash::kind)
    }

    /// `app.about`: the panel, with no timer. One that is up is taken over: from then on it has none.
    pub(crate) fn show_about(&mut self) {
        self.ui.splash = Some(Splash::about());
    }

    /// `app.about {close: true}`: the panel goes. Closing what is not up is not an error.
    pub(crate) fn close_splash(&mut self) {
        self.ui.splash = None;
    }

    /// Escape, before anything else takes it: it dismisses the panel and is used up, so the drawing under it does not also clear its selection. Run at the start of a
    /// frame, before the shortcuts and the drawing's keys.
    pub(crate) fn splash_keys(&mut self, ctx: &Context) {
        // Over About, Escape is the Help pane's while the pane has the keyboard.
        if self.ui.splash.is_some() && !self.help_keys_held() && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            self.ui.splash = None;
        }
    }

    /// Draws the panel over the window, counts its time, and dismisses it on a click outside the links.
    pub(crate) fn splash(&mut self, ctx: &Context, t: Tokens) {
        let Some(mut splash) = self.ui.splash.take() else { return };
        let size = panel_size(ctx.content_rect());
        let over = splash.over(ctx.pointer_hover_pos());
        let Some(texture) = self.splash_picture(ctx, size, &mut splash, over) else { return };
        let about = splash.kind() == SplashKind::About;
        let k = size.x / ART_SIZE.x;
        let mut shown = Shown::default();
        let frame = Frame::new()
            .fill(t.panel_fill)
            .stroke(Stroke::new(1.0, t.ribbon_border))
            .corner_radius(CornerRadius::ZERO)
            .inner_margin(Margin::ZERO)
            .shadow(egui::Shadow { offset: [0, 6], blur: 24, spread: 0, color: t.page_shadow });
        let modal = Modal::new(Id::unique("splash")).backdrop_color(t.scrim).frame(frame).show(ctx, |ui| {
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            let (panel, response) = ui.allocate_exact_size(size, Sense::click());
            response.widget_info(|| WidgetInfo::labeled(Role::Image, true, "DiaCraft, Diagramming software"));
            match &texture {
                Some(texture) => {
                    ui.painter().image(texture.id(), panel, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), t.image_tint);
                }
                None => {
                    // The picture's own paper, and a short wait in the free half of it (the right of the text zone, clear of the lines).
                    ui.painter().rect_filled(panel, 0.0, t.splash_paper);
                    let at = panel.min + vec2((TEXT_ZONE[2] + (ART_SIZE.x - TEXT_ZONE[2]) / 2.0) * k, ART_SIZE.y / 2.0 * k);
                    ui.painter().text(
                        at,
                        egui::Align2::CENTER_CENTER,
                        PICTURE_WAIT,
                        FontId::proportional(((LINE_SIZE + 2.0) * k).max(1.0)),
                        t.splash_ink,
                    );
                    shown.waiting = true;
                }
            }
            let zone = Rect::from_min_max(panel.min + vec2(TEXT_ZONE[0], TEXT_ZONE[1]) * k, panel.min + vec2(TEXT_ZONE[2], TEXT_ZONE[3]) * k);
            shown.panel = Some(panel);
            shown.zone = Some(zone);
            shown.on_panel = response.clicked() || response.secondary_clicked();
            self.paint_text(ui, &t, (panel, zone), about, &mut shown);
            // About is a dialog, with its help button at the bottom left; the splash at the start is none.
            if about {
                let corner = Rect::from_min_size(pos2(panel.left(), panel.bottom() - 26.0), vec2(26.0, 26.0));
                ui.scope_builder(UiBuilder::new().max_rect(corner), |ui| crate::window::widgets::dialog_help(ui, "splash", None));
            }
        });
        crate::dialogs::ask::keep_centred(ctx, modal.response.rect);
        splash.panel = shown.panel;
        let mut notes = std::mem::take(&mut shown.rects);
        if shown.waiting {
            notes.extend(shown.panel.map(|rect| ("splash.waiting", rect)));
        }
        notes.extend(shown.panel.map(|rect| ("splash.panel", rect)));
        notes.extend(shown.zone.map(|rect| ("splash.zone", rect)));
        for (name, rect) in notes {
            self.note(name, rect, true);
        }
        if let Some(url) = shown.opened {
            self.click_opens(ctx, url);
        }
        if shown.licenses {
            // The window of the third-party licences takes over from the panel: the link runs the command, as a program on the control channel does.
            ctx.request_repaint();
            if let Err(e) = self.execute("app.licenses", &json!({})) {
                self.set_notice(&e.to_string());
            }
            return;
        }
        let outside = modal.backdrop_response.clicked() || modal.backdrop_response.secondary_clicked();
        if outside || shown.on_panel {
            // Gone: the frame that follows is drawn without it.
            ctx.request_repaint();
            return;
        }
        request_splash_frame(ctx, &splash, over, texture.is_some());
        self.ui.splash = Some(splash);
    }

    /// The picture first. **On a dense screen it is the cover where the window has it** (the desktop carries it, the web build has it once the File view has fetched it),
    /// so that the panel is not the splash copy blown up; the web build does not fetch it for the splash, and draws the copy until then. Else the copy: one that cannot be had or decoded
    /// is no splash, and says so once (the status bar, the log). **One that has not come yet is a panel with the words and no picture** (the web build fetches it, and the host wakes
    /// the window when it is here): the layout does not move when it comes, and its four seconds begin then. Counts the timer while there is a picture; `None` when the panel goes.
    fn splash_picture(&mut self, ctx: &Context, size: Vec2, splash: &mut Splash, over: bool) -> Option<Option<TextureHandle>> {
        let source = self.asset_source();
        let cover = if drawn_from_cover(size.x, ctx.pixels_per_point()) { self.artwork.cover_if_here(ctx, &source) } else { None };
        let texture = match cover {
            Some(cover) => Some(cover),
            None => match self.artwork.splash_picture(ctx, &source) {
                Picture::Ready(texture) => Some(texture),
                Picture::Waiting => None,
                Picture::Failed(error) => {
                    let message = format!("DiaCraft artwork could not load: {error}");
                    log::error!("{message}");
                    self.set_notice(&message);
                    return None;
                }
            },
        };
        if texture.is_some() {
            splash.tick(self.clock.now(), over);
            if splash.ended() {
                return None;
            }
        }
        Some(texture)
    }

    /// The text over the picture, in the zone: the version, the git release, the © line, the licence line with its two links and the link to the third-party licences, each
    /// line one row that is cut short with `…` if it does not fit the zone's width, the licence two rows that break where its sentence does. The block is laid out from the
    /// zone's bottom up: it starts its own height above the bottom (never above the zone's top). About adds the GitHub link beside the last link, and the notice in its own zone.
    fn paint_text(&self, ui: &mut Ui, t: &Tokens, (panel, zone): (Rect, Rect), about: bool, shown: &mut Shown) {
        let k = panel.width() / ART_SIZE.x;
        let block = self.text_block_rect(ui, t, zone, k);
        self.paint_text_block(ui, t, block, k, about, shown);
        if about {
            paint_about_notice(ui, t, panel, k, shown);
        }
    }

    /// The block's rect: the rows' heights are their galleys', laid out as the labels lay them out (a row is a whole number of pixels, and as tall as its tallest glyph's line).
    /// It starts its own height above the zone's bottom, never above its top.
    fn text_block_rect(&self, ui: &Ui, t: &Tokens, zone: Rect, k: f32) -> Rect {
        let font = |size: f32| FontId::proportional((size * k).max(1.0));
        let title_font = theme::font_strong((TITLE_SIZE * k).max(1.0));
        let build = &self.build;
        let (version, copyright) = (format!("DiaCraft {}", env!("CARGO_PKG_VERSION")), format!("© {} the DiaCraft contributors", build.year));
        let rows = [
            (version.as_str(), &title_font),
            (build.git.as_str(), &font(LINE_SIZE)),
            (copyright.as_str(), &font(LINE_SIZE)),
            ("Licensed under the MIT License", &font(LINE_SIZE)),
            ("or the Apache License 2.0.", &font(LINE_SIZE)),
            ("Third-party licences", &font(LINE_SIZE)),
        ];
        let height: f32 =
            ui.fonts_mut(|f| rows.iter().map(|(text, font)| f.layout_no_wrap((*text).to_owned(), (*font).clone(), t.splash_ink).size().y).sum());
        let top = (zone.max.y - height - block_gaps(k)).max(zone.min.y);
        Rect::from_min_max(pos2(zone.min.x, top), zone.max)
    }

    /// The text block: the version, the git release, the © line, the licence line with its two links and the link to the third-party licences.
    fn paint_text_block(&self, ui: &mut Ui, t: &Tokens, block: Rect, k: f32, about: bool, shown: &mut Shown) {
        let font = |size: f32| FontId::proportional((size * k).max(1.0));
        let title_font = theme::font_strong((TITLE_SIZE * k).max(1.0));
        let build = &self.build;
        let (version, copyright) = (format!("DiaCraft {}", env!("CARGO_PKG_VERSION")), format!("© {} the DiaCraft contributors", build.year));
        let rects = &mut shown.rects;
        let opened = &mut shown.opened;
        let licenses = &mut shown.licenses;
        ui.scope_builder(UiBuilder::new().max_rect(block).layout(Layout::top_down(Align::Min)), |ui| {
            ui.spacing_mut().item_spacing = vec2(0.0, ROW_GAP * k);
            let version = ui.add(line(version, title_font.clone(), t.splash_ink));
            rects.push(("splash.version", version.rect));
            let git = ui.add(line(build.git.clone(), font(LINE_SIZE), t.splash_ink));
            rects.push(("splash.git", git.rect));
            ui.add_space(GROUP_GAPS[0] * k);
            let copyright = ui.add(line(copyright, font(LINE_SIZE), t.splash_ink));
            rects.push(("splash.copyright", copyright.rect));
            ui.add_space(GROUP_GAPS[1] * k);
            // The line is as tall as its text, not as tall as a button.
            ui.spacing_mut().interact_size.y = 0.0;
            // "Licensed under the MIT License or the Apache License 2.0." in two rows that break where the sentence does (no "at your option").
            let licence = ui.scope(|ui| {
                ui.spacing_mut().item_spacing = vec2(0.0, LICENCE_ROW_GAP * k);
                let mit = ui
                    .horizontal(|ui| {
                        ui.spacing_mut().item_spacing = Vec2::ZERO;
                        ui.add(line("Licensed under the ".to_owned(), font(LINE_SIZE), t.splash_ink));
                        link(ui, "MIT License", MIT_URL, font(LINE_SIZE), t.splash_link)
                    })
                    .inner;
                let apache = ui
                    .horizontal(|ui| {
                        ui.spacing_mut().item_spacing = Vec2::ZERO;
                        ui.add(line("or the ".to_owned(), font(LINE_SIZE), t.splash_ink));
                        let apache = link(ui, "Apache License 2.0", APACHE_URL, font(LINE_SIZE), t.splash_link);
                        ui.add(line(".".to_owned(), font(LINE_SIZE), t.splash_ink));
                        apache
                    })
                    .inner;
                (mit, apache)
            });
            let (mit, apache) = licence.inner;
            rects.push(("splash.link.mit", mit.0));
            rects.push(("splash.link.apache", apache.0));
            if mit.1 {
                *opened = Some(MIT_URL);
            } else if apache.1 {
                *opened = Some(APACHE_URL);
            }
            rects.push(("splash.licence", licence.response.rect));
            // The third-party licences: a link under the licence line that runs `app.licenses` (`licenses.rs`). About adds the GitHub link on the same row, so the block keeps
            // its six rows and its height.
            ui.add_space(GROUP_GAPS[2] * k);
            ui.horizontal(|ui| {
                let third = link(ui, "Third-party licences", LICENSES_HINT, font(LINE_SIZE), t.splash_link);
                rects.push(("splash.link.licenses", third.0));
                *licenses = third.1;
                if about {
                    ui.add_space(LINK_GAP * k);
                    let project = link(ui, "GitHub", PROJECT_URL, font(LINE_SIZE), t.splash_link);
                    rects.push(("splash.link.project", project.0));
                    if project.1 {
                        *opened = Some(PROJECT_URL);
                    }
                }
            });
        });
    }
}

/// The notice, About's alone: wrapped in its own zone, the clear corner over the picture's title, at the size that holds it whole in that zone.
fn paint_about_notice(ui: &mut Ui, t: &Tokens, panel: Rect, k: f32, shown: &mut Shown) {
    let legal = Rect::from_min_max(panel.min + vec2(LEGAL_ZONE[0], LEGAL_ZONE[1]) * k, panel.min + vec2(LEGAL_ZONE[2], LEGAL_ZONE[3]) * k);
    let (start, least) = ((LEGAL_SIZE * k).max(1.0), (LEGAL_LEAST_SIZE * k).max(1.0));
    let notice = about_notice();
    let size = ui.fonts_mut(|f| {
        fit_size(start, least, legal.height(), |size| f.layout(notice.clone(), FontId::proportional(size), t.splash_ink, legal.width()).size().y)
    });
    ui.scope_builder(UiBuilder::new().max_rect(legal).layout(Layout::top_down(Align::Min)), |ui| {
        let label = Label::new(RichText::new(notice).font(FontId::proportional(size)).color(t.splash_ink)).wrap().selectable(false);
        let row = ui.add(label);
        shown.rects.push(("splash.trademark", row.rect));
    });
}

/// The one frame the timer asks for is at its end; a held timer has none to wait for, and the frame the pointer leaves with comes by itself. A panel that waits for its picture has no
/// timer yet, and the host's wake-up is its next frame. It never asks for a frame each frame: kittest's `run` fails on a window that repaints for ever.
fn request_splash_frame(ctx: &Context, splash: &Splash, over: bool, has_picture: bool) {
    if splash.timed() && !over && has_picture {
        ctx.request_repaint_after(splash.left());
    }
}

/// The gaps of the text block in points, for a picture shown at `k` points to its pixel: between its six rows (the version, the git release, the © line, the licence's two
/// rows and the link), and the more space between their groups. The block is its rows' heights and this.
pub(crate) fn block_gaps(k: f32) -> f32 {
    (4.0 * ROW_GAP + LICENCE_ROW_GAP + GROUP_GAPS[0] + GROUP_GAPS[1] + GROUP_GAPS[2]) * k
}

/// The size for a text to be laid out at, from `start` down to `least` in steps of a twentieth: the first at which `height_at(size)` is at most `room`, or `least` when none of
/// them is (or `start` when that is smaller than `least`). It never returns more than `start` or less than the smaller of the two, and a height that is not a number fits nothing.
/// The notice is laid out at [`LEGAL_SIZE`] when its corner holds it and smaller when it does not: with the fonts of the tests, two steps smaller (9.93 of the picture's pixels) at
/// the panel's full size, and three steps at the most (9.43) at the six sizes of the tests. A wider face makes it smaller still rather than longer than its corner, which would put
/// it over the picture's title.
pub(crate) fn fit_size(start: f32, least: f32, room: f32, mut height_at: impl FnMut(f32) -> f32) -> f32 {
    let least = least.min(start);
    let mut size = start;
    for _ in 0..FIT_STEPS {
        if size <= least {
            return least;
        }
        if height_at(size) <= room {
            return size;
        }
        size *= 0.95;
    }
    least
}

/// The panel's size in points in a window of `screen`: the picture's size in points, [`ART_SIZE`], **the same at every pixel density**,
/// scaled down (never up) to fit with a margin. A window of no size, or of one that is no number, has a panel of a point or so, never one of no size or of NaN.
pub(crate) fn panel_size(screen: Rect) -> Vec2 {
    let room = (screen.size() - Vec2::splat(2.0 * MARGIN)).max(Vec2::splat(1.0));
    let fit = (room.x / ART_SIZE.x).min(room.y / ART_SIZE.y).min(1.0);
    ART_SIZE * fit
}

/// Whether a panel `width` points wide at `pixels_per_point` is drawn from the cover (twice the splash copy's pixels each way) rather than from the copy: **when it is more pixels wide than
/// the copy**, which would be blown up to fill it. At the panel's full size that is every density above one pixel to the point; a panel shrunk to fit a small window on such a screen that is
/// still no more pixels than the copy has it, which is not blown up there (and the cover would be shrunk past half, which its texture's filter does not smooth). A width or a density that is
/// no number, nothing or less is the copy, and no product of them is made that could be no number.
pub(crate) fn drawn_from_cover(width: f32, pixels_per_point: f32) -> bool {
    width > 0.0 && pixels_per_point > 0.0 && width * pixels_per_point > ART_SIZE.x
}

/// The words of About's notice: the trademark line and then the Excalidraw notice, one paragraph.
fn about_notice() -> String {
    format!("{TRADEMARK} {EXCALIDRAW_NOTICE}")
}

/// A line of the text: one row, cut short with `…` if it is too wide, and not selectable (a selectable label would take the press that is meant to close the panel).
fn line(text: String, font: FontId, colour: Color32) -> Label {
    Label::new(RichText::new(text).font(font).color(colour)).truncate().selectable(false)
}

/// A link: the licence's name, underlined besides its colour, with the page (or what the link shows) in its tooltip. → where it is, and whether it was pressed.
fn link(ui: &mut Ui, text: &str, url: &str, font: FontId, colour: Color32) -> (Rect, bool) {
    let response: Response = ui.add(Label::new(RichText::new(text).font(font).color(colour).underline()).sense(Sense::click()).selectable(false));
    response.widget_info(|| WidgetInfo::labeled(Role::Link, true, text));
    let rect = response.rect;
    let response = response.on_hover_cursor(CursorIcon::PointingHand).screen_tip(url);
    (rect, response.clicked())
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/window/splash/tests.rs"]
mod tests;
