//! The egui visuals of the theme's tokens, and applying a theme to a context.

use egui::Theme;

use super::Tokens;

impl Tokens {
    /// An egui `Visuals` for the widgets egui draws itself (menus, text fields, sliders, tooltips), so that they
    /// match the rest of the window: built from the tokens and from nothing else.
    pub(crate) fn visuals(&self, theme: Theme) -> egui::Visuals {
        let mut v = match theme {
            Theme::Dark => egui::Visuals::dark(),
            Theme::Light => egui::Visuals::light(),
        };
        v.override_text_color = Some(self.text);
        v.panel_fill = self.ribbon_fill;
        v.window_fill = self.panel_fill;
        v.extreme_bg_color = self.input_fill;
        v.faint_bg_color = self.panel_header_fill;
        v.window_stroke = egui::Stroke::new(1.0, self.separator);
        v.popup_shadow = egui::Shadow { offset: [0, 2], blur: 8, spread: 0, color: self.page_shadow };
        v.selection.bg_fill = self.accent_soft;
        v.selection.stroke = egui::Stroke::new(1.0, self.accent);
        v.hyperlink_color = self.accent;
        let widgets = &mut v.widgets;
        widgets.noninteractive.bg_fill = self.panel_fill;
        widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0, self.separator);
        widgets.noninteractive.fg_stroke = egui::Stroke::new(1.0, self.text);
        widgets.inactive.bg_fill = self.input_fill;
        widgets.inactive.weak_bg_fill = self.control_idle_fill;
        widgets.inactive.bg_stroke = egui::Stroke::new(1.0, self.input_border);
        widgets.inactive.fg_stroke = egui::Stroke::new(1.0, self.text);
        widgets.hovered.bg_fill = self.hover;
        widgets.hovered.weak_bg_fill = self.hover;
        widgets.hovered.bg_stroke = egui::Stroke::new(1.0, self.accent);
        widgets.hovered.fg_stroke = egui::Stroke::new(1.0, self.text);
        widgets.active.bg_fill = self.pressed;
        widgets.active.weak_bg_fill = self.pressed;
        widgets.active.bg_stroke = egui::Stroke::new(1.0, self.accent);
        widgets.active.fg_stroke = egui::Stroke::new(1.0, self.text);
        widgets.open.bg_fill = self.accent_soft;
        widgets.open.weak_bg_fill = self.accent_soft;
        widgets.open.fg_stroke = egui::Stroke::new(1.0, self.text);
        v
    }
}

/// Makes `ctx` follow `theme` (and not the desktop's), with the visuals and spacing this window uses.
pub fn apply(ctx: &egui::Context, theme: Theme) {
    ctx.set_visuals_of(Theme::Light, Tokens::light().visuals(Theme::Light));
    ctx.set_visuals_of(Theme::Dark, Tokens::dark().visuals(Theme::Dark));
    ctx.all_styles_mut(|style| {
        style.spacing.item_spacing = egui::vec2(6.0, 4.0);
        style.spacing.button_padding = egui::vec2(6.0, 2.0);
        style.spacing.menu_margin = egui::Margin::same(4);
    });
    ctx.set_theme(egui::ThemePreference::from(theme));
}
