//! What the window itself remembers: the tab that is open, which panels are folded, the view of each page.
//!
//! None of it is the document. It is the window's, so it is changed by the window's commands (`commands.rs`), not
//! by the engine's, and nothing here is saved: the View settings it draws from (the grid, the rulers, the guides, the connection points) are the drawing's,
//! and are here as the drawing showed them when a command last ended (`window_settings.rs`).

mod backstage_page;
mod open_place;
mod stencil_state;

pub use backstage_page::BackstagePage;
pub use open_place::OpenPlace;
pub use stencil_state::{StencilState, StripList, Zones};

use std::collections::HashMap;
use std::sync::Arc;

use egui::{Rect, Theme};

use crate::canvas::picture::Pictures;
use crate::canvas::view::View;
use crate::edit::EditState;

/// The ribbon tab open when the window starts.
pub(crate) const FIRST_TAB: &str = "Home";

/// The View tab's toggles a new drawing starts with (what a drawing with no windows part shows): the grid and the rulers on
/// (on for a new drawing), the guides on, the connection points off. The engine's
/// ([`diacraft_engine::view::NEW_DRAWING`]); a drawing that holds a windows part shows its own (`window_settings.rs`).
pub(crate) const NEW_DRAWING_VIEW: crate::window::window_settings::ViewSettings = crate::window::window_settings::NEW_DRAWING;

/// The window's own state.
pub struct UiState {
    /// The open ribbon tab, by its label.
    pub tab: String,
    /// The ribbon is folded to the tab row.
    pub ribbon_collapsed: bool,
    /// The Shapes window is folded to a strip.
    pub shapes_collapsed: bool,
    /// The grid shows (View, Show). **What the drawing shows** (`window_settings.rs`): on for a drawing that holds no windows part (a new one),
    /// its drawing window's `ShowGrid` for one that does, and off where that holds none. Turning the box writes it into the
    /// drawing, which a save keeps.
    pub show_grid: bool,
    /// The display's scaling of the last frame: device pixels to a point (egui's `pixels_per_point`), which the grid drawn and the lines a drag snaps to depend on
    /// (`DiacraftApp::scaling`).
    pub scaling: f64,
    /// The rulers show. As the grid: on with no windows part, the drawing window's `ShowRulers` with one, off where that holds none.
    pub show_rulers: bool,
    /// The guides show (View, Show, Guides). On with no windows part; the drawing window's `ShowGuides` with one, and on where that holds none.
    pub show_guides: bool,
    /// The connection points of the shapes in view are marked whatever the tool (View, Visual Aids, Connection Points). Off, they are marked only
    /// while the Connector tool is on or a connector's end is dragged. Off with no windows part; the drawing window's `ShowConnectionPoints`
    /// with one, and off where that holds none.
    pub show_connection_points: bool,
    /// The program-wide "Enable AutoConnect" setting (File, Options, Advanced): **on at first**, as the specification says it is, and the window's
    /// own (not saved, like the Developer tab). Off, no drawing shows AutoConnect arrows and the View box is greyed out. The drawing's own box
    /// is the drawing's (`autoconnect.set`).
    pub enable_autoconnect: bool,
    /// The program-wide "Select shapes partially within area" setting (File, Options, Advanced): **off at first**, as the page states, and the window's own (not
    /// saved). On, a net or a loop takes the shapes it touches as well as those wholly inside it (`edit/drags/region.rs`).
    pub select_partial: bool,
    /// Which parts of the status bar are shown, for a window that has no settings of the person's (`status_menu.rs`); a window that has them keeps the choice there.
    pub(crate) status_bar: crate::window::status_menu::StatusBarPrefs,
    /// The language the status bar names, and what it was read for (`status_bar.rs`).
    pub(crate) status_language: Option<(crate::window::status_bar::LanguageKey, String)>,
    /// The Select by Type dialog, while it is open (`select_by_type.rs`).
    pub select_by_type: Option<crate::dialogs::select_by_type::SelectByTypeDialog>,
    /// The Protection dialog, while it is open (`dialogs/protection.rs`).
    pub(crate) protection: Option<crate::dialogs::protection::ProtectionDialog>,
    /// The Behavior dialog, while it is open (`dialogs/behavior.rs`).
    pub(crate) behavior: Option<crate::dialogs::behavior::BehaviorDialog>,
    /// What the Insert tab keeps: the picture chooser and the dialogs of Link, Field and Symbol (`insert/picture.rs`).
    pub(crate) insert: crate::insert::picture::InsertState,
    /// What the window keeps of comments (`features/comments.rs`): the comment being typed, the one that is open, and the filter. Not saved.
    pub(crate) comments: crate::features::comments::CommentsUi,
    /// What Change Shape says of the shapes it left as they were (`arrange_change_shape`), and what Align says of the shapes their move locks held (`arrange_align`),
    /// put in the status bar once the command that made it has ended.
    pub change_note: Option<String>,
    /// What the engine said of the shapes a lock made a command pass over (`locked` with `says`), kept until the outermost command run
    /// has ended and then put in the status bar: a window command that wraps an engine one (`arrange.flip`, Delete, Cut) takes away, at its end, the notice its inner command set. `arrange.distribute` puts here the lock's words and what is on no guide, together.
    pub lock_note: Option<String>,
    /// What the follow rules of the garden and panel said in the answer of a command that ran (`follow_notes`, `follow_notice.rs`), kept until the outermost command has ended and then put in
    /// the status bar, as the lock's words are.
    pub follow_note: Option<String>,
    /// What a diagram copy omitted or approximated, shown after the outer command clears earlier notices.
    pub copy_note: Option<String>,
    /// The Repeat Plants card, while it is open (`dialogs/garden.rs`).
    pub(crate) repeat_plants: Option<crate::dialogs::garden::RepeatPlantsCard>,
    /// The question before Convert to Group breaks a shape from its master, while it is asked (`clipboard.rs`).
    pub break_master: Option<crate::clipboard::BreakMaster>,
    /// How deep `DiacraftApp::execute` is in commands that run commands (a window command and the engine commands it runs): the lock's words go in the status bar at 0.
    pub exec_depth: u32,
    /// The file dialog the log last said was open: the log says when one opens and when it closes.
    pub logged_file_dialog: Option<crate::files::file_dialog::FileDialog>,
    /// The file choosers that are up, and the drawing they are for (`files/chooser.rs`).
    pub(crate) choosers: crate::files::chooser::Choosers,
    /// How much a Freeform stroke is smoothed before its curve is fitted, 0 to 1 (`window.freeformSmoothing`): the window's own setting, not saved. The specifications give no
    /// control for it (the Draw tab is the ink tab), so it is a window command, as the program-wide AutoConnect setting is.
    pub freeform_smoothing: f64,
    /// The windows part of the drawing when the window last showed its settings (`window_settings.rs`): a command that leaves another one (an undo of a box turned, a
    /// program's `window.settings.set`) has the window show the drawing's settings again. Compared by pointer.
    pub windows_seen: Option<Arc<diacraft_engine::doc::RawElement>>,
    /// The Developer tab is on (it is off until turned on).
    pub developer_tab: bool,
    /// Run in developer mode (File, Options, Advanced; `window.developerMode`), **for a window with no settings**, as `connection_min_gap` is: a window with a profile
    /// keeps it in `InterfacePrefs::developer_mode`. **Dialogs read it through `DiacraftApp::developer_mode`**, and it is set through `set_developer_mode`. Not the Developer tab's
    /// box (`developer_tab`): the two are separate settings.
    pub developer_mode: bool,
    /// The window's language: the system's preferred ones, a run's override and the language in effect (`i18n.rs`).
    pub(crate) language: crate::window::i18n::LanguageState,
    /// The page the drawing area shows, by id.
    pub page: Option<u32>,
    /// The view of each page that has had one.
    pub views: HashMap<u32, View>,
    /// The File view, when it is open.
    pub backstage: Option<BackstagePage>,
    /// The place chosen on the Open page.
    pub open_place: OpenPlace,
    /// The tab of Home's Open section: Recent or Favorites.
    pub(crate) home_tab: crate::backstage::recent::ListTab,
    /// The first row of the Open page's list takes the keyboard focus in the next frame (Ctrl+O).
    pub recent_focus_first: bool,
    /// The list of recent drawings was read again since the File view opened: once each time it opens.
    pub recent_read: bool,
    /// The theme the window follows.
    pub theme: Theme,
    /// How many drawings this window has made, for their names (`Drawing1`, `Drawing2`).
    pub new_count: u32,
    /// Which drawing the window shows: it moves whenever a drawing replaces the open one. **A session that is opened starts its revision again from 1**, so a
    /// cache that is kept for a revision of the drawing (the scene's neighbours: the format view, the panes' tree, picture and answers) is kept for a
    /// generation and a revision.
    pub generation: u64,
    /// The drawing area's rectangle on the last frame it was drawn, rulers excluded.
    pub canvas_rect: Option<Rect>,
    /// The page whose tab was last scrolled into view in the row of page tabs.
    pub tab_scrolled_to: Option<u32>,
    /// What the drawing area drew in the last frame.
    pub report: CanvasReport,
    /// The words the page-edge drag's label shows while a drag is on (`canvas/page_resize.rs`); `None` otherwise.
    pub(crate) page_resize_label: Option<String>,
    /// The pages' settings and scales read so far, for a generation and a revision (`canvas/page_drawing.rs`).
    pub(crate) page_reads: std::cell::RefCell<crate::canvas::page_drawing::PageReads>,
    /// The pictures of the pages: the render worker and the picture on the screen.
    pub pictures: Pictures,
    /// The tool, the selection and the drag in progress (`edit`).
    pub(crate) edit: EditState,
    /// The views of the drawing: the one in front keeps its state in the fields above (`page`, `views`, `canvas_rect`, `tab_scrolled_to`, `report`, `pictures` and `edit`), and each of
    /// the others keeps its own in the set (`drawing_views.rs`). `views` above is the zoom and middle of each page, never this.
    pub(crate) drawing_views: crate::window::drawing_views::DrawingViews,
    /// The stencils the Shapes window lists and which one shows its masters.
    pub stencils: StencilState,
    /// What the formatting controls show of the selection, and the machine's fonts for the Font box (`format.rs`).
    pub(crate) format: crate::features::format::FormatState,
    /// The copy a copy or a cut asked to put on the system clipboard, until the frame that has egui's context takes it (`clipboard.rs`).
    pub(crate) system_copy: Option<crate::host::system_clipboard::SystemCopy>,
    /// Where the ribbon's body was drawn in the last frame: a press on it does not end the text box that is open (`edit/typing/text.rs`).
    pub ribbon_body: Option<Rect>,
    /// Where the status bar drew the language in the last frame: a press on it, which opens the Language window, does not end the text box that is open.
    pub(crate) status_language_rect: Option<Rect>,
    /// Languages and proofing: the Language window, the kinds of language in play and the chooser of a dictionary (`proof.rs`).
    pub(crate) proof: crate::window::proof::ProofUi,
    /// The card of the folded ribbon group that is open: its id, and the number of the last pass that drew it (`ribbon/controls.rs`, `draw_fold`). It
    /// is open only while a pass draws it each time, so a card whose button is not drawn any more (another tab, a window with room for the group) is closed.
    pub fold_card: Option<(egui::Id, u64)>,
    /// The mini toolbar of shapes over the drawing's right-click menu, while it is open (`mini_toolbar.rs`).
    pub(crate) mini: crate::ribbon::mini_toolbar::MiniToolbar,
    /// The fingers on the drawing and in the Shapes window (`touch.rs`).
    pub(crate) touch: crate::canvas::touch::TouchState,
    /// The ribbon's KeyTips: whether their boxes show, and what was typed (`ribbon/keytips.rs`).
    pub(crate) keytips: crate::ribbon::keytips::KeyTips,
    /// The Print view's settings, its preview and the print under way (`print.rs`).
    pub(crate) print: crate::backstage::print::PrintState,
    /// What the page on view says of its setup, the Page Setup dialog and the Reorder Pages dialog (`page_setup.rs`).
    pub(crate) page_setup: crate::dialogs::page_setup::PageSetupState,
    /// What the Design tab's galleries and Connectors menu show of the page on view (`ribbon/design.rs`).
    pub(crate) design: crate::ribbon::design::DesignState,
    /// What the ribbon's verdicts read from the drawing (`features/kept_verdicts.rs`).
    pub(crate) kept_verdicts: crate::features::kept_verdicts::KeptVerdicts,
    /// The rows of Process, Rules to Check, as last read (`ribbon/rule_rows.rs`).
    pub(crate) rule_rows: crate::ribbon::rule_rows::KeptRows,
    /// The pictures of the Effects and Connectors tiles of the Variants menu (`ribbon/scheme_tiles.rs`).
    pub(crate) scheme_tiles: crate::ribbon::scheme_tiles::SchemeTiles,
    /// The tiles of the Backgrounds and Borders & Titles galleries, made the first time each menu opens (`page_design_ui.rs`).
    pub page_designs: crate::features::page_design::Pictures,
    /// The Change Style gallery of the Org Chart tab.
    pub org_styles: crate::features::org::style::Gallery,
    /// The tiles of the Change Family gallery of the Org Chart tab (`features/org/family.rs`).
    pub org_families: crate::features::org::family::Gallery,
    /// Change Style's **Apply Automatic Layouts to Shape Styles**: checked when the window opens, and kept for the window's life. **Provisional**: where
    /// the reference keeps the mark (the drawing or the program) was not read, so it is the window's own setting. A family chosen sends it as `orgchart.change_family`'s `layout`.
    pub org_auto_layout: bool,
    /// The Arrange Subordinates dialog of a position's right-click menu, while it is open (`features/org/family.rs`).
    pub(crate) org_arrange: Option<crate::features::org::family::ArrangeDialog>,
    /// The tiles of the Data Graphics gallery and the field chosen there (`features/data/graphic.rs`).
    pub(crate) data_graphics: crate::features::data::graphic::DataGraphicsState,
    /// What the Container Format tab shows of the selection (`features/container.rs`).
    pub(crate) container: crate::features::container::ContainerView,
    /// What the Cross-Functional Flowchart tab shows of the page and the selection (`features/swimlane.rs`).
    pub(crate) swimlane: crate::features::swimlane::SwimlaneView,
    /// The pictures of the tiles of the Cross-Functional Flowchart tab's Style gallery, made the first time its menu opens (`features/swimlane.rs`).
    pub(crate) swimlane_pictures: crate::features::swimlane::StylePictures,
    /// What the Org Chart tab shows of the drawing and the selection (`features/org.rs`).
    pub(crate) org: crate::features::org::OrgView,
    /// The tiles of the Callout gallery, made the first time its menu opens (`ribbon/callouts.rs`).
    pub(crate) callouts: crate::ribbon::callouts::CalloutsState,
    /// What the Quick Styles gallery shows of the first shape selected (`format_fx.rs`).
    pub(crate) quick: crate::features::format_fx::QuickState,
    /// What the row of page tabs is doing with the pointer: a tab being dragged, a name being typed (`page_tabs.rs`).
    pub(crate) tabs: crate::window::page_tabs::TabsState,
    /// The docking panes at the right of the drawing area (`panes.rs`).
    pub(crate) panes: crate::panes::PanesState,
    /// The External Data window: where it docks, whether it shows below the drawing, and the data sets it has seen (`external_data/`).
    pub(crate) external_data: crate::panes::external_data::ExternalDataState,
    /// The Help pane: the places it has been, its search, and the topics the browser fetched (`help.rs`).
    pub(crate) help: crate::help::HelpState,
    /// The stencil files the page is fetching and the command that waits for one (`stencil_host.rs`).
    pub stencil_files: crate::host::stencil_host::Fetching,
    /// The title bar's search box (`help/search.rs`).
    pub(crate) search: crate::help::SearchState,
    /// The Text dialog, while it is open (`dialogs/text.rs`).
    pub(crate) text_dialog: Option<crate::dialogs::text::TextDialog>,
    /// The Layer Properties and Assign to Layer dialogs, while they are open (`dialogs/layers.rs`).
    pub(crate) layers: crate::dialogs::layers::LayersState,
    /// The Define Shape Data dialog and the question a drop asks, while they are open (`shape_data.rs`).
    pub(crate) shape_data: crate::dialogs::shape_data::DataState,
    /// The Automatic Link wizard and the question before a link takes another's place, while they are open (`features/data/link_wizard.rs`).
    pub(crate) link_data: crate::features::data::link_wizard::LinkDataState,
    /// Refresh Data, Configure Refresh, the trust question, the Refresh Conflicts pane's list and Select Matching Row, while they are open (`features/data/refresh.rs`, `configure_refresh.rs`, `refresh_conflicts.rs`).
    pub(crate) refresh: crate::features::data::refresh::RefreshState,
    /// The ShapeSheet windows: the tabs of the sheet area, where it docks, the view toggles and the focus (`sheet/`).
    pub sheet: crate::sheet::SheetState,
    /// The Snap & Glue dialog, while it is open (`dialogs/snap.rs`).
    pub(crate) snap_dialog: Option<crate::dialogs::snap::SnapDialog>,
    /// The Zoom dialog, while it is open (`dialogs/zoom.rs`).
    pub zoom_dialog: Option<crate::dialogs::zoom::ZoomDialog>,
    /// The Reports dialog, while it is open (`dialogs/reports.rs`).
    pub(crate) reports_dialog: Option<crate::dialogs::reports::ReportsDialog>,
    /// Compare Drawings: the dialog, the last comparison the Compare pane shows, and the threads of its choosers (`features/compare.rs`).
    pub(crate) compare: crate::features::compare::CompareUi,
    /// Quick Import and the Data Selector while one is open, the choosers of the files they read and the files used before (`features/data/file.rs`).
    pub(crate) data: crate::features::data::file::DataUi,
    /// What the Run Report step keeps for the session: the format, the separator, the pages and the folder last written to (`reports_run.rs`).
    pub report_run: crate::dialogs::reports_run::Choices,
    /// The Ruler & Grid dialog, while it is open (`dialogs/ruler_grid.rs`).
    pub(crate) ruler_grid: Option<crate::dialogs::ruler_grid::RulerGridDialog>,
    /// The Offset dialog, while it is open (`dialogs/operations.rs`).
    pub(crate) offset_dialog: Option<crate::dialogs::operations::OffsetDialog>,
    /// The Fit Curve dialog, while it is open (`dialogs/operations.rs`).
    pub fit_dialog: Option<crate::dialogs::operations::FitCurveDialog>,
    /// The Array Shapes dialog, while it is open (`features/array.rs`).
    pub(crate) array: Option<crate::features::array::ArrayDialog>,
    /// The Move Shapes dialog, while it is open (`features/move_shapes.rs`).
    pub(crate) move_shapes: Option<crate::features::move_shapes::MoveDialog>,
    /// Whether the Move Shapes dialog was last left on Distance/Angle, the choice it opens with for the rest of the session (`features/move_shapes.rs`).
    pub move_polar: bool,
    /// The Distribute Shapes dialog, while it is open (`features/distribute.rs`).
    pub(crate) distribute: Option<crate::features::distribute::DistributeDialog>,
    /// The Configure Layout and Spacing Options dialogs, and the page breaks last read (`features/relayout.rs`).
    pub(crate) relayout: crate::features::relayout::RelayoutState,
    /// The Third-party licences window, while it is open (`licenses.rs`).
    pub(crate) licenses: Option<crate::window::licenses::LicensesWindow>,
    /// The Find or Replace dialog, while it is open, and the searches it keeps (`dialogs/find.rs`).
    pub(crate) find: crate::dialogs::find::FindState,
    /// The engine's answers to whether each shape operation can run on the shapes selected (`operations.rs`).
    pub(crate) shape_ops: crate::features::operations::OpsState,
    /// What the engine said of the edges of the shapes selected, for the keys and rows that double and halve connection points (`edit/connectors/conn_edges.rs`).
    pub(crate) points: crate::edit::connectors::conn_edges::PointsView,
    /// What the last doubling or halving says, put in the status bar once the window command that made it has ended (`DiacraftApp::execute`).
    pub points_note: Option<String>,
    /// The least distance between the points a doubling makes, in paper inches (File, Options, Advanced; `window.connectionMinGap`), **for a window with no settings**: a window with
    /// a profile keeps it in `InterfacePrefs::connection_min_gap` and never reads this. Read and written only through `DiacraftApp::connection_min_gap` and `set_connection_min_gap`,
    /// and not in a drawing.
    pub connection_min_gap: f64,
    /// Show New screen on launch (File, Options, Advanced; `window.newScreenOnLaunch`), **for a window with no settings**, as `connection_min_gap` is: a window with a profile keeps
    /// it in `InterfacePrefs::new_screen_on_launch`.
    pub new_screen_on_launch: bool,
    /// Collapse the Search box by default, **for a window with no settings**, as `connection_min_gap` is: a window with a profile keeps it in
    /// `InterfacePrefs::collapse_search`. Read and written only through `DiacraftApp::search_collapsed` and `set_search_collapsed`.
    pub collapse_search: bool,
    /// The ScreenTip style, Show other ScreenTips and Show shortcut keys in ScreenTips, **for a window with no settings**, as `connection_min_gap` is: a window with a
    /// profile keeps them in `InterfacePrefs`. Read and written only through `DiacraftApp::screentip_style`, `other_tips` and `tip_keys` and their setters (`help/tips.rs`).
    pub(crate) screentip_style: crate::help::ScreenTipStyle,
    pub(crate) other_tips_off: bool,
    pub(crate) tip_keys_off: bool,
    /// The key that shows KeyTips on a Mac (File, Options, Advanced; `window.macKeyTips`), **for a window with no settings**, as `connection_min_gap` is: a window with a profile keeps
    /// it in `InterfacePrefs::mac_keytips`.
    pub(crate) mac_keytips: crate::ribbon::keytips::MacKeyTips,
    /// The Options dialog, while it is open (`options_dialog.rs`).
    pub(crate) options_dialog: Option<crate::backstage::options_dialog::OptionsDialog>,
    pub(crate) doc_properties: Option<crate::backstage::doc_properties::DocProperties>,
    /// The Info page of the File view: the summary fields as typed.
    pub(crate) info: crate::backstage::doc_properties::InfoPage,
    /// The heading of the File > New page on view, and the templates it lists (`new_page.rs`).
    pub(crate) new_page: crate::backstage::new_page::NewPageState,
    /// The splash popup or the About panel, while it is up (`splash.rs`).
    pub splash: Option<crate::window::splash::Splash>,
    /// The page's colour palette, read for a drawing, a revision and a page (`ribbon/palette.rs`).
    pub(crate) palette: Option<((u64, u64, u32), Arc<crate::ribbon::palette::PaletteView>)>,
    /// The Recent Colors of the palettes, newest first and ten at most: kept while the window is open.
    pub recent_colours: Vec<diacraft_engine::formatting::Rgb>,
    /// The Colors dialog (More Colors...), while it is open (`dialogs/colors.rs`).
    pub(crate) colors_dialog: Option<crate::dialogs::colors::ColorsDialog>,
    /// The New Theme Colors or Edit Theme Colors dialog, while it is open (`dialogs/theme_colours.rs`).
    pub(crate) theme_colours: Option<crate::dialogs::theme_colours::ThemeColoursDialog>,
    /// The Edit Item dialog of a data graphic, while it is open (`features/data/graphic_item.rs`).
    pub(crate) data_graphic_item: Option<crate::features::data::graphic_item::DataGraphicItemDialog>,
    /// The Edit Data Graphic or New Data Graphic dialog, while it is open (`features/data/graphic_edit.rs`).
    pub(crate) data_graphic_edit: Option<crate::features::data::graphic_edit::DataGraphicEditDialog>,
    /// The Configure Callout dialog of a data callout, while it is open (`features/data/callout_fields.rs`).
    pub(crate) callout_fields: Option<crate::features::data::callout_fields::CalloutFieldsDialog>,
    /// The Calendar, Gantt Chart or Timeline dialog of a Schedule stencil's shape, while it is open (`dialogs/schedule.rs`).
    pub(crate) schedule_dialog: Option<crate::dialogs::schedule::ScheduleDialog>,
    /// The theme or variant shown on the page while a tile is under the pointer (`theme_preview.rs`).
    pub(crate) theme_preview: crate::features::theme_preview::ThemePreview,
    /// Presentation Mode, while it is on (`presentation.rs`).
    pub(crate) presentation: Option<crate::canvas::presentation::Presentation>,
    /// What the window asks of the system on its next pass for Presentation Mode: full screen as it starts, the window as it was as it ends (`presentation.rs`).
    pub(crate) presentation_ask: Option<crate::canvas::presentation::Ask>,
}

/// What the drawing area drew in a frame: for tests and for `ui.inspect`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CanvasReport {
    /// The page's rectangle on the screen, in points.
    pub page: Option<Rect>,
    /// How many grid lines were drawn, across and down.
    pub grid_lines: (usize, usize),
    /// The grid drawn on each axis (`[x, y]`): its finest lines, how many make a major and which gray each takes; `None` on an axis
    /// with no line, or with the grid off.
    pub grid: [Option<diacraft_engine::snap::GridLook>; 2],
    /// Whether the rulers were drawn.
    pub rulers: bool,
    /// How many page break lines were drawn, across the page and down it.
    pub page_breaks: (usize, usize),
    /// The picture of the page that was laid over the grid, if there was one.
    pub picture: Option<PictureReport>,
    /// The picture is the preview of a theme or a variant under the pointer, drawn from a copy of the drawing (`theme_preview.rs`), and not the page's own.
    pub preview: bool,
}

/// The picture of a page, as the last frame laid it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PictureReport {
    /// Its size in pixels.
    pub size: [usize; 2],
    /// How many of its pixels are not clear.
    pub lit: usize,
    /// It was drawn within the short limits of a view that was moving, and is to be drawn again at rest.
    pub rough: bool,
}

impl Default for UiState {
    #[expect(clippy::too_many_lines, reason = "value table: one field a line")]
    fn default() -> Self {
        UiState {
            tab: FIRST_TAB.to_owned(),
            ribbon_collapsed: false,
            shapes_collapsed: false,
            show_grid: NEW_DRAWING_VIEW.grid,
            scaling: 1.0,
            show_rulers: NEW_DRAWING_VIEW.rulers,
            show_guides: NEW_DRAWING_VIEW.guides,
            show_connection_points: NEW_DRAWING_VIEW.connection_points,
            enable_autoconnect: true,
            select_partial: false,
            status_bar: crate::window::status_menu::StatusBarPrefs::default(),
            status_language: None,
            select_by_type: None,
            protection: None,
            behavior: None,
            insert: crate::insert::picture::InsertState::default(),
            comments: crate::features::comments::CommentsUi::default(),
            change_note: None,
            lock_note: None,
            follow_note: None,
            copy_note: None,
            repeat_plants: None,
            break_master: None,
            exec_depth: 0,
            logged_file_dialog: None,
            choosers: crate::files::chooser::Choosers::default(),
            freeform_smoothing: diacraft_engine::draw::pen::DEFAULT_SMOOTHING,
            windows_seen: None,
            developer_tab: false,
            developer_mode: false,
            language: crate::window::i18n::LanguageState::default(),
            page: None,
            views: HashMap::new(),
            backstage: None,
            open_place: OpenPlace::Recent,
            home_tab: crate::backstage::recent::ListTab::Recent,
            recent_focus_first: false,
            recent_read: false,
            theme: Theme::Light,
            new_count: 0,
            generation: 0,
            canvas_rect: None,
            tab_scrolled_to: None,
            report: CanvasReport::default(),
            page_resize_label: None,
            page_reads: Default::default(),
            pictures: Pictures::new(),
            edit: EditState::default(),
            drawing_views: crate::window::drawing_views::DrawingViews::new(),
            stencils: StencilState::default(),
            format: crate::features::format::FormatState::default(),
            system_copy: None,
            ribbon_body: None,
            status_language_rect: None,
            proof: Default::default(),
            fold_card: None,
            mini: crate::ribbon::mini_toolbar::MiniToolbar::default(),
            touch: crate::canvas::touch::TouchState::default(),
            keytips: crate::ribbon::keytips::KeyTips::default(),
            print: crate::backstage::print::PrintState::default(),
            page_setup: crate::dialogs::page_setup::PageSetupState::default(),
            design: crate::ribbon::design::DesignState::default(),
            kept_verdicts: crate::features::kept_verdicts::KeptVerdicts::default(),
            rule_rows: crate::ribbon::rule_rows::KeptRows::default(),
            scheme_tiles: crate::ribbon::scheme_tiles::SchemeTiles::default(),
            page_designs: crate::features::page_design::Pictures::default(),
            org_styles: crate::features::org::style::Gallery::default(),
            org_families: crate::features::org::family::Gallery::default(),
            org_auto_layout: true,
            org_arrange: None,
            data_graphics: crate::features::data::graphic::DataGraphicsState::default(),
            container: crate::features::container::ContainerView::default(),
            swimlane: crate::features::swimlane::SwimlaneView::default(),
            swimlane_pictures: crate::features::swimlane::StylePictures::default(),
            org: crate::features::org::OrgView::default(),
            callouts: crate::ribbon::callouts::CalloutsState::default(),
            quick: crate::features::format_fx::QuickState::default(),
            tabs: crate::window::page_tabs::TabsState::default(),
            panes: crate::panes::PanesState::default(),
            external_data: Default::default(),
            help: crate::help::HelpState::default(),
            stencil_files: crate::host::stencil_host::Fetching::default(),
            search: crate::help::SearchState::default(),
            text_dialog: None,
            layers: Default::default(),
            shape_data: Default::default(),
            link_data: Default::default(),
            refresh: Default::default(),
            sheet: Default::default(),
            snap_dialog: None,
            zoom_dialog: None,
            reports_dialog: None,
            compare: crate::features::compare::CompareUi::default(),
            data: Default::default(),
            report_run: Default::default(),
            ruler_grid: None,
            offset_dialog: None,
            fit_dialog: None,
            array: None,
            move_shapes: None,
            move_polar: false,
            distribute: None,
            relayout: crate::features::relayout::RelayoutState::default(),
            licenses: None,
            find: Default::default(),
            shape_ops: Default::default(),
            points: Default::default(),
            points_note: None,
            connection_min_gap: diacraft_engine::draw::conn_points::DEFAULT_MIN_GAP,
            new_screen_on_launch: false,
            collapse_search: false,
            screentip_style: Default::default(),
            other_tips_off: false,
            tip_keys_off: false,
            mac_keytips: Default::default(),
            options_dialog: None,
            doc_properties: None,
            info: crate::backstage::doc_properties::InfoPage::default(),
            new_page: Default::default(),
            splash: None,
            palette: None,
            recent_colours: Vec::new(),
            colors_dialog: None,
            theme_colours: None,
            data_graphic_item: None,
            data_graphic_edit: None,
            callout_fields: None,
            schedule_dialog: None,
            theme_preview: crate::features::theme_preview::ThemePreview::new(),
            presentation: None,
            presentation_ask: None,
        }
    }
}
