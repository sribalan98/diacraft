//! The sentences of a write of a scene.

/// Every class of the table, in order, each with its one and its many sentence: `{n}` is the count, and `{names}` the names of the cases.
pub(super) const SCENE_CLASSES: &[(&str, &str, &str)] = &[
    ("excalidraw_write_pages_left_out", "1 other page was not saved: {names}.", "{n} other pages were not saved: {names}."),
    ("excalidraw_write_hidden_left_out", "1 shape on hidden layers was not saved.", "{n} shapes on hidden layers were not saved."),
    ("excalidraw_write_shape_dropped", "1 line too long for the file was left out.", "{n} lines too long for the file were left out."),
    (
        "excalidraw_write_shape_as_outline",
        "1 shape was saved as its outline, so it edits as lines.",
        "{n} shapes were saved as their outlines, so they edit as lines.",
    ),
    (
        "excalidraw_write_holes_filled",
        "1 shape with holes or several pieces was saved with each piece filled.",
        "{n} shapes with holes or several pieces were saved with each piece filled.",
    ),
    (
        "excalidraw_write_outline_approximated",
        "1 outline was saved with fewer points, and its curves are less smooth.",
        "{n} outlines were saved with fewer points, and their curves are less smooth.",
    ),
    (
        "excalidraw_write_corner_approximated",
        "1 shape was saved with smaller or differently rounded corners.",
        "{n} shapes were saved with smaller or differently rounded corners.",
    ),
    (
        "excalidraw_write_picture_dropped",
        "1 picture of a kind the file cannot hold, or too large for it, was saved as a rectangle.",
        "{n} pictures of a kind the file cannot hold, or too large for it, were saved as rectangles.",
    ),
    ("excalidraw_write_picture_crop_dropped", "1 cropped picture was saved whole.", "{n} cropped pictures were saved whole."),
    (
        "excalidraw_write_fill_pattern",
        "1 shape with a fill pattern was saved with a solid fill.",
        "{n} shapes with a fill pattern were saved with a solid fill.",
    ),
    (
        "excalidraw_write_gradient_dropped",
        "1 gradient was saved as a solid fill of its first colour.",
        "{n} gradients were saved as a solid fill of their first colour.",
    ),
    (
        "excalidraw_write_line_pattern_approximated",
        "1 line was saved with a plain dashed pattern.",
        "{n} lines were saved with a plain dashed pattern.",
    ),
    (
        "excalidraw_write_line_end_approximated",
        "1 line end was saved as the nearest kind of end.",
        "{n} line ends were saved as the nearest kind of end.",
    ),
    ("excalidraw_write_effect_dropped", "1 shape lost shadows or other effects.", "{n} shapes lost shadows or other effects."),
    ("excalidraw_write_text_moved", "The text of 1 connector was placed on the line.", "The text of {n} connectors was placed on the line."),
    (
        "excalidraw_write_text_format_dropped",
        "1 text lost bold, italic, underline, several sizes or colours, indents or other text formats.",
        "{n} texts lost bold, italic, underline, several sizes or colours, indents or other text formats.",
    ),
    ("excalidraw_write_font_substituted", "1 text was saved in another font: {names}.", "{n} texts were saved in another font: {names}."),
    ("excalidraw_write_field_as_text", "1 field was saved as the text it showed.", "{n} fields were saved as the text they showed."),
    (
        "excalidraw_write_glue_dropped",
        "1 connector end was saved unglued, because it was glued to something the file cannot hold.",
        "{n} connector ends were saved unglued, because they were glued to something the file cannot hold.",
    ),
    (
        "excalidraw_write_container_flattened",
        "1 container or list was saved as plain shapes: its members no longer move with it.",
        "{n} containers or lists were saved as plain shapes: their members no longer move with them.",
    ),
    (
        "excalidraw_write_link_dropped",
        "1 link was not saved: a shape keeps only its first web or email link.",
        "{n} links were not saved: a shape keeps only its first web or email link.",
    ),
    (
        "excalidraw_write_lock_dropped",
        "1 shape lost protections the file has no place for.",
        "{n} shapes lost protections the file has no place for.",
    ),
];
