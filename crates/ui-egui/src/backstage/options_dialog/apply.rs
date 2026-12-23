//! The phases of applying the Options dialog: parsing the typed boxes and sending the chosen settings.

use serde_json::{Value, json};

use super::{OptionsDialog, parse_min_gap, parse_recent_count};
use crate::app::DiacraftApp;
use crate::ribbon::keytips::MacKeyTips;

/// The values parsed from the boxes typed in: the minimum distance in inches and the number of recent drawings.
pub(super) struct TypedOptions {
    pub(super) gap: Option<f64>,
    pub(super) recent: Option<u32>,
}

/// What OK refuses, and the box whose words say why.
pub(super) enum TypedRefusal {
    Gap(String),
    Recent(String),
}

/// The settings OK sends after the dialog closes: each change and what its box showed before and now.
pub(super) struct StoredOptions {
    pub(super) mac_keytips: Option<MacKeyTips>,
    pub(super) recent: Option<u32>,
    pub(super) tips: Option<bool>,
    pub(super) new_screen: Option<bool>,
    pub(super) developer_mode: Option<bool>,
    pub(super) start: bool,
    pub(super) now: bool,
    pub(super) partial_start: bool,
    pub(super) partial: bool,
    pub(super) gap: Option<f64>,
}

/// Parses the typed boxes that changed, the minimum distance first and the number of recent drawings after it. → their values, or the first refusal.
pub(super) fn typed_options(dialog: &OptionsDialog) -> Result<TypedOptions, TypedRefusal> {
    let gap =
        if dialog.min_gap.trim() != dialog.min_gap_start.trim() { Some(parse_min_gap(&dialog.min_gap).map_err(TypedRefusal::Gap)?) } else { None };
    let recent = if dialog.recent.trim() != dialog.recent_start.trim() {
        Some(parse_recent_count(&dialog.recent).map_err(TypedRefusal::Recent)?)
    } else {
        None
    };
    Ok(TypedOptions { gap, recent })
}

/// Sends the proofing, language and ScreenTip changes OK chose, saying why if a command refuses.
pub(super) fn send_option_commands(
    app: &mut DiacraftApp,
    proofing_change: Option<(&'static str, Value)>,
    language_changes: Vec<(&'static str, Value)>,
    tip_changes: Vec<(&'static str, Value)>,
) {
    for (command, params) in proofing_change.into_iter().chain(language_changes).chain(tip_changes) {
        if let Err(e) = app.execute(command, &params) {
            app.set_notice(&e.to_string());
        }
    }
}

/// Sends the settings stored after the dialog closes, one command for each that changed.
pub(super) fn store_options(app: &mut DiacraftApp, options: StoredOptions) {
    let StoredOptions { mac_keytips, recent, tips, new_screen, developer_mode, start, now, partial_start, partial, gap } = options;
    if let Some(choice) = mac_keytips
        && let Err(e) = app.execute("window.macKeyTips", &json!({"key": choice.word()}))
    {
        app.set_notice(&e.to_string());
    }
    if let Some(count) = recent
        && let Err(e) = app.execute("window.recentNumber", &json!({"count": count}))
    {
        app.set_notice(&e.to_string());
    }
    if let Some(shown) = tips
        && let Err(e) = app.execute("window.shapesTips", &json!({"shown": shown}))
    {
        app.set_notice(&e.to_string());
    }
    if let Some(on) = new_screen
        && let Err(e) = app.execute("window.newScreenOnLaunch", &json!({"on": on}))
    {
        app.set_notice(&e.to_string());
    }
    if let Some(on) = developer_mode
        && let Err(e) = app.execute("window.developerMode", &json!({"on": on}))
    {
        app.set_notice(&e.to_string());
    }
    if start != now
        && let Err(e) = app.execute("window.developer", &json!({"on": now}))
    {
        app.set_notice(&e.to_string());
    }
    if partial_start != partial
        && let Err(e) = app.execute("window.selectPartially", &json!({"on": partial}))
    {
        app.set_notice(&e.to_string());
    }
    if let Some(inches) = gap
        && let Err(e) = app.execute("window.connectionMinGap", &json!({"inches": inches}))
    {
        app.set_notice(&e.to_string());
    }
}
