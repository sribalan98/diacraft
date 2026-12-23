//! The window around the drawing: its title and status bars, page tabs, notices, splash and launch, theme, icons and fonts, languages and the views of a drawing.

pub mod branding;
pub mod clock;
pub mod font_list;
pub mod fonts;
pub mod icon_image;
pub mod icons;
pub mod licenses;
pub mod notice;
pub mod splash;
pub mod status_menu;
pub mod theme;
pub mod window_settings;

pub(crate) mod drawing_views;
pub(crate) mod findings;
pub(crate) mod follow_notice;
pub(crate) mod i18n;
pub(crate) mod inner_window;
pub(crate) mod language_list;
pub(crate) mod launch;
pub(crate) mod page_tabs;
pub(crate) mod proof;
pub(crate) mod status_bar;
pub(crate) mod title_bar;
pub(crate) mod widgets;
