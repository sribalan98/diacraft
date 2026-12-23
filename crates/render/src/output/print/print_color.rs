//! How a print's colours come out: as the drawing has them, or as greys (the Print view's **Black and white**).

/// How a print's colours come out: as the drawing has them, or as greys (the Print view's **Black and white**). [`Renderer::set_print_color`](crate::Renderer::set_print_color)
/// sets it for the sheets a renderer draws ([`Renderer::render_sheet`](crate::Renderer::render_sheet) and [`draw_sheet`](crate::output::print::draw_sheet)).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum PrintColor {
    /// The colours as they are.
    #[default]
    Color,
    /// Every colour as the grey of its luma, `0.299 R + 0.587 G + 0.114 B` (BT.601's weights, `diacraft_color::luma`), alpha kept: fills,
    /// lines, gradients, shadows, text, pictures and the colours of a theme alike (**ours**: a plain grayscale, not pure black
    /// on white).
    Grayscale,
}

impl PrintColor {
    /// The word `file.print` and `print.set` take and give for it: `color` or `grayscale`.
    pub const fn word(self) -> &'static str {
        match self {
            PrintColor::Color => "color",
            PrintColor::Grayscale => "grayscale",
        }
    }
}
