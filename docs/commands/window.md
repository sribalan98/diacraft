# Window commands

<!-- generated: commands window -->
| Id | Label | Menu | Shortcut | Parameters |
| --- | --- | --- | --- | --- |
| `app.about` | About DiaCraft | File |  | close: true to close the panel at once, and without it the panel opens. It is the octopus cover over the whole popup, with the version, the git release, the year and the licence with a link to each of its two pages. It has a link to the third-party licences, which runs `app.licenses`. It has no timer, and goes on a click outside the links or on Escape, as the splash at the start does |
| `app.closeWindow` | Close Window | File |  | none |
| `app.feedback` | Feedback | Help |  | open: true or false, optional (default true). It makes the address for filing an issue on DiaCraft's public repository, with the version, the system and the language filled in and a heading for the person's words. It opens it in the browser and answers url and opened. DiaCraft sends nothing: the person reads and edits the page. With false it answers the address and opens nothing. A program's call opens nothing unless DiaCraft was started with --automation-open-links |
| `app.licenses` | Third-Party Licences | File |  | close: true to close the window at once, and without it the window opens. It shows THIRD-PARTY-LICENSES.txt, the libraries DiaCraft is built from and the licences they are under, in a list. The list scrolls with the wheel, the bar, Page Up, Page Down, Home, End and the arrow keys. The window needs no drawing and goes on Escape or its Close button |
| `app.ownWindow` | Open in Its Own Window | File |  | none |
| `arrange.add_to_group` | Add to Group | Home > Arrange > Group |  | none |
| `arrange.align` | Align Selected Shapes | Home > Arrange |  | how: text, left, center, right, top, middle or bottom: the shapes selected after the first move to the first |
| `arrange.array_shapes` | Array Shapes | Home > Arrange > Position |  | close: true to close the Array Shapes dialog without sending anything, and without it the dialog opens on the shapes selected (OK runs `shape.array`) |
| `arrange.avoidPageBreaks` | Avoid Page Breaks | Home > Arrange > Position |  | on: true or false, and without it the page's box is toggled (`page.avoid_page_breaks`) |
| `arrange.changeShape` | Change Shape | Home > Editing |  | master: text, the id or the name of the master the selected shapes are changed to (`shape.change`); stencil: text, optional, the id of the stencil it is in (the built-in stencils are searched when it is left out) |
| `arrange.convert_to_group` | Convert to Group | Home > Arrange > Group |  | break_master: true or false, optional (default false), true converts a shape made from a master and breaks its link to it, and without it a person is asked first while a program is refused in words |
| `arrange.distribute` | Distribute Shapes | Home > Arrange > Position |  | how: text, what is made even for three or more shapes selected. Across the page: space_across (the gaps between them), left, center or right. Down it: space_down, top, middle or bottom. The undo step is Distribute Horizontal Spacing for space_across, Distribute Vertical Spacing for space_down and Distribute Shapes for the others; guides: true or false, optional. True glues each shape to a guide of its own, so moving the first or last guide spaces the others again (`shape.distribute` with `guides`) |
| `arrange.flip` | Flip Selected Shapes | Home > Arrange > Position |  | axis: text, horizontal (left to right) or vertical (top to bottom) |
| `arrange.group` | Group | Home > Arrange > Group |  | none |
| `arrange.moveOffPageBreaks` | Move off Page Breaks | Home > Arrange > Position |  | none |
| `arrange.move_shapes` | Move Shapes | Home > Arrange > Position |  | close: true to close the Move Shapes dialog without sending anything, and without it the dialog opens on the shapes selected (Apply and OK run `shape.move_by`) |
| `arrange.order` | Change the Drawing Order of Selected Shapes | Home > Arrange |  | to: text, front, back, forward or backward |
| `arrange.remove_from_group` | Remove from Group | Home > Arrange > Group |  | none |
| `arrange.reverseEnds` | Reverse Ends of Selected Connectors | Home > Tools |  | none |
| `arrange.rotate` | Rotate Selected Shapes | Home > Arrange > Position |  | by: number, degrees counterclockwise: 90 is Rotate Left and -90 is Rotate Right |
| `arrange.rotate_diagram` | Rotate Diagram | Home > Arrange > Position |  | how: text, rotate_right, rotate_left, flip_horizontal or flip_vertical: `shape.rotate_diagram` of the shapes selected, or of every joined set of the page when none is |
| `arrange.ungroup` | Ungroup | Home > Arrange > Group |  | none |
| `clipboard.copy` | Copy | Home > Clipboard |  | none |
| `clipboard.copyDrawio` | Copy as draw.io Diagram | Home > Clipboard |  | none |
| `clipboard.copyExcalidraw` | Copy as Excalidraw | Home > Clipboard |  | none |
| `clipboard.copyPageExcalidraw` | Copy Page as Excalidraw | Home > Clipboard |  | none |
| `clipboard.cut` | Cut | Home > Clipboard |  | none |
| `clipboard.duplicate` | Duplicate | Home > Clipboard |  | dx: number, optional, inches to the right of the originals, 0.25 by default; dy: number, optional, inches up from the originals, -0.25 by default |
| `clipboard.paste` | Paste | Home > Clipboard |  | x: number, optional, the paper inch of the page where the middle of the copies goes; y: number, optional, the same up the page. Give both or neither: with neither the copies land a step of 3% of the page width right and down, or, after a click of the person on empty paper with nothing selected, at the click |
| `draw.closeShape` | Close Shape | Draw > Create |  | none |
| `edit.select` | Select Shapes | Home > Editing |  | ids: array of whole numbers, the shapes of the page shown to select (an empty array clears the selection) |
| `edit.selectAll` | Select All | Home > Editing | `Cmd+A` | none |
| `edit.selectByType` | Select by Type | Home > Editing > Select |  | types: array of words, optional, any of shape, group, guide, ole, metafile, bitmap and ink. The shapes of any of these types are selected; roles: array of words, optional, connector and container; layers: array of layer names or numbers, optional (the numbers being the IX of the page's layers). The shapes of the page on view that the engine's `select.by_type` takes for them are selected, with no dialog, and at least one list must be given |
| `edit.selectRegion` | Select in a Region | Home > Editing > Select |  | polygon: array of [x, y] pairs, inches from the page's left and bottom edges. The region's last point joins the first; rect: array of four numbers [x0, y0, x1, y1] in inches, instead of polygon; partial: true or false, optional (default: the window's option, `window.selectPartially`). True also selects the shapes the region touches, not only those wholly inside it; add: true to keep what is selected and add the shapes after it. The shapes of the page on view that the engine's `select.by_region` takes are selected, as a net or a loop with the pointer does |
| `format.allowThemes` | Allow Themes | Home > Shape Styles |  | allow: true or false, optional: shape.allow_themes of the shapes selected on the page on view. False clears Allow Themes (the shapes keep the theme they show and a later theme leaves them), and true ticks it again. Left out, the check item's press: the other way from how the box reads |
| `format.backgroundColor` | Background Color | Design > Backgrounds |  | background_color: text, the colour of the ground of the background design the page on view shows. It is #RRGGBB, a colour of the theme of the page the design is drawn on as theme:accent1 (with a shade as theme:accent1:40), or default for the design's own ink. Design, Backgrounds, Background Color sends it as page.design_background_color for the page on view |
| `format.bevel` | Bevel | Home > Shape Styles |  | top: text, optional, none or a bevel's name: shape.bevel of the shapes selected, whose keys these are and which says what each takes; top_width: number, optional, in points; top_height: number, optional, in points; bottom: text, optional. As top, for the bottom bevel; bottom_width: number, optional, in points; bottom_height: number, optional, in points; depth_colour: text, optional. The colour of the sides as #RRGGBB; depth_size: number, optional, in points; contour_colour: text, optional, the colour of the outline as #RRGGBB; contour_size: number, optional, in points; material: text, optional. A material's name; lighting: text, optional, a lighting's name; lighting_angle: number, optional, in degrees; reset: boolean, optional, true to set 3-D Format back first |
| `format.glow` | Glow | Home > Shape Styles |  | preset: text, optional, none to take the glow away: shape.glow of the shapes selected, whose other keys these are; colour: text, optional. The colour of the glow as #RRGGBB; glow_colour: text, optional, the same (what the palette of the Format Shape pane sends); size: number, optional. In points on the paper, from 0 (none) to 150; transparency: number, optional, from 0 to 100 percent |
| `format.gradient` | Gradient Fill | Home > Shape Styles |  | target: text, optional, fill (the default) or line: which gradient is set; on: boolean, optional, false to turn the gradient off, and anything else given turns it on; kind: text, optional. It is linear, radial, rectangular or path, with origin; origin: text, optional. Where a radial or rectangular gradient starts: center, top_left, top_right, bottom_left or bottom_right, and for a radial one also top or bottom; direction: whole number, optional, from 0 to 13. The layout and its origin as FillGradientDir holds them; angle: number, optional. Degrees clockwise from the right as seen on the page, for a linear gradient; rotate_with_shape: boolean, optional. Whether a fill's gradient turns with the shape; stops: array, optional, from 2 to 10 objects {position: from 0 to 1, color: #RRGGBB, transparency: from 0 to 100 percent}. They replace the stops the shape has; stop: whole number, optional. The stop edited by stop_color, stop_position, stop_transparency or remove_stop (the one the Format Shape pane has selected when it is left out); stop_color: text, optional. The colour of that stop as #RRGGBB; line_stop_color: text, optional, the same for the line's gradient; stop_position: number, optional. Its place from 0 to 1; stop_transparency: number, optional. Its transparency from 0 to 100 percent; add_stop: boolean, optional, true to add a stop in the widest gap, in the colour between its neighbours; remove_stop: boolean, optional, true to take that stop away |
| `format.options` | Format Options | Home > Shape Styles |  | tab: text, optional, Fill & Line (the default), Effects or Alt Text (Size & Properties opens it too). The Format Shape pane opens on it for the shapes selected (Fill Options, Line Options, More Lines and More Arrows are this); section: text, optional, a section to open and bring into view, the others staying as they are. It is Fill or Line of the Fill & Line tab (the tab is Fill & Line when none is named, and Fill Options and Line Options are this). Or it is Shadow, Reflection, Glow, Soft Edges, 3-D Format or 3-D Rotation of the Effects tab (the tab is Effects when none is named, and the options items of the six sub-menus of the Effects menu are this) |
| `format.painter` | Format Painter | Home > Clipboard | `Cmd+Shift+P` | on: true to pick up the formatting of the shape selected. With two shapes selected or more, the first is the one copied and the others are painted at once. False puts the painter down, and without it the painter is toggled; keep: true to keep the painter on after it paints, until Escape (a double click on the button); to: array of whole numbers, optional. The shapes of the page shown to paint with what the painter holds, as a click on each would (the painter must be on) |
| `format.paper` | Add Paper | Design > Hand-Drawn |  | on: true or false, optional. True puts the Sketch Paper design behind the page on view as page.design_background does, and false takes it off. Without it the page turns the other way from how it is: the row that reads Add Paper or Remove Paper sends no parameter |
| `format.quickStyle` | Quick Styles | Home > Shape Styles |  | row: whole number, optional, from 1 to 6. The row of the Theme Styles in the gallery, with column; column: whole number, optional, from 1 to 7. The column of the Theme Styles, with row; variant: whole number, optional, from 0 to 3: one of the four Variant Styles instead |
| `format.reflection` | Reflection | Home > Shape Styles |  | preset: text, optional, none to take the reflection away: shape.reflection of the shapes selected, whose other keys these are; transparency: number, optional, from 0 to 100 percent; size: number, optional. How much of the shape the copy shows, from 0 to 100 percent; blur: number, optional. In points on the paper, from 0 to 100; distance: number, optional, the gap below the shape in points on the paper, from 0 to 100 |
| `format.removeTheme` | Remove Theme | Home > Shape Styles |  | none |
| `format.rotateText` | Rotate Text | Home > Paragraph |  | by: number, degrees on the page, counterclockwise: the text block of every shape selected is turned by this much about its pin (90 is the Rotate Text button) |
| `format.rotation3d` | 3-D Rotation | Home > Shape Styles |  | preset: text, optional, none to take the 3-D rotation away: shape.rotation_3d of the shapes selected, whose other keys these are; x: number, optional, the turn about the vertical axis in degrees; y: number, optional. The turn about the horizontal axis in degrees; z: number, optional, the turn about the view axis in degrees; perspective: number, optional, the field of view in degrees from 0 to 120; keep_text_flat: boolean, optional. True to leave the text out of the turn; distance_from_ground: number, optional, in points; reset: boolean, optional, true to set 3-D Rotation back first |
| `format.shadow` | Shadow | Home > Shape Styles |  | on: boolean, optional, false to take the shadow away, and anything else given turns it on; preset: text, optional, none, bottom_right, bottom, bottom_left, right, center, left, top_right, top or top_left; color: text, optional. The colour of the shadow as #RRGGBB; shadow_color: text, optional, the same (what the palette of the Format Shape pane sends); transparency: number, optional, from 0 to 100 percent; size: number, optional. In percent of the shape, from 0 to 200; blur: number, optional, in points on the paper, from 0 to 100; angle: number, optional, degrees clockwise from the right as seen on the page; distance: number, optional. In points on the paper, from 0 to 1000 |
| `format.shape` | Format Selected Shapes | Home > Shape Styles |  | fill: text, optional, the fill as a colour #RRGGBB or none. With nothing selected, every key sets what the next shapes drawn take, as document.next_format does, one undo step; line: text, optional, the line as a colour #RRGGBB or none; weight: number, optional. The thickness of the line in points on the paper; pattern: whole number, optional, the line pattern from 0 (no line) to 23; begin_arrow: whole number, optional. The line end at the start of the line from 0 to 45; end_arrow: whole number, optional, the line end at the end of the line from 0 to 45; begin_arrow_size: whole number, optional. How big the line end at the start is, from 0 (very small) to 6 (colossal), 2 being medium; end_arrow_size: whole number, optional. How big the line end at the end is, from 0 (very small) to 6 (colossal), 2 being medium; begin_marker: text, optional. One of DiaCraft's line ends at the start of the line by its id (shape.line_styles lists them), not with begin_arrow; end_marker: text, optional. One of DiaCraft's line ends at the end of the line by its id, not with end_arrow; dash_style: text, optional, one of DiaCraft's dash styles by its id, not with pattern; rounding: number, optional. The radius that rounds the corners in inches; fill_transparency: number, optional, how see-through the fill is, from 0 to 100 percent; line_transparency: number, optional. How see-through the line is, from 0 to 100 percent; fill_pattern: whole number, optional, the fill pattern from 1 (solid) to 24 (hatches and stipples); fill_background: text, optional. The colour between the marks of a pattern as #RRGGBB; fill_pattern_master: text, optional, the id of a fill pattern master of a built-in stencil, which the Pattern fill list offers while its stencil is open; line_pattern_master: text, optional. The id of a line pattern master of a built-in stencil, which the Dash type list offers while its stencil is open; line_cap: text, optional, round, flat or square; compound: text, optional, single, double, thick_thin, thin_thick or triple |
| `format.size` | Increase or Decrease Font Size | Home > Font |  | step: text, up or down: the next size of the list above or below the size of the shape selected first, or with nothing selected of the next shape drawn, for the next shapes |
| `format.softEdges` | Soft Edges | Home > Shape Styles |  | preset: text, optional, none to take the soft edges away: shape.soft_edges of the shapes selected, whose other keys these are; size: number, optional, in points on the paper, from 0 (none) to 100 |
| `format.text` | Format Selected Text | Home > Font |  | font: text, optional, the name of the face. With nothing selected, every key sets what the next shapes drawn take, as document.next_format does, one undo step; size: number, optional, the size in points; bold: boolean, optional; italic: boolean, optional; underline: boolean, optional; strike: boolean, optional; color: text, optional. The colour of the text as #RRGGBB; align: text, optional, left, center, right, justify or distributed; valign: text, optional, top, middle or bottom; bullet: whole number, optional. 0 for no bullet and 1 to 7 for the marks of the table; indent: text, optional, increase or decrease. A quarter inch to the next multiple; case: text, optional, normal, all_caps, initial_caps or small_caps; direction: text, optional, ltr or rtl. The reading direction of the paragraphs; vertical: boolean, optional, true to run the text down the block and false across; position: text, optional, normal, superscript or subscript; language: text, optional. A language tag such as en-US, or x-none for no language; no_proofing: boolean, optional. True for Do not check spelling and false to clear it (of the shapes, not of the characters, so a selection is needed); transparency: number, optional, from 0 to 100 percent; scale: number, optional. The width of the characters from 1 to 600 percent; spacing: number, optional, the space between letters in points, from -1584 (condensed) to 1584 (expanded); ind_left: number, optional. The indent before the text in inches on the paper; ind_right: number, optional, the indent after the text in inches on the paper; ind_first: number, optional. The indent of the first line in inches on the paper, negative to hang; space_before: number, optional, the space before a paragraph in points; space_after: number, optional. The space after a paragraph in points; line_spacing: number, optional, the space between lines as a percentage of the size, not with line_height; line_height: number, optional. An exact space between lines in points; bullet_chars: text, optional, the characters of a custom bullet; bullet_size: number, optional. The size of the bullet as a percentage, not with bullet_points; bullet_points: number, optional, the size of the bullet in points; text_position: number, optional. Where the text after a bullet starts in inches on the paper; tabs: array, optional, the tab stops of the whole text as objects of position (inches) and alignment (left, center, right or decimal); tabs_add: array, optional. Not with tabs, stops each shape gains beside its own, as objects as tabs takes them; tabs_slots: object, optional, not with tabs or tabs_add, the dialog's change of its stop list. It holds from, the stops it opened with, and to, the stops at OK, each as tabs takes it. Each shape takes to's stop in each slot that changed and keeps its own in the others; default_tab: number, optional, the distance between the default tab stops in inches on the paper; margin_left: number, optional. The left margin of the text block in points; margin_right: number, optional, the right margin in points; margin_top: number, optional, the top margin in points; margin_bottom: number, optional, the bottom margin in points; label: text, optional. The name of the undo step (the Text dialog's OK sends Character Properties) |
| `format.toggle` | Bold, Italic, Underline, Strikethrough, Bullets, Vertical Text, Caps | Home > Font |  | what: text, bold, italic, underline, strike, bullets, vertical, all_caps or small_caps. It is turned off when every shape selected has it and on otherwise (bullets is the first bullet or none, and the two caps are their case or normal). With nothing selected, it is turned off when the next shape drawn has it and on otherwise, for the next shapes |
| `operations.combine` | Combine the Selected Shapes | Developer > Shape Design > Operations |  | none |
| `operations.fitCurve` | Fit Curve the Selected Shapes | Draw > Shape Operations > Operations |  | tolerance: number of 0 or more, in the cells' own units like the engine's (`shape.fit_curve`); flags: whole number, optional, 0 or a sum of 1 (periodic splines), 2 (circular arcs) and 4 (break at abrupt changes). Each shape selected stays the same shape, and its paths are made of fewer segments within the tolerance |
| `operations.fitCurveDialog` | Fit Curve | Draw > Shape Operations > Operations |  | close: true to close the Fit Curve dialog without changing anything, and without it the dialog opens on a tolerance of a hundredth of an inch (a quarter of a millimetre on a metric page) with no box ticked. OK runs `operations.fitCurve` with the tolerance typed in the page's measurement unit and the flags the boxes say. Cancel changes nothing |
| `operations.fragment` | Fragment the Selected Shapes | Developer > Shape Design > Operations |  | none |
| `operations.intersect` | Intersect the Selected Shapes | Developer > Shape Design > Operations |  | none |
| `operations.join` | Join the Selected Shapes | Developer > Shape Design > Operations |  | none |
| `operations.offset` | Offset the Selected Shapes | Developer > Shape Design > Operations |  | distance: number above 0, at least 0.0001, in the cells' own units like the engine's (`shape.offset`). For each path of each shape selected, it makes two shapes, one on each side, and the originals stay |
| `operations.offsetDialog` | Offset | Developer > Shape Design > Operations |  | close: true to close the Offset dialog without changing anything, and without it the dialog opens on the distance of 0.25 inch (6 mm on a metric page). OK runs `operations.offset` with the distance typed in the page's measurement unit, and Cancel changes nothing |
| `operations.subtract` | Subtract the Selected Shapes | Developer > Shape Design > Operations |  | none |
| `operations.trim` | Trim the Selected Shapes | Developer > Shape Design > Operations |  | none |
| `operations.union` | Union the Selected Shapes | Developer > Shape Design > Operations |  | none |
| `operations.updateAlignmentBox` | Update Alignment Box | Developer > Shape Design > Operations |  | none |
| `page.select` | Go to Page | Page |  | id: whole number, the id of the page to show |
| `print.set` | Print Settings | File > Print |  | printer: text, the name of a printer in the window state's print.printers. Or `pdf` to save what would be printed as a file; copies: whole number, 1 to 999; collate: true or false; two_sided: text, default, off, long or short; color: text, color or grayscale; pages: text, what to print. It is all (Print All Pages), current (Print Current Page), view (Current View, the part of the page on view the drawing area shows), selection or custom. Selection is Print Selection, the shapes selected on the page on view, refused with nothing selected. Custom is Custom Print, the pages from `from` to `to`; from: whole number, Custom Print's first page, counted from 1 among the pages that print. Giving it chooses Custom Print; to: whole number, Custom Print's last page, at most the number of pages that print. Giving it chooses Custom Print; sheet: whole number, the sheet to show in the preview, from 1; zoom: number of percent from 25 to 400, or the text `fit` |
| `print.start` | Print | File > Print |  | path: text, the file to write when the destination is a PDF a program names it, and the window opens no dialog for it. Leave it out when the destination is a printer |
| `shapes.closeStencil` | Close Stencil | Home > Shapes > More Shapes |  | id: text, the id of an open stencil (see `stencil.list`), a built-in one or one opened from a file: it leaves the title list, and More Shapes opens a built-in one again |
| `shapes.copy` | Copy Masters | Home > Shapes |  | master: text, optional, the id of one master to copy, and without it the masters selected in the Shapes window are copied; stencil: text, optional, the id of the stencil of master as shape.drop takes it |
| `shapes.insertSelected` | Insert Selected Shapes | Home > Shapes |  | none |
| `shapes.moreResults` | More Results | Home > Shapes > More Shapes |  | stencil: text, the id of a stencil that has results in the search that is shown (a group of `stencil.search`): its heading shows all of them. Refused in words when no search is shown, the stencil has no result or all of its results are shown |
| `shapes.moveStencil` | Move Stencil | Home > Shapes > More Shapes |  | id: text, the id of a stencil in the title list (not Quick Shapes or the search results); to: whole number, optional. The place it takes among the stencils, from 0; by: whole number, optional, how many places it moves, negative for up. Give to or by, one of them |
| `shapes.openStencil` | Open Stencil | Home > Shapes > More Shapes |  | path: text, optional, the stencil file (.diacraft-stencil, .vssx or .vssm) to open (the stencil is then the one the Shapes window shows). Without it a person's click shows the file dialog, and a program's call is refused in words |
| `shapes.retryStencil` | Try Again | Home > Shapes > More Shapes |  | id: text, the id of a built-in stencil whose file could not be loaded in the browser (the Shapes window shows why, under its title): the file is asked for once more, and the gallery shows Loading until it comes. Refused in words for a stencil that has not failed |
| `shapes.search` | Search for Shapes | Home > Shapes > More Shapes |  | text: text, optional, the words to look for in the names and search words of the masters of every stencil (at most 128 characters, whole words, any case). The results show as the stencil `search`: one heading for each stencil with a match, the open stencils first and each run in the order of the names. Each shows its first four results in the order of theirs (`shapes.moreResults` shows them all). Blank text clears the search and shows the stencil shown before it. Without `text`, the words of the last search are searched again; mode: text, optional, `all` (the default, a master must have every word) or `any` (one word is enough) |
| `tool.arc` | Arc Tool | Home > Tools > Drawing Tools | `Cmd+7` | none |
| `tool.area_select` | Area Select | Home > Editing > Select |  | none |
| `tool.connector` | Connector Tool | Home > Tools | `Cmd+3` | none |
| `tool.ellipse` | Ellipse Tool | Home > Tools > Drawing Tools | `Cmd+9` | none |
| `tool.freeform` | Freeform Tool | Home > Tools > Drawing Tools | `Cmd+5` | none |
| `tool.lasso_select` | Lasso Select | Home > Editing > Select |  | none |
| `tool.line` | Line Tool | Home > Tools > Drawing Tools | `Cmd+6` | none |
| `tool.pencil` | Pencil Tool | Home > Tools > Drawing Tools | `Cmd+4` | none |
| `tool.pointer` | Pointer Tool | Home > Tools | `Cmd+1` | none |
| `tool.rectangle` | Rectangle Tool | Home > Tools > Drawing Tools | `Cmd+8` | none |
| `tool.text` | Text Tool | Home > Tools | `Cmd+2` | none |
| `tool.text_block` | Text Block Tool | Home > Tools | `Cmd+Shift+4` | none |
| `tool.vertical_text` | Vertical Text Box Tool | Insert > Text |  | none |
| `view.autoConnect` | AutoConnect | View > Visual Aids |  | on: true or false, and without it the box is toggled (View, Visual Aids, AutoConnect: the drawing's own setting, one `autoconnect.set` which a save keeps, and on means the pointer resting on a shape shows its four arrows). Refused while the program-wide setting is off |
| `view.connectionPoints` | Connection Points | View > Visual Aids |  | on: true or false, and without it the connection points are toggled. On, the connection points of the shapes in view are marked whatever the tool. Off, they are marked only while the Connector tool is on or a connector's end is dragged |
| `view.fitPage` | Fit Page to Window | View |  | none |
| `view.fitWidth` | Page Width | View |  | none |
| `view.grid` | Grid | View > Show |  | on: true or false, and without it the grid is toggled |
| `view.guides` | Guides | View > Show |  | on: true or false, and without it the guides are toggled |
| `view.pageBreaks` | Page Breaks | View > Show |  | on: true or false, and without it the box is toggled (View, Show, Page Breaks). It is the drawing's own setting: one `page_breaks.set`, which a save keeps and which is no undo step. On draws the lines where the page passes the printer paper |
| `view.pan` | Pan | View |  | dx: number, points to move the page to the right; dy: number, points to move it down |
| `view.rulers` | Ruler | View > Show |  | on: true or false, and without it the rulers are toggled |
| `view.zoom` | Zoom | View |  | percent: number, the zoom in percent from 1 to the page's top, at least 1000. A number past either end stops there; x: number, a screen x to zoom about (optional); y: number, a screen y to zoom about (optional, with x) |
| `view.zoomIn` | Zoom In | View | `Cmd+=` | none |
| `view.zoomOut` | Zoom Out | View | `Cmd+-` | none |
| `window.addShapeDataSet` | Add Shape Data Set | Data > Show/Hide |  | close: true to close the Add Shape Data Set dialog without sending anything, and without it the dialog opens (OK sends one `shapedata.set_add`, and Cancel nothing). The Add... button of the Shape Data Sets window opens it |
| `window.altText` | Edit Alt Text | Home > Shape Styles |  | of: text, optional, shape (the default) or page. A shape opens the Format Shape pane at its Alt Text section, with the Title box ready for typing. A page opens Page Setup on its Alt Text tab. The shape's right-click menu and the Accessibility pane's Add Alt Text fix run it; id: whole number, optional, the shape when of is shape, shown and selected on its page. The default is the shapes selected, and with none the command is refused; page: whole number, optional, the page's id (default: the page on view for a page, the page holding the shape for a shape) |
| `window.askShapeData` | Ask for Shape Data | Data > Show/Hide |  | id: whole number, the shape (not needed with close); page: whole number, optional, the page's id (default: the page on view); close: true to close the card, sending nothing. It opens the card a drop asks: the shape's fields that have Ask on drop, each with an editor of its type. OK sends one `shapedata.set` of the values changed, and Cancel nothing. A shape with no field that asks opens nothing. The Shapes window runs it after each drop |
| `window.assignLayer` | Assign to Layer | Home > Editing > Layers |  | close: true to close the Assign to Layer dialog without sending anything, and without it the dialog opens for the shapes selected. Each layer is ticked, clear or mixed by how many of them are on it. OK sends one `command.batch` of `layer.add` and `layer.assign` for what was changed, and Cancel nothing |
| `window.autoAlign` | Auto Align | Home > Arrange > Align |  | none |
| `window.autoAlignAndSpace` | Auto Align & Space | Home > Arrange > Position |  | none |
| `window.autoSpace` | Auto Space | Home > Arrange > Position |  | none |
| `window.autolinkAfterRefresh` | Autolink After Refresh | Data > External Data |  | on: true or false, optional, whether Autolink After Refresh is ticked, and without it the box is turned the other way. While it is ticked, the refreshes the window makes ask `data.refresh` to link the rows they add to shapes of the page on view. They link by the rules of the data set's last Link Data run, and the Automatic Link wizard opens when it has none |
| `window.backstage` | File View | File |  | page: text, `Home`, `New`, `Open` (not in the browser version), `Info` or `Print` to open the File view on it, or `close` to leave it |
| `window.behavior` | Behavior | Developer > Shape Design |  | close: true to close the dialog without writing, and without it the Behavior dialog opens on the shapes selected, on its Behavior tab. It has Interaction style (greyed), Selection highlighting, Resize behavior, Connector splitting, Miscellaneous and Group behavior. Each box is ticked, clear or mixed as the shapes' cells say (`shape.behavior`), and greyed when it fits none of the shapes. OK sends the boxes that changed to the shapes they fit in one `shape.set_behavior`, or one `command.batch` of them, named Shape behavior. Cancel and Escape write nothing. The Double-Click tab is greyed |
| `window.callout` | Callout | Insert > Diagram Parts |  | style: text, optional, the id of a tile of callout.styles (default: the first). It adds a callout of that style for each shape selected on the page on view, tied to it. With no shape selected, it adds one tied to nothing at the middle of the drawing area (`callout.insert`). The callouts made become the selection |
| `window.calloutFields` | Configure Callout | Insert > Diagram Parts |  | id: whole number, optional, a data callout of the page on view (default: the one shape selected). It opens the Configure Callout dialog, which lists the Shape Data of the shape the callout is tied to with a box each. OK sends one `callout.fields`, Cancel and Escape change nothing. When the callout is tied to no shape, it says why there is nothing to ask; close: true to close the dialog |
| `window.checkDiagram` | Check Diagram | Process > Diagram Validation |  | none |
| `window.closeView` | Close Window | View > Window |  | view: whole number, optional, the id of the window to close, and without it the window in front. Only the window closes and the drawing stays open, and the drawing's only window cannot be closed |
| `window.collapseSearch` | Collapse the Search Box by Default | File > Options > General |  | on: true or false, and without it the setting is turned on or off: the title bar's search box shrinks to a magnifier. One of the person's settings, off at first |
| `window.colorsDialog` | More Colors | Home > Shape Styles > Fill |  | target: text, the colour to choose, as the palette's key names it: fill, line, color (the text), stop_color, line_stop_color, fill_background, shadow_color, glow_colour, depth_colour, contour_colour or background_color (the ground of the page's background design). It may be theme_accent1 to theme_accent6, theme_dark, theme_light or theme_background, a colour of the open `New Theme Colors` dialog. It may be data_graphic_fill or data_graphic_text, the fill or text colour of the Color assignments row last used in the open Edit Item dialog. And without it the dialog is not opened; close: true to close the Colors dialog without changing anything. OK sends one `format.shape`, `format.text`, `format.gradient`, `format.shadow`, `format.glow`, `format.bevel` or `format.backgroundColor` with the colour as #rrggbb, a fixed colour that goes first in Recent Colors. For a colour of `New Theme Colors` or of Edit Item, OK only gives the colour to that dialog. Cancel and Escape change nothing |
| `window.columnSettings` | Column Settings... | Data > External Data |  | set: whole number, optional, the id of the data set (default: the tab in front). Opens the Column Settings dialog of that data set, its first column highlighted; close: true to close the dialog without sending anything |
| `window.compareDrawings` | Compare Drawings | Review > Compare |  | other: text, optional, the path of the other drawing. It is compared with the drawing on view at once, as OK of the dialog does, on a copy of the drawing and off the window's thread. The Compare pane opens, and without it the dialog opens; this_is: text, optional, newer (the default) or older, which of the two the drawing on view is (the dialog's Compare type); scope: text, optional, drawing (the default) or org. Org is Compare Organization Data: the dialog is titled so, and only the positions of an organization chart are compared; again: true to compare again with what the last comparison asked. It is Compare Again; results: text, optional, a path that ends in .csv. It compares again and writes the items there (Save Results, whose button asks the chooser for the path); choose: whole number, optional, the number from 0 of a line of the Compare pane to show. Its page is brought up and its shape selected; close: true to close the dialog and the pane, which changes nothing |
| `window.configureRefresh` | Configure Refresh | Data > External Data |  | set: whole number, optional, the id of a data set as data.sets lists it (default: the tab in front, else the first data set); close: true to close the box without sending anything, and without it Configure Refresh opens. OK sends one `data.configure_refresh`. Change Data Source... first warns that replacing the source might break existing shape links, then opens the Data Selector on its file page |
| `window.connectionMinGap` | Minimum Distance Between Doubled Connection Points | File > Options > Advanced |  | inches: number, paper inches from 0.01 to 2 (0.254 mm to 50.8 mm), the least distance between the points a doubling makes. An edge whose added points would be closer is not doubled. It is the program-wide setting, 3 mm at first, saved with the person's settings and no edit of the drawing. It is sent as `min_gap` with every doubling and read for every enabled state (File, Options, Advanced) |
| `window.connectionPointsDo` | Double or Halve Connection Points | Home > Tools |  | action: text, double or halve (the engine's `shape.connection_points`). Double adds a point in the middle of each portion of the edge and moves no existing point. Halve takes away the points of the last doubling and never an original point; target: text, optional, pointer, all or menu. Pointer, the default, is the edge under the pointer, else every edge of the shapes selected, as Ctrl+Alt+K and Ctrl+Alt+Shift+K do. All is every edge of the shapes selected, as the ribbon's rows do. Menu is the edge at the right click that opened the menu, else every edge, as the right-click rows do. It is refused in words when it would change nothing (the rows are greyed then), and the status bar says what changed |
| `window.containerAdd` | Add Container | Insert > Diagram Parts > Container |  | style: text, optional, one of the ids container.styles lists (default strip). The container goes round the shapes selected and holds them. With none selected, an empty one is dropped in the middle of the view. The container it makes is selected |
| `window.containerDo` | Container | Container Format |  | op: text, what to do to the containers selected (add_member: to the shapes selected): style, heading, margin, fit, auto_resize, lock, disband, select_contents or add_member; value: text, optional, what the operation takes. A style id (style), top or right or bottom or left or rotate (heading), none or narrow or medium or wide or inches (margin), none or expand or fit (auto_resize) |
| `window.contextHelp` | Help on This | Help |  | place: text, optional, a place of the help map to open the help of (ribbon:Control, group:Group, tab:Tab, dialog:id, dialog:id/tab, pane:word, backstage:Page, window:area or cmd:command). Without it, the place F1 would take: the dialog on view, else the control, else the pane or area with the keyboard or the pointer, else the help home. It opens the Help pane, a dialog staying open, and answers what the pane shows with the place it took as `context` |
| `window.copyPagePicture` | Copy Page as Picture | Page |  | page: whole number, optional, the id of the page to copy (the page on view when left out, a background page and a page with no shapes too). The whole page on its paper, with its backgrounds behind it, goes on the system clipboard as pictures alone, whatever is selected, and the shapes do not go. The drawing does not change and the call is no undo step |
| `window.customDictionaries` | Custom Dictionaries | File > Options > Proofing |  | close: true to close the Custom Dictionaries window, and without it the window opens (File, Options, Proofing, Custom Dictionaries), refused while Suggest from main dictionary only is on. Its buttons send dictionary.new, dictionary.attach, dictionary.add_word, dictionary.remove_word, dictionary.clear, dictionary.set_default, dictionary.set_language and dictionary.detach |
| `window.customProperties` | Custom Properties... | File |  | close: true to close the Custom Properties dialog without sending anything, and without it the dialog opens on the drawing's custom properties (OK sends one `document.set_properties` with the rows changed, and Cancel nothing) |
| `window.dataField` | Choose Data Field | Data > Show/Hide |  | field: text, optional, the label of a data field of the page on view: it is highlighted in Data Graphic Fields, and the Data Graphics gallery, Position and Configure act on it. Without it no field is highlighted |
| `window.dataGraphicConfigure` | Configure | Data > Data Graphics |  | none |
| `window.dataGraphicItem` | Edit Item | Data > Data Graphics > Configure |  | name: text, the data graphic the item is in (data_graphic.list names them), needed unless close is true; index: whole number, optional, the item to edit, counting from 1, with the Data field list greyed. Without it the dialog is titled `New Item` and its OK adds an item; close: true to close the dialog without changing anything. OK sends one `data_graphic.item`, and Cancel and Escape send nothing |
| `window.dataGraphicPosition` | Position | Data > Data Graphics |  | horizontal: text, optional, far_left, left_edge, left, center, right, right_edge or far_right; vertical: text, optional, above, top_edge, top, middle, bottom, bottom_edge or below. Moves the data graphic items of the field highlighted in Data Graphic Fields, on the shapes selected, to the place or the pair of places given (the presets of the Position menu give both). Greyed with no shape selected, where `data_graphic.position` without `ids` still moves every shape of the page that shows the field |
| `window.dataGraphicSelect` | Select Shapes that use this Graphic | Data > Data Graphics |  | name: text, the data graphic of the drawing. It selects the shapes of the page on view that have it, and is refused where none has |
| `window.dataSelector` | Custom Import | Data > External Data |  | close: true to close the Data Selector, which changes nothing, and without it the Data Selector opens on its first page. Its pages choose a file, its worksheet or range or its delimiter, the columns, rows and key, and Finish sends one `data.import` |
| `window.defineShapeData` | Define Shape Data | Data > Show/Hide |  | set: text, optional, the name of a shape data set, to open the dialog on the set's fields and not a shape's. OK then sends one `shapedata.set_define`, and the Define... button of the Shape Data Sets window runs it so; close: true to close the Define Shape Data dialog without sending anything, and without it the dialog opens. It opens on the fields of the one shape selected, hidden ones too. OK sends one `shapedata.define` with the whole list, and Cancel nothing. The shape's right-click menu (Data, Define Shape Data) and the Shape Data window's own menu open it |
| `window.deleteDataGraphic` | Delete Data Graphic | Data > Data Graphics |  | name: text, the data graphic of the drawing, not needed with close; close: true to close the question without deleting anything. Asks Yes or No whether to delete a data graphic that shapes use, as Delete in the gallery's tile menu does. Yes sends one `data_graphic.delete` and No nothing. A data graphic no shape uses is deleted at once |
| `window.deleteShapeDataSet` | Delete Shape Data Set | Data > Show/Hide |  | name: text, the set to ask about, not needed with close; close: true to close the question without deleting anything. Asks Yes or No whether to delete the set, as the Delete button of the Shape Data Sets window does (Yes sends one `shapedata.set_delete`, No nothing) |
| `window.developer` | Show the Developer Tab | Window |  | on: true or false, and without it the tab is toggled |
| `window.developerMode` | Run in Developer Mode | File > Options > Advanced |  | on: true or false, and without it the setting turns the other way. One of the person's settings, off at first and kept with them, and in no drawing. It is not the Developer tab, which `window.developer` shows |
| `window.displayLanguage` | Display Language | File > Options > Language |  | code: text, auto (the system's preferred languages) or the code of an offered language (en, de, fr and the others Options lists), in any case. The window shows it from the next frame, with no restart, and keeps it with the person's settings, auto at first. Another code is refused in words, and no dialog opens (File, Options, Language) |
| `window.distributeShapes` | More Distribute Options | Home > Arrange > Position |  | close: true to close the Distribute Shapes dialog without sending anything, and without it the dialog opens. It opens with Horizontal Space pressed, and one of its eight buttons is pressed at a time (OK runs `shape.distribute`, with `guides` when its box is ticked) |
| `window.dropFiles` | Drop Files | File |  | paths: array of text, the files dropped, at most 8 taken, each read under the automation roots as file.open reads it; x: number, optional, the window point of the drop from the left in logical pixels, with y. By the browser's rule, a picture's middle goes under that point, held to the page; y: number, optional, from the top. With no point, as the desktop's drop: the middle of the part of the page the window shows. A drawing among them opens (with no dialog) and a picture (PNG, JPEG, GIF, BMP, TIFF, EMF, WMF, SVG or SVGZ) is placed on the page in view with an undo step of its own. It answers {placed: [{path, page, id}], opened: [path], refused: [{path, says}]} |
| `window.editDataGraphic` | Edit Data Graphic | Data > Advanced Data Linking |  | name: text, optional, the data graphic of the drawing to open on, as Edit... in the gallery's tile menu does. Only selected shapes then means the selected shapes that have it; close: true to close the Edit Data Graphic dialog without changing anything, and without it the dialog opens. It opens on the data graphic of the first shape selected that has one, and is refused when no shape selected has one. OK and Apply send one `data_graphic.edit` with the whole list of items, the default position and the two display options. With Only selected shapes chosen, that is for the shapes selected when it opened. Cancel and Escape send nothing |
| `window.editText` | Edit Text | Home > Tools |  | id: whole number, optional, a shape of the page on view, which is selected (default: the one shape selected). It opens the shape's text for editing in the drawing, as F2 and a double click do: all its characters selected, the edit ended by Escape, Ctrl+Enter or a click away. One `shape.set_text` is sent when the text changed, and a group whose IsTextEditTarget is FALSE opens the member on top of it. It is refused in words with nothing or several shapes selected and no id, for a guide, and for locked text (LockTextEdit) |
| `window.enableAutoConnect` | Enable AutoConnect | File > Options > Advanced |  | on: true or false, and without it the setting is toggled (File, Options, Advanced, Enable AutoConnect: the program-wide setting, on at first and not saved, and off means no drawing shows arrows and the View box is greyed out) |
| `window.explorerBranch` | Fold or Unfold a Branch of Drawing Explorer | View > Show > Task Panes |  | branch: text, foreground_pages, background_pages, styles, masters, fill_patterns, line_patterns or line_ends (or its title). Or page, shapes (a page's or a group's Shapes folder), layers (a page's Layers folder) or group; page: whole number, optional, the id of the page, needed for page, shapes, layers and group; shape: whole number, optional. The id of the group, needed for group, and for shapes it names the group's folder and not the page's; open: true to unfold it, false to fold it, and without it the branch is toggled |
| `window.explorerPick` | Select a Shape of Drawing Explorer | View > Show > Task Panes |  | id: whole number, the shape; page: whole number, optional, the id of its page (default: the page on view). The page is shown and the shape selected alone and brought into view. A member of a group is selected inside it, and a shape that cannot be selected is told in words |
| `window.explorerRename` | Rename in Drawing Explorer | View > Show > Task Panes |  | of: text, page, shape, layer, style or master; id: whole number, its id (a layer's number); page: whole number, optional, the page of a shape or a layer (default: the page on view). Opens the name box of the row, which F2 does. A folder, a pattern and a built-in style keep their names |
| `window.externalData` | External Data Window | Data > Show/Hide |  | shown: true to show the External Data window, false to close it, and without it and without dock the window is toggled; dock: text, optional, bottom (below the drawing, the default) or right (a pane of the right dock). It moves the window there, open or closed as it is, and a window that opens docks where it was put last |
| `window.externalDataArrange` | Arrange External Data | Data > External Data |  | column: text, optional, the identity of a column of the data set as data.sets lists it, to arrange the rows by it, and left out or null for Original Order, the data set's own order. Choosing the column the rows are arranged by turns them the other way, and arranging is not a step of Undo; set: whole number, optional, the id of the data set (default: the tab in front) |
| `window.externalDataSelect` | Select External Data Rows | Data > External Data |  | rows: array of whole numbers, optional, the ids of rows of the data set as data.rows lists them, to select alone, and a missing row is refused. Unless the focus row is among them, the first one is the focus row. Give rows or all and not both. Selecting is no undo step; all: true, optional, selects every row of the data set; set: whole number, optional, the id of the data set (default: the tab in front) |
| `window.field` | Field | Insert > Text |  | close: true to close the Field dialog without sending anything, and without it the dialog opens. It opens for the open text box, the field going where the caret is, or for the one shape selected, the field going at the end of its text. OK sends one `text.insert_field` |
| `window.find` | Find | Home > Editing > Find | `Cmd+F` | mode: text, find or replace, default find (or the mode the open dialog has): the dialog to open, a floating window that does not shade the drawing area. An open one changes to it and keeps what was typed; what: text, optional, for Find what; with: text, optional, for Replace with; scope: text, optional, selection, page or all; in: array of text, shape_data, shape_name or user_cell, optional. It is what the Find dialog looks in, and the Replace dialog replaces shape text; match_case: true or false, optional; whole_words: true or false, optional; action: text, optional, next, replace or replace_all. It does what the button of that name does. Find Next runs `edit.find` from the match the dialog is at, then shows its page and selects its shape. Replace runs `edit.replace` of that match and goes on. Replace All runs `edit.replace` for every match as one undo step. The answer's `find` says what it did; close: true to close the dialog |
| `window.followLink` | Follow Hyperlink | Insert > Links |  | id: whole number, the shape whose link is followed. `hyperlink.follow` says where it goes, and a link of this drawing shows its page (and selects its shape). A web, FTP or mail address is answered with opened false and a note and is not opened, because only a person's click opens one. A program started with --automation-open-links has it opened under the same rules and is answered opened true |
| `window.freeformSmoothing` | Freeform Smoothing | File > Options > Advanced |  | smoothing: number, 0 to 10, how much a stroke of the Freeform tool is smoothed before its curve is fitted. It is the window's own setting, 5 at first and not saved, and only read when it is left out; percent: number, 0 to 100, the former name and scale of the same setting, still taken as an alias. Give either `smoothing` or `percent`, not both |
| `window.fullScreen` | Full Screen | View > Views |  | on: true or false, optional: true goes to full screen with the keyboard locked (a click is what lets the browser do it), false leaves it, and without it the window turns the other way from how it is |
| `window.headerFooter` | Edit Header & Footer | File > Print |  | close: true to close the Edit Header & Footer dialog without sending anything, and without it the dialog opens on the drawing's print header and footer (OK sends one `file.set_print_header_footer` with what was changed, and Cancel nothing) |
| `window.help` | Help | Help | `F1` | topic: text, optional, the id of the topic to open. An unknown id opens the help home with a line saying so, and without it, with nothing else, the help home opens; anchor: text, optional, a heading of the topic; search: text, optional. Words to search the topics for; back: true to go back one place of the pane's history; forward: true to go forward one; close: true to close the Help pane. It opens the Help pane at the right of the drawing area, and answers what the pane shows |
| `window.hyperlinks` | Link | Insert > Links | `Cmd+K` | close: true to close the Hyperlinks dialog, sending nothing, and without it the dialog opens for the shapes selected. For one shape it opens on its hyperlinks, and OK sends one `hyperlink.set` with the list. For several it opens on one empty row, and OK sends one `hyperlink.add`. That adds the rows to every shape and keeps the links each has, passing over a shape on a locked layer with a notice. Cancel sends nothing. A program gives links to shapes with `hyperlink.add` and no dialog |
| `window.ignoreIssue` | Ignore This Issue | Process > Diagram Validation |  | rule: true or false, whether the issue selected in the Issues pane or its rule is meant; on: true to ignore, false to stop ignoring. It is refused in words when no issue is selected or the issue is in the state the choice leads to |
| `window.insertPage` | Insert Page | Page |  | none |
| `window.insertPicture` | Pictures | Insert > Illustrations |  | path: text, optional, the picture file (PNG, JPEG, GIF, BMP, TIFF, EMF, WMF, SVG or SVGZ). `insert.picture` puts it on the page on view, with no dialog, and it becomes the selection. Without it a person's click shows the desktop's file chooser, and the file chosen is inserted the same way. A program's call without it is refused in words |
| `window.keyTips` | KeyTips | Window |  | show: true or false, optional. True shows the first level of the ribbon's KeyTips as the key that shows them does (over the File view, that view's boxes). False hides the boxes of whatever level shows, with the menu or folded group's card they are in. Without it they turn the other way. On a Mac desktop that holds only once window.macKeyTips chose a key, and not with a dialog or Presentation Mode over the window |
| `window.language` | Set Proofing Language | Review > Language |  | close: true to close the Language window without changing anything, and without it the window opens (Review, Language, and a click on the status bar's language). It opens on the characters selected in the open text box, else on the shapes selected, else on the drawing. Its OK sends `format.text` with the language and Do not check spelling that were changed, or `document.language` for the drawing, one undo step. A program sends those commands itself |
| `window.languagePreferences` | Language Preferences | Review > Language |  | none |
| `window.layerProperties` | Layer Properties | Home > Editing > Layers |  | close: true to close the Layer Properties dialog without sending anything, and without it the dialog opens on the layers of the page on view. OK and Apply send one `command.batch` of `layer.delete`, `layer.set` and `layer.add` for what was changed, and Cancel nothing |
| `window.linkData` | Link Data | Data > Advanced Data Linking |  | set: whole number, optional, the id of a data set as data.sets lists it (default: the tab in front, else the first set); close: true to close the wizard, sending nothing, and without it the Automatic Link wizard opens. Its first page asks which shapes, all of the page's or the ones selected. Its second asks which Data Column equals which Shape Field and whether to Replace existing links. Finish sends one `data.autolink` |
| `window.linkRow` | Link to Selected Shapes | Data > External Data |  | set: whole number, a data set's id as data.sets lists it (not needed with close); row: whole number, a row's id as data.rows lists it (not needed with close); shapes: array of 1 to 5000 whole numbers, optional. The shapes to link to the row (default: the shapes selected); page: whole number, optional, the id of the shapes' page (default: the page on view); replace: true or false, optional, as data.link takes it. Left out, a shape that holds another row of the set is asked about where the set's link replace rule is prompt, and otherwise nothing is asked. In the question, Replace links the shapes and Cancel changes nothing; close: true to close the question without linking |
| `window.macKeyTips` | Show KeyTips With | File > Options > Advanced |  | key: off, option or shift_option. What shows the ribbon's KeyTips on a Mac: nothing (the default), a tap of Option, or a tap of Shift with Option. One of the person's settings, in the desktop version on a Mac only |
| `window.masterHelp` | Help on a Master | Help |  | master: text, what shape.drop takes as the master; stencil: text, optional, the id of its stencil as shape.drop takes it. It opens the Help pane on the topic of stencils and masters, the Help of a master's menu in the Shapes window. For a master that names a help file of its own the pane says that DiaCraft does not open it, and the answer gives the name as `masterHelp` |
| `window.newComment` | New Comment | Review > Comments |  | id: whole number, optional, the shape the comment is for (default: the shape selected when one is, else the page); page: whole number, optional, the id of the page (default: the page on view). Opens the Comments pane with a box for the comment, and the comment is made by `comment.add` when it is posted |
| `window.newDataGraphic` | Create New Data Graphic | Data > Advanced Data Linking |  | close: true to close the `New Data Graphic` dialog, changing nothing, and without it the dialog opens with no item, Far Right and Middle as the default position and both display options clear. `New Item` opens Edit Item to add an item to its list. OK and Apply send one `command.batch` named `New Data Graphic`, making the data graphic. With shapes selected, they ask whether to give it to them in the same undo step. Cancel and Escape send nothing |
| `window.newScreenOnLaunch` | Show New Screen on Launch | File > Options > Advanced |  | on: true or false, and without it the setting is turned on or off. One of the person's settings, off at first, and it takes effect at the next start (File, Options, Advanced) |
| `window.newView` | New Window | View > Window |  | none |
| `window.nextView` | Next Window | View > Window | `Cmd+F6` | none |
| `window.openView` | Open | File | `Cmd+O` | none |
| `window.options` | Options | File |  | tab: text, General, Proofing, Save (desktop), Language, Customize Ribbon or Advanced. The Options dialog opens on it with what the window holds. The General page shows the choice of ScreenTip style and the box Collapse the Search box by default. The Proofing page shows the spelling boxes, and the Save page the AutoRecover row: a check box and a box of minutes. The Language page shows the display language, the editing languages and the regional format, and the Customize Ribbon page the Developer tab's box. The Advanced page shows the boxes Select shapes partially within area, Minimum distance between doubled connection points, Show Shapes window ScreenTips, Show other ScreenTips and Show shortcut keys in ScreenTips. It also shows the box Show this number of Recent Documents, the box `Show New screen on launch`, on a Mac desktop the choice Show KeyTips with, and the box Run in developer mode. OK sends `proofing.options`, `window.recoveryInterval` (desktop), `window.displayLanguage`, `language.editing`, `window.regionalFormat`, `window.screentipStyle`, `window.collapseSearch`, `window.developer`, `window.selectPartially`, `window.connectionMinGap`, `window.macKeyTips` (on a Mac desktop), `window.recentNumber`, `window.shapesTips`, `window.otherTips`, `window.tipKeys`, `window.newScreenOnLaunch` and `window.developerMode` for what was changed; close: true to close the dialog without changing anything |
| `window.orgChartAutoLayout` | Apply Automatic Layouts to Shape Styles | Org Chart > Shapes > Change Style |  | on: true or false, and without it the mark is turned. Checked, a family chosen in Change Style is laid out again as a second undo step, Layout, after Apply Style, and cleared, every position keeps its centre. The mark is the window's own (provisional), checked when the window opens |
| `window.orgChartDo` | Org Chart | Org Chart |  | op: text, what the Org Chart tab does: layout, relayout, style, family, arrange, picture, picture_delete or picture_hide; value: text, optional, what the operation takes. One of the six layouts of orgchart.layout (layout), default or an id of orgchart.styles (style), an id of orgchart.change_family (family), or horizontal, vertical_right, vertical_left or inherit (arrange, to the position selected); path: text, optional, the picture file. It is for picture, to the position selected. Without it a person's click shows the file chooser, as Insert, Pictures does, and a program's call is refused in words. The page is the one on view |
| `window.otherTips` | Show Other ScreenTips | File > Options > Advanced |  | shown: true or false, and without it the setting is turned on or off. The tips that neither the ScreenTip style nor Show Shapes window ScreenTips governs: those of the status bar, the panes, the page tabs, the dialogs and the hover texts a drawing carries. One of the person's settings, on at first |
| `window.pageSetup` | Page Setup | Design > Page Setup |  | tab: text, Print Setup, Page Size, Drawing Scale, Page Properties, Layout and Routing or Alt Text. The Page Setup dialog opens on it for the page on view, and changes nothing until its OK; page: whole number, optional. The id of the page to set up instead of the page on view, or with `new` the page whose setup the added page takes; new: text, optional, background or foreground. The dialog is for a page of that type that is still to be made, named Background-N for a background page or Page-N for a foreground page, for the first N no page has. The name stays when the Type is switched. Its OK adds the page with what the dialog holds, in one undo step, where Cancel adds nothing; close: true to close the dialog without sending anything |
| `window.pane` | Task Pane | View > Show > Task Panes |  | pane: text, size_position, format_shape, pan_zoom, drawing_explorer, shape_data, shape_data_sets, comments, accessibility, issues, help, compare, data_graphic_fields, external_data or refresh_conflicts (or the pane's title, Size & Position and so on). It is the pane at the right of the drawing area. external_data is the External Data window, which is shown where it docks, as window.externalData shows it; shown: true to open it, false to close it, and without it the pane is toggled |
| `window.paneDock` | Dock a Pane | View > Show > Task Panes |  | pane: text, the pane to put in a space (it is opened if it is not open); with: text, optional, another pane that is open. The pane shares its space, with tabs along the bottom, and without it the pane takes a space of its own at the bottom of the stack |
| `window.paneFloat` | Float Window | View > Task Panes |  | pane: text, shapes (the Shapes window) or a pane as window.pane names it, size_position and so on or its title. The Help pane stays docked; floating: true to float it over the drawing, opening it if it is closed. False docks it, and without it a window that is docked floats and one that floats docks; x: number, optional. The distance in points from the left of the program window to the left of the floating window; y: number, optional. The distance in points from the top of the program window to its top; width: number, optional, its width in points; height: number, optional, its height in points. What is left out is where and as large as the window floated last, or as it is docked. The window is kept whole inside the program window and never smaller than its least size |
| `window.paneMove` | Move a Pane's Space | View > Show > Task Panes |  | pane: text, an open pane; up: true to move its space one place up the stack, false to move it one place down |
| `window.paneTab` | Show a Pane's Tab | View > Show > Task Panes |  | pane: text, an open pane that shares a space with others: its tab comes to the top of the space |
| `window.pasteAsHyperlink` | Paste as Hyperlink | Home > Clipboard > Paste |  | x: number, optional, the paper inch of the page where the middle of the shape it makes goes; y: number, optional, the same up the page. Give both or neither: with neither it goes where a pasted text goes. It reads the system clipboard. DiaCraft shapes copied from a saved drawing become a text shape showing the drawing's file name, with one hyperlink to that file. Plain text that is one web, FTP, mail or file address becomes a text shape showing it, with one hyperlink to it. It is one undo step (edit.paste_hyperlink), and the shape made is selected. Anything else is refused in words |
| `window.pasteSpecial` | Paste Special | Home > Clipboard > Paste | `Cmd+Alt+V` | format: text, optional, one of shapes, svg, emf, wmf, png, bitmap, bmp, tiff, jpeg, gif, html, rtf, excalidraw, text or files. That format alone is read from the system clipboard and pasted as one undo step with no dialog (with the dialog open it is the dialog's OK); x: number, optional. The paper inch of the page where the paste goes; y: number, optional, the same up the page (give both or neither); close: true to close the dialog and paste nothing. Without format and close it opens the Paste Special dialog, which lists the formats the system clipboard holds that DiaCraft reads |
| `window.presentation` | Presentation Mode | View > Views | `F5` | on: true or false, optional. With true, the drawing's pages show one at a time in full screen with nothing but the page, starting on the page on view. When a background page is on view, it starts on the first page that is not a background. With false it ends and gives back the window as it was, and without it the mode turns the other way from how it is |
| `window.previousView` | Previous Window | View > Window | `Cmd+Shift+F6` | none |
| `window.proofingOptions` | Proofing Options | File > Options > Proofing |  | none |
| `window.protection` | Protection | Developer > Shape Design |  | close: true to close the dialog without writing, and without it the Protection dialog opens on the shapes selected. Under Protect, it has the boxes Width, Height, Aspect ratio, X position, Y position, Rotation, Begin point, End point, Text and Format. Then come From selection, From deletion, From group formatting, From replacement, From theme colors, From theme effects, From theme fonts, From theme connectors and From theme index. Each is ticked, clear or mixed as the shapes' locks say (`shape.protection`), with All and None. OK sends one `shape.protect` with the boxes that changed, Cancel and Escape write nothing |
| `window.quickImport` | Quick Import | Data > External Data |  | close: true to close Quick Import, which changes nothing, and without it the box that takes a file opens. Done imports it with `data.import` and brings up the External Data window. When the build has `data.autolink`, Done links with it the rows to the shapes of the page on view whose text is a value of the data. It shows how far it got |
| `window.recent` | Recent Drawings | File > Open |  | action: text, list, open or remove. `list` answers the recent drawings, most recent first, as drawings (each with path, name, at and favorite) and count. Through the control channel with --automation-read-root, it answers only those inside the read roots. `open` opens the drawing at path as file.open does, with no question about unsaved changes and nothing put on the list. Only what a person opens in the window is listed. `remove` takes path off the list of recent drawings and the favourites, and leaves the file where it is; path: text, the drawing's path as the list keeps it, for open and remove |
| `window.recentNumber` | Show This Number of Recent Documents | File > Options > Advanced |  | count: whole number from 0 to 50, how many recent drawings the File views show. Home shows the first ten at most, the Open view this many, and 0 none. The list keeps every entry, and the favourites show whatever the number. It is the program-wide setting, 50 at first, saved with the person's settings (File, Options, Advanced) |
| `window.recover` | Recover Drawings | File |  | none |
| `window.recoveryInterval` | AutoRecover Interval | File > Options > Save |  | minutes: whole number from 0 to 120, how many minutes pass between the desktop program's recovery copies of a drawing with unsaved changes, and 0 writes none. The Save page's box takes 1 to 120 and its check box maps to 0. The person's setting, 10 at first, saved with the settings (File, Options, Save) |
| `window.refreshAll` | Refresh All | Data > External Data |  | none |
| `window.refreshData` | Refresh Data | Data > External Data |  | set: whole number, optional, the id of a data set as data.sets lists it, which is selected in the list; close: true to close the box, which changes nothing, and without it the Refresh Data box opens. It lists each data set with when it was last refreshed and how its last refresh went. It has Refresh, Refresh All, Stop, Configure..., Show this dialog box on file open, Close and Help |
| `window.regionalFormat` | Regional Format | File > Options > Language |  | format: system or language. How the dates of print headers and footers are written: system by the system's regional settings, language by those of the language of the window. One of the person's settings, system at first (File, Options, Language) |
| `window.relayout` | Re-Layout Page | Design > Layout |  | style: text, optional, flowchart, hierarchy, compact_tree, radial or circular; direction: text, optional, the direction of the style (page.relayout); alignment: text, optional, for a hierarchy; spacing: number, optional. It is in paper inches; connector_style: text, optional; appearance: text, optional; apply_routing: true or false, optional; enlarge_page: true or false, optional. It runs `page.relayout` for the shapes selected on the page on view, or for the whole page when none is, and what is selected stays selected |
| `window.relayoutOptions` | More Layout Options | Design > Layout |  | close: true to close the Configure Layout dialog without sending anything, and without it the dialog opens with what the page's layout cells say (Apply and OK run `page.relayout`) |
| `window.renameDataGraphic` | Rename Data Graphic | Data > Data Graphics |  | name: text, the data graphic of the drawing, not needed with close; close: true to close the dialog without renaming anything. Opens the Rename Data Graphic dialog, as Rename... in the gallery's tile menu does: its Name box holds the name, OK sends one `data_graphic.rename` and Cancel nothing |
| `window.renameDataSet` | Rename Data Source | Data > External Data |  | set: whole number, optional, the id of the data set (default: the tab in front). Shows the External Data window and opens an editor in the data set's tab, holding its name. Enter sends one data.set with rename, Escape keeps the old name, and an empty name and the name of another data set are refused; close: true to close the editor without sending anything |
| `window.reorderPages` | Reorder Pages | Page | `Cmd+Alt+P` | close: true to close the Reorder Pages dialog, and without it the dialog opens |
| `window.ribbon` | Collapse the Ribbon | Window | `Cmd+F1` | collapsed: true or false, and without it the ribbon is toggled |
| `window.rulerGrid` | Ruler & Grid | View > Show |  | close: true to close the Ruler & Grid dialog without sending anything, and without it the dialog opens on the page on view with what its cells say, per axis. OK sends one `page.ruler_grid` with the fields that were changed, and none when nothing was. A value out of range is refused in words with the dialog left open. Cancel and Escape send nothing |
| `window.sampleDetail` | Sample Detail | File > New |  | sample: text, optional, the id of a sample in sample.list: the File view opens on `New`, Sample Diagrams, with the information pane of that sample (Open makes the drawing and Close goes back); close: true to close the information pane |
| `window.screenTip` | ScreenTip | Insert > Text |  | close: true closes the ScreenTip dialog without changing a shape. Otherwise opens it for the one shape selected. OK sends shape.set_screen_tip. A program can set that cell without a dialog. |
| `window.screentipStyle` | ScreenTip Style | File > Options > General |  | style: descriptions, names or none. What the tips of the ribbon, the Quick Access Toolbar, menus and the File view show: the feature descriptions and Learn more (the default), the names and why a control is off, or no tip. One of the person's settings |
| `window.search` | Search | Help | `Alt+Q` | query: text, optional, the words to put in the title bar's Search box, at most 255 characters. A longer text is cut, and without it the box keeps what it holds; run: whole number, optional, the row of the list to run, counted from 0, as Enter on it would. A row that asks a person for a file is not run; close: true to close the list and empty the box, and without it the list is opened. The answer lists the rows as the box shows them, each with its kind (command, menu, help or drawing), label, place, id, enabled, reason and key |
| `window.selectByType` | Select by Type | Home > Editing > Select |  | close: true to close the dialog without selecting, and without it the Select by Type dialog opens. It lists the seven types, the two roles and the layers of the page on view, each ticked or not. OK is quiet until something is ticked, then sends one `edit.selectByType` with what is ticked. Cancel and Escape select nothing |
| `window.selectMatchingRow` | Select Matching Row | Data > External Data |  | set: whole number, optional, the id of a data set; shape: whole number, optional, the shape in conflict; page: whole number, optional, the id of the shape's page. Left out, the shape selected in the Refresh Conflicts pane, else the first shape whose row cannot be told from another; close: true to close the box, and without it the box opens. It lists the rows the shape could be linked to, and OK sends one `data.resolve` with action row |
| `window.selectPartially` | Select shapes partially within area | File > Options > Advanced |  | on: true or false, and without it the setting is toggled (File, Options, Advanced, Select shapes partially within area). It is the program-wide setting, off at first and not saved. On means that a net, Area Select and Lasso Select also select the shapes they touch |
| `window.shapeFilter` | Filter this stencil | Window > Shapes |  | query: text, case-insensitive substring of current stencil master names (scan at most 4096 input Unicode characters, CR/LF become spaces, other controls are removed, then cap at 128 Unicode characters) |
| `window.shapeReports` | Shape Reports | Review > Reports |  | close: pass true to close the Reports dialog, which changes nothing. Otherwise it opens on the first report or keeps the one chosen. Its Run opens the Run Report step for the report chosen. There OK with Table on the page calls `report.run` with place true on the page on view, OK with CSV file calls `report.export`, and Close changes nothing; report: text, optional. The id or the name of a report of `report.list` to choose in the dialog; run: pass true to open the Run Report step, without which the list of reports is shown |
| `window.shapes` | Shapes Window | View > Task Panes |  | shown: true or false, and without it the Shapes window is toggled |
| `window.shapesTips` | Show Shapes Window ScreenTips | View > Task Panes |  | shown: true or false, and without it the tooltips of the Shapes window's tiles are turned on or off |
| `window.shapesheet` | Show ShapeSheet | Developer > Shape Design |  | of: text, shape or page or document or style or master, and without it the sheet of the first shape selected, or of the page on view when none is; id: whole number. The shape (of shape), or the shape of the master (of master); page: whole number. The page of the shape, or the page itself (of page), default the page on view; style: whole number, the style (of style); master: whole number, the master (of master). Its page sheet opens unless id names a shape of it. It opens the sheet in a tab of the sheet area, or brings forward the tab that shows that sheet already, and gives the sheet the focus |
| `window.sheetAddRow` | Add a Row to a ShapeSheet Section | ShapeSheet Design > Editing |  | section: text, Prop or Hyperlink or Actions (or their labels Shape Data and Hyperlinks). A row is added at the end of that section of the sheet on top, as the Editing group's Shape Data, Link and Shape Action do. The section is made first, with its one row, when the sheet has none |
| `window.sheetClose` | Close a ShapeSheet Tab | Developer > Shape Design |  | tab: whole number from 0, or text, the title of the tab, and without it the tab on top: the tab closes, and the sheet area goes with the last one |
| `window.sheetCollapse` | Fold or Open a Section | ShapeSheet Design > View |  | section: text, the name of a section of the sheet on top, in any letter case; open: true or false, and without it the section is folded or opened the other way |
| `window.sheetDeleteRow` | Delete a ShapeSheet Row | ShapeSheet Design > Rows |  | none |
| `window.sheetDeleteSection` | Delete a ShapeSheet Section | ShapeSheet Design > Sections |  | none |
| `window.sheetDock` | Dock the ShapeSheet | Developer > Shape Design |  | at: text, below or beside or fill: where the sheet area sits (beside is shown below while the middle band is narrower than 640 points) |
| `window.sheetEdit` | Edit a ShapeSheet Cell | ShapeSheet Design > Editing |  | text: text, the formula to type in the selected cell. It begins an edit there, or replaces the text of the open edit; commit: true, the edit is committed as the formula bar's accept does it. That is one sheet.set_cell, and the selection stays; cancel: true, the edit is given up and nothing is sent. With none of them an edit begins on the formula's own text. What the engine answered is in the answer's sheet.last: a refused text is an answer, with its words and the fault marked, and the edit stays open |
| `window.sheetEditFormula` | Edit a ShapeSheet Formula | ShapeSheet Design > Editing |  | text: text, optional, the formula to put in the Edit Formula card, which opens on the selected cell when it is not open; commit: true to commit what the card holds as OK does. That is one sheet.set_cell with force, and a refused text keeps the card open with the fault marked and the engine's words; close: true to close the card as Cancel does. With none of them the card opens on the selected cell's formula |
| `window.sheetInsertRow` | Insert a ShapeSheet Row | ShapeSheet Design > Rows |  | at: text, after or before, optional: where the row goes beside the selected row, after it (the default, the ribbon's Insert) or before it (the right-click menu's Insert Row). With a header or a cell of the section's own selected, the row goes at the end. It sends one sheet.add_row for the selected cell's or row's section (one undo step), selects the added row and says what it did in the footer. A refusal shows there and in sheet.last |
| `window.sheetInsertSection` | Insert a ShapeSheet Section | ShapeSheet Design > Sections |  | sections: array of text, optional, the labels of the sections to insert as sheet.sections lists them in can_add (Scratch, Shape Data, Geometry, Ellipse, Infinite Line). They are inserted with no card by one command.batch of sheet.add_section (one undo step). Without it the Insert Section card opens, whose OK sends the same batch for the boxes ticked and whose Cancel sends nothing; close: true to close the card without sending anything |
| `window.sheetSections` | Show Sections | ShapeSheet Design > View |  | shown: array of text, the names of the sections to show, as the sheet names them (Shape Transform, Geometry1, User), the others being hidden, and without it every section shows |
| `window.sheetSelect` | Select a Cell of the ShapeSheet | ShapeSheet Design > View |  | cell: text, the reference of a cell as `sheet.read` gives it in `ref` (Width, Geometry1.X2, Prop.Cost.Value). With section, it is the name of a cell of it; section: text, the name of a section of the sheet on top; row: whole number or text. It is a row of the section as `sheet.read` gives it (a number, or a name), and with no cell the whole row is selected. The selection is brought on view |
| `window.sheetTab` | Show a ShapeSheet Tab | Developer > Shape Design |  | tab: whole number from 0, or text, the title of the tab: the tab comes on top |
| `window.sheetView` | Formulas and Values | ShapeSheet Design > View |  | formulas: true or false, whether a cell box shows its formula; values: true or false, whether it shows its value (both are on at first, and at least one stays on) |
| `window.showComment` | Show Comment | Review > Comments |  | comment: whole number, the comment to show: its page is shown, its shape selected, its card opened in the Comments pane |
| `window.showFinding` | Show Accessibility Finding | Review > Accessibility |  | rule: text, the id of the finding's rule as review.check_accessibility gives it (alt_text_missing_on_shape and the others). The finding's page is shown, its shape selected and the Accessibility pane opened; page: whole number, the id of the finding's page; shape: whole number, optional, the id of the finding's shape. A finding of a page has none; row: optional, the row of a hyperlink finding as the check gives it |
| `window.showIgnoredIssues` | Show Ignored Issues | Process > Diagram Validation |  | on: true or false, optional, whether the ignored issues are listed, and without it the other way than it is (process.show_ignored) |
| `window.showIssue` | Show Issue | Process > Diagram Validation |  | issue: whole number, the id of the issue as process.issues lists it. The issue's page is shown, its shape selected (an issue of a page selects none) and the Issues pane opened with the issue marked |
| `window.showLinkedRow` | Show Linked Row | Data > External Data |  | id: whole number, optional, a shape linked to a row of a data set (default: the one shape selected); page: whole number, optional, the id of the shape's page (default: the page on view); set: whole number, optional. The id of the data set whose row to go to (default: the first one in tab order that the shape is linked to). It shows the External Data window with the row's data set tab in front, and selects that row alone and scrolls it into view |
| `window.showLinkedShapes` | Linked Shapes | Data > External Data |  | set: whole number, optional, the id of the data set (default: the tab in front); row: whole number, optional, the id of a row of it (default: the focus row of the tab); shape: whole number, optional. A shape the row is linked to, shown on its page, which comes to the front, and selected alone. Left out, every shape the row is linked to on the page on view is selected, which is More... of the row menu's Linked Shapes; page: whole number, optional. The id of the shape's page (default: the page that holds the link, and with no shape the page on view) |
| `window.showView` | Switch Windows | View > Window |  | view: whole number, the id of a window that `views` of the window's state lists, which comes to the front on its page with its zoom and its selection |
| `window.snapGlue` | Snap & Glue | View > Visual Aids |  | tab: text, General or Advanced: the Snap & Glue dialog opens on it with the document's settings (OK sends one `snap.set` with what was changed, the options and the six snap strengths); close: true to close the dialog without sending anything |
| `window.sourceProperties` | Source Properties... | Data > External Data |  | set: whole number, optional, the id of the data set (default: the tab in front). It opens Source Properties, which says what kind of source the data set was read from, where it is, when it was last read, how many rows it holds and how many are linked. It also sets the data set's display name and its rule for linking a row to a shape that holds another of its rows (OK sends one undo step); close: true to close the dialog, sending nothing |
| `window.spacingOptions` | Spacing Options | Home > Arrange > Position |  | close: true to close the Spacing Options dialog without sending anything, and without it the dialog opens with the page's two spaces (OK runs `page.spacing`) |
| `window.spelling` | Spelling | Review > Proofing |  | none |
| `window.spellingAct` | Spelling Window Button | Review > Proofing |  | action: text, ignore, ignore_all, add, change, change_all, delete, delete_all or cancel: the button pressed. It is refused in words when it cannot be done at the word shown; to: text, optional, what Change and Change All put in place of the word (default the text of Change to) |
| `window.statusBar` | Customize Status Bar | Window |  | item: text, an item of the Customize Status Bar menu by its name or its key. The keys are page_number, width, height, length, angle, language, permissions, macro_recording, upload_status, zoom_to_fit, pan_zoom_window, switch_windows, view_shortcuts, zoom_slider or zoom; shown: true or false, and without it the item is turned. It is one of the person's settings, and nothing of the drawing |
| `window.stencil` | Show a Stencil | View > Task Panes |  | stencil: text, the id or the name of a stencil in `stencil.list`: the Shapes window shows its masters |
| `window.stepComment` | Step Through Comments | Review > Comments |  | forward: true for the next comment, false for the previous one, from the comment that is open (`comment.next` and `comment.previous` say how they are ordered) |
| `window.swimlaneDo` | Swimlanes | Cross-Functional Flowchart |  | op: text, what to do to the lane, the phase or the structure selected, or to the page's first structure with none selected. It is insert (a swimlane before or after the lane selected, or at the end), separator (splits the phase selected, or the last), orientation or direction. Direction runs the structure from the left or the right (`swimlane.direction`, one undo step "Change Direction"). It may be rotate_label, earlier or later (the lane selected moves one place), or style, the Style gallery's look on the structure (`swimlane.style`, one undo step "Apply Style"); value: text, optional. It is before or after (insert), horizontal or vertical (orientation), left_to_right or right_to_left (direction) or one of the Style gallery's ids, such as no-fill-1 or side-fill-2 (style). The lane or phase it adds is selected |
| `window.symbol` | Symbol | Insert > Text |  | text: text, the characters to put in, with no dialog, where the caret of the open text box is (over the characters selected in it) or at the end of the text of the one shape selected |
| `window.symbols` | More Symbols | Insert > Text |  | close: true to close the Symbol dialog without inserting, and without it the dialog opens for the text box that is open or the one shape selected (Insert sends `text.insert`, or `shape.set_text` over the characters selected in the box) |
| `window.tab` | Open a Ribbon Tab | Window |  | tab: text, the label of the tab (Home, Insert, ...) |
| `window.templateDetail` | Template Detail | File > New |  | template: text, optional, the id of a template in template.list. The File view opens on `New` with the detail of that template in place of the gallery, the page a press on its tile shows. Create makes the drawing and Close goes back; close: true to go back to the gallery |
| `window.textDialog` | Text | Home > Font |  | tab: text, Font, Character, Paragraph, Text Block, Tabs or Bullets. The Text dialog opens on it for the shapes selected, or for the characters selected in the open text box. OK sends one `text.format` with what was changed, and Cancel nothing; close: true to close the dialog without sending anything |
| `window.theme` | Theme | Window |  | theme: text, light or dark |
| `window.themeColors` | Create New Theme Colors | Design > Variants > Colors |  | edit: text, optional, the name of a set of the drawing's custom theme colors to change in the Edit Theme Colors dialog. Without it the `New Theme Colors` dialog opens with a proposed name and the colours of the page on view, which must have a theme; close: true to close the dialog, changing nothing. Apply and OK make the set with `theme.colors_new` or change it with `theme.colors_edit`, and give it to the page on view if it has a theme. Cancel and Escape send nothing |
| `window.tipKeys` | Show Shortcut Keys in ScreenTips | File > Options > Advanced |  | shown: true or false, and without it the setting is turned on or off: whether the title of a tip says its key in brackets. One of the person's settings, on at first |
| `window.unlinkFromRow` | Unlink from Row | Data > External Data |  | none |
| `window.zoomDialog` | Zoom | View > Zoom |  | close: pass true to close the Zoom dialog without changing the zoom. Otherwise it opens at the current zoom. (OK runs `view.zoom` for a listed percentage or a typed one, `view.fitWidth` for Page width and `view.fitPage` for Whole page, and Cancel changes nothing) |
<!-- end generated -->


## How the window's commands work

The window's commands change what the window shows, and what is selected, and not the drawing. `engine.execute` and
`engine.commands` of the [control protocol](../control-protocol.md) reach them as they reach the engine's. Each takes the keys
its parameters name and nothing else.

- **They answer with the window state** ([below](#the-window-state)), which `ui.inspect` also carries under `ui`.
- **A parameter of the wrong type is refused** in words that name it, and nothing changes. One that is `null` counts as left out.
- **None of them is an edit.** They do not move `revision` or the undo history. The `view.*` commands and `page.select` need a
  drawing, and `file.new` resets the view.
- **The four boxes `view.grid`, `view.rulers`, `view.guides` and `view.connectionPoints` are the drawing's settings.** With a
  drawing open, the box is written into it by the engine's `window.settings.set`. That makes the drawing unsaved and is no
  undo step: Ctrl+Z leaves the box as it was turned, and no revision moves. A save keeps it. A batch or a
  `window.settings.set` sent through the channel is shown as the box turned.
- **A command that acts on the selection runs on the page the selection was made on.** That covers `operations.*`,
  `format.*`, `format.rotateText`, `arrange.*`, `clipboard.copy`, `clipboard.cut` and `clipboard.duplicate`. Such a command is
  refused with `the shapes selected are on another page than the one shown` when another page is on view. A client can send
  `edit.select` on page 1, then `page.select` of page 2, then the command, in one frame. Shape ids belong to their page, and
  the command must not reach page 2's shapes of the same numbers. A frame drawn between them drops the selection instead.
- **The editing commands are the engine's**, and so are `file.save`, `file.save_as` and the ShapeSheet's queries and writes.
  The window shows a change a command made at its next frame.

## Keys

**The keys of the window.** Each key is a window command with a parameter. These come from the specifications:

* **Ctrl+B, Ctrl+I, Ctrl+U** (bold, italic and underline).
* **Ctrl+Shift+> and Ctrl+Shift+<** (font size). They are the keys of the full stop and the comma with Shift, as `>` and `<` are on a
  US keyboard: assumed.
* **Ctrl+Shift+L, C, R, J** (left, centre, right, justify) and **Ctrl+Shift+T, M, V** (top, middle, bottom).
* **Ctrl+L, Ctrl+R, Ctrl+H, Ctrl+J**: Rotate Left, Rotate Right, Flip Horizontal and Flip Vertical. The specification lists the four
  commands and the four keys, and the letters are matched to the commands in that order: **assumed**.
* **Ctrl+Shift+F, Ctrl+Shift+B** (bring to front, send to back).
* **Ctrl+Shift+G and Ctrl+Shift+U** (group and ungroup). **Ctrl+G** groups too, except on a Mac, where Command+G is the system's
  key to find the next match.

**DiaCraft's own keys** among those wired:

* **Ctrl+Alt+R** is Reverse Ends.
* **Ctrl+C, Ctrl+X and Ctrl+V** are the platform's keys: the specification names the commands, and not the keys.
* **Ctrl+D** (duplicate) is named for the web only, so its desktop key is DiaCraft's own.

The engine has a key of its own for each of these six commands. **The window runs its own commands in their place**, as they take the
selection and the page on view.

* On a desktop, the window's libraries turn Ctrl+C, Ctrl+X and Ctrl+V into copy, cut and paste events and send no key. So the window
  takes those events itself when no text field has the keyboard.
* With a text box open, the formatting keys work on the characters selected. The others, Ctrl+Z, and copy, cut and paste are the
  box's: the clipboard keys then copy and paste the box's text.
* **Ctrl+D** ends the edit and duplicates the shape.
* A text field that has the keyboard (the Font list's box) has all its keys.

**A key fires for the press that names it, and for no other.** The modifiers are matched exactly, with `Cmd` as the platform's command
key: Ctrl on Windows and Linux, Command on a Mac.

* So Ctrl+K is run by neither Ctrl+Alt+K nor Ctrl+Shift+K, and Ctrl+Shift+K (Small Caps) is not run by Ctrl+Alt+Shift+K.
* Ctrl+Shift+U in an open box is not Underline, unless a key of the table lists that very combination.
* **The one allowance is an extra Shift on a key that is a character and no letter**: `=`, `-`, `,`, `.` or a digit. A layout that
  types `=` with Shift (the Portuguese one) sends Ctrl+= as Ctrl+Shift with the key `=`, and that is still Zoom In.
* A letter, a function key, Delete and the arrow keys take no extra Shift, and **no key takes an extra Alt**.

**A press that typed a character is the text's.** Many layouts type characters with AltGr: € and @ on the German and many others, ł on
the Czech, Hungarian and Slovak, ś, ą and ż on the Polish. A Ctrl+key command would also have run for them (Save for ś, Select All for
ą, Undo for ż, Link for ł) wherever the press arrives with Ctrl and Alt held.

**How a press with AltGr arrives depends on the system.** This was read from the window libraries' code, and not tried on a Windows
machine.

* **On Windows, the AltGr key arrives as the character's key with no modifier held, and the text.** So the character types in every
  field.
* On Windows, **Ctrl and the left Alt key** type the same character on a layout with AltGr, and arrive with Ctrl and Alt held. The
  window keeps that text, and a press with Super as well, a release, no text and control characters still type nothing.
* **On Linux, AltGr is a third modifier, neither Ctrl nor Alt.** So the character arrives with no modifier, and Ctrl+Alt is a chord
  with no text.
* **In a browser on Windows, AltGr is Ctrl and Alt held together.**

The window does not depend on which. When a frame carries typed text, the key presses in it with Alt and Ctrl or Command held are
taken out of the frame's events before anything reads them. So **no Ctrl+key command runs for such a press, and every text box of the
window receives the character alone**.

* That covers a shape's text, the Shape Data and dialog fields, and the ShapeSheet's cell editor and formula bar. The text box's own
  editor reads Ctrl+K as "cut the rest of the line", which cut it before the character went in.
* With a shape selected, the character starts the shape's text. In the ShapeSheet's grid, it starts the cell's edit.
* **On a Mac, Option types characters** (å, a dead key's accent). They start a shape's text and a cell's edit as they type in a
  field.
* The keys of Option and Command together (Option+Command+J and the other Mac keys below) stay the window's, as a press with Command
  held types no text. Option+Command+K is no Command+K.

The window's chords that are not in the table are matched exactly too: Ctrl+Enter, which ends a shape's text and posts a comment, and
Ctrl+Home, Ctrl+End, Ctrl+Page Up and Ctrl+Page Down in the ShapeSheet. The keys with no modifier (Escape, Enter, the arrows, Tab, F2)
type no character, so no layout puts them under AltGr.

### Keys on a Mac

**On a Mac, a key the system or the app menu reserves is not used.** The list of reserved keys comes from Apple's Human Interface
Guidelines ([Keyboards](https://developer.apple.com/design/human-interface-guidelines/keyboards)), Apple's
[Mac keyboard shortcuts](https://support.apple.com/en-us/102650) and the app menu, and a test checks the window's keys against it.
These are DiaCraft's own:

| Command | Mac key | Why not the other systems' key with Command |
|---|---|---|
| Flip Horizontal | **Shift+Command+H** | Command+H is the app menu's Hide, which takes the key before the window sees it |
| Flip Vertical | **Option+Command+J** | Command+J scrolls to the selection |
| Text Block Tool | **Option+Command+4** | Shift+Command+4 is the system's screenshot of a part of the screen |
| Text dialog | **Command+T** | F11 is Show Desktop; Command+T is the Mac's own key to show the fonts |
| Center | **Shift+Command+E** | Shift+Command+C shows the Colors window. It sits beside Shift+Command+L, R and J, the other alignments. The Mac's own Command+\| can be pressed on no common Mac layout but the Latin American one |
| Increase and Decrease Font Size | **Option+Command+.** and **Option+Command+,** | Shift+Command+, cannot be pressed on the French, Belgian and Italian layouts, whose comma has no Shift character of its own |
| All Caps | **Option+Command+A** | Shift+Command+A deselects all |
| Align Text Bottom | **Option+Command+B** | Shift+Command+V pastes as, and is Paste Special's |
| Format Painter | **Option+Command+C** | The Mac's own key to copy a style. Shift+Command+P is Page Setup |
| Group | **Option+Command+G** | Shift+Command+G finds the previous match. A sibling Craft app gives its Group the same key |
| Paste Special | **Shift+Command+V** | The Mac's "paste as", which is what Paste Special does. Control+Command+V is reserved on the Mac |
| Fit to Window | **Command+0** | Shift+Command+W closes a file and its windows in Apple's table of standard keys |

Every other key is the other systems' with Command for Ctrl. No specification gives the reference application's keys on a Mac.

**Every Mac key is one the common Mac layouts can press.** This was measured from the layouts' own tables on a Mac, every key with each
modifier, and checked by a test.

* The layouts are US, ABC, British, German, Austrian, Swiss, French, ABC-AZERTY, Belgian, Spanish, Latin American, Portuguese,
  Brazilian, Italian, Swedish, Norwegian, Danish, Finnish, Icelandic and Dutch: 28 layouts on an ISO and an ANSI keyboard.
* With Command held, the window takes a key's character from the layout's Command table. That table ignores Option and, on many
  layouts (the US and British ones among them), Shift too.
* A letter of that table wins, and a character the window has no key for falls back to the key's US position.
* So a key with Command and no Shift is a letter, a digit, `-`, `,` or `.`. A key with Shift is a letter, and Option may be added to
  either.

### Zoom keys

The window's keys for zoom are **Alt+F6** (`view.zoomIn`), **Alt+Shift+F6** (`view.zoomOut`) and **Ctrl+Shift+W**
(`view.fitPage`, Fit to Window). They sit beside the window's own Ctrl+= and Ctrl+-, with Command for Ctrl on a Mac.

* **On a Mac, Fit to Window is Command+0**: Apple's table of standard keys gives Shift+Command+W to closing a file and its windows, and
  asks an app not to use it for anything else. Command+0 is in no row of that table, takes Command alone, sits beside Command+= and
  Command+-, and is the key the sibling Craft apps give their own Fit in Window.
* **On a Mac, Command+Plus zooms in too.** With Command held the window takes the layout's Command table, so the `=` that the
  Portuguese, Icelandic, German and Nordic layouts type with Shift+0 arrives as `0` (Fit to Window). There `+` is a key of its own.
* The US and British layouts give `=` for Shift+Command+= as well. Each measured layout reaches one of the two keys, the Swiss ones
  only by the key at the US position of `=`.
* Elsewhere Ctrl+Plus still scales the whole window and does not zoom the drawing: the shortcut list gives Ctrl+Plus to the web app
  only.
* **With Ctrl and Shift held (Command and Shift on a Mac), the pointer over the drawing is a magnifier.**
  - A click zooms in to the next preset and a right click zooms out to the preset below, about the point clicked.
  - A drag zooms to the rectangle dragged, and a drag with the right button moves the page. Escape cancels a drag.
  - It selects nothing and opens no menu. Ctrl with the wheel zooms about the pointer too.

## KeyTips

KeyTips are small boxes of one or two characters over the ribbon. Type what a box shows, and the window does what a click on that
control does. Where the reference application's behaviour has not been read, DiaCraft's own rules are built. A row the specification
marks unknown has no key and no box.

**Where.** The desktop version on Windows and Linux, the browser version, and a Mac desktop once a key is chosen. Not over a dialog
or Presentation Mode.

**The browser version.** The key at the position of Period with Alt alone shows and hides the first level, and with Control alone on a
Mac (the browser says the system).

* The position decides, not the character, and a Shift may be held.
* The page stops the browser from acting on that key, and the window drops the character the page sends before the key, over a dialog
  too. A held chord is one press.
* Alt and F10 do what they do on the desktop only where the pair of browser and window kind (a tab, or a window of its own) is on a
  safe list, where the page also takes their key events. **The list is empty until Alt and F10 are measured**, so they do nothing in
  the browser.
* Alt held with `H`, `F` or `Q` is not taken. The Mac desktop's setting does not apply.

**A Mac desktop.** KeyTips are off until `[interface] mac_keytips` is `option` or `shift_option` (File, Options, Advanced, Show KeyTips
with; `window.macKeyTips`).

* Then a tap of Option, or of Option with Shift, shows and hides the boxes. With Shift+Option, Option alone does nothing.
* Ctrl, Command, another key, a click or the wheel during the tap make it none.
* F10 does not show them, and Alt held with a letter is not taken. A tap types no character.

**Showing on Windows and Linux.** A tap of Alt (pressed and released with no other key, click or wheel between), or F10 with no
modifier, shows the first level. The same again hides the boxes.

* Over a File view that is already open, however it was opened, they show that view's boxes (the rail's and the account's), as `Alt`,
  `F` does.
* AltGr, Alt+Tab, Alt with a click, Shift+F10 and Ctrl+F10 show nothing.
* A click, a lost focus and a dialog hide the boxes. The click does what it would do.
* `window.keyTips {show?}` does it for a program.

**First level.**

* `F` File, and the tabs: `H` Home, `N` Insert, `JI` Draw, `G` Design, `A` Data, `P` Process, `R` Review, `W` View, `L` Developer,
  `E` Help.
* The contextual tabs: `JC` Container Format while a container is selected, `JS` ShapeSheet Design while the ShapeSheet window has the
  focus, `O` Org Chart while the drawing holds an org chart, `S` Cross-Functional Flowchart while the page has swimlanes.
* `1` Save, `2` Undo (greyed: the undo list is not built), `3` Redo, and `Q` Search.
* At the right end, `ZP` the account, `ZR` the arrow that folds the ribbon away, and `ZS` Share. All three are greyed and do nothing.
  `ZR` has no box while the ribbon is collapsed, and `ZS` none where the tab row is too narrow for Share.
* On Windows and Linux, Alt held with `H`, `F` or `Q` acts as Alt and then the key.
* When the object of a contextual tab stops being selected, the boxes close.

**A tab.** Every tab has letters on its controls and its dialog launchers, but **Developer**.

* `L` opens Developer and ends KeyTips with no box, so the next letters reach the drawing: with one shape selected they start typing
  into it. Its controls keep their letters as data.
* A group folded into one button has its own key on that button (`Z` and a letter, `Z1` to `Z5` on Org Chart). It opens the group's
  card, which shows the keys of its controls. A group shown in full has no `Z` box.

**The File view.** `H` Home, `N` `New`, `O` Open, `I` Info, `S` Save, `A` Save As, `P` Print, `E` Export, `D` Account (greyed), `B`
About, `T` Options, and `G` on the account in the title bar (greyed).

* A key does what a click on the entry does. `N`, `O` and `P` then show the page's own boxes in place of the rail's (below).
* Esc leaves the File view.

**The File view's pages.** Only DiaCraft's twins of the reference application's controls have a letter. Esc goes back to the rail's
boxes. A control's key does what a click on it does, and ends KeyTips.

* **`New`** (the Featured heading): `S` the Search templates box (the keyboard goes into it), `G` its magnifier button, `D` Blank
  drawing, `L` Basic Diagram, `M1` to `M8` the next eight Featured tiles.
* **Open**: `R` Recent, `C` This PC, `O` Browse, `Y1` the Drawings tab, `Y3` to `Y9` the first seven drawings listed, favourites
  first.
* **Print**: `P` Print or Save as PDF, `N` Copies, `I` Printer, `H` Pages:, `J` to, `C` Collation, `G` Page Setup..., `E` Edit Header
  & Footer, `W` Fit.
* Copies, Pages: and to are numbers with a button on each side. `N`, `H` and `J` move the keyboard to the plus button, or to the minus
  button at the highest value. Space or Enter then changes the number.
* The Home page has no boxes, and Save As and Export open dialogs.

**A key.** A button does what a click does.

* A menu, a split button and a gallery open their menu, with a box on each row that has a letter (below). The arrow keys with Enter
  or Space still reach and run every item. Esc closes the whole menu, and goes back to the level it was opened from.
* Font and Font Size open their list with the keyboard in its box.
* A greyed box's key does nothing, and so does a key no box shows.
* The first character of a two-character key leaves the boxes that start with it.

**Menus.** A row's key does what a click on it does, and a disabled row keeps a greyed box. A row that opens a sub-menu opens it as a
level of its own, with its boxes.

* The letters are the reference application's. Among them: Paste `P`, `S`, `H`, `L`; Effects `S`, `R`, `G`, `E`, `B`, `D`, with each
  sub-menu's options row; Line `U`, `N`, `M` on its palette, and `W`, `D`, `A`, `L` on its rows.
* Letters of DiaCraft's own are on rows the reference application has not. They are Fill's Gradient `G`, Pattern `P` and
  Transparency `T`, and Line's Transparency `T` and Decorative Dashes `E`. Others are Begin Arrow `B`, End Arrow `E`, Decorative Begin
  `DB` and Decorative End `DE`, Reverse Ends `E`, Previous Comment `V` and Next Comment `N`, and the Heading Style rows.
* Tiles, colour swatches, lists, and the menus the reference application had disabled when its letters were read, have none.

**The collapsed ribbon.** A tab's key shows that tab's body over the page with its boxes, and the ribbon stays collapsed. The body
folds away when the boxes, and any menu opened from them, are gone.

**Leaving.** Esc takes back a typed character, then goes up a level, then hides the boxes.

* Enter, Tab and the arrow keys hide them and do nothing else. In a menu they are the menu's.
* While boxes show, no letter reaches a text box or the drawing. A chord with Ctrl or Command hides them, and runs.

**Look.** A large button's box is at its bottom middle, a small one's over its lower half under the icon, and a box's and a tab's on
the lower edge.

* A rail entry's box is under its caption, or beside its icon where the rail is short of room.
* No box covers another, and one that would leave the window moves inward.
* The colours are the theme's `keytip_fill` and `keytip_text`. A greyed box has its characters in the disabled label colour.

## Menus, questions and cards

**Shift+F10 and the Menu key open the drawing's right-click menu** while the keyboard is the drawing's: no text box,
dialog, File view, pane or ribbon control has it, and no other menu is open. Where the menu opens is DiaCraft's own.

* It is the menu a right click on the first shape selected would open, with the same rows and states, at the middle of that shape's
  box on the screen.
* With nothing selected it is the empty page's short menu, at the last press on the drawing area, 22 pixels lower. When there has
  been no press, it opens in the middle of the drawing window.
* A shape scrolled off the window has its menu at the window's nearest edge, and the menu stays inside the window.
* Paste from it puts the copies where the menu opened, as Paste from a right click does at the click.
* Escape closes it, and gives the keyboard back to the drawing. The selection is not changed.

The Save and Export dialogs check the name they were given, and the window then adds `.vsdx` or `.png` to a name
with no type. Save Results of the Compare pane adds `.csv` to a name that does not end in it.

* When the file with the type added is there (a file, a folder or a link), the window asks before it writes: Replace or Cancel.
* A name that already had its type was checked by the dialog, and is not asked about again.

The window's three questions, and the progress card of a file being read, are modals over a shade.

* Nothing under them takes the pointer, and the shortcuts and drawing keys are held.
* With the File view open, only the shortcuts of `New`, Open, Save and Save As run. So Delete and Ctrl+Z reach no drawing the person is
  not looking at.
* Escape is Cancel. A drag that was on when a card came up is dropped.

**Enter and the buttons of a dialog.** Enter is a dialog's default button only while nothing has the keyboard. A button or a
row that Tab has reached takes Enter as its own press, and the default button does not run as well. A text box keeps its own
use of Enter.

## The Design tab

The window sends these commands from the Design tab. The page controls, the page tabs and the Page Setup dialog are on
[the page commands' page](page.md), and the theme commands on [the theme commands' page](themes.md).

| Control | Sends |
|---|---|
| Design, Layout, Connectors (Right Angle, Straight Lines, Curved Lines) | `connector.style {style, page}`, and `ids` when connectors are among the shapes selected: only the connectors, a shape that is no connector left out. With none, the page's default. The row of the page's default is marked while no connector is selected |
| Design, Layout, Connectors, Show Line Jumps | `connector.line_jumps {show, page}` with the state the page is not in. The box is ticked while the page's `LineJumpCode` is above 0, read from the page on view each time the box is drawn, so it agrees with Page Setup's Add line jumps to. Ticking it gives back the drawing's own code: its root style's when 1 to 5, else 1 |
| Design, Themes (a tile, or a row of the gallery) | `theme.apply {theme, page}` for the page on view. A right click on a tile, **Apply to All Pages**, sends `theme.apply {theme, scope: all}`. The tiles are `theme.list`'s `themes`, read once for each revision, page and selection |
| Design, Themes, No Theme | `theme.apply {theme: none, page}`, marked while `theme.list`'s `page.theme` is `none` |
| Design, Themes, `Apply Theme to New Shapes` | `theme.apply_to_new_shapes {on}` with the state the setting is not in. The box is ticked while the setting is on |
| Design, Variants (a tile) | `theme.variant {variant, page}`, the colours and styles together. The tile is pressed while `page.colors` is its place. It is quiet while the page has no theme, and the window refuses with "the page has no theme: apply one first" |
| Design, Variants, Colors (a colour variant) | `theme.variant {colors, page}`: the colours' variant alone, the styles left as they are |
| Design, Variants, Colors, Built-In (a row) | `theme.color_set {set, page}` for the page on view. The row is marked while the page's colour scheme is the set's, and the pointer on it previews the set |
| Design, Variants, Colors, Custom (a row) | `theme.color_set {set: "custom:<name>", page}`, previewed and marked as a built-in row is. A right click shows Apply to All Pages (`scope: all`), Apply to Current Page, Edit... (`window.themeColors {edit}`), Duplicate (`theme.colors_duplicate`) and Delete (`theme.colors_delete`) |
| Design, Variants, Colors, `Create New Theme Colors...` | `window.themeColors`. The dialog's Apply and OK send `theme.colors_new`, then `theme.colors_edit`, with `theme.color_set` in one `command.batch` labelled "Edit Theme Colors" when the page does not hold the set |
| Design, Variants, Effects (a tile) | `theme.effects {scheme, page}` for the page on view. The tile of the page's scheme is marked |
| Design, Variants, Connectors (a tile) | `theme.connectors {scheme, page}` for the page on view, marked in the same way |
| Design, Variants, Embellishment (Automatic, Low, Medium, High) | `theme.embellishment {level, page}` for the page on view. The row of the page's level is marked |

The specification says the style goes to the connectors selected and, with the page itself selected, to the
default for connectors to come. DiaCraft's own choices follow.

* The window sends the connectors among the shapes selected, and the page's default when it finds none. That includes shapes selected
  that are no connectors.
* Show Line Jumps is the page's, and never a selected connector's.
* The marks on Right Angle, Straight Lines and Curved Lines are the page's default, and show only while no connector is selected. The
  engine has no reader for a selected connector's own style: the path reader answers for a path of lines only, and a curve is not
  one.

The specifications describe the reference application's galleries, and the layout is DiaCraft's own.

* The Themes strip shows the first three themes of `theme.list`, and the arrow the whole list under a **Built-In** heading.
* The Variants strip shows the four variants of the page's built-in theme, or of the colour set it has.
* A theme or variant applies to the page on view, and not to the first page.
* **A tile under the pointer is previewed** on the page: the page is drawn from a copy of the drawing
  with the theme applied, and nothing is edited. A tile's tooltip is its name.
* A right click on a tile of the Themes menu shows the two rows under the tiles, as a context menu cannot open inside a menu in the
  window.
* The **Colors** menu lists the four colour variants (`theme.variant {colors}`), the drawing's own sets under **Custom**,
  the 24 sets under **Built-In** and `Create New Theme Colors...`.
  So the variants stay quiet until the page has a built-in theme or a colour set.
* Under Variants, **Effects** and **Connectors** open the tiles, and **Embellishment** the four levels. All three are
  greyed while the page has no theme ("the page has no theme: apply one first").
* The Themes menu ends with the check item `Apply Theme to New Shapes`.

Each of the two menus is a grid of up to four columns under a **Built-In** heading, with fewer columns where there
is less room beside the row. The layout is DiaCraft's own.

* It holds one tile for each scheme of `theme.list`'s `schemes`, in its order, with the scheme's name under it.
* A tile's picture is the [sample of a scheme](themes.md), drawn by the renderer that draws the page.
* The window makes the picture the first time the tile is on the screen, and keeps it until the page's theme cells, theme parts or
  custom colour set change. So a scheme added to the list needs no change of the window.
* The tile of the page's scheme is marked. A page whose number is none of the list marks none.
* A tile under the pointer previews its scheme on the page, except the page's own.
* A press sends the command for the page on view and closes the menus. A press on the page's own tile changes nothing, and makes no
  undo step.

## Floating windows

The Shapes window and every task pane but Help can float over the drawing in one frame. The specifications say only that a pane
floats and docks from its window menu, that F6, Alt+Space and Float Window float it, and that dragging the Shapes heading floats that
window. The rules below are DiaCraft's own.

**How a window floats.** A title dragged out of its dock and let go over the drawing area floats the window, with its corner
where the pointer held it.

* **Float Window** in a pane's menu or a stencil title's menu does the same, and so does
  `window.paneFloat {pane, floating?, x?, y?, width?, height?}`.
* `pane` is `shapes` or a pane's word. `floating` true floats (a closed pane opens floating), false docks (a closed pane opens
  docked), and left out changes over.
* A window takes the place and size it floated at last. Else it takes a step down from the drawing area's corner, at the size it had
  docked: 28 points for each window already floating, wrapping after six.
* `x`, `y`, `width` and `height` set what they name.

**Moving and sizing.** A floating window's title moves it. Its edges and corners (4 and 10 points wide) size it, to at least
200 by 120 points for a pane and 120 by 200 for the Shapes window.

* A double-click on the title, **Dock Window** in the menu, or `floating: false` docks it.
* A pane then takes a space of its own at the bottom of the stack, and the Shapes window goes back to the left.

**Never lost.** A window that floats is kept whole inside the program's window in every frame. It is moved in, and made
smaller down to the window's own size, when the window gets smaller. Dock Window and the command dock it wherever it stands.

**What the frame does to the page.** A floating window takes the pointer where its own parts do not. A press, a drag or a
let-go over it does not reach the drawing under it, and a master let go on it goes nowhere. It stands under menus and dialogs.

**What is kept.** The place and size of each window that floated are kept while the program runs. A pane closed while it
floats floats again there when it opens. A run starts docked, and nothing is written to the settings or to the drawing.

**Help and External Data.** The Help pane stays docked, and the command refuses it in words. The External Data window floats
as a pane of the right dock: **Float Window** in its menu below the drawing moves it to the right dock and floats it, and **Dock at
Bottom** moves it back.

The window state's `paneFloating` is a list of `{pane, x, y, width, height}` for the panes that float, and `shapesFloating` says
whether the Shapes window does. `panes` holds only the docked panes.

## Windows of a drawing

A drawing can be open in several windows inside DiaCraft's window, each called a view. The window's own commands open, show and close
them: none is an undo step, moves the revision, or marks the drawing unsaved.

They work when:

* `window.newView`: a drawing is open, and has fewer than 8 views;
* `window.showView`: a drawing is open;
* `window.nextView`, `window.previousView` and `window.closeView`: the drawing has 2 views or more.

**What a view keeps.** The page on view, the zoom and middle of each page, the selected shapes, the open text box and a drag under way
belong to the view.

* The shapes, the undo and redo steps, the unsaved mark and the View tab's boxes (Ruler, Grid, Page Breaks, Guides, Connection Points)
  belong to the drawing, so every view follows them.
* The tool, the Format Painter, the panes and the dialogs belong to the window, and stay on when another view comes to the front.

**Making a view the one in front** sends the text box that is open (one undo step, as a change of page sends it), and calls off a drag
under way.

* It shows the view's own page, or the first page when its page was deleted meanwhile.
* It drops from its selection what the drawing does not hold.

**`New Window`** opens on the page on view, with the zoom and middle every page has in the view in front and nothing selected, and
takes the front. It takes the lowest number from 1 that no view of the drawing has, and an id that no view of the run has had.

**Names.** With one view the drawing has its name. With several, each view is the name, a colon and its number (`plan.vsdx:2`).

* The program window's title names the view in front, and the star of unsaved changes goes before the name.
* A name too long for its tab is cut before the number.

**The row of tabs** above the drawing area shows with two views or more: one tab for each view, in the order they were opened, with a
cross that closes it. The elements are `view-tab.<id>` and `view-tab.<id>.close`. The page tabs below the drawing area belong to the
view in front.

**Keys.** Ctrl+F6 and Ctrl+Tab show the next view, and with Shift the one before. They go round the order of opening, and work while a
shape's text is edited.

* A Mac binds Command+F6 and Shift+Command+F6, and neither Control+Tab nor Control+F6, which it keeps.
* A browser's tab keeps Ctrl+Tab.
* KeyTips number the first nine rows of the Switch Windows menu 1 to 9.

**Another drawing** (`file.new`, `file.open`, a recovered drawing) closes every view but the one in front. That view shows the first
page of the drawing, fitted, with the number 1.

**A page that grows** on its left or bottom carries the middle of every view that has a view of that page, so nothing jumps in any of
them. The measure is read from the drawing, without touching a view's scene or selection.

**The pictures.** Each view has its own picture and worker.

* A view that is not shown gives up its worker and keeps its last image, which it paints again when it is shown.
* The images of the views that are not shown together hold at most 24 million pixels, and the view hidden longest loses its image
  first.

**Limits.** At most 8 views of a drawing. A refused command changes nothing, and says why in words: `window.newView` with 8 open,
`window.closeView` on the only view, `window.showView` of an id that is not there. A program that names no view works in the view in
front at the moment the message is answered.

The window state's `views` is `{arrangement: "tabs", active, list: [{view, title, number, document, page, zoomPercent, shown, rect}]}`.
The keys `page`, `zoomPercent`, `pageRect` and `selection` are the view in front's. Arrange All and Cascade have no command: the views
show one at a time.

## Presentation Mode

`window.presentation {on?}` is the window's command for Presentation Mode. **F5**, View, Views, **Presentation Mode** and the status
bar's **Presentation Mode** button run it. Without `on` it turns the other way, so F5 also leaves.

It is the window's and not the engine's: it changes what the window shows, never the drawing. **It writes no cell, makes no undo
step, and does not mark the drawing unsaved.**

The last column says where each rule comes from: seen in the reference application, its documentation, a community report, or
DiaCraft's own choice. A choice marked provisional holds until the reference application's behaviour is seen, and a difference then
comes as a fix.

| What | DiaCraft | Basis |
|---|---|---|
| Where it starts | The page on view, a background page too. From a page it moves through the pages that are not backgrounds, and from a background page through the background pages | seen; where Page Down goes from a background page is provisional |
| What shows | The page alone, full screen, fitted whole and centred on a dark surround: the same near-black in both themes. It is drawn as the drawing area draws it, the page over its background pages, with no grid, guides, connection points, page breaks, handles or comment marks. The pointer is the arrow, and the hand over a shape that has a link | provisional |
| Moving | Page Down, Right, Down, and a click where there is no link go to the next page. Page Up, Left and Up go to the previous one, with no wrap at either end. Space, Backspace, Enter, Home, End, the wheel and the zoom keys do nothing. A key matches only with its own modifiers: Shift+F5 is not F5 | seen |
| The right-click menu, Shift+F10 and the Menu key | Previous Page (quiet on the first page), Next Page (quiet on the last page), Go To and Close, with Esc beside Close | seen (the four items); the dividers are provisional |
| A click on a shape with a link | Follows its first link, with no Ctrl. A page of this drawing, or a shape on it, is shown in the mode. A web, FTP or mail address goes to the system and the mode stays. Anything else ends the mode first, and is followed as outside it | documented (the plain click); the rest provisional |
| Background pages | A mode started on a page moves through the pages that are not backgrounds, each shown over its background pages and never a background page alone. One started on a background page, or moved to one by Go To, the Page dialog or a program's `page.select`, moves through the background pages | seen (a background page from the Page dialog); the rest provisional |
| Zoom | None in the mode | provisional |
| When it can start | With a drawing, not from the File view or with a dialog open. F5 in a shape's text sends what was typed, then starts the mode | seen (the first); the rest DiaCraft's own |
| Screen readers | The mode's surface is named "Presentation Mode, {page name}, page {n} of {m}" | DiaCraft's own |

**Go To** is one flat list, a submenu of Go To. Its parts were seen in the reference application; each kind numbered from 1 is
DiaCraft's own.

* It holds the label **Foreground**, a divider, the label **Background**, the foreground pages, and then the background pages. Each
  page is numbered and named, the page shown ticked, at most 400 of each kind. Then comes **Page...**.
* The labels are inert: a click keeps the menu open and changes nothing. They and the divider stay in a drawing with no background
  page.
* A choice shows that page at once, and the mode then moves through the pages of its kind.

**The Page dialog** (Go To's Page...) is a modal dialog. It was seen in the reference application; its title, marks and Help button
are DiaCraft's own.

* Every page is in one column, in the order of the page tabs: the foreground pages, then the background pages.
* Each row is marked by its kind (a sheet, two stacked sheets for a background page) and a dot for the page shown. It is named so for
  a screen reader ("Page-2, page, shown").
* The first row is selected on every opening, as the reference application does. **OK is inactive while the row selected is the page
  shown.**
* Up, Down, Home and End move the selection, End to the last row.
* OK, Enter and a double-click show the page selected in the mode, a background page too. The mode then moves through the pages of
  its kind.
* Cancel and one Esc close it with the mode on, and a second Esc leaves the mode.
* **Help** opens the dialog's topic in the Help pane, over the mode. The reference application opens a topic in a web browser.
* No command opens it, and the Page dialog of Shift+F4 is not wired.

**Leaving.** Esc, F5 and the menu's Close leave the mode. **End does not leave.** Esc and Close were seen in the reference
application, F5 is a community report, and the rest is provisional.

* A close (Alt+F4, the frame's button) ends the mode, and then asks about unsaved changes. A drawing that replaces the one shown ends
  it.
* The window comes back as it was: in the system's full screen, maximised, or restored at its size and place.
* The ribbon, the panes, the rulers and each page's zoom and scroll were never changed. The page last shown is the page on view.

**On the desktop** the window asks the system for full screen on the pass after the command, having read how the window was. Leaving
asks to end full screen, and then for the window maximised, or the size and place it had. A window that was in full screen before
stays so.

**In the browser** the mode asks the page for full screen with the keyboard locked as it starts, as `window.fullScreen` does, unless
the page is in full screen already.

* When the browser leaves full screen by itself, the mode ends with it. Leaving the mode gives up only the full screen the mode asked
  for.
* The page takes F5 from the browser's reload, as it takes every function key a command has. Shift+F5 is not taken.
* The Full Screen box (`window.fullScreen`) keeps its id, label, place, parameters and behaviour. Its words in the status bar are not
  said for the mode's full screen.

## The status bar

**Customize Status Bar.** A right click anywhere on the status bar, on one of its controls too, opens a menu of fifteen items, in the
order seen in the reference application:

```text
Page Number, Width, Height, Length, Angle, Language, Permissions, Macro Recording, Upload Status, Zoom to Fit,
Pan & Zoom Window, Switch Windows, View Shortcuts, Zoom Slider, Zoom
```

* Each is ticked or clear. Page Number, Language, Permissions, Macro Recording and Zoom show their values at the right: "1 of 1", the
  language, "Off", "Not Recording", the zoom.
* Length shows a 1-D shape's length while one is selected.
* A click on an item runs the window's own command, and **the menu stays open**. Escape or a click outside it
  closes it.

**The size of the one shape selected** reads Width, Height and Angle.

* For a 1-D shape, a connector or a line, it reads **Length**, the distance between the shape's two ends, and Angle, with no Width and
  no Height. With Length cleared, Width and Height do not take its place.
* A length is in the page's units with up to three decimals, its trailing zeros dropped, then a space and the unit. Inches are `in`,
  with no period (`Length: 2.236 in`).
* The angle has up to two decimals, then `deg` (`Angle: 26.57 deg`).

**The right end of the bar**, left to right: **Zoom to Fit**, the Pan & Zoom Window button (once its item is ticked), **Switch
Windows**, **Presentation Mode**, Zoom Out, the zoom slider, Zoom In and the percentage.

* A narrow window gives up the view buttons first, then the slider, and keeps Zoom to Fit.
* Switch Windows opens a menu of the windows of the drawing: one row for each, in the order they were opened, the one in front marked,
  and a last row, Close Window (greyed with one window). Choosing a window brings it to the front.
* The Pan & Zoom Window button runs `window.pane` with `pan_zoom`, which opens and closes the pane. It is drawn pressed while the pane
  is open.

**The language** is that of the run at the caret while a shape's text is edited: the run before a caret, the one that
what is typed joins.

* Else it is that of the first selected shape's first run, else the drawing's (`DocLangID`).
* It is written as its English name, such as "German (Germany)". A run in no language (`x-none`, `zxx` or empty) reads the drawing's
  language, as the reference application does.
* A click on it opens the Language window (`window.language`).

`window.statusBar` ticks or clears an item for a program, by its key or its name as the menu shows it, in any case of letters. It
answers the window's state, whose `statusBar` lists the fifteen items in order with `item`, `label`, `shown` and `value`.

The specification lists the items, and not what each covers in DiaCraft's bar. What each covers is DiaCraft's own.

* Page Number covers "Page n of m".
* **Width, Height, Length and Angle are each one field** of the size the bar gives of the one shape selected. With every field of that
  shape cleared, the size is not shown.
* Language and Macro Recording cover the language and the recorder's quiet button.
* **View Shortcuts covers the Presentation Mode button.** The reference application showed no other view button, so the two unnamed
  ones are gone.
* Zoom covers the percentage, and **Zoom Slider the slider with its minus and plus buttons**. Zoom to Fit covers the fit button, which
  is named Zoom to Fit. Pan & Zoom Window and Switch Windows cover the buttons of those names.
* The Snap mark, the findings mark and the notice are DiaCraft's own, and in no item.
* A narrow bar still leaves out the view buttons (Pan & Zoom Window, Switch Windows and Presentation Mode) and then the slider.

**Permissions and Upload Status are ticked and cleared as the others are, and show nothing on the
bar.** DiaCraft restricts no drawing, so Permissions reads Off, and it uploads nothing. Every item is live, and `window.statusBar`
refuses only a name that is no item.

**The choice is one of the person's settings**: `[interface.status_bar]` of `config.toml`, a key for each of the
fifteen items, kept through the window's settings store, and in the browser its storage. This is DiaCraft's own.

* It is saved shortly after a change and when the window closes. It is the same for every drawing.
* It is never the drawing's: no cell, no undo step, no revision and no unsaved mark.
* A key a file does not have reads that item's first-run state: ticked, but for `pan_zoom_window`, which is clear, as the reference
  application starts.
* A window with no settings keeps the choice for as long as it runs.

## Help

`window.help {topic?, anchor?, search?, back?, forward?, close?}` opens the Help pane at the right of the drawing area, and answers
what it shows.

* Give one of `topic`, `search`, `back`, `forward` and `close`. With none of them the pane opens at the help home.
* `anchor` is a heading of the `topic` it is given with. A topic that is not there opens the home, and the answer's `notFound` names
  it. `search` is cut at 255 characters.
* The pane closes the File view, as it is not drawn there.
* It changes nothing in the drawing and opens no dialog, so a program may call it.
* The answer is `{open, topic, anchor, title, search, results, notFound, loading, back, forward, history, keys}`. Its `loading` is true in
  the browser version until the help file has come, and `results` are the ids a search found, once the pane has drawn it.
* The same object is `help` in the window state, null while the pane is closed. `window.pane {pane: help}` opens, closes or toggles
  the pane as it does the others.

**Contextual help.** F1 runs `window.contextHelp` before any other key of the window: in a dialog, the File view, the ShapeSheet and an
open text box too, and ends none of them.

`window.contextHelp {place?}` opens the Help pane on the first of its places that has a topic in the help map, and on the home when
none has.

* `place` is one of `ribbon:Control`, `group:Group`, `tab:Tab`, `dialog:id`, `dialog:id/tab`, `pane:word`, `backstage:Page`,
  `window:area` or `cmd:command`. A tab falls back to its dialog, and a control to its group.
* Without `place`, it takes the first of these that is there:
  * the dialog on view, with the page or tab on view. A window such as Find counts only with the pointer or the keyboard on it;
  * the control the keyboard, then the pointer, is on: a ribbon control, a menu row, a tab or a Quick Access Toolbar button;
  * the pane, window area or File view page that has the keyboard or the pointer;
  * the home.
* With a row of the title bar's search highlighted, the search takes F1 first, and opens that row's topic.
* The answer is `window.help`'s, with `context`, the place taken. A pane already on the topic adds no step of its history.

`window.masterHelp {master, stencil?}` is the **Help** of a master's menu in the Shapes window. It opens the topic on
stencils. For a master whose `HelpTopic` names a help file, it adds a line saying DiaCraft does not open it. `masterHelp` in the
answer holds the cell's text, cut at 120 characters. Every save keeps the cell.

**Dialogs.** Every dialog has a **?** button at its bottom left (`dialog.help.<id>` in
`ui.elements`). It opens the topic of the page or tab on view. The Presentation Mode Page dialog has its own Help button, and About a
corner.

* `<id>` is the dialog's id in the help map.
* While a dialog is up, the Help pane is drawn above the dialog's shade at its place in the dock, and at the right edge over the File
  view and Presentation Mode. The wheel scrolls it, and its links work.
* A click in it gives it the keyboard until a click in the dialog. Escape and Enter are then the pane's, not the dialog's.
* The dialog keeps what was typed in it, and closing it leaves the pane open.

**Keys.** In the pane, while it has the keyboard: Alt+Left to the home, Up and Down a line, Page Up and Page Down a page. Escape gives
the keyboard back, and the drawing's keys stand aside.

**The top of the home** says `DiaCraft <version> (<git release>)`. Then it links to the public repository and to **Report a problem or
suggest a feature**, which runs `app.feedback`. Both go through the window's one way to open an address, so only a person's click
opens one.

**Feedback.** `app.feedback {open?}` makes the address of an issue on the public repository, and opens it in the browser. The program
sends nothing.

* The address holds `DiaCraft <version> (<git release>), <system>, English` and a heading for the person's words, percent-encoded, at
  most 1,500 bytes of body.
* It answers `{url, opened, note?}`. `open: false` answers the address and opens nothing.
* A call from a program opens nothing (`opened: false`), unless DiaCraft was started with `--automation-open-links`.
* The Help tab's Feedback, the File view's Feedback and the home's report link run it.
* A line break in an address is refused everywhere else. The window's last check takes it only in this address's own shape.

**The Help tab** (Help & Support): Help (`window.help`), Contact Support (`window.help {topic: get-help}`), Feedback (`app.feedback`),
Show Training (`window.help {topic: learn}`), `What's New` (`window.help {topic: whats-new}`) and About DiaCraft (`app.about`).

**After an update.** The first start of a version above the settings' `interface.last_seen_version` says in the status bar:

```text
DiaCraft was updated to <version>. What's new
```

* A click on it opens the topic `What's New`.
* Settings that exist and record no version count as an update from an older DiaCraft. So the first start says it once and records its
  version. A recorded value that is no version counts as none.
* A first start, where no settings existed, records the version and says nothing. An older build says nothing, and leaves the higher
  version recorded.
* With another notice up at the start, the next start says it.
* In the browser version a first visit stores nothing. Its version waits in the run, and is written with the first setting the person
  changes, so the next visit is no update.

**`What's New`** is the release notes of the site's changelog for the version and the two before it, written by
`cargo xtask help --write`. `cargo xtask help check` fails while it differs. The names of other programs that the notes use are said
in neutral words, and a note that still holds one is refused.

**The topics the program makes**:

* `keyboard-shortcuts` lists every key of the window's table for the system it runs on;
* `all-commands` lists the commands of the ribbon by tab and group, with their keys and descriptions. Then it lists the commands no
  control reaches that need no value typed.

## The title bar's search

`window.search {query?, run?, close?}` is the title bar's Search box as a program sees it: Alt+Q, and Option+Command+F on a Mac.

* `query` puts words in the box, cut at 255 characters. `close: true` closes the list and empties the box, and without `close` the
  list is opened.
* The answer is `{open, query, reached, rows}`, each row `{kind, label, place, id, enabled, reason, key}`, with `kind` one of
  `command`, `menu`, `help` or `drawing`.
* `run` is the number of a row, from 0, and runs it as Enter on it would. A row that cannot run is refused with its reason.
* A row that would ask a person for a file (`file.export`, `orgchart.import`, `window.insertPicture`, `shapes.openStencil`) is
  refused, in the words "That row asks for a file: run its command with a path". The rows of `file.save` and `file.save_as` run the
  engine's own commands, which say what they need.
* The recent drawings in the answer are only those inside the folders the control channel may read.
* The command is refused behind a dialog and in Presentation Mode, and it ends no text edit.

**What is listed**: every ribbon control that does something, on any tab (a hidden or contextual one too),
its menu rows and launchers. Then every command no control reaches that has a menu path and needs nothing typed, the File view's
`New`, Open, Save, Save As and Print first.

* Queries, commands that need a value and commands for programs are not listed.
* Before anything is typed, it lists the five commands last run from search, latest first. They are kept as `recent_search` in the
  person's settings, ids only. Then come up to five recent drawings.
* With words, it lists at most five commands. Each word must be the start of a word of the label, the tab or group, or a keyword of
  the tips table, and a label that starts with the words comes first.
* Then comes **Search help for "words"**, then the recent drawings whose names hold every word.
* A gallery, a palette, a box, or a menu the window fills, opens its tab and drops there.

**Keys.** Down and Up move through the rows.

* Enter runs the row reached. With none reached, it runs the first enabled command (a split button's own command), or the help row.
* Right or Enter on a menu row reached by the arrows opens its list at the side. Left or Escape closes it.
* Escape closes the list and keeps the words. A second Escape empties the box and gives the keyboard back.
* Tab goes on to the next control in the window's order. On the tab row, the box is drawn after Comments.
* F1 on a highlighted row opens the topic of its place.
* A command run from the box acts on the selection, and on the characters selected in a text edit that is open, and the edit goes on.

## ScreenTips

The tips of the window are one widget. A supertip, on a ribbon control, a menu row, a toolbar button or an entry of the File view's
rail, holds:

* the name, with its key;
* the description of the control's row in the tips table: its own id's, else its command's when it fixes no parameters;
* the reason the control is greyed;
* **Learn more**, where the help map gives the control, its group or its command a topic. A press of Learn more sends `window.help`
  with the topic and the anchor.

Four window commands set what shows: `window.screentipStyle`, `window.otherTips`, `window.tipKeys` and `window.collapseSearch`. Each
is a person's setting, kept in `[interface]` of the settings and shown in the window state. Options' OK sends those that were changed.
None changes a drawing, and none opens a dialog. `window.screentipStyle` refuses in words any style but the three, and the other three
turn over when given no value.

## Options: language and the ribbon

**File, Options, Language** holds three groups.

* **Display language** lists **Use the system's language** and each offered language by its own name. **OK** sends
  `window.displayLanguage {code}`, and the window redraws in the language with no restart.
* Under the list, a translated language says that an AI translated it, with a link to [translating DiaCraft](../translating.md),
  and which parts of the window are translated so far.
* **Editing languages** adds, removes and prefers the languages a person writes in (`language.editing`).
* **Regional format** says whether the dates of print headers and footers follow the system or the display language
  (`window.regionalFormat {format}`).

Every ribbon label is looked up by its English text in the context `ribbon`, so a row in a catalog translates it. The names that
programs, KeyTips and help read stay the English ones.

**The Developer tab is off in a window**, and is turned on in **File, Options, Customize Ribbon**. The dialog sends
`window.developer {on?}`, and `window.options {tab?, close?}` opens and closes it.

* **A right click on the ribbon's tab row or body opens its own menu**: **Add to Quick Access Toolbar** (quiet: the toolbar cannot be
  changed), **Customize the Ribbon...** (this dialog, on Customize Ribbon), **Collapse the Ribbon** (`window.ribbon {collapsed: true}`)
  and **Hide Quick Access Toolbar** (quiet).
* The dialog lists ten sections, of which General, Proofing, Save (desktop), Language, Advanced and Customize Ribbon work. The
  others are quiet, and each one's tooltip is its name with the words below:

  ```text
  (not available yet)
  ```
* Its Main Tabs list shows every tab ticked and quiet, except the Developer box.
* **OK sends one `window.developer` if the box was changed.** Cancel and Escape send nothing, and the File view closes behind the
  dialog.
* Where the window is too narrow for the list of sections beside the page, the page shows alone.
* The setting is the window's, and is not saved. The dialog's note says it is for this window only, and the next window starts with
  the tab off.
* The dialog's layout, its captions and the quiet tabs are DiaCraft's own. The specification says only that the Main Tabs list
  orders the tabs as the row does.

## The browser version's own commands

Three window commands need the page of a browser. They are on the desktop's list too, where each is disabled and says why: "only the
browser version has this: ...". A window with no page (the desktop) has no page to ask. They are the window's and not the engine's:
they change what the window shows or does, and never the document.

| Command | Where | What it does |
|---|---|---|
| `app.ownWindow` | File view, Home, "In a window of its own" (a button: **Open in its own window**) | Asks the browser to open the app in a window of its own, by the browser's install prompt. The loader keeps the prompt, as the browser sends it before the program has started. It runs only where the browser gave a prompt that has not been used. Otherwise it is disabled, and its reason is the steps in words, or "DiaCraft is in a window of its own already" |
| `window.fullScreen` | View tab, Views, **Full Screen** (a box, checked while the page is in full screen) | Goes to full screen with the keyboard locked, which needs the click the press is, or leaves it. Without `on` it turns the other way from how the page is. Leaving, by the command or by Esc held, lets the keyboard go |
| `app.closeWindow` | **Ctrl+W** (Command+W on a Mac), the browser version only | Asks about unsaved changes as closing the window does, then asks the page to close the window. It works from the File view and from a text box, as the other keys on files do |

* The steps `app.ownWindow` gives are: Safari, File, then Add to Dock; Firefox, no windows of their own for web apps on Linux or macOS;
  any other browser, the install button of the address bar or the browser's menu.
* `window.fullScreen` says in the status bar "Full screen. Hold Esc to leave it." Where the browser gave full screen and no keyboard
  lock, it adds "... this browser kept its keys ...".
* `app.closeWindow` asks about each master window behind the document in front, the drawing, and then each stencil open for editing
  ("DiaCraft is closing.").
* A window the browser opened for an installed app closes. A tab that was not opened by a script may not, and the status bar says the
  browser keeps it.
* The browser's own question about leaving the page (below) is taken away first. So the person answers DiaCraft's question once, and
  the browser does not ask a second time when the window closes.

The names, the places and Ctrl+W as the key are DiaCraft's own: no specification gives any of these. The reference application's
Close closes a drawing and leaves the app open, which this does not, and its Exit closes the app.
[Presentation Mode](#presentation-mode) is another command: neither starts the other, or changes the other's box or state.

**The keys the page takes.** In the browser version the page stops the browser from acting on some keys before it does. They are
**every chord of the command key and every function key that a command of the window has, except Ctrl+C, Ctrl+X and Ctrl+V with
nothing else held**. Those are the browser's copy, cut and paste events, which the window gets from the page.

* The list comes from the same table the window runs its keys from, so a key added to a command is taken with no second list.
* Ctrl+N and Ctrl+W are among them. In a window of its own, and in full screen with the keyboard locked, the browser passes them to
    the page. In a tab it does not.
* A key a tab does pass to the page is acted on by the browser too, unless the page prevents it. Without that, in a Chrome tab,
  **Ctrl+R (Rotate Right) would reload the page and lose the drawing**.
* In the same way Ctrl+U (Underline) would open the page's source in a tab, Ctrl+H (Flip Horizontal) the history, Ctrl+J (Flip
  Vertical) the downloads, Ctrl+F (Find) the browser's find bar, and Ctrl+D (Duplicate) the bookmark box. Ctrl+- would zoom the
  browser's page as well as the drawing.
* **The page takes a key for its own press only.** It takes a press the window would run a command for, and the window runs a key for
  the press that names it ([above](#keys)). So Ctrl+Alt+N is no `New`, and the page does not take it.
* **A press where AltGr typed a character is left to the browser**, which has to see it to type the character. Its key event has Ctrl
  and Alt held and names the character (`ł`, `€`, `@`), so it gives no shortcut.

**Asking before the page is left.** A tab that is closed or reloaded loses the changes of a drawing, a stencil or a master window that
are not saved. So the page asks the browser to ask first while any of these holds:

* the drawing has unsaved changes. An edit and its undo leave it clean. A save the browser has not confirmed, or that failed, and a
    label being typed that the drawing does not have count too;
* a master window has changes that are not in its master;
* a stencil open for editing has unsaved changes, or a file the browser has not handed over.

The window tells the page when the answer changes, in the frame that made the edit, the save or the drawing. **The browser then shows
its own "Leave site?" box** when the person closes the tab, reloads the page or goes elsewhere. The words are the browser's: a page
cannot give them.

* A saved drawing, a blank drawing and a page with nothing in it, with no stencil or master window that has unsaved changes, ask
  nothing. They hold no handler, so the browser's back and forward cache is not blocked.
* **Close (Ctrl+W)** asks DiaCraft's question first, and takes the handler off before it asks the browser to close the window. The
  page keeps it off until it knows whether the browser kept the window.
* A tab the browser will not close (a script did not open it) keeps the drawing, and the handler comes back.
* The desktop window has no page, and asks only its own question.

**What a tooltip shows.** A tip's title says the key of its command, and Show shortcut keys in ScreenTips takes it out. A menu row
paints a key at its right edge only for DiaCraft's own keys.

* Where the key is the browser's, a tip says so in place of the key, as the tooltip of the Blank drawing tile on the Home page does.
* It names the key of `New` (`Ctrl+N`, or the command key of a Mac) where it reaches the window. In a tab it says "Ctrl+N belongs to
  the browser in a tab; open DiaCraft in its own window, or in full screen, to use it".
* A tooltip never shows a key that opens a browser tab.

## The window's commands in detail

What a command's parameters say is in the table above. This part adds the elements a dialog or a pane shows in `ui.elements`,
its key in the window state, and what the window does besides.

### View

- **`view.zoom`**: the page's top is the larger of 1000 and the zoom at which the page's longest side is 32,717 device
  pixels: 2478.56 on Letter at 125 % display scaling, and 3098.2 at 100 %. Without `x` and `y` it zooms about the middle of
  the drawing area.
- **`view.zoomIn`, `view.zoomOut`**: the smallest preset at least 1.25 times the zoom, or the largest at most 0.8 times it,
  about the middle of the drawing area, stopping at the page's top and at 1 %. Alt+F6 and Alt+Shift+F6 are their keys
  besides Ctrl+= and Ctrl+-. `view.fitPage` is Ctrl+Shift+W, and Command+0 on a Mac.
- **`view.fitPage`, `view.fitWidth`**: the whole page in the drawing area; the page as wide as the area.
- **`view.grid`, `view.rulers`, `view.guides`**: hidden guides are not drawn and cannot be selected or dragged. They still
  pull a drag that snaps to guides: the drawing's Snap & Glue settings say so, not the box. An opened file starts each box
  from its drawing window. A drawing with no windows part, or whose windows part holds no drawing window, shows the grid,
  the rulers and the guides on.
- **`view.connectionPoints`**: an opened file sets it from its drawing window's `ShowConnectionPoints`, off where it has none.
  `file.new` turns it off, and Grid, Ruler and Guides on. A save keeps it, as it keeps Grid. A shape whose `Connection`
  section has more than 256 rows shows no points, and a frame marks at most 4,096.
- **`view.autoConnect`**: no undo step; the drawing is unsaved, and Ctrl+Z leaves the box as it was turned. The control is
  greyed out while the program-wide setting is off.
- **`window.enableAutoConnect`**: File, Options, Advanced has no page for it.

### Dialogs of the View and Review tabs

- **`window.snapGlue`**: the Snap & Glue dialog, the Visual Aids launcher (Alt+F9), with every box from `snap.settings`.
  OK (`snapglue.ok`) sends one `snap.set` with the options changed, none when nothing was. It is no undo step and marks the
  drawing unsaved. Cancel and Escape send nothing.
  - The boxes are `snapglue.option.<option>`, each named by its option in `snap.settings`. `snapglue.note` is the line under
    Glue to, and `snapglue.error` the sentence a refused OK leaves in the dialog.
  - The Advanced tab's snap strength rows are `snapglue.strength.<ruler | grid | guides | points | geometry |
    extensions>.slider` and `.box`, and `snapglue.strength.note` is the line under them. A slider has an accessible name such
    as `Grid snap strength`, and `ui.key` and `ui.text` into a box work as in any text field. A box that is no whole number
    of pixels from 0 to 999 refuses OK in words in `snapglue.error`.
  - The View tab's Snap and Snap to Grid boxes (`ribbon.View.SnapToggle`, `ribbon.View.SnapToGrid`) and the status bar's Snap
    mark (`status.snap`) each send one `snap.set {snap}` or `{grid}`, the other way from how the drawing has it.
- **`window.zoomDialog`**: View, Zoom, Zoom, and the status bar's zoom percentage. It opens on the zoom's choice: a listed
  percentage, else Percentage, with the zoom in the Percentage box. It needs a drawing.
  - The choices are `zoom.choice.400`, `200`, `150`, `100`, `75`, `50`, `zoom.choice.page_width` and
    `zoom.choice.whole_page`. A number typed in `zoom.percent` is a whole number from 1 to the page's top, as `view.zoom`
    gives it, with or without a percent sign. The top is 1,000 until the drawing area has drawn the page. Any other number, a
    fraction or a word is refused in `zoom.error`, and the dialog stays open.
  - `zoom.ok` and `zoom.cancel` are its buttons (Escape is Cancel), and `zoom.content` is the list.
  - The window state's `zoomDialog` is the name of the dialog's choice (`whole_page`, `percent`, `200` and so on), null when
    it is closed.
- **`window.shapeReports`**: the Reports dialog, Review, Reports, Shape Reports. It needs a drawing.
  - `reports.item.<id>` is a report of its list: a click chooses it, a double click runs it. `reports.description` and
    `reports.columns` are the chosen report's description and columns. `reports.run` and `reports.close` are its buttons
    (Escape is Close, Enter is Run), and `reports.message` holds the words of a Run that placed nothing.
  - **The Run Report step** has `runreport.format.table` and `runreport.format.csv`. For a CSV file it has `runreport.path`,
    `runreport.browse` (only where the window has a Save dialog for it), `runreport.separator.comma`, `.semicolon` and
    `.tab`, and `runreport.pages.this` and `.all`. Its buttons are `runreport.ok` and `runreport.cancel`, with
    `runreport.message`. Escape leaves the step, and Enter is OK while nothing has the keyboard.
  - OK with Table on the page sends `report.run {report, page, place: true}` for the page on view. The table lands at the
    page's centre as one undo step and is selected, the dialog closes, and the status bar says what was placed.
  - OK with a CSV file sends `report.export {report, path, scope, page?, separator}`. The dialog closes, and the status bar
    says `Exported <file name>: <n> rows.`. A typed file that is there is replaced by a second OK.
  - A report that matches nothing leaves the step open with its message, and changes nothing.
  - The window state's `shapeReports` is the id of the report chosen, null when the dialog is closed.
    `shapeReportsMessage` is the message under the list. `shapeReportsRun` is the step while it is open, `{format, path,
    separator, pages, message}`, else null.
  - A drop of a report master's tile places the table at the drop point, or shows the message in the status bar.
- **`window.compareDrawings`**: Review, Compare (`CompareDrawings`), and Org Chart, Organization Data
  (`OrgChartDataCompare`), which sends `scope: "org"`.
  - The dialog's elements are `compare.dialog`, `compare.other`, `compare.browse`, `compare.newer`, `compare.older`,
    `compare.ok`, `compare.cancel` and `compare.message`.
  - The Compare pane's elements are `pane.compare`, `compare.head`, `compare.total`, `compare.filter.<group>`,
    `compare.again`, `compare.save`, `compare.close` and `compare.item.<n>`.
  - The window state's `compareDrawings` is `null` when nothing of it is open, else `{dialog, running, pane, run: {org,
    this_is, total, same, cut, rows, kinds, marks}, chosen, hidden, refusal}`.
  - A comparison changes nothing and records no undo step.

### External data

- **`window.quickImport`**: Data, External Data, `QuickDataLinkDataToShapes`.
  - The box's elements are `data.quick.dialog`, `data.quick.file`, `data.quick.recent`, `data.quick.browse`,
    `data.quick.done` and `data.quick.cancel`. While its list is open, `data.quick.recent.<n>` are the files imported before,
    latest first, at most 10. The desktop keeps them in the settings as `[interface] data_files`.
  - The progress box has `data.quick.phase.<0-3>`, `data.quick.cancel` (greyed once the rows are imported),
    `data.quick.close` and `data.quick.done`. After a failure it has `data.quick.custom`, `data.quick.close` and
    `data.quick.message`.
  - The window state's `quickImport` is `null` while closed, else `{stage, path, recent, set, message, phases, reading}`, with
    `stage` `box`, `running`, `done` or `failed`. `reading` is true while the file is read, which the window does not wait for.
- **`window.dataSelector`**: the Data Selector of Custom Import, Data, External Data, `DataLinkDataToShapes`.
  - Its elements are `data.selector.dialog`, `data.selector.source.<excel, csv, access, sharepoint, sqlserver, odbc or
    previous>`, `data.selector.file`, and then, all under `data.selector.`: `.recent` (the files imported before, as in Quick
    Import), `.browse`, `.choice.<n>`, `.customRange` and `.headers`. Also under `data.selector.` are `.delimiter.<comma,
    semicolon, tab or other>`, `.otherDelimiter`, `.encoding`, `.preview`, `.selectColumns`, `.selectRows`, `.keyColumns`,
    `.key.<n>`, `.keyOrder`, `.cancel`, `.back`, `.next`, `.finish`, `.message` and `.reading`, the line that says the file is
    being read.
  - A box over a page has `data.box.ok` and `data.box.cancel`, with `data.columns.<n>`; or `data.rows.<n>`,
    `data.rows.selectAll` and `data.rows.clearAll`; or `data.range.field`, `data.range.grid` and `data.range.cell.<A1>`.
  - The window state's `dataSelector` is `null` while closed, else `{page, box, kind, path, choices, selection, headers,
    delimiter, encoding, headings, columnsKept, rowsKept, key, range, changing, reading, message}`. While `reading` is true,
    `.next`, `.finish` and `data.box.ok` are greyed, and the state is that of the table read before. The next answer comes in a
    later frame: a program asks `ui.inspect` until `reading` is false.

### Page and colour dialogs

- **`window.rulerGrid`**: the Ruler & Grid dialog, the launcher of View, Show (`RulerAndGridDialog`).
  - The lists are `rulergrid.subdivisions.x`, `rulergrid.subdivisions.y`, `rulergrid.grid.x` and `rulergrid.grid.y`. While
    one is open, its rows are `rulergrid.grid.x.fine`, `normal`, `coarse` and `fixed`, or `rulergrid.subdivisions.x.fine`,
    `normal` and `coarse`.
  - The boxes are `rulergrid.ruler_zero.x`, `rulergrid.min_spacing.x` and `rulergrid.grid_origin.x`, and their `.y` twins: a
    length in the page's drawing unit, a number alone being in it. A text that is no length is refused in
    `rulergrid.error`. The buttons are `rulergrid.ok` and `rulergrid.cancel`.
  - The window state's `rulerGrid` is null while it is closed, else `{page, unit, x, y, error}`, each axis `{grid,
    min_spacing, grid_origin, subdivisions, ruler_zero}` as the dialog holds it.
- **`window.colorsDialog`**: the Colors dialog. More Colors in the Fill, Line and Font Color menus opens it, and so do the
  Format Shape pane's colour buttons and Background Color.
  - `target` `color` is the text's colour, and `background_color` the ground of the page's background design.
  - It opens only when the command its target sends can run, and is refused with that command's reason otherwise: a shape's
    colours need a selection, and `background_color` a ground on the page on view.
  - It opens on the Standard tab, with the selection's colour as `New` and `Current`; for `background_color`, the
    ground's.
  - Its elements are `colors.tab.standard`, `colors.tab.custom` and the cells `colors.standard.#rrggbb`. The Custom tab has
    `colors.field`, `colors.bar`, `colors.model.rgb`, `colors.model.hsl`, `colors.red`, `colors.green` and `colors.blue`, or
    `colors.hue`, `colors.saturation` and `colors.lightness`, and `colors.hex`. Then come `colors.new`, `colors.current`,
    `colors.error`, `colors.ok` and `colors.cancel`.
  - For a text colour with a text box open, OK sends `text.format` of the characters selected in it. A refusal is said in
    `colors.error`. The hex box is refused in words when it holds no colour. Escape is Cancel.
  - The window state's `colorsDialog` is `{target, tab, model, new, current, hex, error}` or null. `recentColours` is the
    Recent Colors, latest first.
- **`window.themeColors`**: Design, Variants, Colors, `Create New Theme Colors`.
  - Without `edit`, a page with no theme refuses it: "the page has no theme: apply one first". With `edit`, it opens on any
    page. `close` closes any Colors dialog over it too.
  - Its elements are `themecolors.name`; the nine colour buttons `themecolors.accent1` to `themecolors.accent6`,
    `themecolors.dark`, `themecolors.light` and `themecolors.background`; `themecolors.preview`, `themecolors.apply`,
    `themecolors.ok`, `themecolors.cancel`, `themecolors.why` and `themecolors.error`. Each colour button opens the palette
    `palette.themecolors.<slot>.<pick>`, with `palette.themecolors.<slot>.more` for the Colors dialog.
  - Apply and OK send `theme.colors_new {name, colors, page}` for a set of the dialog's own, else `theme.colors_edit`. When
    the page has a theme and does not hold the set, `theme.color_set` goes in the same `command.batch`. An empty or taken
    name keeps OK and Apply greyed.
  - The window state's `themeColors` is `{title, name, set, colors, why, error}` or null.
  - The Colors menu's elements are `menu.colors.custom` and `menu.colors.builtin` (the headings) and `menu.custom.<name>` (a
    set of the drawing). After a right click on one, they are `menu.customaction.apply_all`, `apply_page`, `edit`,
    `duplicate` and `delete`.
- **`window.dataGraphicItem`**: the dialog of one item of a data graphic definition: Data, Data Graphics, Configure, and the
  Add Item and Edit Item buttons of Edit Data Graphic. From Edit Data Graphic, the window state's `dataGraphicItem.draft` is
  true and OK sends nothing.
  - With `index`, the title is **Edit Item**. Without it, the title is the other one, OK adds an item, and the Data field list
    ends with **More Fields...**, which opens the Field dialog over this one (see `window.field`).
  - A name the drawing has no definition of, or an `index` past its items, is refused in words and opens nothing.
  - OK records no undo step when nothing changed. A refusal is said in `dgitem.error`, with the dialog left open. Escape
    closes an open edit box or calendar first.
  - The elements are `dgitem.field` (with `dgitem.field.<n>` and `dgitem.field.more`), `dgitem.type`
    (`dgitem.type.<text | data_bar | icon_set | color_by_value>`) and `dgitem.style` (`dgitem.style.<name in lower case with
    dashes>`).
  - `dgitem.detail.<n>` is a detail row. A value with choices has `dgitem.detail.<n>.choice.<m>`; any other has
    `dgitem.detail.<n>.edit` while it is edited. The choices of `Field 2` to `Field 5` of a data bar are `[Not used]` and
    then the data fields.
  - Each rule the set shows has `dgitem.rule.<n>.icon`, `dgitem.rule.<n>.operator` (`.operator.<word>`), and
    `dgitem.rule.<n>.value1` and `.value2`. A set shows five rules; Icon set 1 shows three, and Icon sets 2 and 4 two. A
    value's entries are `.current`, `.enter_value`, `.enter_date`, `.enter_expression` and `.more_fields`, then `.edit` or
    `.field.<k>`.
  - The calendar is `dgitem.calendar.prev`, `.next` and `.day.<d>`. The method is `dgitem.method` (`dgitem.method.unique`,
    `.range`).
  - Each row of Color assignments has `dgitem.assign.<n>.value` (or `.from` and `.to`), `.fill` and `.text`. Their palettes
    are `palette.dgitem.<n>.fill.<pick>` and `palette.dgitem.<n>.text.<pick>`, with `.default` for the text and `.more`.
  - The rest are `dgitem.insert`, `dgitem.delete`, `dgitem.use_default`, `dgitem.horizontal` and `dgitem.vertical` (with
    `.<word>` entries), `dgitem.ok` and `dgitem.cancel`.
  - The window state's `dataGraphicItem` is `{title, name, index, fields, fieldEnabled, styles, methods, item, detailRows,
    positionEnabled, listsEnabled, shownPosition, selectedRow, swatches, calendarMonth, why, error}` or null. Its `item` is what
    OK would send, and `detailRows` the Details list as drawn, `[caption, shown value]` in order. Its `swatches` holds `{fill,
    text}` for each row of Color assignments: the colours the two swatches show as `#rrggbb`, or null. A range row with no
    fill shows the drawing theme's fill colour mixed with white by its place.

### Find and the ribbon

- **`window.find`**: Home, Editing, Find. **The dialog floats and does not shade the drawing area.** It is not a modal
  (`is_modal_open` is false), and the drawing under it takes the pointer and the keys. It needs a drawing.
  - `what` and `with` hold at most 1,024 characters. `in` covers the Find dialog's four boxes; the Replace dialog replaces
    shape text alone.
  - `action` `next` runs `edit.find` from the match the dialog is at with a limit of 1, then `page.select` and `edit.select`
    to show it; the view moves to the shape when it is out of sight. The action `replace` runs `edit.replace` of that match, then Find
    Next from after the replaced text, or Find Next alone when the dialog is at none. The action `replace_all` is one `edit.replace`,
    one undo step.
  - The window state's `find` is `null` when the dialog is closed, else `{mode, what, with, scope, in, matchCase,
    wholeWords, current, line, problem, history}`. Its `current` is the match Find Next is at, and `line` the Found in line or what a
    button did. Its `problem` says whether the line is a refusal, and `history` holds the earlier searches.
  - The elements are `find.window`, `find.what`, `find.with` (Replace), `find.what.earlier` and `find.with.earlier` (the
    lists of earlier entries, whose rows are `find.what.history.<n>`), `find.special`, and `find.special.^t`, `.^l`, `.^-`
    and `.^?`.
  - Then come `find.scope.selection`, `find.scope.page` and `find.scope.all`; `find.in.text`, `find.in.data`,
    `find.in.name` and `find.in.user` (Find); `find.match_case`, `find.whole_words` and `find.found_in`; `find.next`,
    `find.replace` and `find.replace_all` (Replace); and `find.close`.
  - Enter in Find what is Find Next, and Escape closes the dialog.
- **`window.ribbon`**: folds the ribbon to the tab row. **`window.shapes`** folds the Shapes window to a strip.
- **`window.tab`**: `File` opens the File view.
- **`window.theme`**: `light` or `dark`.

### Shapes window

- **`window.stencil`**: a stencil that is not open is opened first with `stencil.open {id}`. The More Shapes menu does both,
  and a title row of the list shows an open stencil. **While a search is on, showing another stencil ends the search**:
  `shapeSearch` is `null` and `shapeFilter` empty after it. The results are the only view while they last.
- **`window.shapeFilter`**: an empty query clears the filter. It does not change the drawing or the history, and a change of
  stencil clears the filter.
- **`shapes.search`**: it searches the bundled stencils that are closed too, as `stencil.search` does.
  - The box's Enter and the magnifier send it. Stop search, which takes the magnifier's place while a search is on, sends
    blank text.
  - The results stand where the title list and the open stencil's tiles stood, with no title row of their own and no other
    stencil's.
  - Blank text brings the title list back. A search of other words, or a change of mode, starts every heading at four.
  - A refusal is the engine's, in words, and the results stay.
  - The answer's `shapeSearch` is `null` or `{text, mode, matches, listed, complete}`.
- **`shapes.moreResults`**: `stencil` is the group's `id` in `stencil.search`'s answer. A press of the element
  `shapes.moreResults.<stencil id>` does the same.

### The File view

- **`window.backstage`**: `Info` and `Print` need a drawing. Ctrl+P shows Print too.
- **`window.customProperties`**: the Custom Properties dialog, File, Info, Custom Properties. It lists the drawing's custom
  properties as `document.properties` does: a row for each, with its name, type and value boxes, and `Remove`, greyed for a
  property of a type the dialog cannot edit. `doc-properties.add` adds a row; `doc-properties.ok` and `doc-properties.cancel`
  are its buttons. OK is one undo step, and Escape sends nothing. It needs a drawing.
- **`window.openView`**: the File view's Open page (Ctrl+O).
  - The places are `open.place.Recent`, `open.place.ThisPC` and `open.place.Browse`. The tab `open.tab.Drawings` shows the
    favourites first, by file name, under `open.favorites.heading` (`open.favorites.row.<n>`). Then come the recent rows,
    latest first, up to the Options number (`open.recent.heading`, `open.recent.row.<n>`), and `open.browse`.
  - Recent is chosen, and the first row has the keyboard focus. Browse, and Ctrl+F12, run `file.open`'s dialog.
  - Home has the tabs `home.recent.tab.Recent` and `home.recent.tab.Favorites`, at most ten rows `home.recent.row.<n>`
    (`home.favorites.row.<n>`, by file name) and `home.recent.more`. `home.recent.more` stays when the Options number is 0
    and no row shows.
  - The browser version refuses it: it has no Open page and keeps no list. There, Ctrl+O is the page's chooser, and Home
    shows `home.recent.browser`.
- **`window.recent`**: `list` answers `{count, drawings, kept}`, each drawing `{path, name, at, favorite}`, with
  `at` in UTC. A call with `open` runs in the next frame, under the request's roots: it is refused outside them, and refused as
  `file.open` is while a master window of the drawing is open. A call with `remove` answers `{removed, count}`, and takes away the
  message of that drawing when its file was gone (`open-error.removeFromList`).
  **Nothing a program opens or saves is put on the list**: not through `file.open`, `file.save`, `window.recent`,
  or input the channel hands the window. The window state has `recentCount`, never a path.
- **`window.templateDetail`**: the elements are `backstage.detail`, `backstage.detail.picture`,
  `backstage.detail.units.metric`, `backstage.detail.units.us`, `backstage.detail.create` and `backstage.detail.close`. A
  template with `variant_choices` has a tile each, `backstage.detail.variant.<id>`. Create asks about unsaved changes, then
  runs `file.new {template, units}`, with `variant` when a tile other than the first is marked. An id that is no template is
  refused in words, with the ids there are.
- **`window.sampleDetail`**: the elements are `backstage.tile.sample.<id>` (the tiles, not drawn where a narrow window gives
  the pane their place), `backstage.sample.detail`, `backstage.sample.open` and `backstage.sample.close`. Open asks about
  unsaved changes, then runs `file.new {sample}`.

### Print

- **`print.set`**: the choices are set all or none. `color` `grayscale` gives black and white for a printer or `pdf`: the
  preview is drawn again in greys, and the PDF has every colour as its grey. A `from` and `to` range past the
  pages that print, or running backwards, is refused in words and nothing changes.
- **`print.start`**: the next frame begins the print. The window state's `print.busy` and `print.last` say how it goes and
  how it ended. The words name the drawing that was sent, though another may be in the window by then. A job that stops
  after some sheets reached the printer (a cancel, a refusal) says how many jobs and sheets went.
- **`window.headerFooter`**: Edit Header & Footer of the Print view, on the drawing's print header and footer
  ([file commands](file.md)). OK sends only the settings changed. It is refused with no drawing open.
  - In `ui.elements`, `print.headerFooter` is the link. In the dialog, `print.headerFooter.<key>` is each of the six texts
    (`header_left` to `footer_right`), and `print.headerFooter.field.<key>` each Insert Field menu.
  - The other elements are `print.headerFooter.` followed by `header_margin`, `footer_margin`, `font_family`, `font_points`,
    `bold`, `italic`, `color`, `ok` or `cancel`, and the help button `dialog.help.print_header_footer`.

### Options and settings

- **`window.keyTips`**: the ribbon's KeyTips, whose rules are under [KeyTips](#keytips). It is refused on a Mac desktop while
  `window.macKeyTips` is `off`, with a dialog open, and in Presentation Mode.
  - The window state's `keyTips` is `null` while no box shows, else `{level, typed, card?, menu?, page?}`. Its `level` is
    `first`, `File` or a tab's name, and `page` the File view's page (`New`, `Open` or `Print`) when its own boxes show.
    Its `typed` is the first character of a two-character key. Its `card` is the id of the folded group whose card the boxes are
    in, and `menu` the id of the control whose menu a key opened.
  - A box is on each row of that menu that has a letter, the sub-menu open deepest having them. The arrow keys with Enter or
    Space reach every row.
  - Each box is the element `keytip.<KEY>`, not enabled when it is greyed. Keys sent with `ui.key` reach the KeyTips as a
    person's do: a tap of Alt is `ui.key {key: "AltLeft", alt: true}`.
- **`window.developerMode`**: kept as `[interface] developer_mode`. It opens no dialog and is no edit. The window state's
  `developerMode` says the setting.
- **`window.macKeyTips`**: kept as `[interface] mac_keytips`. It shows no box and is no edit. It is refused but in the
  desktop version on a Mac: the browser version has its own keys. The window state's `macKeyTips` says the setting.
- **`window.connectionPointsDo`**: double and halve are a DiaCraft extra ([draw commands](draw.md)).
  - It sends the engine's `shape.connection_points`, with the window's minimum distance (`window.connectionMinGap`) as
    `min_gap`. It sends `id` and `edge` for the edge it picked, or `ids` for every edge. The status bar says what changed
    ("Connection points doubled on 1 edge of shape 3 (1 to 3)").
  - The window asks the engine what the edges of the shapes selected can take once for each drawing, revision, page,
    selection and minimum distance, not for each frame. It does not read more than 256 shapes or 16,384 edges: the command is
    then left on, and the engine's words say what happened.
  - It is refused in words when it would change nothing: `nothing to halve: the edge has no points a doubling made`, `no
    edge has room: ...`, a connector alone, or nothing selected. It is refused for an `action` or a `target` it does not
    know too.
    A `set_count` is refused as the engine refuses it. It is one undo step.
  - The keys stand aside while a menu is open or a shape's text is edited.
- **`window.connectionMinGap`**: a value outside the range is refused in words. It is kept as `[interface]
  connection_min_gap`, saved shortly after a change and when the window closes, and read by the next window. A window with
  no settings keeps it until it closes. A change takes effect with no other selection. The window state's
  `connectionMinGap` is its value.
- **`window.options`**: the Options dialog, File, Options. `Save` is on the desktop alone. The File view closes behind it.
  The window state's `options` is the tab the dialog is open on, or null.
  - It opens with every box as the window has it. The Language page has the display language, the editing languages (the
    preferred one first) and the regional format. The General page has the ScreenTip style, and the Save page its check box
    and box of minutes. The General and Advanced pages have their boxes, and the Advanced page, on a Mac desktop, the choice
    Show KeyTips with. The Proofing page's boxes are what `proofing.options` answers.
  - In `ui.elements` the sections are `options.section.<name>`. General, Proofing, Save on the desktop, Language, Advanced
    and Customize Ribbon are enabled.
  - **Language page**: `options.language.auto` and `options.language.<code>` (the display language);
    `options.language.ai` (the link under a translated language) and `options.language.partial` (the sentence under it).
    Editing languages are `options.editing.row.<tag>` (the first is the preferred one), `options.editing.add` (the list of
    languages to add, with `options.editing.add.filter` and `options.editing.add.item.<tag>` while it is open),
    `options.editing.remove`, `options.editing.prefer` and `options.editing.note`. Regional format is
    `options.regional.system`, `.language` and `options.regional.note`.
  - **General page**: `options.screentip.descriptions`, `.names` and `.none` (the ScreenTip style), and
    `options.collapseSearch`.
  - **Proofing page**: `options.proofing.<key>` are its seven boxes, by the keys of `proofing.options`: `ignore_uppercase`,
    `ignore_numbers`, `ignore_internet`, `flag_repeated`, `main_dictionary_only`, `check_as_you_type` and `hide_errors`.
    `hide_errors` is greyed while `check_as_you_type` is clear. `options.proofing.dictionaries` opens the Custom Dictionaries
    window, and is greyed while `main_dictionary_only` is ticked. `options.proofing.autocorrect` and
    `options.proofing.grammar` are greyed.
  - **Advanced page**: `options.otherTips`, `options.tipKeys`, `options.partial`, `options.shapesTips`,
    `options.newScreen` and `options.developerMode` (the boxes). On a Mac desktop it has `options.macKeyTips.off`,
    `.option` and `.shift_option` (Show KeyTips with). `options.min_gap` is the text box of the distance, a length with a
    unit (millimetres when it has none), and `options.error` the words that refused it. The box of the number of recent
    drawings is `options.recentCount`. Its buttons `options.recentCount.less` and `.more` take one off and add one, and are
    greyed where the number would leave 0 to 50 or the box holds no whole number. Its refusal words are
    `options.recentCount.error`.
  - **Customize Ribbon**: the Main Tabs `options.tab.<tab>`; only `options.tab.Developer` is enabled.
  - **Save page**: `options.recovery` (the check box), `options.recoveryMinutes` (the box of minutes, greyed while the check
    box is clear) and `options.recoveryMinutes.error` (the words that refused it).
  - `options.ok` and `options.cancel` are the buttons. OK sends one command for each choice that was changed:
    `window.displayLanguage`, `language.editing`, `window.regionalFormat`, `window.recoveryInterval` (0 with the check box
    clear), `window.screentipStyle`, `window.collapseSearch`, `window.otherTips`, `window.tipKeys`, `window.developer`,
    `window.selectPartially`, `window.connectionMinGap`, `window.recentNumber`, `window.shapesTips`,
    `window.newScreenOnLaunch`, `window.developerMode` and `window.macKeyTips` (on a Mac desktop). The Proofing boxes that
    changed go in one `proofing.options`.
  - When a box refuses what it holds, OK keeps the dialog open on that box's page with the words under the box, and sends
    nothing. The distance takes a length from 0.254 mm to 50.8 mm. The number of recent drawings takes digits alone: over 50,
    it keeps the leading digits up to 50 (120 gives 12). The minutes take a whole number from 1 to 120 while the check box is
    ticked.

### Layers and Shape Data

- **`window.layerProperties`**: Home, Editing, Layers. Each row comes from `layer.list`.
  - The boxes are `layers.row.<n>.visible`, `.print`, `.active`, `.lock`, `.snap`, `.glue` and `.color`, and the name button
    `layers.row.<n>.name`.
  - The list draws the rows in view and one or two past each edge, so only those rows have elements. Scroll the list, or
    walk it with Tab, to reach another row.
  - The buttons are `layers.new`, which opens the `New Layer` dialog over it; `layers.remove` (with, for a layer with shapes,
    `layers.remove_with_shapes`, `layers.remove_keep` and `layers.remove_cancel`); `layers.rename`; `layers.colour.none`
    and `layers.colour.<n>`; `layers.unreferenced`; and `layers.ok`, `layers.apply` and `layers.cancel`. Apply is enabled
    only while the dialog has something to send.
  - The batch's undo step is "Layer Properties", and it holds `layer.delete {unreferenced}` when that box is ticked. A
    refusal is said in `layers.error`, and the dialog stays open.
  - **The `New Layer` dialog** is `new_layer.name` (its text box, which has the keyboard when it opens), `new_layer.ok`,
    `new_layer.cancel` and `new_layer.error`. OK adds the name to the list of the dialog under it and sends nothing. A name
    the engine refuses is said in `new_layer.error`, and the dialog stays open. The window state's `newLayer` is true while
    it is open.
- **`window.defineShapeData`**: Data, Show/Hide, and the shape's right-click menu, Data, Define Shape Data.
  - The elements are `data.field.<n>` (the list), `data.new`, `data.delete`, the boxes `data.label`, `data.type` and
    `data.type.<id>`, and `data.language`, with `data.language.filter` and `data.language.item.<tag>` while its list is
    open.
  - Then come `data.format`, `data.formats` (the List formats button) and `data.format.<n>` (the entries of its menu);
    `data.calendar` and `data.calendar.<n>` (a date field's calendar list); `data.value`, `data.prompt`, `data.hidden`,
    `data.ask`, `data.error`, `data.ok`, `data.cancel` and `dialog.help.define_shape_data`.
  - A control that does not apply to the field's type is listed as not enabled.
  - With Run in developer mode on (`window.developerMode`) there are also `data.up`, `data.down`, `data.name` (read-only for
    a field the shape has), `data.sort_key`, and the column headings `data.column.label`, `data.column.name` and
    `data.column.sort_key`.
  - OK's `shapedata.define` holds only the boxes that were changed, as the undo step "Define Shape Data". A refusal is said
    in the dialog, which stays open.
  - For a set, OK's `shapedata.set_define` changes the shapes the set was applied to in the same step. When one of them has
    `LockCustProp` on, the dialog closes and the message **Shape Data definitions are protected** opens instead
    (`shapeData.setProtected` in the window state, `setprotected.ok`), with the set as it was.
- **`window.addShapeDataSet`**: the elements are `setadd.name`, `setadd.source.new`, `setadd.source.shape` and
  `setadd.source.set`. The last two are greyed with no one shape selected, and with no set. `setadd.existing` is live with
  the third option, and `setadd.existing.<n>` while its list is open. Then come `setadd.error`, `setadd.ok`, `setadd.cancel`
  and `dialog.help.add_shape_data_set`. With the name blank, a message comes up (`setname.ok`) and the dialog stays.
- **`window.deleteShapeDataSet`**: `setdelete.yes` sends one `shapedata.set_delete`; `setdelete.no` and Escape send
  nothing. When a shape the set was applied to has `LockCustProp` on, no question is asked. The message **Shape Data
  definitions are protected** opens instead, with the element `setprotected.ok` (`shapeData.setProtected` is true), and
  nothing is sent. `close` closes the question or the message.
- **`window.askShapeData`**: the card has a box or a drop-down for each field with Ask on drop (`ask.<row>`,
  `ask.<row>.item.<n>`), `ask.ok`, `ask.cancel` and `ask.error`.

### Linked data

The rules of linked data are on [the data page](data.md). Every command here is greyed until the drawing holds a data
set, but `window.autolinkAfterRefresh`, which is live whenever a drawing is open.

- **`window.linkData`**: the Automatic Link wizard. Its elements are `linkdata.scope.all`, `linkdata.scope.selected`,
  `linkdata.column.<n>` and `linkdata.column.<n>.<k>` (the k-th column of the list), and `linkdata.field.<n>` and
  `linkdata.field.<n>.<k>` (0 the shape's text, 1 its name, then the fields). Then come `linkdata.delete.<n>`,
  `linkdata.and`, `linkdata.replace`, `linkdata.cancel`, `linkdata.back`, `linkdata.next`, `linkdata.finish` and
  `linkdata.error`.
- **`window.refreshAll`**: one `data.refresh` of every data set that Refresh Data lists, in tab order.
  - Where a file is not one the person picked in this session, it first asks "Refresh reads *path*. Read it?" and answers
    `{asked: true}`. The elements are `refresh_trust.read` and `refresh_trust.cancel`.
  - A data set that cannot be read gets a box with `refresh_error.skip`, `refresh_error.stop` (greyed) and
    `refresh_error.more` (greyed).
  - The window state's `refresh` tells all of refreshing: `{dialog, asking, failures, autolink, reading, web,
    configure, conflicts}`. Its `dialog` is `{sets: [{set, name, lastRefreshed, progress}], selected, order, showOnOpen}` or null. Its `asking`
    is `{set, path, words}` or null, and `failures` is `[{name, reason}]`. Its `web` is `{queue, choosing}` or null.
    Its `configure` is `{set, name, location, range, filter, every, interval, key, overwrite, keyLocked, source, error,
    warning, reading}` or null.
  - `reading` lists the ids of the data sets whose files are being read, for the person or by the clock.
  - `conflicts` is `{listed, leftOut, conflictCount, line, selected, matching, said}`. Each listed conflict is `{set,
    setName, page, pageName, shape, shapeName, line, kind, rows}`. `matching` is `{set, page, shape, rows, rowsLine, chosen,
    error}` or null.
  - The pane lists at most 4,096 conflicts. `conflictCount` is how many there are, and `leftOut` how many it does not list.
    `line` is the line it shows when some are left out ("Listed: 4096 of 5000. Resolve these, and the rest are listed."),
    else null.
  - Select Matching Row lists at most 64 rows. `rowsLine` is the line under its list when the shape could have more
    ("Listed: 64 of 300 rows."), else null.
- **`window.refreshData`**: the elements are `refreshdata.row.<set>`, `refreshdata.heading.source`,
  `refreshdata.heading.last`, `refreshdata.heading.progress`, `refreshdata.refresh` (greyed until a row is selected),
  `refreshdata.refresh_all`, `refreshdata.stop` (greyed unless files are being read, when the two before it are greyed),
  `refreshdata.configure` (greyed until a row is selected),
  `refreshdata.show_on_open` and `refreshdata.close`.
- **`window.configureRefresh`**: `close` closes the warning too. The elements are `configure.name`, `configure.location`,
  `configure.range`, `configure.filter`, `configure.change_source`, `configure.every`, `configure.interval` (with
  `configure.interval.up` and `configure.interval.down`), `configure.key.columns`, `configure.key.column.<n>`,
  `configure.key.order`, `configure.overwrite`, `configure.error`, `configure.ok` and `configure.cancel`. While OK waits
  for a file, `configure.reading` says so and all but `configure.cancel` are greyed. The warning's are `change_source.ok` and
  `change_source.cancel`.
- **`window.autolinkAfterRefresh`**: no undo step.
- **`window.selectMatchingRow`**: the elements are `selectrow.row.<n>`, `selectrow.ok` (greyed until a row is chosen),
  `selectrow.cancel` and `selectrow.error`.
- **`window.linkRow`**: the card that asks has `link_replace.replace` (the Yes button) and `link_replace.cancel` (No), and
  the command answers `{asked: true}`. Yes sends `data.link` with `replace`.
- **`window.unlinkFromRow`**: the shape's right-click menu, Data, Unlink from Row (`menu.CanvasUnlinkRow`): one
  `data.unlink` of the shapes selected. It is greyed while none of them is linked to a row.
- **`window.assignLayer`**: greyed out with nothing selected. Each layer has a box, `assign.layer.<n>`. The buttons are
  `assign.all` and `assign.none` (disabled while the list is empty), `assign.new` (which opens the `New Layer` dialog over
  it, as for `window.layerProperties`), `assign.preserve`, `assign.ok` and `assign.cancel`.
  - As in `window.layerProperties`, only the rows in view and next to it have elements.
  - On a page with no layer, the `New Layer` dialog opens with it (the window state's `newLayer` is true). Its OK lists the
    layer ticked; its Cancel leaves the Assign to Layer dialog open with the empty list.
  - OK's batch is the undo step "Assign to layer": `layer.add`, and `layer.assign` with `mode` `add` and `remove` for the
    boxes that changed.

### Containers and diagrams

- **`window.containerAdd`**: Insert, Diagram Parts, Container. The container selected brings the Container Format tab. It
  needs a drawing.
- **`window.containerDo`**: the Container Format tab, and the right-click row Container, Add to Underlying Container.
  - The Container Format tab's margin menu sends one of nine lengths in inches: 0 to 40 mm in a metric drawing, or 0 to 1 in
    in a US one.
  - `lock` toggles. It is refused, and the control greyed, while a cross-functional flowchart's frame is among the containers
    selected (`container.info`'s `lock_fixed`).
  - `disband` leaves selected the shapes the frames held. `select_contents` selects the members.
  - It works on the containers among the shapes selected that the window acts on (`container.info`'s `window_acts`), and
    `add_member` on all the shapes. A list that holds `User.msvSDContainerNoRibbon` TRUE and a UML classifier are left out.
    A cross-functional flowchart's frame, lane or phase, a pool, and any other container that holds the
    row are not, though their selection brings no Container Format tab (`format_tab`).
  - It is refused in words with nothing selected, or with no such container among them.
  - In `ui.elements` the tiles of the galleries are `menu.container.<style id>`, and the rows of the menus
    `menu.<control id>`.
- **`window.orgChartDo`**: the Org Chart tab. It adds the page on view and the position selected, and sends
  `orgchart.layout`, `orgchart.relayout`, `orgchart.change_style`, `orgchart.arrange`, `orgchart.picture_set`,
  `orgchart.picture_delete` or `orgchart.picture_hide`. It is enabled where the drawing has a position.
  - The position selected is a group position, or any member of it, which stands for its position (`orgchart.info`'s
    `position_id`). A group and its member selected together are one position. With none selected, it is refused with
    `select a position of the org chart first`.
  - `style`: the status bar says how many pictures a family without a slot keeps and does not show.
  - `family` acts on a page with no position too. It is sent with the mark of Apply Automatic Layouts to Shape Styles as its
    `layout`. Checked, it makes an "Apply Style" step and a "Layout" step; cleared, "Apply Style" alone, every position
    keeping its centre. The family's stencil then opens in the Shapes window, and a layout the chart refused is said in the
    status bar.
  - `picture`: on a frame of no size the picture is kept and not shown, and the status bar says so. `picture_hide` toggles.
- **`window.orgChartAutoLayout`**: Org Chart, Change Style, **Apply Automatic Layouts to Shape Styles**
  (`menu.LayoutApplyToShapeStyle`, the gallery's last row). The mark is the window's own setting, kept for the window's
  life; where the reference app keeps it was not read. `window.orgChartDo {op: "family"}` sends it as
  `orgchart.change_family`'s `layout`, and the window state's `orgChart.autoLayout` says it. It is enabled where Change Style
  is, with a drawing open.
- **`window.relayout`**: Design, Layout, Re-Layout Page. The tiles are `menu.relayout.<style>[.<direction>]`
  (`flowchart.top_to_bottom`, `hierarchy.left_to_right`, `compact_tree.down_right`, `radial`, `circular`, ...: 14 in all).
  It needs a drawing with a shape.
- **`window.relayoutOptions`**: the Configure Layout dialog (More Layout Options), opened with what `page.layout` says. Its
  elements are `relayout.style.<kind>`, `relayout.direction.<name>`, `relayout.alignment.<name>`, `relayout.spacing`,
  `relayout.connector_style.<name>`, `relayout.appearance.<name>`, `relayout.apply_routing`, `relayout.enlarge`,
  `relayout.to_selection`, `relayout.to_page`, `relayout.preview`, `relayout.error`, `relayout.ok`, `relayout.cancel` and
  `relayout.apply`. The window state's `relayoutDialog` is its style while it is open.
- **`window.autoSpace`**: Home, Arrange, Position, Auto Space, and Data, Data Graphics, Auto Space. It sends
  `shape.autospace` for the shapes selected, or with none selected for the shapes of the page joined by connectors,
  each measured with its data graphic. It needs a drawing with a shape.
  - With none selected, a chain's gap of at most 4 × the spacing closes, and a wider one is kept.
  - A selection that holds a joined shape spaces its chains. It closes the gaps of the columns and rows that hold a selected
    shape, and keeps the others.
- **`window.autoAlign`**: Home, Arrange, Align, Auto Align. It sends `shape.autoalign` for the shapes selected, or with none
  selected for the shapes of the page joined by connectors. The notice says when a selection has no connectors between its
  shapes. It needs a drawing with a shape.
- **`window.autoAlignAndSpace`**: Home, Arrange, Position, Auto Align & Space. It sends `shape.autoalign_space`, as
  `window.autoAlign` sends `shape.autoalign`.
- **`window.spacingOptions`**: its elements are `spacing.horizontal`, `spacing.vertical`, `spacing.same` (the box **Use same
  spacing for both**), `spacing.ok`, `spacing.cancel` and `spacing.error`. While the box is ticked, OK sends the horizontal
  value as the vertical one too. The window state's `spacingDialog` is true while it is open.

### Arrange

- **`arrange.array_shapes`**: its elements are `array.row_spacing`, `array.rows`, `array.column_spacing`, `array.columns`,
  `array.centers`, `array.edges`, `array.rotation`, `array.apply`, `array.ok`, `array.cancel` and `array.error`. Apply and
  OK select the copies. It is greyed with nothing selected. The window state's `arrayDialog` is null while it is closed,
  else `{page, rows, row_spacing, columns, column_spacing, between, match_rotation, applied, error}`.
- **`arrange.move_shapes`**: its elements are `move.mode.xy`, `move.mode.polar`, `move.x`, `move.y`, `move.distance`,
  `move.angle`, `move.duplicate`, `move.apply`, `move.ok`, `move.cancel` and `move.error`. The shapes moved stay selected,
  and the copy of a Duplicate does not. It is greyed with nothing selected. The window state's `moveDialog` is null while
  it is closed, else `{mode, x, y, distance, angle, duplicate, applied, error}`.
- **`window.distributeShapes`**: More Distribute Options. Its buttons are `distribute.vertical.<space_down | top | middle |
  bottom>` and `distribute.horizontal.<space_across | left | center | right>`, one of the eight pressed at a time. Then come
  `distribute.guides` (the box **Create guides and glue shapes to them**), `distribute.ok`, `distribute.cancel` and
  `distribute.error`. It is greyed, with the engine's count in its words, when fewer than three shapes that a distribution
  counts are selected. The window state's `distributeDialog` is null while it is closed, else `{vertical, horizontal,
  guides}`; the group that has no button pressed holds null.
- **`arrange.distribute`**: Distribute Horizontally sends `space_across`, and Distribute Vertically `space_down`. It is
  greyed as the dialog is.
- **`arrange.moveOffPageBreaks`**: `shape.move_off_page_breaks` for the shapes selected, or for the page.
- **`arrange.rotate_diagram`**: Home, Arrange, Position. No end is glued again: every end stays on the connection point or
  the whole shape it is glued to. A connector whose two shapes turned about each other is routed again from where its ends
  went. A set that would cover a shape that stays is pushed clear of it. The selection is kept, and each call is one undo
  step.
- **`view.pageBreaks`**: the window state's `pageBreaks` is the box. `ui.inspect`'s canvas report says how many lines were
  drawn (`pageBreaks`: across the page and down it).

### Insert

- **`window.insertPicture`**: Insert, Illustrations, Pictures. **A request without `path` is refused in words** (``a
  program's call opens no file dialog: give a `path` ``): a program opens no dialog. The person's Pictures button, and a
  `ui.click` on it, show the desktop's file chooser on a thread of its own. The window state's `pictureDialog` is true while
  the chooser is up. **It is refused in words while another file dialog is open**: one is open at a time (`fileDialog`).
- **`window.dropFiles`**: does what a drop of those files does, in their order. Each drawing or picture is
  one undo step.
- **`window.callout`**: Insert, Diagram Parts, Callout. Its elements are the Callout control `ribbon.Insert.CalloutGallery`,
  its tiles `menu.callout.<style id>` (fourteen, in rows of four), and, while one callout is the one shape selected, its
  yellow handle `callout.tip`. A drag of the handle onto a shape sends `callout.attach`, and onto bare page
  `callout.detach` with the place.
- **`window.swimlaneDo`**: the Cross-Functional Flowchart tab, which shows while the page on view has swimlanes, and the
  Swimlane rows of a lane's right-click menu.
  - `insert` puts the lane at the end with none selected; `after` is the default. `rotate_label` acts on the lanes selected,
    or the first structure's.
  - Each op sends the engine's `swimlane.insert`, `swimlane.insert_phase`, `swimlane.orientation`, `swimlane.direction`,
    `swimlane.rotate_label`, `swimlane.move` or `swimlane.style`.
  - It is refused in words on a page with no swimlanes. A lane dragged by its header is reordered by the engine when it is
    let go (`shape.move`).
- **`window.hyperlinks`**: Insert, Links, Link (Cmd+K), and the shape's right-click menu, Hyperlink, with one shape or more
  selected.
  - With several shapes selected, the window state's `hyperlinks` gives `ids` and `adding`. A shape passed over on a locked
    layer is counted in the notice.
  - The elements are `links.heading`, `links.row.<n>`, `links.new`, `links.delete`, `links.default`, `links.address`, and
    `links.address.browse`, whose menu is `links.address.browse.internet` (greyed) and `links.address.browse.local`. Then
    come `links.relative_path` (greyed), `links.sub_address`, `links.sub_address.browse`, `links.description`, `links.ok`
    and `links.cancel`.
  - Each row of `hyperlinks.rows` gives its `extra_info`.
  - `links.sub_address.browse` opens the Hyperlink dialog over this one. While it is open, `hyperlinks.target` is `{page,
    pages, shape, zoom, zooms: [{label, enabled}]}`, the page and zoom chosen by their labels, else null. Its elements are
    `link_target.page` with `link_target.page.item.<n>`, `link_target.shape`, `link_target.zoom` with
    `link_target.zoom.item.<n>`, `link_target.ok` and `link_target.cancel`. Its OK writes the draft's Sub-address and zoom,
    and sends nothing.
  - `links.address.browse.local` shows the desktop's file picker titled Link to File, on a thread of its own, and writes
    the path chosen into the Address. `fileDialog` is `linkFile` while it is up. In the browser version it is greyed.
- **`window.followLink`**: answers what `hyperlink.follow` says (`{page, id, link, kind, new_window, extra_info, ...}`), not
  the window state.
  - A link of this drawing shows its shape in the middle of the view. Its zoom is the one its `extra_info` gives when it is
    `zoom=<n>`, with `n` from 10 to 400.
  - A shape's name that the page does not hold shows the page, and `note` and the status bar say so.
  - A web, FTP or mail address follows [the protocol's rules](../control-protocol.md#opening-web-and-mail-addresses).

### Views and windows

- **`window.presentation`**: Presentation Mode, whose rules are under [Presentation Mode](#presentation-mode).
  - The window state's `presentation` is `null` while it is off, else `{page, name, number, count, backgrounds, pageRect,
    pointsPerInch, picture, fullScreenAsked, pageDialog}`. Its `backgrounds` says whether the pages it moves through are the
    background pages. Its `pageDialog` is `null` while the Page dialog is closed, else `{pages, selected}`: the page ids in the
    list's order and the one selected.
  - The elements are `presentation`, the page and its surround. While the right-click menu is open they are
    `presentation.menu.previous`, `.next`, `.goto`, `.goto.foreground` and `.goto.background` (the labels),
    `.goto.divider`, `.goto.page.<id>`, `.goto.dialog` (Page) and `.close`. While the Page dialog is open they are
    `pageDialog.page.<id>`, `pageDialog.list`, `pageDialog.ok`, `pageDialog.cancel` and `pageDialog.help`. No
    command opens the Page dialog.
  - A program's command that changes the drawing during the mode runs as it would outside it. A `page.select` moves the
    mode to that page, of either kind. A drawing that replaces the one shown ends the mode.
  - It is refused with no drawing, from the File view, and with a dialog open.
- **`window.newView`**: View, Window, `New Window`. It opens another view of the drawing on the page on view, with the zoom and
  middle every page has in the view in front and nothing selected, and brings it to the front. It is refused with 8 views
  open ("8 windows of this drawing are open, and that is the most: close one first."). No undo step. The window state's
  `views` lists the views.
- **`window.showView`**: View, Window, Switch Windows. The text box that is open is sent first, as one step. A view that is
  not there is refused ("No window 5 is open: the window's state lists them under views.").
- **`window.nextView`, `window.previousView`**: Ctrl+F6 and Ctrl+Tab (Command+F6 on a Mac), with Shift the other way. They
  show the view after or before the one in front in the order they were opened, going round. They are refused with one
  view.
- **`window.closeView`**: nothing is asked. The drawing's only view cannot be closed ("This is the drawing's only window,
  and it stays open.").

### Text

- **`window.screenTip`**: Insert, Text, ScreenTip. It is greyed, and refused in words, with none or several shapes
  selected. The window state's `screenTip` is `{page, id, text, truncated, error}` or null. The elements are
  `screentip.text`, `screentip.ok` and `screentip.cancel`. An unchanged text sends nothing, and Escape and Cancel change
  nothing. The dialog turns a carriage return in the text into a line feed. The tip a shape shows when the pointer rests on
  it is drawn by the window's one tip widget, and is not an element. `shape.screen_tip` and `shape.set_screen_tip` read and
  write the tip with no dialog.
- **`window.field`**: Insert, Text, Field. The elements are `field.category.<id>`, `field.field.<id>`, `field.formula`,
  `field.format`, `field.ok` and `field.cancel`.
  - More Fields of a data graphic item (`window.dataGraphicItem`) opens the same dialog over that one. It has the categories
    `shape_data`, `date_time`, `document`, `page`, `geometry`, `user_cell` and `custom` (no `object`), none chosen at first.
    `field.formula` is always drawn, and live for `custom` alone. There is no `field.format` or sample.
  - That dialog's OK sends nothing. The item's Data field takes a Shape Data label in braces, the formula of another
    category's field, or the formula as typed. Cancel and Escape change nothing.
  - The window state's `field` is `{for, id, page, at, category, names, field, formula, format, sample, sampleError,
    error}` or null. Its `for` is `text` or `dataGraphicItem`, and `names` the field names listed. Its `id` is the shape, or null
    where More Fields was opened with no shape selected. The category `shape_data` then has no field, `names` is empty, and OK is greyed
    until another category is chosen.
- **`window.symbols`, `window.symbol`**: Insert, Text, Symbol. The Symbol dialog's elements are `symbol.set.<name>`,
  `symbol.char.<hex code>`, `symbol.insert` and `symbol.close`. `window.symbol` sends one `text.insert` or `shape.set_text`.

### About, licences and feedback

- **`app.about`**: About DiaCraft, in the File view. The octopus cover shows as a popup over the whole window.
  - The build line is `0.2.0` for a build of its tag, and `0.2.0-dev+<commit>` before the tag exists. Each licence name is a
    link to its page.
  - It goes on a click outside the links, on the panel, or on Escape, and uses each up: nothing under the popup takes the
    press or the key, so the drawing, the ribbon and the shortcuts do not see it. Closing what is not open is not an error.
  - At its start the desktop app, unless `DIACRAFT_NO_SPLASH` is set, and the web page show the same panel for four seconds
    of the window's clock, held while the pointer is over it.
  - In `ui.elements`: `splash.panel`, `splash.zone` (where the text goes), `splash.version`, `splash.git`,
    `splash.copyright`, `splash.licence`, `splash.link.mit`, `splash.link.apache` and `splash.link.licenses`.
  - About alone has `splash.trademark`: the trademark line; the notes on OpenDocument Format, LibreOffice and OpenOffice, on
    ArchiMate, UML and BPMN; that draw.io is a registered trademark of draw.io Ltd; and whose mark Excalidraw is.
  - A press on a licence link asks the window to open its page in another tab, and leaves the popup up. The link under them,
    Third-party licences, runs `app.licenses`, and the popup gives way to the window.
- **`app.ownWindow`, `window.fullScreen`, `app.closeWindow`**: the browser version's own commands: a window of its own,
  full screen with the keyboard locked, and Ctrl+W. They are in the registry of every build. `engine.commands` lists them
  here with `enabled: false` and the reason (`only the browser version ...`), so `engine.execute` refuses them. The desktop
  window has its own full screen and close button, and the browser version has no control channel.
- **`app.licenses`**: the Third-party licences window, File view, About. It is a modal card.
  - In the web build the file is `THIRD-PARTY-LICENSES-WEB.txt`, the crates of the web build. The desktop window carries
    its file built in. The web window fetches its file when the card first opens: until it has come the card says it is
    loading, and if it could not be had the card says why and works without it.
  - The rows are the file's lines broken at 100 columns.
  - One that is open stays as it is, and a start or About panel that is up is closed. Escape is used up. Closing what is not
    open is not an error.
  - In `ui.elements`: `licenses.title`, `licenses.list` (or, while the text is on its way or could not be had,
    `licenses.notice`) and `licenses.close`. The window state's `licenses` says `rows`, `offset` and `text` (`"ready"`,
    `"waiting"` or `"failed"`, and then `error`).
- **`app.feedback`**: Help, Feedback, and the File view's Feedback ([Help](#help)). A program's call answers `opened: false`
  and a `note`. A click the channel sends on the button says why in the status bar.

### Pages and tools

- **`page.select`**: `page.duplicate`, an engine command run through the window, shows the copy it makes, as a tab chosen
  does.
- **`tool.pointer`, `tool.connector`, `tool.text`, `tool.text_block`**: the tool the primary button works with. The Text
  tool is used up by the box it opens: the window state's `tool` is `pointer` again while the box is typed in. The Text
  Block tool stays on until Esc or the Pointer Tool.
- **`tool.vertical_text`**: Insert, Text, Text Box, Vertical Text Box: the Text tool for a box whose words run down it
  (`text.box` with `vertical`), with no key.
  - A click makes a box 0.3194 by 2.1111 inches, with its centre 0.1333 inch left of and above the click. A drag makes one
    of the size dragged.
  - Running the command does not move the Insert tab's Text Box button, which follows the row chosen in its own menu.
  - It is used up by the box it opens, as the Text tool is. A click on a shape types into that shape and leaves the way its
    text runs. The window state's `tool` is `vertical_text` while it is on.
- **`tool.rectangle`, `tool.ellipse`, `tool.line`, `tool.freeform`, `tool.arc`, `tool.pencil`**: the drawing tools of
  Home, Tools, Drawing Tools. Each is a mode that stays on until the Pointer Tool or Esc.
  - A drag with one is one `shape.draw` on release: a stroke of points through the pointer's frames. Esc in the middle drops
    it and sends nothing.
  - The Drawing Tools split button's own part shows and runs the tool used last, Home's and Developer's alike (the window
    state's `drawingTool`).
  - With every tool but Rectangle and Ellipse, a press or a release on a connection point glues that end of a line. The
    release sends the point as `shape.draw`'s `begin` or `end`.
  - The window state's `drawing` is null but while a drag with one is on: `{tool, points, continuing, vertex, closing,
    glued}`. Its `continuing` is the id of the shape whose path it goes on from. Its `vertex` is `start` or `end` for the vertex it
    goes on from, null when it goes on from none. Its `closing` says whether the release would close the path. Its `glued` is the
    `{begin, end}` a release would glue, each `{id, point}` or null.
- **`tool.area_select`, `tool.lasso_select`**: Home, Editing, Select, Area Select and Lasso Select; the Draw tab has Lasso
  Select too. Each is a mode for the next drag. It is used up by one drag (the Pointer Tool is back), put down by Esc, and
  left on by a click that is no drag. A drag with Area Select is a net, even from a press on a shape; a drag with Lasso
  Select is a loop. Each ends in one `select.by_region`, and sends nothing that changes the drawing. The window state's
  `tool` is `area_select` or `lasso_select` while one is on.
- **`window.selectByType`**: the elements are `select_type.type.<word>`, `select_type.role.<word>`,
  `select_type.layer.<ix>`, `select_type.ok` and `select_type.cancel`. The window state's `selectByType` is what is
  ticked, `null` when it is closed. Of many layers, only the rows in view and next to it have elements.
- **`edit.selectByType`**: the answer is the window state, and `selection` is the selection it made. The engine's words
  refuse a call that gives none of the three lists.
- **`window.behavior`**: Developer, Shape Design, Behavior.
  - The elements are `behavior.tab.behavior` and `behavior.tab.double_click` (greyed), `behavior.line` and `behavior.shape`
    (greyed), `behavior.box.<key>` for the boxes that tick, `behavior.choice.<key>.<word>` for the three lists, and
    `behavior.ok` and `behavior.cancel`.
  - The window state's `behavior` is `{ids, page, tab, boxes, choices, live, error}`, and `null` when it is closed. A box is
    `true`, `false` or `"mixed"`; a list holds its word, or `null` when the shapes differ. `live` says which boxes fit some
    shape.
  - OK sends one `shape.set_behavior`, or one `command.batch` named Shape behavior when the boxes fit different shapes.
- **`window.protection`**: Developer, Shape Design, Protection. The elements are `protection.box.<word>` for its 19 boxes,
  the words of `shape.protect`'s locks, then `protection.all`, `protection.none`, `protection.ok` and `protection.cancel`.
  The window state's `protection` is `{ids, page, locks, error}`, each lock `true`, `false` or `"mixed"`, and `null` when
  it is closed.
- **`window.selectPartially`**: File, Options, Advanced. The window state's `selectPartially` is its value.
- **`draw.closeShape`**: Draw, Create, Close Shape. It sends `shape.close` of every shape selected, on the page shown, as one
  `command.batch` and one undo step. It is greyed out with nothing selected. A shape whose path is closed already, or is no
  open path, refuses it in the engine's words.
- **`window.freeformSmoothing`**: File, Options, Advanced has no page for it. Giving both `smoothing` and `percent` is
  refused in words. Without either, the command only reads: the window state's `freeformSmoothing` is the value on the 0 to
  10 scale.
- **`format.rotateText`**: several shapes are one `command.batch`, one undo step.

### Page setup

- **`window.insertPage`**: Shift+F11. It adds a foreground page at the end of the drawing, like the page on view in its setup
  (`page.add {like}`), and shows it (`page.select`). The selection plays no part, and the page's own `page.add` is the one
  undo step, `New Page`. With a background page on view, the added page is not a background and has no background page. It
  is greyed out with no drawing open.
- **`window.pageSetup`**: Shift+F5, and the Design tab's Page Setup launcher.
  - The Alt Text tab's boxes are `pagesetup.alttext.title` and `pagesetup.alttext.description`.
  - The dialog works on a draft, and sends its commands only when its OK (`pagesetup.ok`) is pressed.
  - A foreground draft from `new` offers the background page of the page it copies. The box `pagesetup.new_window` and
    `pagesetup.units` are greyed.
- **`window.copyPagePicture`**: a row of the page tab's menu, after Duplicate. The pictures go in the formats
  of the window's system. It needs a drawing and a window with a system clipboard. The status bar says `Copied page <name>
  as a picture`.
- **`window.reorderPages`**: it needs two pages that are not backgrounds, as the dialog puts those in order.

### Help and search

- **`window.help`**: Help, Help, and F1. The rules and the answer are under [Help](#help).
  - The elements are `help.back`, `help.forward`, `help.home`, `help.search`, `help.open_site` (a published topic),
    `help.title`, `help.version`, `help.repository` and `help.report` (the top of the home), and `help.heading.<anchor>`.
    Then come `help.link.<n>`, `help.topic.<id>` (the home's list), `help.result.<n>`, `help.result.home`, `help.copy.<n>`,
    `help.caption`, `help.note`, `help.cutshort`, `help.notfound`, `help.cannot`, `help.noresult`, `help.loading`,
    `help.failed` and `help.retry`. While a link has outlined a control, `help.outline` is there too.
- **`window.contextHelp`**: answers as `window.help` does, with `context`, the place taken. It opens no dialog, closes none
  and changes nothing in the drawing. A dialog on view draws its help button as `dialog.help.<id>`.
- **`window.masterHelp`**: the Help of a master's menu in the Shapes window (`shapes.tileMenu.help`). The answer holds
  `help.masterFile` and `masterHelp` for a master that names a help file of its own, which DiaCraft does not open.
- **`window.search`**: the title bar's Search box: Alt+Q, and Option+Command+F on a Mac.
  - A recent drawing's row opens it in the next frame. It opens nothing while a master window of the drawing is open: the
    window's notice gives the engine's words.
  - The rules and the answer are under [The title bar's search](#the-title-bars-search). The window state has `search`:
    `{open, query, focused, reached, side, compact}`.
  - The elements are `titlebar.search`, `titlebar.magnifier`, `search.list`, `search.row.<n>` and
    `search.side.<level>.<n>`.

### Panes

- **`window.pane`**: a pane opens in a space of its own at the bottom of the stack.
  - **Refresh Conflicts**: its rows are `pane.refresh_conflicts.row.<set>.<page>.<shape>` and
    `pane.refresh_conflicts.page.<page>`. Its buttons are `pane.refresh_conflicts.delete`, `.delete_all`, `.keep`,
    `.keep_all`, `.autolink`, `.match` and `.ignore`. `.delete_all` and `.keep_all` act on the listed rows only.
  - **Data Graphic Fields**: its check boxes are `pane.data_graphic_fields.tick.<field>`, and its names
    `pane.data_graphic_fields.field.<field>`.
  - **Issues**: its rows are `issues.row.<issue>`, its fix button `issues.fix`, its check button `issues.check`, its status
    line `issues.status`, and its right-click menu's rows `issues.menu.<choice>`.
  - **Shape Data**: its fields are `pane.data.<row>`, a drop-down's items `pane.data.<row>.item.<n>`, and on a variable list
    `pane.data.<row>.new`. Its button is `pane.shape_data.define`. The right-click menu's rows are
    `pane.shape_data.menu.define` and `pane.shape_data.menu.sets`, which opens the Shape Data Sets pane.
  - **Shape Data Sets**: `pane.sets.row.<n>` is a set's name, which a click chooses, and `pane.sets.tick.<n>` its check box.
    The others are `pane.sets.add`, `pane.sets.delete`, `pane.sets.rename`, `pane.sets.define`, `pane.sets.rename_box`
    (while a name is typed), `pane.sets.to_drawing`, `pane.sets.to_stencil` (always greyed), `pane.sets.remove_existing`,
    `pane.sets.apply` and `pane.sets.error`.

### The External Data window

The rules of the window are on [the data page](data.md). A program changes columns with `data.columns` and renames with
`data.set`, which open nothing.

- **`window.externalData`**: Data, Show/Hide. With `dock` alone the window moves and stays open or closed. No undo step.
  - The window state's `externalData` is `{shown, dock, tabs, activeSet, sort, selectedRows, focusRow, columnSettings,
    menu, rename, sourceProperties, drag}`. Its `sort` is `{column, ascending}` or null. Its `columnSettings` is null unless that
    dialog is open (see `window.columnSettings`). Its `menu`, `rename` and `sourceProperties` are null unless the row menu, the
    Rename box or Source Properties is open. Its `drag` is null unless rows are being dragged out of the grid, else `{set, rows,
    cancelled, over, shape}`, with `over` `none`, `page` or `shape`.
  - Its elements are `externaldata`, `externaldata.title`, `externaldata.menu` (its rows `externaldata.menu.bottom`,
    `.right` and `.close`), `externaldata.tab.<set id>`, `externaldata.heading.<column>`, `externaldata.line.<row id>` and
    `externaldata.link.<row id>`. It also has `externaldata.close` (Close, on the strip of the window below the drawing) and
    `externaldata.empty.quick_link` (the only button of a window with no data set).
- **`window.externalDataArrange`**: Arrange by. The same column again turns the order: ascending, then descending, then
  ascending once more. A left click on a column heading sends it for that column. It sends `data.view`, so it is no undo
  step. It is refused for a drawing with no data set.
- **`window.showLinkedRow`**: Data, Show Linked Row of a shape's right-click menu. For a shape linked to rows of several data
  sets, the menu's entry opens a list of them (`menu.CanvasShowLinkedRow.<set id>`), each sending its `set`. It is refused
  for a shape linked to no row, and to none of `set`.
- **`window.columnSettings`**: it is refused for a drawing with no data set. While it is open, the window state's
  `externalData.columnSettings` is `{set, columns: [{identity, name, visible, width, type}], chosen, renaming, error,
  typesAndUnits}`: the draft in the dialog's order, `width` being the text of its box. Its `typesAndUnits` is null or `{type,
  units, durationUnits, currency, calendar, language, hyperlink, live}`: what each box of Types and Units says, and which
  are live. Its elements are `columns.*` and `types.*`.
- **`window.externalDataSelect`**: Select All of the row menu. No undo step. A call with neither or both of `rows` and `all`
  is refused.
- **`window.showLinkedShapes`**: Linked Shapes of the row menu. No undo step.
- **`window.renameDataSet`**: Data Source, Rename of the row menu. The editor is no dialog. The name is refused over the tab.
  The window state's `externalData.rename` is `{set, name, error}` while it is open, and its elements are
  `externaldata.rename.name` and `.error`. It is refused for a data set with no tab.
- **`window.sourceProperties`**: Data Source, Properties of the row menu. The window state's `externalData.sourceProperties`
  is `{set, name, type, location, refreshed, totalRows, linkedRows, replace, error}` while it is open, and its elements are
  `externaldata.source.*`.

### Drawing Explorer

- **`window.explorerPick`**: no undo step. A member of a group is selected inside its group, also when the group is set to
  Group only.
- **`window.explorerRename`**: a pattern and a built-in style are refused, and so is a page, shape or layer that the drawing does
  not hold. A program renames with `page.rename`, `shape.rename`, `layer.set`, `style.rename` or `master.rename`, which open
  nothing.

### The ShapeSheet window

- **`window.shapesheet`**: the sheet area is below the drawing at first. The ShapeSheet Design tab shows. The answer's
  `sheet` is the sheets' window state ([below](#the-window-state)).
- **`window.sheetEdit`**: `commit` sends one `sheet.set_cell` with `force: true`.
  - **A text the engine refuses is an answer, not an error.** The answer's `sheet.last` is `{ok: false, error}`, with the
    command's words. `sheet.edit.fault` marks the byte range when the text does not parse, and the edit stays open.
    `sheet.last.answer` is what `sheet.set_cell` answered (`shown`, `recalculated`).
  - It is refused in words for `commit` and `cancel` together (`give commit or cancel, not both`), for `cancel` or `commit`
    with no edit open (`no edit is open`), and with no cell selected. `window.sheetSelect` is refused while an edit is open.
- **`window.sheetInsertRow`, `window.sheetDeleteRow`**: the Rows group. A refusal is an error with the engine's words, kept in
  `sheet.last` and the footer as well.
- **`window.sheetInsertSection`, `window.sheetDeleteSection`**: the Sections group. The card's `sheet.card` is `{kind:
  "insertSection", items, error}`: one item for each section some sheet takes, with its `state` (`offered`, `has` or
  `elsewhere`) and whether it is `ticked`. Delete deletes the section of the selected cell with `sheet.delete_section`.
- **`window.sheetEditFormula`**: the Edit Formula card (Ctrl+E). Its `sheet.card` is `{kind: "editFormula", cell, text,
  refusal}`.
- **`window.sheetAddRow`**: the Editing group's Shape Data, Link and Shape Action. The window state's `sheet.ops` says what
  each control can do, `{ok, reason}` for `insertRow`, `deleteRow`, `insertSection`, `deleteSection`, `editFormula`,
  `shapeData`, `link` and `shapeAction`.

### Comments, text and alt text

- **`window.newComment`**: Review, `New Comment`, or Add Comment of the shape's right-click menu.
- **`window.editText`**: Edit Text of the right-click menu of a shape, a lane and a connector. The menu's row names the shape
  right-clicked. The window state's `editingText` is true while the box is open. A connector's or a line's box opens on its
  text block, on the line. It is also refused for a shape the page on view does not have, and the menu's row
  is greyed for the same reasons it is refused.
- **`window.altText`**: the shape's right-click menu row **Edit Alt Text...** (`menu.CanvasAltText`) sends it. With nothing
  selected and no `id` it is refused (`nothing is selected`). It changes nothing in the drawing: the boxes send
  `shape.alt_text` and `page.alt_text`.
- **`window.showFinding`**: the Accessibility pane opens with the finding marked and its details and fix in view. A finding
  the check has not found is refused (`no finding of the rule ...`).
- **`window.stepComment`**: from the comment that is open.

### Data graphics

The data graphics' rules are on [the data page](data.md).

- **`window.dataField`**: Position and Configure act on the field it highlights.
- **`window.dataGraphicConfigure`**: opens Edit Item for the item of the highlighted field. It is refused while no shape shows
  the field.
- **`window.renameDataGraphic`**, **`window.deleteDataGraphic`**: the gallery's tile menu. Cancel and Escape send nothing, a
  refusal is said in the dialog, and a name the drawing does not have is refused.
- **`window.newDataGraphic`**: Data, Advanced Data Linking, Advanced Data Graphics, `Create New Data Graphic`. OK and Apply
  wait for an item. With shapes selected they first ask "Apply this data graphic to the selected shapes?": the card
  `card_apply_new_graphic`, its buttons `apply_new.yes` and `apply_new.no`, Escape going back to the dialog, and `asking`
  true in the window state. Then they send one `command.batch` named `New Data Graphic` of `data_graphic.define` and, for
  Yes, `data_graphic.apply {graphic}`.
- **`window.editDataGraphic`**: also Data, Edit Data Graphic of a shape's right-click menu. Its title is **Edit Data Graphic:**
  and the data graphic's name. With no shape selected that has a data graphic it is refused (`select a shape that has a data graphic`).
  - OK and Apply send one `data_graphic.edit {name, items, default_position, show_border, hides_text}`, with `scope:
    "selected"`, `ids` and `page` when Only selected shapes is chosen. OK closes the dialog. Apply keeps it open as the Edit
    Data Graphic of what it made.
  - `New Item` and Edit Item open Edit Item over it (`dataGraphicItem` in the window state has `draft: true`). Its OK gives the
    item to the dialog's list and sends nothing.
  - The elements are `dgedit.new_item`, `dgedit.edit_item`, `dgedit.delete`, `dgedit.up` and `dgedit.down`, per row
    `dgedit.row.<n>` and `dgedit.row.<n>.field` (with `.<k>` entries), `dgedit.horizontal` and `dgedit.vertical` (with
    `.<word>` entries), `dgedit.border`, `dgedit.hide_text`, `dgedit.scope.all` and `dgedit.scope.selected`,
    `dgedit.apply`, `dgedit.ok`, `dgedit.cancel`, and `dgedit.why` or `dgedit.error`.
  - The window state's `dataGraphicEdit` is `{title, name, items, selectedRow, defaultPosition, showBorder, hidesText, scope,
    scopeEnabled, changed, asking, shapes, why, error}` or null. Its `name` is null while the `New Data Graphic` dialog has made none.

### Diagram validation

- **`window.checkDiagram`**: Process, Check Diagram runs `process.check_diagram`. A check that found an issue opens the
  Issues pane. One that found none shows the box "No issues were found." with OK and opens no pane. The window state has
  `issues` while the pane is drawn.
- **`window.showIssue`**: an issue the drawing does not list is refused (`no issue has id ...`).
- **`window.ignoreIssue`**: it sends `process.ignore_issue`, `process.stop_ignoring_issue`, `process.ignore_rule` or
  `process.stop_ignoring_rule`.

### Text and shape formatting

These commands format the shapes selected on the page on view. Their rules are on [the format page](format.md) and [the
text page](text.md). A program reaches the `shape.*` and `text.*` commands with `ids`.

- **`window.textDialog`**: the Text dialog (F11, the launchers of the Font and Paragraph groups). OK is `textdialog.ok`. It
  sends nothing when nothing changed. The boxes start from `shape.formatting` and `text.settings`.
- **`edit.select`**: an id the page does not have is ignored.
- **`format.shape`**: it sends `shape.format`, and with nothing selected `document.next_format`.
- **`format.gradient`**: it sends `shape.gradient`. An edit of one stop sends the whole list.
- **`format.shadow`**: it sends `shape.shadow`. `size` and `blur` are held to their ranges.
- **`format.reflection`**, **`format.glow`**, **`format.softEdges`**, **`format.bevel`**, **`format.rotation3d`**: they send
  `shape.reflection`, `shape.glow`, `shape.soft_edges`, `shape.bevel` and `shape.rotation_3d`.
  - `preset: none` takes a reflection, glow, soft edges or 3-D rotation away. A bevel has no `preset`: `top` and `bottom` both
    `none` take it away. These are the "No ..." items of the Home tab's Effects sub-menus.
  - The sections of the Format Shape pane send each of the five. One call is one undo step. It is refused while nothing is
    selected.
  - A shape locked against formatting is passed over and named in the answer's `locked` and `says`, which the status bar
    shows. A call of only such shapes is refused.
- **`format.backgroundColor`**: Design, Backgrounds, Background Color.
  - It is refused in the engine's words while the page on view shows no background design of DiaCraft's, or one with no
    ground. The Backgrounds menu's row `menu.BackgroundColor` is greyed then, and its arrow opens nothing.
  - Otherwise the arrow opens the palette beside it: `palette.background_color.default`,
    `palette.background_color.theme:<colour>[:<shade>]`, `palette.background_color.standard.#rrggbb`,
    `palette.background_color.recent.#rrggbb` and `palette.background_color.more`, with no `none` row. The theme swatches are
    the design page's.
- **`format.paper`**: Add Paper and Remove Paper. A page that is already as asked is left alone, so another background
  design stays when `on` is false.
- **`format.quickStyle`**: it sends `shape.quick_style`. It is refused in words while the page has no theme.
- **`format.allowThemes`**: it is refused in words with nothing selected.
- **`format.removeTheme`**: it sends `shape.remove_theme`. The theme is taken off each shape until a
  theme or variant is chosen for the page again, in one undo step "Remove Theme".
  - It is refused in words with nothing selected, and where no shape selected shows a theme it can lose: a page with no theme,
    a shape it was used on, or a shape whose Allow Themes is cleared.
  - The Quick Styles menu's row `menu.RemoveTheme` sends it and is greyed then.
- **`format.options`**: the Format Shape pane. It is refused while nothing is selected, and a `section` of the other tab is
  refused. The section opens, the others stay as they were, and the pane scrolls as far as it must to show it.
  - The Fill & Line tab's headings are `pane.format.fill.heading` and `pane.format.line.heading`. A press on one folds or
    opens its section. Both start open, and the folds last while the program runs.
  - The heading of an Effects section is `pane.format.effects.<n>`, its place among the six: 0 Shadow, 1 Reflection, 2 Glow,
    3 Soft Edges, 4 3-D Format, 5 3-D Rotation. A press opens or closes the section, and `pane.format.effects.<n>.body` is
    drawn only while it is open. Whether it is open lasts until the window closes.
  - The controls of Reflection, Glow and Soft Edges are `pane.format.reflection.*`, `pane.format.glow.*` and
    `pane.format.soft_edges.*`: `presets` (and its row `presets.0`), `colour` (glow), and the number boxes `transparency`,
    `size`, `blur` and `distance`, each with `.down`, `.slider` and `.up`. The glow colour's palette is
    `palette.glow_colour.*`.
  - The 3-D Format controls are the galleries `pane.format.bevel.top.presets`, `.bottom.presets`, `.material` and
    `.lighting`. A tile is the gallery's name and the word the command takes, as `.material.metal`. The number boxes are
    `.top.width`, `.top.height`, `.bottom.width`, `.bottom.height`, `.depth.size`, `.contour.size` and `.angle`, each with
    `.down` and `.up`. The swatches are `.depth.colour` and `.contour.colour`, with the palettes `palette.depth_colour.*` and
    `palette.contour_colour.*`, and `.reset` sets them back.
  - The 3-D Rotation controls are `pane.format.rotation.presets` (and `presets.0`), `.x` (with `.left` and `.right`), `.y`
    (`.up`, `.down`), `.z` (`.counterclockwise`, `.clockwise`), `.perspective` (`.narrow`, `.widen`), `.keep_text_flat`,
    `.ground` (`.down`, `.up`) and `.reset`.
  - The Alt Text tab is `pane.format.tab.alt_text`. Its boxes are `pane.alttext.title` and `pane.alttext.description`, and its
    buttons `pane.alttext.clear`, `pane.alttext.title.inherit` and `.description.inherit`. The last two are Use master's
    title and description, drawn only when they act.
- **`format.painter`**: the window state's `formatPainter` is `{keep, from}` while it is on, else null.
- **`format.text`**: it sends `text.format`. For the characters selected in the open text box, the box stays open.
- **`format.toggle`**, **`format.size`**: with nothing selected, the step of `format.size` is named Increase Font Size or
  Decrease Font Size.
- **`arrange.rotate`**, **`arrange.flip`**, **`arrange.order`**, **`arrange.align`**: they send `shape.rotate`,
  `shape.flip`, `shape.order` and `shape.align`.
- **`arrange.reverseEnds`**: Ctrl+Alt+R, and a row of a connector's right-click menu, of Rotate Shapes and of the Connector
  button's menu. It sends `connector.reverse_ends` in one undo step. The status bar says what the engine left alone, such as
  a protected end or a path it cannot reverse. It is refused in words with nothing selected and with no connector or line
  among the shapes selected.

### Clipboard

The clipboard's rules are on [the clipboard page](clipboard.md). Among them are [a text box that is open](clipboard.md),
[what the control channel reads and writes](clipboard.md), [where pasted shapes land](clipboard.md),
[Paste Special](clipboard.md) and [Paste as Hyperlink](clipboard.md). The shape commands are refused while a text box is open.

- **`clipboard.copy`**, **`clipboard.cut`**: with characters selected in an open text box, they copy or cut those characters
  and leave the box open, in the window's next frame. With a caret the call ends the edit first. Otherwise they send
  `edit.copy` and `edit.cut` of the shapes selected, or with nothing selected copy the page shown.
  - A cut is one undo step and leaves nothing selected. It takes the shapes off at once, and its paste is of the session's
    own copy, which `file.new` and `file.open` empty.
  - A person's copy of shapes puts the shapes and their pictures on the system clipboard, and no plain text.
    A copy over the control channel puts no shapes there: it puts the text the shapes show,
    and the session keeps the copy to paste. On a Wayland display without data-control, a request with no
    input serial does not set the system selection, so another program's text stays.
  - **For testers:** a copy or cut through the channel, by a request or by a click or key the channel hands the window,
    puts only the labels' text on the system clipboard. A check of what a person's Copy offers needs a real key press or
    click.
- **`clipboard.copyDrawio`**: it sends `edit.copy_drawio` of the shapes selected, or of the page shown when nothing is
  selected. Its `text` goes to the system clipboard as text alone, as draw.io's own Copy puts a diagram.
  The notice says what was written only in part. The session's copy and the drawing are not changed. It is refused with
  nothing to copy.
- **`clipboard.copyExcalidraw`**: it sends `edit.copy_excalidraw` of the shapes selected, and its
  `text` goes to the system clipboard as text alone. The notice holds the sentences of what the copy could not keep. It is
  refused with nothing selected.
- **`clipboard.copyPageExcalidraw`**: the same of the page shown, whatever is selected (`edit.copy_page_excalidraw`). It is
  refused when the page shows no shape, its own or a background page's.
- **`clipboard.paste`**: it sends `edit.paste`, and the shapes pasted are selected. A person's paste sends the selection as
  `selected`. A paste at a click on empty paper is a person's alone; a request does not take it.
  - A person's paste in a window with a system clipboard also pastes what another program copied (`edit.paste_external`).
    Over the control channel it pastes the session's copy and reads nothing of the system clipboard. It is refused while
    that copy is empty.
- **`window.pasteSpecial`**: also the right-click menu of an empty part of the page and of a picture, and Shift+Command+V on
  a Mac. **Over the control channel it is refused**, as it reads the system clipboard, and it never opens the dialog.
  - The dialog lists the formats the system clipboard holds that DiaCraft reads, `paste_special.as.<format>` each, the
    first selected. Its other elements are `paste_special.paste`, the greyed `paste_special.link` and `paste_special.icon`,
    `paste_special.result`, `paste_special.said` (why nothing was pasted), `paste_special.nothing` (an empty list),
    `paste_special.ok` and `paste_special.cancel`. Escape is Cancel.
  - The window state's `pasteSpecial` is the dialog, `{phase, formats, names, selected, result, said}`, null when closed.
- **`window.pasteAsHyperlink`**: Home, Paste, Paste as Hyperlink (`menu.PasteAsHyperlink`). It opens no dialog. What it
  cannot paste is said in the status bar.
  - It sends `edit.paste_hyperlink {address, description?, page?, x?, y?}`. Shapes copied from a saved drawing give the
    drawing's path.
  - It is refused with no drawing, with a text box open, with no system clipboard whose formats can be listed (the web app),
    and **over the control channel**. A program calls `edit.paste_hyperlink` with the address.
  - While the Paste menu is open, the item is greyed until the clipboard's formats are listed, and when they hold neither
    DiaCraft shapes nor text.
- **`clipboard.duplicate`**: it sends `shape.duplicate`. The clipboard is untouched and the copies are selected. With a
  shape's text box open it ends the edit first, and what was typed is a step of its own. An `edit.undo` of the duplicate
  opens that text box again.

### Moving stencils and floating windows

- **`shapes.moveStencil`**: Quick Shapes stays first, and the window gathers the groups in this order.
- **`shapes.insertSelected`**: Ctrl+Enter. The masters go to the middle of the view, a grid step apart, in one undo step. It
  is refused with none selected.
- **`shapes.copy`**: a master menu's Copy, and Ctrl+C in the gallery. It sends `stencil.copy` for the page shown.
  The session's clipboard then holds what a drop of each would make, for `clipboard.paste`, and the
  drawing is not changed. A person's copy goes to the system clipboard too; one over the control channel does not. Without
  `master` it is refused when none is selected or more than 256 are.
- **`window.paneFloat`**: the rules are under [Floating windows](#floating-windows).
  - The elements of a floating pane are those of a docked one, with its menu's rows `pane.menu.float` and `pane.menu.dock`.
- **`window.shapesTips`**: one of the person's settings.

### Language and proofing

- **`window.language`**: the Language window. Its title is Language of the drawing when it opens on the drawing. It is
  refused when the shapes selected are on another page or there is no drawing.
  - Its elements are `language.filter` (the box that narrows the list), `language.list`, a row `language.item.<tag>` for
    each language shown, `language.noProofing` (Do not check spelling, not for the drawing), `language.ok` and
    `language.cancel`. The list shows the person's editing languages first, a line, then every language by name.
  - The `format.text` of OK is labelled Set Language. Nothing changed sends nothing, and Escape is Cancel.
  - The window state's `languageDialog` is `drawing`, `text`, `shapes` or null.
- **`window.spelling`**: F7. What is typed in an open text is sent first. The check starts at the first shape selected,
  else the first shape of the page on view.
  - While it stops at a word, the shape's text is open for reading only with the word selected, and the card stands on the
    side away from it.
  - Its elements are `spelling.context`, `changeTo`, `suggestion.<n>`, `ignore`, `ignoreAll`, `add`, `change`, `changeAll`,
    `delete`, `deleteAll`, `addTo` (with more than one dictionary), `options` and `cancel`. At the end they are
    `spelling.complete`, `unchecked.<n>` and `ok`.
- **`window.spellingAct`**: each button sends one command: `spelling.change`, `change_all`, `delete`, `delete_all`,
  `ignore`, `ignore_all` or `dictionary.add_word`.
- **`window.proofingOptions`**: OK sends one `proofing.options` with the boxes that changed.
- **`window.displayLanguage`**: `auto` shows English when the system prefers no offered language. The offered languages are
  `en`, `da`, `de`, `es`, `fr`, `it` and `sv`. The setting is `[interface] language`. The window state has
  `displayLanguage` and `displayLanguageNow`, the code in effect.
- **`window.regionalFormat`**: the setting is `[interface] region`, and `regionalFormat` in the window state.
- **`window.screentipStyle`**: the setting is `[interface] screentip_style`, and `screentipStyle` in the window state.
- **`window.otherTips`**: the setting is `[interface] other_tips`, and `otherTips` in the window state.
- **`window.tipKeys`**: the setting is `[interface] tip_keys`, and `tipKeys` in the window state.
- **`window.collapseSearch`**: the setting is `[interface] collapse_search`, and `collapseSearch` in the window state.

### Recent drawings, recovery and the start

- **`window.recentNumber`**: the setting is `[interface] recent_count`. Anything else than 0 to 50 is refused
  in words.
- **`window.recoveryInterval`**: desktop only. The setting is `[interface] recovery_minutes`, and a window with no settings
  keeps it for its run. Anything else than 0 to 120 is refused in words. The window state's `recovery.interval` says it.
- **`window.recover`**: File, Recover Drawings, desktop only. The Recover drawings card lists the recovery copies that no
  running window owns, newest first. Each has its name, its file (or Never saved) and when it was written, told as the recent
  list tells a time.
  - With none it is refused in words (`no recovery copies are listed`). A copy that Open put on view leaves the list.
  - The card's elements are `recovery.open.<n>` and `recovery.discard.<n>`, one pair for each copy, `recovery.later` and its
    help button `dialog.help.recovery`. Open is greyed while the drawing on view has unsaved changes or the card waits for
    its worker. A program opens a copy only inside a [read root](../control-protocol.md#keeping-files-to-folders), and
    discards one only inside a write root, where roots are given.
  - The window state's `recovery` is `{interval, copies, card}`: the minutes, how many copies the list holds and whether the
    card is open.
- **`window.newScreenOnLaunch`**: whether the next start shows the File view on Home with the blank drawing behind it. The
  setting is `[interface] new_screen_on_launch`. It shows no File view and is no edit. The window state's
  `newScreenOnLaunch` says the setting.
- **`window.statusBar`**: Customize Status Bar, a right click on the status bar. The setting is `[interface.status_bar]`.
  `permissions` and `upload_status` have no part to show. A name that is no item is refused.
  - The bar's controls are `status.pan_zoom`, `status.switch_windows` (its menu's row is `status.switch_windows.window`),
    `status.presentation` and the zoom controls. The language text is `status.language`.

### Stencils, groups and shape operations

- **`shapes.openStencil`**, **`shapes.closeStencil`**: they send `stencil.open` and `stencil.close`. **A request without
  `path` is refused in words** (``a program's call opens no file dialog: give a `path` ``).
  - A person's click on More Shapes, Open Stencil, and a `ui.click` on it, show the desktop app's file dialog. It is refused
    where there is none, and while another file dialog is open (`fileDialog` in the window state).
  - A stencil opened by `engine.execute stencil.open` is listed and shown too.
- **`shapes.retryStencil`**: Try Again under a built-in stencil whose file the browser could not fetch. It is refused in
  words (`bad_params`) for a stencil that has not failed. A window that reads its stencil files itself never has a stencil
  that failed.
- **`arrange.changeShape`**: Home, Editing, Change Shape. It is greyed with nothing selected and while the document's
  `DocLockReplace` is on.
  - Each changed shape takes another id (`shape.change` answers `renumbered`), and the selection takes those
    ids in its order. The status bar names a shape that could not be changed.
  - While the menu is open, the gallery's tiles are `ribbon.Home.changeShape.<master>`.
- **`arrange.group`**, **`arrange.ungroup`**: `shape.group` of the shapes selected, and the group is selected. It groups one
  shape alone too, unless it is a group. One member of a group alone moves into a group of its own.
  `shape.ungroup` selects the members.
- **`arrange.add_to_group`**: `shape.add_to_group` into the group selected with the shapes, which stays selected. With
  several groups the first group selected takes the others too, a loose shape selected before it included. It is greyed
  unless a group is selected with at least one other shape of the same list.
- **`arrange.remove_from_group`**: the members are selected afterwards, and the status bar says what a lock kept. A group
  that loses its last member is deleted in the same step. It is greyed unless a member of a group is selected.
- **`arrange.convert_to_group`**: `shape.convert_to_group` of the SVG, EMF and WMF pictures among the shapes selected, or,
  with none, of the plain shapes. The groups made are selected. The status bar says what was left as it is, what was drawn
  differently, and a refusal. It is greyed with nothing selected and for a group alone.
  - When a person chooses it for a shape made from a master, the window asks first (`breakmaster.ok`,
    `breakmaster.cancel`).
- **`operations.offset`**, **`operations.fitCurve`**: they act on the shapes selected in the order the window keeps the
  selection in. The number is in the cells' own units, as the engine's are; the window's dialogs turn the page's measurement
  unit into them.
  - A refusal is the engine's words (`Offset needs a distance above 0 ...`, `Fit Curve's flags are 0 or a sum of 1 ...`).
    They are enabled as the Offset and Fit Curve rows of the Operations menus are. Each is one undo step, and nothing is
    selected after it.
- **`operations.offsetDialog`**, **`operations.fitCurveDialog`**: the Offset dialog has a Distance box in the page's unit.
  The Fit Curve dialog has a Tolerance box and the boxes Periodic splines, Circular arcs and Break at abrupt changes.
  - OK reads the length in the page's unit and carries it through the drawing scale. A refusal stays in the dialog in words.
  - The window state has `offsetDialog` (the text of the box, or null) and `fitCurveDialog` (`{tolerance, flags}`, or null).
    They are enabled as the operation is.
- **`operations.union`**, **`operations.combine`**, **`operations.fragment`**, **`operations.intersect`**,
  **`operations.subtract`**, **`operations.join`**, **`operations.trim`**: they send `shape.union` and the others of the
  shapes selected, in the order the window keeps the selection in. The first selected is the first shape, and a rubber band
  selects back to front.
  - They are enabled when the engine allows the operation for the selection. A refusal is the engine's words (`nothing is
    selected`, `Union needs two shapes at least ...`, `shape 1 cannot be deleted (LockDelete) ...`).
  - Each is one undo step, and nothing is selected after it. They are the Developer tab's Operations menu, which the Draw
    tab's Shape Operations group repeats.

## The window state

The answer of every window command is the window's state, and `ui.inspect` carries it under `ui`. It is the state as it is
when the answer is made ([What an answer describes](../control-protocol.md#what-an-answer-describes)). The keys a command
above describes are named with it. This part says what the others hold.

### The view and the page

- `tab`, `ribbonCollapsed`, `shapesCollapsed`, `stencil`, `page`, `theme`, `views`, `presentation` and `backstage` are what
  the window shows. The View tab's boxes are `grid`, `rulers`, `guides` and `connectionPoints`. The key `guide` is the id of
  the guide selected, or null, and `selectedGuides` lists the guides selected.
- `pageRect` is where the page is on the screen in points, `[left, top, width, height]`. `pointsPerInch` is the zoom as
  points to a paper inch. With them a client aims a drag at a place of the page.
- **`pageRect`, `pointsPerInch` and `zoomPercent` are worked out from the view as it is when the answer is made, not read from
  the last frame.** A `view.pan` or `view.zoom` is in its own answer and in any `ui.inspect` after it, with no frame between.
- `dirty` is whether the drawing has changes not saved.

### Tools, the selection and drags

- `tool` is `pointer`, `connector`, `text`, `vertical_text`, `text_block`, `area_select` or `lasso_select`, or a drawing tool:
  `rectangle`, `ellipse`, `line`, `freeform`, `arc` or `pencil`.
- `drawingTool` is the drawing tool the Drawing Tools split button's own part shows and runs: the one used last in the window,
  `rectangle` in a window that has used none.
- `selection` lists the shapes selected, and `editingText` is true while a text box is open.
- `textBlock` is null unless the Text Block tool is on and one shape is selected. Then it is `{corners, pin, direction}` of
  the shape's text block on the page in inches: the four corners in the order of the block's own frame, the pin it turns
  about, and the way the text runs in degrees.
- `drag` is null, or where the drag in progress would land: `{delta, sized, turned, corners, guideAt, guidePoint, snap,
  marks}`.
  - `guidePoint` is the `{x, y}` a guide point is dragged to. `snap` says whether the release sends `snap`. `turned` is the
    angle in degrees a turn by the rotation handle comes to.
  - `corners` is the Text tool's drag as `[[x, y], [x, y]]` in inches: the corner the press landed at, and the pointer's. The
    release sends that box as `text.box`.
  - `marks` lists what the preview draws, each `{mark: "line" | "gap" | "place" | "size" | "angle", ...}` with its segment
    (`from`, `to`) and its `label` where it has one.
- `lastSnap` is the `snap` of the answer of the last command a drag sent, with `held`, or null.
- `extensionMarks` are the dotted extension lines shown while a drawing tool is on and no button is down. Each is `{mark:
  "extension", option, points, shape, hit}`, as `drag.marks` has them during a drag.
- `pageResize` is null unless a Ctrl drag of a page edge is on. Then it is the words of the label the drag shows: the two
  sides of the page it would make, in the unit of Page Setup's Custom size boxes.
- `container` is `{selected, heldBy}`. `selected` holds the ids of the containers among the shapes selected, which bring the
  Container Format tab. `heldBy` holds, for each shape selected that is no container, the containers that hold it, which
  light.

### Panes and windows

- `panes` lists the panes open: the panes of each space from the top of the stack down.
- `explorerOpen` lists the branches of Drawing Explorer that are unfolded.
- The Shapes window's keys are `shapesSelection`, the selected master ids in the order chosen, and `shapesFocus`, the part
  with the keyboard (`collapse`, `expand`, `search`, `more`, `title:<id>`, `tile:<id>`) or null. The key `stencilOrder` holds the
  stencil ids in the title list's order, and `shapesTips` whether tiles have tips.
- `altText` is null unless the Alt Text tab of Format Shape is on the screen. Then it is `{shapes, blocked, title,
  description, canClear}`.
  - `blocked` is the words that stop both boxes: no shape selected, more than 256, or a locked layer.
  - Each of `title` and `description` is `{shown, hint, mixed, readOnly, note, canInherit}`: what the box holds, and its
    ghost text, the master's text a shape inherits or "(multiple values)". The key `mixed` says whether the shapes differ,
    `readOnly` why that box takes no typing, and `note` the line under it.
- `accessibility` is null unless the Accessibility pane is on the screen. Then it is `{errors, warnings, findings, cut,
  checks, selected, error}`.
  - `findings` holds the first findings as the check gives them (`rule`, `severity`, `page`, `shape`, `name`, `message`,
    `fix`). `checks` counts how many times the pane has checked, and `selected` is the place of the finding marked in
    `findings`.
  - The pane's items are `accessibility.item.<n>` for the n-th finding, its groups `accessibility.group.errors` and
    `.warnings`, its rules `accessibility.rule.<id>`, and its buttons `accessibility.recheck` and `accessibility.fix`.
- `sheet` is the ShapeSheet windows' state: `{open, focus, dock, shownDock, formulas, values, active, tabs, sections, lines,
  visualLines, pairColumns, first, visible, hscroll, selected, bar, painted, work, edit, footer, last, changed, columns,
  rowNames, menu}`.
  - `selected` is `{section, row, cell, header}`. `edit` is null or `{cell, section, text, typing, inBar, kind, fault,
    refusal, live}`. Its `live` is what `sheet.evaluate` said of the text, `{value, error, fault, exhausted}`.
  - `footer` is what the footer says, and `last` what the window's last commit came to, `{ok, answer, error}`. `changed`
    holds the references of the cells that commit worked out again on the sheet on top.
  - `columns` holds the widths a drag gave columns, `{section: {title: points}}`. `rowNames` holds the names of the rows on
    view with the ink of each. `painted` has `changed` for each box, and `work` also counts `evaluations`.

### Dialogs

- `pageSetup` is the tab the Page Setup dialog is open on, or null. `textDialog`, `snapGlue` and `options` are the same for
  the Text, Snap & Glue and Options dialogs. `reorderPages` is whether the Reorder Pages dialog is open.
- `pageSetupDraft` is null unless Page Setup is open. Then it is the dialog's draft, `{page, new, name, type, background,
  units, newWindow}`.
  - `new` is, for a dialog that makes a page, the kind of page it makes, else null. `type` is `background` or `foreground`.
    `background` is the id of the background page chosen, or null for None.
  - `units` is the words of the Measurement units list: the units chosen, or those the page will have. `newWindow` is false
    for a dialog that makes a page, else null.
- `pageSetupRouting` is the Layout and Routing draft with its Spacing dialog and its preview, or null while the dialog is
  closed.
- `pageSetupScale` is the Drawing Scale draft, or null while the dialog is closed: `{choice, family, preset, custom: {paper,
  paper_unit, drawing, drawing_unit}, pageSize: {width, height, unit}}`.
  - `choice` is `none`, `predefined` or `custom`. `family` is the family the family box shows, as the engine's word, and
    `preset` the scale the scale box shows, by its id.
  - `pageSize` is what the Page size (in measurement units) boxes `pagesetup.scale.page_width` and
    `pagesetup.scale.page_height` show or hold as typed, and the code of the units they are in.
  - Its controls are `pagesetup.scale.{none, predefined, family, preset, custom, paper, paper_unit, drawing, drawing_unit}`.
    While a box is open, its rows are `pagesetup.scale.family.<family>` and `pagesetup.scale.<id>`.
- `pageSetupSize` is the Page Size tab's draft, or null while the dialog is closed: `{choice, family, preset, custom: {width,
  height}, unit, orientation}`.
  - `choice` is `auto`, `predefined`, `custom`, `paper` or `fit`. `family` is the family box's words (`Metric (ISO)`), and
    `preset` the size chosen, by its id.
  - `custom` is the two Custom size boxes as shown or typed, in `unit`: `in`, `mm`, `cm`, `pt`, `p`, `c` or `d`.
  - Its controls are `pagesetup.size.{auto, predefined, family, preset, custom, width, height, same_as_paper, fit}` and
    `pagesetup.orientation.{portrait, landscape}`. While a box is open, its rows are `pagesetup.size.family.<family>` (the
    words in lower case joined by `_`, as `metric_iso`) and `pagesetup.size.<id>`.
- `pageSetupPreview` is the Preview of the Print Setup, Page Size and Drawing Scale tabs, or null while the dialog is
  closed: `{paper: {kind, name, assumed, width, height, orientation}, page: {width, height, orientation}, zoom, sheets, lines:
  {paper, page, zoom}}`.
  - `paper` is the printer paper, one sheet as held, in inches, and `page` the page on paper that OK would leave. The key `zoom` is
    the Print zoom line's words, and `sheets` the `[across, down]` sheets the page would print on, null where printing
    refuses it. The key `lines` holds the three lines' words.
  - Its parts are `pagesetup.preview` and `pagesetup.preview.{paper, page, zoom}`.
- `linkData` is `{wizard, question}`, each null while closed.
  - `wizard` is `{set, page, step, scope, columns, fields, pairs, replace, error}`, with `step` `shapes` or `pairs`, `scope`
    `all` or `selected`, and each pair as `data.autolink` takes it.
  - `question` is `{set, row, page, shapes}`.
- `fileDialog` is the file dialog that is open (`open`, `save`, `export`, `picture`, `stencil`, `print`, `linkFile`,
  `compareDrawing`, `compareResults`, `dataFile`, `employeeTable`, `reportFile` or `dictionary`), or null. One is open at
  a time. While one is, the buttons and keys of the others do nothing, and a command that asks for another is refused in
  words.
  - A chooser answers only the drawing it was opened for. When another drawing has replaced that one, nothing is saved,
    exported or put in, and the window says so. A drawing to open, a stencil and a dictionary are taken all the same.
  - The cards and dialogs about a drawing close when another replaces it, the question about replacing the file of an
    export or of a PDF among them.
- `print` is the Print view's state: `{destination, copies, collate, two_sided, color, pages, sheet, sheets, zoom,
  plan_error, printers, service, busy, last, preview: {requested, received, drawn, lost}}`.
- `splash` is `start` while the popup at the start is up, `about` for the one `app.about` shows, else null.
- `licenses` is `{rows, offset, text}` while the Third-party licences window is open, else null.
  - `rows` is the number of rows of its list, and `offset` is where the list is scrolled to in points.
  - `text` is `ready`, `waiting` (on its way) or `failed`. `rows` is 0 unless it is `ready`. With `failed` comes `error`, the
    reason in words.
