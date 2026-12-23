//! The window commands of the program and its views: windows, full screen, KeyTips, the File view, document properties and the program's settings.

use diacraft_engine::{EngineError, Result, shown};
use serde_json::{Map, Value};

use super::{backstage_page, bad, flag, optional_whole, text};
use crate::app::DiacraftApp;
use crate::state::BackstagePage;

impl DiacraftApp {
    /// Whether the program or view command `id` can run now, and if not why; `None` for an id of another area.
    pub(super) fn app_views_enabled(&self, id: &str) -> Option<std::result::Result<(), String>> {
        Some(match id {
            // The detail of a template and the pane of a sample make the drawing with `file.new`.
            "window.templateDetail" | "window.sampleDetail" => self.command_enabled("file.new"),
            // The Custom Properties dialog sends `document.set_properties`, which needs a document.
            "window.customProperties" => self.command_enabled("document.set_properties"),
            // The browser version's own commands (`page_host.rs`): they need the page of a browser.
            "app.ownWindow" => self.own_window_enabled(),
            "window.fullScreen" => self.full_screen_enabled(),
            "app.closeWindow" => self.close_window_enabled(),
            // Presentation Mode (`presentation.rs`): with a drawing, and not from the File view or a dialog.
            "window.presentation" => self.presentation_enabled(),
            // Several views of the drawing (`drawing_views.rs`): with a drawing, and with the room the limits leave.
            "window.newView" | "window.showView" | "window.nextView" | "window.previousView" | "window.closeView" => self.view_command_enabled(id),
            // The ribbon's KeyTips (`ribbon/keytips.rs`): where a key shows them, with no dialog or Presentation Mode over the window, and shown from nothing not over the File view.
            "window.keyTips" => self.keytips_enabled(),
            "window.macKeyTips" => self.mac_keytips_enabled(),
            // The Open page is the desktop's: in the browser version Ctrl+O is the page's chooser, which this command does not open (a program's call opens no dialog).
            "window.openView" => self.open_view_enabled(),
            // Recover Drawings lists the copies a start found: with none, it is greyed in the File view and refused here.
            #[cfg(not(target_arch = "wasm32"))]
            "window.recover" => self.recover_verdict(),
            _ => return None,
        })
    }

    /// Runs the program or view command `id`; `None` for an id of another area.
    pub(super) fn app_views_command(&mut self, id: &str, p: &Map<String, Value>) -> Result<Option<Value>> {
        match id {
            "window.customProperties" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.ui.doc_properties = None;
                } else {
                    self.open_custom_properties()?;
                }
            }
            #[cfg(not(target_arch = "wasm32"))]
            "window.recover" => self.show_recovery(),
            "window.backstage" => {
                let page = backstage_page(id, text(id, p, "page")?)?;
                if (page == Some(BackstagePage::Print) && !self.can_open_print())
                    || (page == Some(BackstagePage::Info) && self.session().document().is_none())
                {
                    return Err(EngineError::Disabled { cmd: id.to_owned(), reason: "no document open".to_owned() });
                }
                if page == Some(BackstagePage::Open) && self.browser_files() {
                    return Err(EngineError::Disabled { cmd: id.to_owned(), reason: "the browser version has no Open page".to_owned() });
                }
                self.ui.new_page.close_detail();
                self.ui.backstage = page;
            }
            "window.openView" => self.show_open_page(),
            "window.recent" => return self.recent_command(p).map(Some),
            "window.templateDetail" => self.template_detail_command(p)?,
            "window.sampleDetail" => self.sample_detail_command(p)?,
            "window.keyTips" => self.set_keytips(flag(id, p, "show")?),
            "window.macKeyTips" => {
                let word = text(id, p, "key")?;
                let choice = crate::ribbon::keytips::MacKeyTips::from_word(word).ok_or_else(|| {
                    let [off, option, shift_option] = crate::ribbon::keytips::MacKeyTips::WORDS;
                    bad(id, format!("`key` must be {off}, {option} or {shift_option}"))
                })?;
                self.set_mac_keytips(choice);
            }
            "app.about" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.close_splash();
                } else {
                    self.show_about();
                }
            }
            "app.feedback" => return self.feedback_command(p).map(Some),
            "app.ownWindow" => self.run_own_window(),
            "window.fullScreen" => self.run_full_screen(flag(id, p, "on")?),
            "app.closeWindow" => self.ask_to_close(),
            "window.presentation" => self.run_presentation(flag(id, p, "on")?),
            "window.newView" | "window.showView" | "window.nextView" | "window.previousView" | "window.closeView" => self.run_view_command(id, p)?,
            "app.licenses" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.close_licenses();
                } else {
                    // The About panel hands over to the window: both are modals, and the window is the one that is wanted.
                    self.close_splash();
                    self.open_licenses();
                }
            }
            _ => return Ok(None),
        }
        Ok(Some(self.window_state()))
    }

    /// Runs the command `id` that changes a setting of the program; `None` for an id of another area.
    pub(super) fn preferences_command(&mut self, id: &str, p: &Map<String, Value>) -> Result<Option<Value>> {
        match id {
            "window.ribbon" => self.ui.ribbon_collapsed = flag(id, p, "collapsed")?.unwrap_or(!self.ui.ribbon_collapsed),
            "window.screentipStyle" => {
                let style = crate::help::ScreenTipStyle::from_word(text(id, p, "style")?)
                    .ok_or_else(|| bad(id, "`style` must be descriptions, names or none"))?;
                self.set_screentip_style(style);
            }
            "window.otherTips" => {
                let shown = flag(id, p, "shown")?.unwrap_or(!self.other_tips());
                self.set_other_tips(shown);
            }
            "window.tipKeys" => {
                let shown = flag(id, p, "shown")?.unwrap_or(!self.tip_keys());
                self.set_tip_keys(shown);
            }
            "window.recentNumber" => {
                let most = crate::backstage::recent_menu::MOST_RECENT_COUNT;
                let wrong = || bad(id, format!("`count` must be a whole number from 0 to {most}"));
                let count = optional_whole(id, p, "count").map_err(|_| wrong())?.filter(|n| *n <= most).ok_or_else(wrong)?;
                self.set_recent_count(count);
            }
            #[cfg(not(target_arch = "wasm32"))]
            "window.recoveryInterval" => {
                let wrong = || bad(id, "minutes must be a whole number from 0 to 120");
                let minutes = optional_whole(id, p, "minutes")
                    .map_err(|_| wrong())?
                    .filter(|value| *value <= u32::from(crate::host::prefs_host::MOST_RECOVERY_MINUTES))
                    .and_then(|value| u16::try_from(value).ok())
                    .ok_or_else(wrong)?;
                self.set_recovery_interval(minutes);
            }
            "window.displayLanguage" => self.set_display_language(text(id, p, "code")?).map_err(|words| bad(id, words))?,
            "window.regionalFormat" => {
                let format = crate::window::i18n::RegionalFormat::from_word(text(id, p, "format")?)
                    .ok_or_else(|| bad(id, "`format` must be system or language"))?;
                self.set_regional_format(format);
            }
            "window.newScreenOnLaunch" => {
                let on = flag(id, p, "on")?.unwrap_or(!self.new_screen_on_launch());
                self.set_new_screen_on_launch(on);
            }
            "window.statusBar" => {
                let name = text(id, p, "item")?;
                let item = crate::window::status_menu::StatusItem::find(name)
                    .ok_or_else(|| bad(id, format!("`item` must be an item of the Customize Status Bar menu, not `{}`", shown(name, 40))))?;
                self.turn_status_item(item, flag(id, p, "shown")?);
            }
            "window.tab" => self.open_tab(text(id, p, "tab")?)?,
            "window.theme" => {
                self.ui.theme = match text(id, p, "theme")? {
                    "light" => egui::Theme::Light,
                    "dark" => egui::Theme::Dark,
                    other => return Err(bad(id, format!("`theme` must be light or dark, not `{}`", shown(other, 32)))),
                };
            }
            "window.developer" => {
                self.ui.developer_tab = flag(id, p, "on")?.unwrap_or(!self.ui.developer_tab);
                if !self.ui.developer_tab && self.ui.tab == "Developer" {
                    self.ui.tab = crate::state::FIRST_TAB.to_owned();
                }
            }
            "window.developerMode" => {
                let on = flag(id, p, "on")?.unwrap_or(!self.developer_mode());
                self.set_developer_mode(on);
            }
            "window.options" => self.options_window(id, p)?,
            _ => return Ok(None),
        }
        Ok(Some(self.window_state()))
    }

    /// `window.options {tab?, close?}`: opens the Options dialog on the tab named, or closes it.
    fn options_window(&mut self, id: &str, p: &Map<String, Value>) -> Result<()> {
        if flag(id, p, "close")?.unwrap_or(false) {
            self.close_options_dialog();
        } else {
            let name = text(id, p, "tab")?;
            let tab = crate::backstage::options_dialog::OptionsTab::from_name(name).ok_or_else(|| {
                let names: Vec<&str> = crate::backstage::options_dialog::OptionsTab::ALL.iter().map(|tab| tab.name()).collect();
                bad(id, format!("no tab `{}`; the tabs that work are: {}", shown(name, 32), names.join(", ")))
            })?;
            self.open_options_dialog(tab);
        }
        Ok(())
    }
}
