//! The window commands of Format, Arrange, Clipboard and Operations, which act on shapes.

use diacraft_engine::draw::Op;
use diacraft_engine::{Result, shown};
use serde_json::{Map, Value, json};

use super::{bad, flag, number, optional_text, optional_whole, text};
use crate::app::DiacraftApp;

impl DiacraftApp {
    /// Whether the Format, Arrange, Clipboard or Operations command `id` can run now, and if not why; `None` for an id of another area.
    pub(super) fn format_arrange_enabled(&self, id: &str) -> Option<std::result::Result<(), String>> {
        Some(match id {
            crate::features::operations::UPDATE_ALIGNMENT_BOX => self.alignment_box_verdict(),
            // Any page can be copied as a picture: it needs a drawing and nothing else, as the page is the argument.
            "window.copyPagePicture"
            // The Font, Paragraph and Shape Styles controls act on the selection, and with nothing selected on what the next shapes drawn take.
            | "format.shape"
            | "format.text"
            | "format.toggle"
            | "format.size"
            // The Colors dialog opens on a drawing; what its target sends says whether it can, at its opening (a selection for a shape's colours, a ground for Background Color).
            | "window.colorsDialog" => self.drawing_verdict(),
            "window.themeColors" => self.theme_colours_enabled(),
            // Remove Theme waits for a shape selected that has a theme it can lose.
            "format.removeTheme" => self.remove_theme_verdict(),
            // They act on the selection.
            "draw.closeShape"
            | "format.gradient"
            | "format.shadow"
            | "format.reflection"
            | "format.glow"
            | "format.softEdges"
            | "format.bevel"
            | "format.rotation3d"
            | "format.allowThemes"
            | "format.options"
            | "format.rotateText"
            | "window.textDialog"
            | "window.protection"
            | "window.behavior"
            | "arrange.rotate"
            | "arrange.flip"
            | "arrange.order" => self.selection_verdict(),
            // Background Color paints the ground of the background design the page on view shows (provisional: `features/page_design.rs`).
            "format.backgroundColor" => self.background_ground().map(|_| ()),
            // Add Paper and Remove Paper send `page.design_background`, which needs a document.
            "format.paper" => self.command_enabled("page.design_background"),
            // Re-Layout Page, Auto Space and the Position menu's items work on a drawing with shapes ("Auto Space ... work on the selected
            // shapes, or on every shape when nothing is selected"), so the menu is quiet in an empty drawing.
            "window.relayout"
            | "window.relayoutOptions"
            | "window.autoSpace"
            | "window.autoAlign"
            | "window.autoAlignAndSpace"
            | "arrange.moveOffPageBreaks"
            | "window.spacingOptions"
            | "arrange.avoidPageBreaks"
            | "arrange.rotate_diagram" => self.relayout_enabled(),
            // The layers' dialogs send `layer.*`, which need a document; Assign to Layer works on the shapes selected.
            "window.layerProperties" => self.command_enabled("layer.add"),
            "window.assignLayer" => self.assign_layer_verdict(),
            // Reverse Ends works on the connectors and lines among the shapes selected (`arrange.rs`).
            "arrange.reverseEnds" => self.reverse_ends_enabled(),
            "arrange.align" => self.align_verdict(),
            // Distribute works on three shapes or more (`features/distribute.rs`).
            "arrange.distribute" | "window.distributeShapes" => self.distribute_enabled(),
            // Change Shape works on the shapes selected, and the document may turn swapping off (`DocLockReplace`).
            "arrange.changeShape" => self.selection_verdict().and_then(|()| self.command_enabled("shape.change")),
            // Duplicate, Array Shapes and Move Shapes work on the shapes selected.
            "clipboard.duplicate" | "arrange.array_shapes" | "arrange.move_shapes" => self.selection_verdict(),
            "clipboard.copy" | "clipboard.copyDrawio" | "clipboard.copyExcalidraw" | "clipboard.copyPageExcalidraw" | "clipboard.cut" => {
                self.copy_enabled(id)
            }
            "window.pasteSpecial" => self.paste_special_enabled(),
            "window.pasteAsHyperlink" => self.paste_hyperlink_enabled(),
            "clipboard.paste" => self.paste_verdict(),
            "format.painter" => self.format_painter_enabled(),
            "format.quickStyle" => match self.quick_refusal() {
                Some(why) => Err(why),
                None if self.ui.edit.selection().is_empty() => Err("nothing is selected".to_owned()),
                None => Ok(()),
            },
            "arrange.group" => self.group_enabled(),
            "arrange.ungroup" => self.ungroup_verdict(),
            "arrange.convert_to_group" => self.convert_to_group_enabled(),
            "arrange.add_to_group" | "arrange.remove_from_group" => self.group_members_enabled(id),
            _ => return None,
        })
    }

    /// Whether `window.assignLayer` can run: the drawing takes `layer.assign` and a shape is selected.
    fn assign_layer_verdict(&self) -> std::result::Result<(), String> {
        self.command_enabled("layer.assign")?;
        if self.ui.edit.selection().is_empty() { Err("nothing is selected".to_owned()) } else { Ok(()) }
    }

    /// Whether `arrange.align` can run: two shapes or more are selected.
    fn align_verdict(&self) -> std::result::Result<(), String> {
        self.drawing_verdict()?;
        if self.ui.edit.selection().len() < 2 { Err("select two shapes or more: the others move to the first".to_owned()) } else { Ok(()) }
    }

    /// Whether `clipboard.paste` can run: a drawing with no open text box, and a clipboard that may hold something.
    fn paste_verdict(&self) -> std::result::Result<(), String> {
        self.drawing_verdict()?;
        if self.ui.edit.editing_text() {
            Err("a text box is open: its text is pasted by its own key".to_owned())
        } else if !self.pastes_from_the_system() && self.session().clipboard().is_none_or(|clip| clip.is_empty()) {
            // Where the person's paste asks the system clipboard, what it holds is known only when it is asked.
            Err("the clipboard is empty".to_owned())
        } else {
            Ok(())
        }
    }

    /// Whether `arrange.ungroup` can run: a selected shape is a group.
    fn ungroup_verdict(&self) -> std::result::Result<(), String> {
        self.selection_verdict()?;
        if self.selection_has_group() { Ok(()) } else { Err("no shape selected is a group".to_owned()) }
    }

    /// Runs the Format command `id`; `None` for an id of another area.
    pub(super) fn format_command(&mut self, id: &str, p: &Map<String, Value>) -> Result<Option<Value>> {
        match id {
            "window.colorsDialog" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.close_colors_dialog();
                } else {
                    let target = match p.get("target") {
                        Some(Value::String(word)) => word.as_str(),
                        _ => {
                            return Err(bad(
                                id,
                                "`target` must be fill, line, color, stop_color, line_stop_color, fill_background, shadow_color, glow_colour, depth_colour, contour_colour, background_color, data_graphic_fill, data_graphic_text or a theme_ colour of New Theme Colors",
                            ));
                        }
                    };
                    self.open_colors_dialog(target)?;
                }
            }
            "window.themeColors" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.close_theme_colours();
                } else {
                    let set = optional_text(id, p, "edit")?;
                    self.open_theme_colours(set)?;
                }
            }
            "window.textDialog" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.close_text_dialog();
                } else {
                    let name = text(id, p, "tab")?;
                    let tab = crate::dialogs::text::TextTab::from_name(name).ok_or_else(|| {
                        bad(id, format!("no tab `{}`; the tabs are: Font, Character, Paragraph, Text Block, Tabs, Bullets", shown(name, 32)))
                    })?;
                    self.open_text_dialog(tab)?;
                }
            }
            "format.rotateText" => self.rotate_text(number(id, p, "by")?.ok_or_else(|| bad(id, "missing `by`"))?)?,
            "format.shape" => self.format_shape(p)?,
            "format.gradient" => self.format_gradient(p)?,
            "format.shadow" => self.format_shadow(p)?,
            "format.reflection" | "format.glow" | "format.softEdges" | "format.bevel" | "format.rotation3d" => self.format_effect(id, p)?,
            "format.backgroundColor" => self.format_background_colour(p)?,
            "format.paper" => self.format_paper(flag(id, p, "on")?)?,
            "format.quickStyle" => self.format_quick_style(p)?,
            "format.allowThemes" => self.format_allow_themes(p)?,
            "format.removeTheme" => self.format_remove_theme()?,
            "format.options" => {
                let tab = match p.get("tab") {
                    None | Some(Value::Null) => None,
                    Some(Value::String(tab)) => Some(tab.as_str()),
                    Some(_) => return Err(bad(id, "`tab` must be text")),
                };
                let section = match p.get("section") {
                    None | Some(Value::Null) => None,
                    Some(Value::String(section)) => Some(section.as_str()),
                    Some(_) => return Err(bad(id, "`section` must be text")),
                };
                self.format_options_command(tab, section)?;
            }
            "format.painter" => {
                let to = match p.get("to") {
                    None | Some(Value::Null) => None,
                    Some(Value::Array(list)) => Some(
                        list.iter()
                            .take(65_536)
                            .map(|v| v.as_u64().and_then(|n| u32::try_from(n).ok()).ok_or_else(|| bad(id, "`to` must hold whole numbers")))
                            .collect::<Result<Vec<u32>>>()?,
                    ),
                    Some(_) => return Err(bad(id, "`to` must be an array of whole numbers")),
                };
                self.format_painter_command(flag(id, p, "on")?, flag(id, p, "keep")?.unwrap_or(false), to)?;
            }
            "format.text" => self.format_text(p)?,
            "format.toggle" => self.format_toggle(text(id, p, "what")?)?,
            "format.size" => self.format_size_step(text(id, p, "step")?)?,
            _ => return Ok(None),
        }
        Ok(Some(self.window_state()))
    }

    /// Runs the Arrange command `id`, or a command of the layout and layer dialogs; `None` for an id of another area.
    pub(super) fn arrange_command(&mut self, id: &str, p: &Map<String, Value>) -> Result<Option<Value>> {
        match id {
            "window.layerProperties" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.close_layer_properties();
                } else {
                    self.open_layer_properties()?;
                }
            }
            "window.assignLayer" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.close_assign_layer();
                } else {
                    self.open_assign_layer()?;
                }
            }
            "window.protection" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.close_protection();
                } else {
                    self.open_protection()?;
                }
            }
            "window.behavior" => self.window_behavior(id, p)?,
            "window.relayout" => self.window_relayout(p)?,
            "window.relayoutOptions" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.close_relayout_dialog();
                } else {
                    self.open_relayout_dialog()?;
                }
            }
            "window.autoSpace" | "window.autoAlign" | "window.autoAlignAndSpace" => self.window_space(id)?,
            "window.spacingOptions" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.close_spacing_dialog();
                } else {
                    self.open_spacing_dialog()?;
                }
            }
            "arrange.moveOffPageBreaks" => self.window_move_off_breaks()?,
            "arrange.avoidPageBreaks" => self.window_avoid_breaks(flag(id, p, "on")?)?,
            "arrange.rotate_diagram" => self.window_rotate_diagram(text(id, p, "how")?)?,
            "draw.closeShape" => self.close_selected_shapes()?,
            "window.copyPagePicture" => self.copy_page_picture(optional_whole(id, p, "page")?)?,
            "arrange.rotate" => self.arrange_rotate(number(id, p, "by")?.ok_or_else(|| bad(id, "missing `by`"))?)?,
            "arrange.flip" => self.arrange_flip(text(id, p, "axis")?)?,
            "arrange.reverseEnds" => self.arrange_reverse_ends()?,
            "arrange.order" => self.arrange_order(text(id, p, "to")?)?,
            "arrange.align" => self.arrange_align(text(id, p, "how")?)?,
            "arrange.distribute" => self.arrange_distribute(text(id, p, "how")?, flag(id, p, "guides")?.unwrap_or(false))?,
            "arrange.array_shapes" | "arrange.move_shapes" => self.arrange_dialog(id, flag(id, p, "close")?.unwrap_or(false))?,
            "window.distributeShapes" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.close_distribute_dialog();
                } else {
                    self.open_distribute_dialog()?;
                }
            }
            "arrange.changeShape" => self.arrange_change_shape(text(id, p, "master")?, optional_text(id, p, "stencil")?)?,
            "arrange.group" => self.arrange_group()?,
            "arrange.ungroup" => self.arrange_ungroup()?,
            "arrange.convert_to_group" => self.arrange_convert_to_group(flag(id, p, "break_master")?.unwrap_or(false))?,
            "arrange.add_to_group" => self.arrange_add_to_group()?,
            "arrange.remove_from_group" => self.arrange_remove_from_group()?,
            _ => return Ok(None),
        }
        Ok(Some(self.window_state()))
    }

    /// Runs the Operations command `id`; `None` for an id of another area.
    pub(super) fn operations_command(&mut self, id: &str, p: &Map<String, Value>) -> Result<Option<Value>> {
        match id {
            "operations.union" => self.run_shape_op(Op::Union)?,
            "operations.combine" => self.run_shape_op(Op::Combine)?,
            "operations.fragment" => self.run_shape_op(Op::Fragment)?,
            "operations.intersect" => self.run_shape_op(Op::Intersect)?,
            "operations.subtract" => self.run_shape_op(Op::Subtract)?,
            "operations.join" => self.run_shape_op(Op::Join)?,
            "operations.trim" => self.run_shape_op(Op::Trim)?,
            "operations.updateAlignmentBox" => self.update_alignment_box()?,
            "operations.offset" => {
                let distance = number(id, p, "distance")?.ok_or_else(|| bad(id, "missing `distance`"))?;
                self.run_shape_op_with(Op::Offset, json!({ "distance": distance }))?;
            }
            "operations.fitCurve" => {
                let tolerance = number(id, p, "tolerance")?.ok_or_else(|| bad(id, "missing `tolerance`"))?;
                let mut args = json!({ "tolerance": tolerance });
                if let Some(flags) = p.get("flags").filter(|v| !v.is_null()) {
                    args["flags"] = flags.clone();
                }
                self.run_shape_op_with(Op::FitCurve, args)?;
            }
            "operations.offsetDialog" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.close_offset_dialog();
                } else {
                    self.open_offset_dialog();
                }
            }
            "operations.fitCurveDialog" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.close_fit_curve_dialog();
                } else {
                    self.open_fit_curve_dialog();
                }
            }
            _ => return Ok(None),
        }
        Ok(Some(self.window_state()))
    }

    /// Runs the Clipboard command `id`; `None` for an id of another area.
    pub(super) fn clipboard_command(&mut self, id: &str, p: &Map<String, Value>) -> Result<Option<Value>> {
        match id {
            "clipboard.copy" => self.clipboard_copy()?,
            "clipboard.copyDrawio" => self.clipboard_copy_drawio()?,
            "clipboard.copyExcalidraw" => self.clipboard_copy_excalidraw()?,
            "clipboard.copyPageExcalidraw" => self.clipboard_copy_page_excalidraw()?,
            "clipboard.cut" => self.clipboard_cut()?,
            "clipboard.paste" => self.clipboard_paste(number(id, p, "x")?, number(id, p, "y")?)?,
            "window.pasteSpecial" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.close_paste_special();
                } else {
                    let at = match (number(id, p, "x")?, number(id, p, "y")?) {
                        (Some(x), Some(y)) => Some((x, y)),
                        (None, None) => None,
                        _ => return Err(bad(id, "`x` and `y` go together: give both or neither")),
                    };
                    match optional_text(id, p, "format")? {
                        Some(word) => {
                            let format = crate::host::system_clipboard::PasteFormat::from_id(word).ok_or_else(|| {
                                bad(
                                    id,
                                    format!(
                                        "no format `{}`; the formats are: {}",
                                        shown(word, 32),
                                        crate::host::system_clipboard::paste_format_words()
                                    ),
                                )
                            })?;
                            self.paste_special_as(format, at)?;
                        }
                        None => self.open_paste_special(at)?,
                    }
                }
            }
            "window.pasteAsHyperlink" => {
                let at = match (number(id, p, "x")?, number(id, p, "y")?) {
                    (Some(x), Some(y)) => Some((x, y)),
                    (None, None) => None,
                    _ => return Err(bad(id, "`x` and `y` go together: give both or neither")),
                };
                self.paste_as_hyperlink(at)?;
            }
            "clipboard.duplicate" => self.clipboard_duplicate(number(id, p, "dx")?, number(id, p, "dy")?)?,
            _ => return Ok(None),
        }
        Ok(Some(self.window_state()))
    }
}
