//! Themes: the themes DiaCraft ships, and applying one, its variants, a colour set or a scheme to a page or to every page (`docs/commands/themes.md`).
//!
//! `catalogue.rs` holds the five original themes (`docs/provenance.md`) and `color_sets.rs` the 24 colour sets; `schemes.rs` and
//! `scheme_catalogue.rs` the effect and connector schemes, kept in a copy of a page's part (`composite.rs`), and [`scheme_sample`] the drawing a
//! menu's tile of one shows; `custom.rs` a drawing's own colour sets. `apply.rs` gives pages a theme, a variant or a set, an instance through its
//! master (`masters.rs`), and a shape put on a page its theme ([`new_shapes`]). `allow.rs` is Allow Themes
//! and `remove.rs` Remove Theme.
//!
//! The commands are in `cmd/theme.rs`, and Quick Styles in `formatting/quick.rs`.

mod allow;
mod apply;
mod carry;
mod catalogue;
mod color_sets;
mod composite;
mod custom;
mod kit;
mod masters;
mod new_colours;
mod palette;
mod preview;
mod remove;
mod sample;
mod scheme_catalogue;
mod schemes;
mod style;

pub use allow::{Allowed, themes_allowed};
pub use apply::{
    Applied, Choice, FollowWork, SELECTORS, Selection, apply, follow_page_theme, follow_page_theme_all, follow_work, new_shapes, reset_follow_work,
    selection_of,
};
pub use catalogue::{CatalogueTheme, VARIANT_NAMES, by_scheme, catalogue, find};
pub use color_sets::{ColorSet, color_sets, find_color_set};
pub use composite::ListKind;
pub use custom::{
    CUSTOM_PREFIX, CUSTOM_SCHEME, CustomSet, Edited, MAX_SET_NAME_CHARS, add_set, check_set_name, custom_sets, delete_set, find_custom_set,
    name_taken, set_of_page,
};
pub use palette::{COLUMNS, Column, Palette, STANDARD_COLOURS, Swatch, ThemePick, ThemeSlot, colours, evaluate_picks, pick_colour, shades};
pub use preview::{MAX_PREVIEW_SHAPES, Preview, PreviewChoice, Request as PreviewRequest, preview};
pub use remove::{Removed, can_remove_theme, remove_theme};
pub use sample::scheme_sample;
pub use schemes::{OfferedScheme, find_scheme, offered_schemes};
pub use style::{Base, DEFAULT_GRAPHIC_STYLE_NAME, THEME_STYLE_NAME, default_graphic_style_id, theme_style_id};

pub(crate) use allow::set_allowed;
pub(crate) use apply::recalculate_after_styles;
pub(crate) use apply::{
    EMBELLISHMENT_LEVELS, MAX_FOLLOWED_SHAPES, apply_within, embellishment_of, follow_page_theme_refs, reads_theme_style, set_embellishment,
    set_scheme, set_variants,
};
pub(crate) use carry::carry_parts;
pub(crate) use color_sets::color_set_by_scheme;
pub(crate) use custom::{SetEdit, duplicate_set, edit_set, has_custom_set, pages_missing_their_set, parsed};
pub(crate) use palette::{PICK_PREFIX, evaluate_colour_formulas};
pub(crate) use preview::{PREVIEW_STEPS, made as made_preview, shapes_up_to, within_shapes};
pub(crate) use schemes::theme_refusal;
#[cfg(feature = "stencil-tables")]
pub(crate) use style::selection_numbers;
