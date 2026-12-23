//! Styles as cells: the styles ODF holds (`styles.rs`), the root style and the style sheets (`sheets.rs`), the cells a property gives (`props.rs`),
//! values parsed once for every shape that names the style (`typed.rs`), strings shown in cells (`texts.rs`), and the stand-in of a gradient
//! (`gradient.rs`). A style is read once, with its part, and every run, paragraph and shape that shows it reads what was found.

pub(super) mod gradient;
pub(crate) mod props;
pub(super) mod sheets;
pub(super) mod styles;
pub(super) mod texts;
pub(super) mod typed;
