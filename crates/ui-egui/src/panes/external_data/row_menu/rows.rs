//! The five groups of the External Data row menu, between its separators.

use egui::Ui;
use egui::containers::menu::SubMenu;

use super::{Choice, Facts, MENU_WIDTH, Row, Trail, list_config};
use crate::app::DiacraftApp;
use crate::window::theme::Tokens;
use crate::window::widgets;

/// The first group: Select All.
pub(super) fn select_all(app: &mut DiacraftApp, ui: &mut Ui, t: &Tokens, facts: &Facts) -> Option<Choice> {
    let mut chosen = None;
    if app.external_data_plain_row(ui, t, "select_all", "Select All", facts.select_all, None) {
        chosen = Some(Choice::SelectAll);
    }
    chosen
}

/// Data Graphic Fields, Link to Selected Shapes, Unlink, Linked Shapes and Link Data...
pub(super) fn data_links(app: &mut DiacraftApp, ui: &mut Ui, t: &Tokens, facts: &Facts) -> Option<Choice> {
    let mut chosen = None;
    // Data Graphic Fields is a check item, ticked while its pane shows.
    let data_graphic_fields = Row {
        label: "Data Graphic Fields",
        name: "externaldata.rowmenu.data_graphic_fields".to_owned(),
        trail: Trail::None,
        ticked: Some(facts.data_graphic_fields_shown),
        enabled: facts.data_graphic_fields,
        why: None,
    };
    if app.external_data_menu_item(ui, t, data_graphic_fields).clicked() {
        chosen = Some(Choice::DataGraphicFields(!facts.data_graphic_fields_shown));
    }
    for (slug, label, enabled, choice) in
        [("link_selected", "Link to Selected Shapes", facts.link_selected, Choice::LinkSelected), ("unlink", "Unlink", facts.unlink, Choice::Unlink)]
    {
        if app.external_data_plain_row(ui, t, slug, label, enabled, None) {
            chosen = Some(choice);
        }
    }
    let list = Row {
        label: "Linked Shapes",
        name: "externaldata.rowmenu.linked_shapes".to_owned(),
        trail: Trail::Opens,
        ticked: None,
        enabled: facts.linked_shapes,
        why: None,
    };
    let list = app.external_data_menu_item(ui, t, list);
    if facts.linked_shapes {
        SubMenu::new().config(list_config()).show(ui, &list, |ui| {
            widgets::menu_scroll::tall_menu(ui, t, MENU_WIDTH, |ui| {
                chosen = app.external_data_linked_rows(ui, t, facts).or(chosen.take());
            });
        });
    }
    let why = (!facts.link_data).then_some("Link Data needs a data set and a shape on the page.");
    if app.external_data_plain_row(ui, t, "link_data", "Link Data...", facts.link_data, why) {
        chosen = Some(Choice::LinkData);
    }
    chosen
}

/// Refresh Data... and Configure Refresh...
pub(super) fn refresh(app: &mut DiacraftApp, ui: &mut Ui, t: &Tokens, facts: &Facts) -> Option<Choice> {
    let mut chosen = None;
    for (slug, label, verdict, choice) in [
        ("refresh", "Refresh Data...", &facts.refresh, Choice::RefreshData),
        ("configure_refresh", "Configure Refresh...", &facts.configure_refresh, Choice::ConfigureRefresh),
    ] {
        if app.external_data_plain_row(ui, t, slug, label, verdict.is_ok(), verdict.as_ref().err().map(String::as_str)) {
            chosen = Some(choice);
        }
    }
    chosen
}

/// Column Settings..., Arrange by and Data Source.
pub(super) fn arrange_and_source(app: &mut DiacraftApp, ui: &mut Ui, t: &Tokens, facts: &Facts) -> Option<Choice> {
    let mut chosen = None;
    if app.external_data_plain_row(ui, t, "column_settings", "Column Settings...", facts.column_settings, None) {
        chosen = Some(Choice::ColumnSettings);
    }
    let arrange = Row {
        label: "Arrange by",
        name: "externaldata.rowmenu.arrange_by".to_owned(),
        trail: Trail::Opens,
        ticked: None,
        enabled: facts.arrange_by,
        why: None,
    };
    let arrange = app.external_data_menu_item(ui, t, arrange);
    if facts.arrange_by {
        SubMenu::new().config(list_config()).show(ui, &arrange, |ui| {
            widgets::menu_scroll::tall_menu(ui, t, MENU_WIDTH, |ui| {
                chosen = app.external_data_arrange_rows(ui, t, facts).or(chosen.take());
            });
        });
    }
    let source = Row {
        label: "Data Source",
        name: "externaldata.rowmenu.data_source".to_owned(),
        trail: Trail::Opens,
        ticked: None,
        enabled: true,
        why: None,
    };
    let source = app.external_data_menu_item(ui, t, source);
    SubMenu::new().config(list_config()).show(ui, &source, |ui| {
        widgets::menu_scroll::tall_menu(ui, t, MENU_WIDTH, |ui| {
            chosen = app.external_data_source_rows(ui, t).or(chosen.take());
        });
    });
    chosen
}

/// Help.
pub(super) fn help(app: &mut DiacraftApp, ui: &mut Ui, t: &Tokens) -> Option<Choice> {
    let mut chosen = None;
    if app.external_data_plain_row(ui, t, "help", "Help", true, None) {
        chosen = Some(Choice::Help);
    }
    chosen
}
