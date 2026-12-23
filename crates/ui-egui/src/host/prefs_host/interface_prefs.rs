//! `[interface]`: the settings of the window that are not the engine's.

use diacraft_engine::draw::conn_points::{DEFAULT_MIN_GAP, MAX_MIN_GAP, MIN_MIN_GAP};
use diacraft_units::Unit;
use serde::{Deserialize, Serialize};

use crate::help::ScreenTipStyle;
use crate::panes::external_data::DataDock;
use crate::panes::measure::length_text;
use crate::ribbon::keytips::MacKeyTips;
use crate::window::i18n::{RegionalFormat, names_a_language};

/// The minutes between recovery copies at first (File, Options, Save; lists AutoRecover's value, every 10 minutes).
pub(crate) const DEFAULT_RECOVERY_MINUTES: u16 = 10;

/// The most minutes between recovery copies: the Save page's box takes 1 to this, and the command 0 (no copies) to this (0 to 120).
pub(crate) const MOST_RECOVERY_MINUTES: u16 = 120;

/// `[interface]`: the settings of the window that are not the engine's. Fields are added here by the designs that need them, each with
/// `#[serde(default)]` and a default, so that a field added changes nothing in the store; a key a build does not know stays in the file.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct InterfacePrefs {
    /// The language of the window's words (File, Options, Language; `window.displayLanguage`): `auto`, which follows the system's preferred languages (English when none
    /// matches), or the code of an offered language (`en`, `de`). A file that has none reads `auto`. It is separate from the drawing's text language.
    pub language: String,
    /// How the dates of print headers and footers are written (File, Options, Language; `window.regionalFormat`): `system`, by the system's regional settings, or
    /// `language`, by the language the window is shown in. A file that has none reads `system`. A word it does not know is `system`, and said.
    pub region: String,
    /// The least distance between the points a doubling of connection points makes, in paper inches, from [`MIN_MIN_GAP`] to [`MAX_MIN_GAP`] (File, Options, Advanced;  `window.connectionMinGap`).
    /// A file that has none reads the default, 3 mm.
    pub connection_min_gap: f64,
    /// Show Shapes window ScreenTips (File, Options, Advanced; `window.shapesTips`): a master's tile shows its name in a tooltip. A file that has none
    /// reads the default, on.
    pub shapes_window_tips: bool,
    /// Show this number of Recent Documents (File, Options, Advanced; `window.recentNumber`): how many recent drawings the list keeps, 0 to
    /// `crate::recent_menu::MOST_RECENT_COUNT`; 0 keeps none, and the favourites stay. A file that has none reads the default, 50.
    pub recent_count: u32,
    /// Show New screen on launch (File, Options, Advanced; `window.newScreenOnLaunch`): the next start shows the File view on Home, with the new blank drawing behind it.
    /// A file that has none reads the default, off.
    pub new_screen_on_launch: bool,
    /// Show KeyTips with, on a Mac (File, Options, Advanced; `window.macKeyTips`): `off`, `option` or `shift_option`. A file that
    /// has none reads the default, off. A word it does not know is off, and said.
    pub mac_keytips: String,
    /// Save AutoRecover information every this many minutes (File, Options, Save; `window.recoveryInterval`): how often the desktop program writes a recovery copy of a drawing with
    /// unsaved changes, 0 to `MOST_RECOVERY_MINUTES`; 0 writes none (the Save page's box is clear). A file that has none reads the default, ten. The browser writes none.
    pub recovery_minutes: u16,
    /// `[interface.status_bar]`: which items of Customize Status Bar are ticked (a right click on the bar; `window.statusBar`). A file that has none of a key
    /// reads that item's first-run state: ticked, but for Pan & Zoom Window.
    pub(crate) status_bar: crate::window::status_menu::StatusBarPrefs,
    /// The newest version of DiaCraft whose window this person has started (`help/update.rs`), as `0.2.7`, or empty before the first: the start of a
    /// newer one says so once. A file that has none reads the default, empty.
    pub last_seen_version: String,
    /// The commands last run from the title bar's search box, newest first: ids of controls and commands, at most five, each at most 64 bytes.
    /// A file that has none reads none, and an id the window no longer knows is dropped when it is read.
    pub recent_search: Vec<String>,
    /// The files the Data Selector and Quick Import offer again from the arrow of their path box (`features/data/file/recent.rs`): the files imported before, newest first, at most ten, as typed
    /// or chosen. A file that no longer exists stays. A file that has none reads none, and an entry that is empty, too long, repeated or past the tenth is dropped when it is read. The
    /// desktop program keeps and reads the list; the browser keeps the files of its own run only and writes none.
    pub data_files: Vec<String>,
    /// Collapse the Search box by default (File, Options, General): the title bar's search box shrinks to a magnifier. A file that has none reads
    /// the default, off. Read and written through `DiacraftApp::search_collapsed` and
    /// [`DiacraftApp::set_search_collapsed`](crate::app::DiacraftApp::set_search_collapsed).
    pub collapse_search: bool,
    /// The ScreenTip style (File, Options, General; `window.screentipStyle`): `descriptions`, `names` or `none`. A file that has none reads
    /// the default, `descriptions`. A word it does not know is `descriptions`, and said.
    pub screentip_style: String,
    /// Show other ScreenTips (File, Options, Advanced; `window.otherTips`): the tips that neither the ScreenTip style nor Show Shapes window ScreenTips governs. A
    /// file that has none reads the default, on.
    pub other_tips: bool,
    /// Show shortcut keys in ScreenTips (File, Options, Advanced; `window.tipKeys`): a tip's title says its key. A file that has none reads the default, on.
    pub tip_keys: bool,
    /// Where the External Data window was docked last (its header menu, `window.externalData`): `bottom`, below the drawing, or `right`, a pane of the right dock. A
    /// new window docks it there. A file that has none reads the default, `bottom`. A word it does not know is `bottom`, and said.
    pub external_data_dock: String,
    /// Run in developer mode (File, Options, Advanced; `window.developerMode`): the program's own setting, never written into a drawing. A file that has none reads the
    /// default, off. Read and written through [`DiacraftApp::developer_mode`](crate::app::DiacraftApp::developer_mode) and
    /// `DiacraftApp::set_developer_mode`.
    pub developer_mode: bool,
}

impl InterfacePrefs {
    /// Brings every value into range, and says, in words for the person, what it changed: nothing for values in range.
    pub(super) fn bring_into_range(&mut self) -> Vec<String> {
        let mut notes = Vec::new();
        if self.recovery_minutes > MOST_RECOVERY_MINUTES {
            self.recovery_minutes = MOST_RECOVERY_MINUTES;
            notes.push(format!("the AutoRecover interval was more than {MOST_RECOVERY_MINUTES} minutes; it is {MOST_RECOVERY_MINUTES} now"));
        }
        if !names_a_language(&self.language) {
            notes.push(format!(
                "the language of the window's words (interface.language) was not auto or a language code such as de or pt-BR; it is {} now",
                diacraft_i18n::DEFAULT_SETTING
            ));
            self.language = diacraft_i18n::DEFAULT_SETTING.to_owned();
        }
        if RegionalFormat::from_word(&self.region).is_none() {
            let [system, language] = [RegionalFormat::System.word(), RegionalFormat::DisplayLanguage.word()];
            notes.push(format!("how dates are written (interface.region) was not {system} or {language}; it is {system} now"));
            self.region = system.to_owned();
        }
        let min_gap = bounded_min_gap(self.connection_min_gap);
        if min_gap != self.connection_min_gap {
            self.connection_min_gap = min_gap;
            notes.push(format!(
                "the minimum distance between doubled connection points (interface.connection_min_gap) was not a distance {}; it is {} now",
                crate::edit::min_gap_range(),
                length_text(min_gap, Unit::Millimetre)
            ));
        }
        let most = crate::backstage::recent_menu::MOST_RECENT_COUNT;
        if self.recent_count > most {
            notes.push(format!(
                "the number of recent drawings (interface.recent_count) was {}, more than the {most} the list keeps; it is {most} now",
                self.recent_count
            ));
            self.recent_count = most;
        }
        if MacKeyTips::from_word(&self.mac_keytips).is_none() {
            let [off, option, shift_option] = MacKeyTips::WORDS;
            notes.push(format!(
                "the key that shows KeyTips on a Mac (interface.mac_keytips) was not {off}, {option} or {shift_option}; it is {off} now"
            ));
            self.mac_keytips = off.to_owned();
        }
        if !self.last_seen_version.is_empty() && crate::help::update::version_of(&self.last_seen_version).is_none() {
            notes.push("the version of DiaCraft last started (interface.last_seen_version) was not a version; it is forgotten".to_owned());
            self.last_seen_version.clear();
        }
        if ScreenTipStyle::from_word(&self.screentip_style).is_none() {
            let [descriptions, names, none] = ScreenTipStyle::ALL.map(ScreenTipStyle::word);
            notes
                .push(format!("the ScreenTip style (interface.screentip_style) was not {descriptions}, {names} or {none}; it is {descriptions} now"));
            self.screentip_style = descriptions.to_owned();
        }
        let files = crate::features::data::file::tidy_files(&self.data_files);
        if files != self.data_files {
            notes.push(format!(
                "the files the Data Selector offers again (interface.data_files) held entries that are empty, too long, repeated or past the {} it keeps; they are dropped",
                crate::features::data::file::MOST_RECENT
            ));
            self.data_files = files;
        }
        if DataDock::from_word(&self.external_data_dock).is_none() {
            let (bottom, right) = (DataDock::Bottom.word(), DataDock::Right.word());
            notes.push(format!(
                "the place of the External Data window (interface.external_data_dock) was not {bottom} or {right}; it is {bottom} now"
            ));
            self.external_data_dock = bottom.to_owned();
        }
        notes
    }
}

impl Default for InterfacePrefs {
    fn default() -> InterfacePrefs {
        InterfacePrefs {
            language: diacraft_i18n::DEFAULT_SETTING.to_owned(),
            region: RegionalFormat::default().word().to_owned(),
            connection_min_gap: DEFAULT_MIN_GAP,
            shapes_window_tips: true,
            recent_count: crate::backstage::recent_menu::DEFAULT_RECENT_COUNT,
            new_screen_on_launch: false,
            mac_keytips: MacKeyTips::default().word().to_owned(),
            recovery_minutes: DEFAULT_RECOVERY_MINUTES,
            status_bar: crate::window::status_menu::StatusBarPrefs::default(),
            last_seen_version: String::new(),
            recent_search: Vec::new(),
            data_files: Vec::new(),
            collapse_search: false,
            screentip_style: ScreenTipStyle::default().word().to_owned(),
            other_tips: true,
            tip_keys: true,
            external_data_dock: DataDock::default().word().to_owned(),
            developer_mode: false,
        }
    }
}

/// `inches` as a minimum distance the setting takes: the nearest end of the range for a number outside it, and the default for one that is no number (a file may say `nan`).
fn bounded_min_gap(inches: f64) -> f64 {
    if inches.is_finite() { inches.clamp(MIN_MIN_GAP, MAX_MIN_GAP) } else { DEFAULT_MIN_GAP }
}
