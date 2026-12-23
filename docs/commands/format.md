# Format commands

<!-- generated: commands format -->
| Id | Label | Menu | Shortcut | Parameters | Kind |
| --- | --- | --- | --- | --- | --- |
| `document.next_format` | Format the Next Shape | Home > Font |  | page: whole number, optional, the page whose theme a theme colour is picked from and whose scale a rounding is in (default: the first page that is not a background); label: text, optional. The name of the undo step (default: the name of the control the keys belong to, as Bold, Fill Color or Font Size, and Format for keys of several); font: text, optional. The name of the face; size: number, optional, the size in points, more than 0 and at most 1000; bold: boolean, optional; italic: boolean, optional; underline: boolean, optional; strike: boolean, optional; color: text, optional. The colour of the text as #RRGGBB, a colour of the page's theme as theme:accent2, or default. A theme colour may have a shade as theme:accent2:40; align: text, optional, left, center, right, justify or distributed; valign: text, optional, top, middle or bottom; bullet: whole number, optional. It is 0 for no bullet and 1 to 7 for the marks of the table; indent: text, optional, increase or decrease. The indent moves a quarter inch to the next multiple from the next shape's indent; case: text, optional, normal, all_caps, initial_caps or small_caps; direction: text, optional, ltr or rtl; vertical: boolean, optional. With true the text runs down the block, and with false across; fill: text, optional. The fill as a colour #RRGGBB, none, a colour of the page's theme as theme:accent2, or default; line: text, optional, the line as a colour #RRGGBB, none, a theme colour as for fill, or default; weight: number, optional. The thickness of the line in points on the paper, more than 0 and at most 1000; pattern: whole number, optional, the line pattern from 0 (no line) to 23; begin_arrow: whole number, optional. The line end at the start of the line from 0 (none) to 45; end_arrow: whole number, optional, the line end at the end of the line from 0 (none) to 45; begin_arrow_size: whole number, optional. It goes from 0 (very small) to 6 (colossal), 2 being medium; end_arrow_size: whole number, optional, from 0 (very small) to 6 (colossal), 2 being medium; begin_marker: text, optional. One of DiaCraft's line ends by its id (see shape.line_styles), not with begin_arrow; end_marker: text, optional, one of DiaCraft's line ends by its id, not with end_arrow; dash_style: text, optional. One of DiaCraft's dash styles by its id, not with pattern; rounding: number, optional, the radius that rounds the corners in inches, from 0 to 100; fill_transparency: number, optional. It goes from 0 (opaque) to 100 (clear) percent; line_transparency: number, optional, from 0 to 100 percent; fill_pattern: whole number, optional. The fill pattern from 1 (solid) to 24; fill_background: text, optional. The colour between the marks of a pattern as #RRGGBB; line_cap: text, optional, round, flat or square; compound: text, optional, single, double, thick_thin, thin_thick or triple | edit |
| `document.next_formatting` | Show the Next Shape's Formatting | Home > Font |  | page: whole number, optional, the page the next shape would be drawn on (default: the first page that is not a background) | query |
| `shape.bevel` | Bevel | Home > Shape Styles |  | ids: array of whole numbers, the shapes to set it on (a group is written itself, and its members keep their own). A shape with LockFormat is not formatted and is listed in the answer's locked, with says, the words of why. A call of only such shapes is refused in words, and a shape on a locked layer refuses the whole call; page: whole number, optional. The id of the page (default: the first page holding all the shapes); top: text, optional. The top bevel: none, round, relaxed_inset, cross, slant, angle, soft_round, convex, divot, riblet or hard_edge; top_width: number, optional, in points from 0 to 1584; top_height: number, optional, in points from 0 to 1584; bottom: text, optional. The bottom bevel, as top; bottom_width: number, optional, in points from 0 to 1584; bottom_height: number, optional, in points from 0 to 1584; depth_colour: text, optional. The colour of the sides as #RRGGBB; depth_size: number, optional, how deep the shape is in points from 0 to 1584; contour_colour: text, optional. The colour of the outline round the faces as #RRGGBB; contour_size: number, optional, in points from 0 to 1584; material: text, optional. It is matte, warm_matte, plastic, metal, dark_edge, soft_edge, flat, wireframe, powder, translucent_powder or clear; lighting: text, optional. It is three_point, balance, soft, harsh, flood, contrasting, morning, sunrise, sunset, chilly, freezing, flat, two_point, glow or bright_room; lighting_angle: number, optional, in degrees from 0 to 359.9; reset: boolean, optional. With true every 3-D Format cell is set to none, the depth white and the contour black, before the settings given. A number outside its range is held to it; theme: object, optional, {cells, quick} as shape.formatting gives it in effects_theme.bevel, how the effect follows the theme, as the Format Painter passes it on. Its cells names the cells that are the call THEMEVAL() (BevelTopType, BevelTopWidth, BevelTopHeight, BevelContourColor, BevelContourSize, BevelMaterialType, BevelLightingType, BevelLightingAngle). Its quick is the whole numbers the call reads on the shape (QuickStyleEffectsMatrix, QuickStyleShadowColor and the scheme cells such as ThemeIndex, from 0 to 65535). A cell named that the shape reads the theme in already is left as it is. One the shape holds a value in where its master or a style calls the theme is taken out so that it reads the call, and any other is written as the call. A number is written where the shape holds another, and a setting given beside them for a cell named is not written to it | edit |
| `shape.format` | Format Shapes | Home > Shape |  | ids: array of whole numbers, the shapes to format (a group is formatted through the shapes inside it). A shape with LockFormat is not formatted and is listed in the answer's locked, with says, the words of why. A call of only such shapes is refused in words, and a member with LockFromGroupFormat is passed over by a format given to its group; page: whole number, optional. The id of the page (default: the first page holding all the shapes); fill: text, optional. The fill as a colour #RRGGBB, none, a colour of the page's theme as theme:accent2, or default. A theme colour may have a shade as theme:accent2:40 lighter or theme:accent2:-25 darker, from -100 to 100, and the names are light, dark, background, accent1 to accent6 and variant1 to variant7. It follows the theme when it changes, and default hands the fill to the theme (see theme.colors); line: text, optional. The line as a colour #RRGGBB, none, a theme colour as for fill, or default; weight: number, optional, the thickness of the line in points on the paper, more than 0 and at most 1000; pattern: whole number, optional. The line pattern from 0 (no line) to 23; begin_arrow: whole number, optional, the line end at the start of the line from 0 (none) to 45; end_arrow: whole number, optional. The line end at the end of the line from 0 (none) to 45; begin_arrow_size: whole number, optional. How big the line end at the start is, from 0 (very small) to 6 (colossal), 2 being medium; end_arrow_size: whole number, optional. How big the line end at the end is, from 0 (very small) to 6 (colossal), 2 being medium; begin_marker: text, optional. One of DiaCraft's line ends at the start of the line by its id (see shape.line_styles), not with begin_arrow; end_marker: text, optional. One of DiaCraft's line ends at the finish of the line by its id, not with end_arrow; dash_style: text, optional, one of DiaCraft's dash styles by its id (see shape.line_styles), not with pattern; rounding: number, optional. The radius that rounds the corners in inches, from 0 to 100; fill_transparency: number, optional. How see-through the fill is, from 0 (opaque) to 100 (clear) percent, on half-percent steps (with a gradient on, the same on every stop); line_transparency: number, optional. How see-through the line is, from 0 to 100 percent; fill_pattern: whole number, optional, the fill pattern from 1 (solid) to 24 (hatches and stipples, the gradients are set by shape.gradient), which turns a gradient off; fill_background: text, optional. The colour between the marks of a pattern as #RRGGBB; fill_pattern_master: text, optional. The id or the name of a built-in fill pattern master (stencil.list says pattern fill), which is copied into the drawing and named by FillPattern as USE with the value 254. It turns a gradient off, and is not given with fill_pattern; line_pattern_master: text, optional. The id or the name of a built-in line pattern master (stencil.list says pattern line), which is copied into the drawing and named by LinePattern as USE with the value 254, not with pattern or dash_style; line_cap: text, optional. How the ends of the line finish: round, flat or square; compound: text, optional. The compound line: single, double, thick_thin, thin_thick or triple | edit |
| `shape.formatting` | Show Formatting | Home > Font |  | ids: array of whole numbers, the shapes to describe (for a group, the first shape inside it, and for the text the group's own words when it shows any); page: whole number, optional. The id of the page (default: the first page holding all the shapes); start: whole number, optional, and with end. It describes the text of the one shape named for the characters from start up to end, counted in characters from 0 and not counting its fields, as text.format counts them. Each of font, size, bold, italic, underline, strike, color, align, bullet, case and direction is then one value or the word mixed when the runs or paragraphs the range touches differ, and mixed lists those. A start equal to end is a point: the run before it, the one typing there joins; end: whole number, optional, see start | query |
| `shape.glow` | Glow | Home > Shape Styles |  | ids: array of whole numbers, the shapes to set it on (a group is written itself, and its members keep their own). A shape with LockFormat is not formatted and is listed in the answer's locked, with says, the words of why. A call of only such shapes is refused in words, and a shape on a locked layer refuses the whole call; page: whole number, optional. The id of the page (default: the first page holding all the shapes); preset: text, optional, none to take the glow away (no other preset is available), and the settings below replace what it wrote; colour: text, optional. The colour of the glow as #RRGGBB; size: number, optional, how far the glow reaches in points on the paper from 0 (none) to 150; transparency: number, optional. How clear the colour is, in percent from 0 (opaque) to 100. A number outside its range is held to it; theme: object, optional, {cells, quick} as shape.formatting gives it in effects_theme.glow, how the effect follows the theme, as the Format Painter passes it on. Its cells names the cells that are the call THEMEVAL() (GlowColor, GlowColorTrans, GlowSize). Its quick is the whole numbers the call reads on the shape (QuickStyleEffectsMatrix, QuickStyleShadowColor and the scheme cells such as ThemeIndex, from 0 to 65535). A cell named that the shape reads the theme in already is left as it is. One the shape holds a value in where its master or a style calls the theme is taken out so that it reads the call, and any other is written as the call. A number is written where the shape holds another, and a setting given beside them for a cell named is not written to it | edit |
| `shape.gradient` | Gradient Fill | Home > Shape Styles |  | ids: array of whole numbers, the shapes to give the gradient (a group is formatted through the shapes inside it). A shape with LockFormat is not formatted and is listed in the answer's locked, with says, the words of why. A call of only such shapes is refused in words, and a member with LockFromGroupFormat is passed over by a format given to its group; page: whole number, optional. The id of the page (default: the first page holding all the shapes); target: text, optional, fill (the default) or line: which of the two gradients is set; on: boolean, optional. With false the gradient turns off (its stops stay), and anything else given turns it on; kind: text, optional, linear, radial, rectangular or path: the layout, and with it origin; origin: text, optional. Where a radial or rectangular gradient starts: center (the default), top_left, top_right, bottom_left or bottom_right, and for a radial one also top or bottom; direction: whole number, optional, from 0 to 13. It is the layout and its origin as the cell FillGradientDir holds them (0 linear, 1 to 7 radial, 8 to 12 rectangular, 13 along the path), which kind and origin name; angle: number, optional. Degrees clockwise from the right as seen on the page, for a linear gradient (90 runs from the top to the bottom); rotate_with_shape: boolean, optional. Whether a fill's gradient turns with the shape (the default of a shape is true); stops: array, optional. From 2 to 10 objects {position: number from 0 to 1, color: text #RRGGBB, transparency: number from 0 to 100, optional, 0 by default}. They replace the stops the shape has. Turned on with none given, the shape keeps its own, or gets two: its colour and a lighter one | edit |
| `shape.line_styles` | Show Line Styles | Home > Shape |  | none | query |
| `shape.quick_style` | Quick Styles | Home > Shape Styles |  | ids: array of whole numbers, the shapes to put the style on (a group is formatted through the shapes inside it). A shape with LockFormat is not formatted and is listed in the answer's locked, with says, the words of why. A call of only such shapes is refused in words, and a member with LockFromGroupFormat is passed over by a format given to its group; page: whole number, optional. The id of the page (default: the first page holding all the shapes); row: whole number, optional, from 1 to 6. It is the row of the Theme Styles in the gallery, with column; column: whole number, optional, from 1 to 7: the column of the Theme Styles, with row; variant: whole number, optional, from 0 to 3. It is one of the four Variant Styles instead of row and column | edit |
| `shape.quick_styles` | Show Quick Styles | Home > Shape Styles |  | ids: array of whole numbers, the shapes the styles are for (the first shape inside the first one named gives the look of every tile); page: whole number, optional. The id of the page (default: the first page holding all the shapes) | query |
| `shape.reflection` | Reflection | Home > Shape Styles |  | ids: array of whole numbers, the shapes to set it on (a group is written itself, and its members keep their own). A shape with LockFormat is not formatted and is listed in the answer's locked, with says, the words of why. A call of only such shapes is refused in words, and a shape on a locked layer refuses the whole call; page: whole number, optional. The id of the page (default: the first page holding all the shapes); preset: text, optional, none to take the reflection away (no other preset is available), and the settings below replace what it wrote; transparency: number, optional. How clear the mirror copy is where it starts, in percent from 0 (opaque) to 100; size: number, optional, how much of the shape the copy shows, in percent from 0 (none) to 100; blur: number, optional. It is in points on the paper from 0 to 100; distance: number, optional, the gap below the shape in points on the paper from 0 to 100. A number outside its range is held to it; theme: object, optional, {cells, quick} as shape.formatting gives it in effects_theme.reflection, how the effect follows the theme, as the Format Painter passes it on. Its cells names the cells that are the call THEMEVAL() (ReflectionBlur, ReflectionDist, ReflectionSize, ReflectionTrans). Its quick is the whole numbers the call reads on the shape (QuickStyleEffectsMatrix, QuickStyleShadowColor and the scheme cells such as ThemeIndex, from 0 to 65535). A cell named that the shape reads the theme in already is left as it is. One the shape holds a value in where its master or a style calls the theme is taken out so that it reads the call, and any other is written as the call. A number is written where the shape holds another, and a setting given beside them for a cell named is not written to it | edit |
| `shape.rotation_3d` | 3-D Rotation | Home > Shape Styles |  | ids: array of whole numbers, the shapes to set it on (a group is written itself, and its members keep their own). A shape with LockFormat is not formatted and is listed in the answer's locked, with says, the words of why. A call of only such shapes is refused in words, and a shape on a locked layer refuses the whole call; page: whole number, optional. The id of the page (default: the first page holding all the shapes); preset: text, optional, none to take the 3-D rotation away (no other preset is available), and the settings below replace what it wrote; x: number, optional. The turn about the vertical axis in degrees from 0 to 359.9; y: number, optional, the turn about the horizontal axis in degrees from 0 to 359.9; z: number, optional. The turn about the view axis in degrees from 0 to 359.9; perspective: number, optional. The field of view in degrees from 0 to 120, which above 0 makes the rotation a perspective one; keep_text_flat: boolean, optional, true to leave the text out of the turn; distance_from_ground: number, optional. It is in points from -4000 to 4000; reset: boolean, optional. With true every 3-D Rotation cell is set to none before the settings given. A number outside its range is held to it | edit |
| `shape.shadow` | Shadow | Home > Shape Styles |  | ids: array of whole numbers, the shapes to give the shadow (a group is formatted through the shapes inside it). A shape with LockFormat is not formatted and is listed in the answer's locked, with says, the words of why. A call of only such shapes is refused in words, and a member with LockFromGroupFormat is passed over by a format given to its group; page: whole number, optional. The id of the page (default: the first page holding all the shapes); on: boolean, optional. With false the shadow is taken away (written on the shape even where it shows none), and anything else given turns it on; preset: text, optional, a shadow to start from. It is none, bottom_right, bottom, bottom_left, right, center, left, top_right, top or top_left, and the settings below replace the preset's; color: text, optional. The colour of the shadow as #RRGGBB (black for a shadow that was off); transparency: number, optional, from 0 (opaque) to 100 (clear), 60 for a shadow that was off; size: number, optional. The size of the shadow in percent of the shape, from 0 to 200 (a number outside is held to the range), 100 for a shadow that was off; blur: number, optional. It is in points on the paper from 0 to 100 (a number outside is held to the range), 4 for a shadow that was off; angle: number, optional. Degrees clockwise from the right as seen on the page (90 is straight down), 45 for a shadow that was off; distance: number, optional. It is in points on the paper from 0 to 1000, 4 for a shadow that was off; theme: object, optional. {cells, quick} as shape.formatting gives it in shadow_theme, how a shadow follows the theme, as the Format Painter passes it on. Its cells names the cells of the shadow that are the call THEMEVAL() (ShdwForegnd, ShdwForegndTrans, ShdwPattern, ShapeShdwType, ShapeShdwOffsetX, ShapeShdwOffsetY, ShapeShdwScaleFactor, ShapeShdwBlur). Its quick is the whole numbers the call reads on the shape (QuickStyleEffectsMatrix, QuickStyleShadowColor and the scheme cells such as ThemeIndex, from 0 to 65535). A cell named that the shape reads the theme in already is left as it is. One the shape holds a value in where its master or a style calls the theme is taken out so that it reads the call, and any other is written as the call. A number is written where the shape holds another, and a setting given beside them for a cell named is not written to it. Turns the shadow on, and not together with on false or the preset none | edit |
| `shape.sketch` | Sketch | Home > Shape Styles |  | ids: array of whole numbers, the shapes to give the hand-drawn sketch (a group is formatted through the shapes inside it). A shape with LockFormat is not formatted and is listed in the answer's locked, with says, the words of why. A call of only such shapes is refused in words, and a member with LockFromGroupFormat is passed over by a format given to its group; page: whole number, optional. The id of the page (default: the first page holding all the shapes); on: boolean, optional. With false the sketch is turned off (only SketchEnabled is written, so the shape keeps its other settings), and anything else given turns it on; amount: whole number, optional. The points of each segment that are moved, from 0 to 25 (a number outside is held to the range), 5 for a shape that holds none of its own; line: number, optional. How far the points of the line move, in percent of the step between them from 0 to 100 (held to the range), 20 for a shape that holds none of its own; fill: number, optional. The same for the outline of the fill, 20 for a shape that holds none of its own; weight: number, optional. What the line is widened by, in points from 0 to 50 (held to the range), 0 for a shape that holds none of its own; seed: whole number, optional, from 0 to 65535 (held to the range). It is which of the sketches is drawn, made from the ids of the page and the shape for a shape that holds none of its own or a 0; new_seed: boolean, optional. With true the seed is the next after the one the shape holds, not together with seed; only: boolean, optional. With true only the cells of the settings given are written, with no default, as the Format Painter does. It writes no seed either, except with on true, which keeps the seed the shape holds and gives the first seed to a shape that holds none; theme: object, optional. {cells, quick} as shape.formatting gives it in effects_theme.sketch, how the four amounts follow the theme, as the Format Painter passes them on. Its cells names the cells that are the call THEMEVAL() (SketchAmount, SketchLineChange, SketchFillChange, SketchLineWeight). Its quick is the whole numbers the call reads on the shape (QuickStyleEffectsMatrix, QuickStyleShadowColor and the scheme cells such as ThemeIndex, from 0 to 65535). A cell named that the shape reads the theme in already is left as it is. One the shape holds a value in where its master or a style calls the theme is taken out so that it reads the call, and any other is written as the call. A number is written where the shape holds another, and a setting given beside them for a cell named is not written to it. Not together with on false; from_style: array of text, optional, of amount, line, fill and weight, the settings given that come from a style of the shape they were read from, as the Format Painter sends them. Each is written only where the shape holds a value of its own there, or its master or styles give it another one | edit |
| `shape.soft_edges` | Soft Edges | Home > Shape Styles |  | ids: array of whole numbers, the shapes to set it on (a group is written itself, and its members keep their own). A shape with LockFormat is not formatted and is listed in the answer's locked, with says, the words of why. A call of only such shapes is refused in words, and a shape on a locked layer refuses the whole call; page: whole number, optional. The id of the page (default: the first page holding all the shapes); preset: text, optional, none to take the soft edges away (no other preset is available), and the size replaces what it wrote; size: number, optional. How wide the faded band is in points on the paper from 0 (none) to 100. A number outside its range is held to it; theme: object, optional, {cells, quick} as shape.formatting gives it in effects_theme.soft_edges, how the effect follows the theme, as the Format Painter passes it on. Its cells names the cells that are the call THEMEVAL() (SoftEdgesSize). Its quick is the whole numbers the call reads on the shape (QuickStyleEffectsMatrix, QuickStyleShadowColor and the scheme cells such as ThemeIndex, from 0 to 65535). A cell named that the shape reads the theme in already is left as it is. One the shape holds a value in where its master or a style calls the theme is taken out so that it reads the call, and any other is written as the call. A number is written where the shape holds another, and a setting given beside them for a cell named is not written to it | edit |
| `text.format` | Format Text | Home > Font |  | ids: array of whole numbers, the shapes whose text to format (a group is formatted through the shapes inside it, and its own words with them when it shows any, as an org chart position does). A shape with LockFormat is not formatted and is listed in the answer's locked, with says, the words of why. A call of only such shapes is refused in words, and a member with LockFromGroupFormat is passed over by a format given to its group; page: whole number, optional. The id of the page (default: the first page holding all the shapes); start: whole number, optional, and with end. It formats only the characters from start up to end of the one shape named (a shape, or a group that shows words of its own). They are counted in characters from 0, not counting its fields, and it keeps its runs and fields. A start equal to end is a point, which formats no character; end: whole number, optional, see start; font: text, optional. The name of the face; size: number, optional, the size in points, more than 0 and at most 1000; bold: boolean, optional; italic: boolean, optional; underline: boolean, optional; strike: boolean, optional; color: text, optional. The colour of the text as #RRGGBB, a colour of the page's theme as theme:accent2 (with a shade as theme:accent2:40, as for shape.format's fill), or default, which hands the colour to the theme; align: text, optional. How the lines of the paragraphs sit: left, center, right, justify (every line but the last of a paragraph fills the margins) or distributed (every line fills them, the last too); valign: text, optional. Where the text sits in its block: top, middle or bottom; bullet: whole number, optional. The bullet of the paragraphs: 0 for none and 1 to 7 for the marks of the table. A paragraph with no indent is also given the hanging form a bulleted paragraph has, `IndLeft` 0.25 and `IndFirst` -0.25 inch, and a bullet taken off takes that away again; indent: text, optional, increase or decrease. The left indent of each paragraph moves to the next multiple of a quarter inch, up or down, and not below 0; case: text, optional. How the letters show (Change Case): normal, all_caps, initial_caps or small_caps (the text itself is not changed, only how it shows); direction: text, optional. The reading direction of the paragraphs: ltr or rtl; vertical: boolean, optional, true to run the text down the block (`TextDirection` 1) and false to run it across; position: text, optional. Where the characters sit against the baseline (`Pos`): normal, superscript or subscript; language: text, optional. The language of the characters (`LangID`) as a language tag such as en-US or fr-FR, written in its canonical case, or x-none for no language, which is never checked, marked or corrected. A shape with no text is given the language on its row 0 so that text typed there takes it. A range splits the runs it starts or ends in, each run made keeping the other cells of the run it came from; no_proofing: boolean, optional, true for Do not check spelling and false to clear it (`NoProofing`). It is one cell of each shape named, written as a local cell and never on its runs, so with start and end it is the shape's; transparency: number, optional. How see-through the colour of the text is (`ColorTrans`), from 0 (opaque) to 100 (clear) percent; scale: number, optional, how wide the characters are (`FontScale`), from 1 to 600 percent of their width, 100 being normal; spacing: number, optional. The space added between letters (`Letterspace`) in points, from -1584 (condensed) to 1584 (expanded), 0 being normal; ind_left: number, optional. The indent of every line of the paragraphs from the left margin (`IndLeft`) in inches on the paper, from -100 to 100, not with indent; ind_right: number, optional. The indent from the right margin (`IndRight`) in inches on the paper, from -100 to 100; ind_first: number, optional. The indent of the first line from ind_left (`IndFirst`) in inches on the paper, negative for a hanging indent, from -100 to 100; space_before: number, optional. The space before each paragraph but the first (`SpBefore`) in points, from 0 to 7200; space_after: number, optional, the space after each paragraph but the last (`SpAfter`) in points, from 0 to 7200; line_spacing: number, optional. The space between lines as a percentage of the largest size on the line (`SpLine` negative), more than 0 and at most 1000, 120 being normal, not with line_height; line_height: number, optional. An exact space between lines in points (`SpLine` positive), more than 0 and at most 7200; bullet_chars: text, optional. The characters of a custom bullet (`BulletStr`), at most 32, which stand for the mark of bullet, and empty for the mark; bullet_size: number, optional. The size of the bullet as a percentage of the paragraph's first character (`BulletFontSize` negative), more than 0 and at most 1000, not with bullet_points; bullet_points: number, optional. The size of the bullet in points (`BulletFontSize` positive), more than 0 and at most 7200; text_position: number, optional. Where the text after a bullet starts, from the bullet's start (`TextPosAfterBullet`), in inches on the paper, from 0 to 100; tabs: array, optional. The tab stops of the whole text with or without a range. They are objects of position (inches on the paper from the edge of the block, from 0 to 100) and alignment (left, center, right or decimal, left when left out). There are at most 60 and no place twice, and an empty array is for no stop. They replace the stops the text has, which are then one row that every paragraph names, and a group named gives them to itself and to every shape inside it, at every depth; tabs_add: array, optional, not with tabs. These are stops each shape gains beside those its own text has, with or without a range, as objects of position and alignment as tabs takes them, at most 60 and no place twice. A stop at a place a shape holds takes that stop's place on it, and a shape that would then hold more than 60 refuses the command with nothing changed. For a group named its own stops and these are the whole list of the group and of every shape inside it; tabs_slots: object, optional, not with tabs or tabs_add. It is the slot change the Text dialog's Tabs tab makes (the slot law). Its from is the array of stops the dialog opened with and its to the array at OK, each as tabs takes it. The stops of each list are numbered from the left in order of place, slot 1, slot 2 and so on. Every shape the call reaches (a group named and every shape inside it) takes to's stop in each slot where to differs from from or has a stop from had not. It loses the stop of each slot past to's end that from had, and keeps its own stop in every other slot. Then it holds its stops in order of place with one stop at a place (the stop written takes the place of one it kept there). A text with several rows ends with one row as for tabs. A call with from and to alike changes nothing, and a row that names more than 60 stops refuses the command with nothing changed; default_tab: number, optional. The distance between the default tab stops (`DefaultTabStop`) in inches on the paper, more than 0 and at most 100; margin_left: number, optional, the left margin of the text block (`LeftMargin`) in points, from 0 to 7200; margin_right: number, optional. The right margin (`RightMargin`) in points, from 0 to 7200; margin_top: number, optional, the top margin (`TopMargin`) in points, from 0 to 7200; margin_bottom: number, optional. The bottom margin (`BottomMargin`) in points, from 0 to 7200; label: text, optional, the name of the undo step (default Format text, and the window's Text dialog gives Character Properties) | edit |
| `text.settings` | Show Text Settings | Home > Font |  | ids: array of whole numbers, the shapes to describe (for a group, the first shape inside it, except the tab stops, which are the group's own); page: whole number, optional. The id of the page (default: the first page holding all the shapes); start: whole number, optional. The character whose run, paragraph and tab stops are read, counted from 0 as text.format counts them (default: the first) | query |
<!-- end generated -->

## Results

| Id | Answer |
| --- | --- |
| `document.next_format` | `{page, label, changed, cells}` |
| `document.next_formatting` | `{page, cells, formatting}`: `formatting` is what `shape.formatting` gives, its `id` aside, for the shape the Rectangle tool would draw on the page; `cells` is how many cells the next shape holds, 0 where nothing was set |
| `shape.bevel` | `{page, formatted, locked?, says?}` |
| `shape.format` | `{page, formatted, locked?, says?}` |
| `shape.formatting` | `{page, shapes: [{id, fill, line, weight, pattern, begin_arrow, end_arrow, begin_arrow_size, end_arrow_size, rounding, font, size, bold, italic, underline, strike, color, align, valign, bullet, ind_left, case, direction, vertical, fill_pattern, fill_transparency, fill_background, line_transparency, line_cap, compound, gradient, line_gradient, shadow, reflection, glow, soft_edges, bevel, rotation_3d}]}` |
| `shape.glow` | `{page, formatted, locked?, says?}` |
| `shape.gradient` | `{page, target, formatted}` |
| `shape.line_styles` | `{line_ends: [{id, name, board, position, parts}], dash_styles: [{id, name, board, position, array, cap, stand_in_pattern}]}`: DiaCraft's own line ends and dash styles |
| `shape.quick_style` | `{page, formatted, matrix, colour}` |
| `shape.quick_styles` | `{page, current: {matrix, colour}, variants: [tile], styles: [tile]}`: the 46 tiles of the gallery for the first shape |
| `shape.reflection` | `{page, formatted, locked?, says?}` |
| `shape.rotation_3d` | `{page, formatted, locked?, says?}` |
| `shape.shadow` | `{page, formatted, locked?, says?}` |
| `shape.sketch` | `{page, formatted, changed, locked?, says?}`: `formatted` is the number of shapes changed and `changed` their ids |
| `shape.soft_edges` | `{page, formatted, locked?, says?}` |
| `text.format` | `{page, formatted, locked?, says?}` |
| `text.settings` | `{page, shapes: [{id, position, language, transparency, scale, spacing, ind_left, ind_right, ind_first, space_before, space_after, line_spacing, line_height, bullet, bullet_chars, bullet_size, bullet_points, text_position, tabs: [{position, alignment}], default_tab, margin_left, margin_right, margin_top, margin_bottom}]}` |

A shape with `LockFormat` is passed over by every edit of this page and listed under `locked`, with the words of why under `says`.
A member with `LockFromGroupFormat` is not formatted through its group.

**`shape.formatting`** also gives `shadow_theme` only where the shadow takes a cell from the theme, and `effects_theme`
only where a cell of the glow, the reflection, the soft edges, the bevel or the sketch calls the theme. It gives
`sketch` and `sketch_held` as [the sketch of single shapes](#the-sketch-of-single-shapes) says. It gives `dash_style`, `begin_marker`
and `end_marker` only where the shape wears one of DiaCraft's designs. Its `font` is the name of the face the text is drawn in, and
never `null`. With `start` and `end` (one shape, characters as `text.format` counts them), the character properties,
`align`, `bullet`, `case` and `direction` are those of the characters in the range. Each is the one value its runs share, or
`"mixed"`, and the entry also holds `mixed`, the list of those.

**`shape.quick_styles`** gives each tile `variant` (or `row` and `column`), `matrix`, `colour`, `fill`, `line`, `weight`,
`fill_transparency`, `gradient` and `shadow`, as the shape looks in that style.

`text.settings` answers what the Text dialog shows that `shape.formatting` does not. It reads the cells as the
picture reads them, for the run, paragraph and stops at the character `start` of one shape, else the first. The numbers are
percentages, points and paper inches as `text.format` takes them. Of `line_spacing` and `line_height`, and of `bullet_size` and
`bullet_points`, the one that does not match the cell is null: the cell holds a share or a length. For a group the answer is the
first member's, except `tabs`, which are the group's own.

## What a formatting command writes

`shape.format`, `text.format` and `shape.formatting` write and read the look of shapes. A formatting command writes a local cell on
the shape, as a file holds it: an instance holds what differs from its master.

* A colour is `F="RGB(r,g,b)"` with `V="#rrggbb"` in lower case. A colour of the page's theme and `default` are written as
  the Themes page says for [a theme colour](themes.md) and for [`default`](themes.md). A number is a value with no formula: a weight in inches on paper
  (`0.01041666666666667` for 0.75 point), and a size the same (`0.1666666666666667` for 12).
* A cell that was a formula (`THEMEVAL()`, `THEMEGUARD(...)`) becomes the value, as any write from the drawing window replaces the
  formula of a cell that is not guarded. So **a value set on a themed shape beats the theme's for that cell, and the theme is not
  changed**. The cells nobody formatted stay the theme's.
* A `GUARD` cell is a `Failed` error, and nothing changes.
* A cell that already holds what would be written is not written. A call that changes nothing is no undo step (`formatted` is 0).
* A recalculation follows [what a command works out again](app.md): the cells written and what reads them, not the page. No connector is routed again, as nothing
  moves. Connectors take the same cells as any shape.

| Parameter | Cells written |
|---|---|
| `fill` `#RRGGBB` | `FillForegnd`; `FillPattern` 1 unless it is 1 to 40 already or a pattern master, the value 254 with a `USE` formula; `FillGradientEnabled` 0 unless it is 0 |
| `fill` `none` | `FillPattern` 0; the colours are not touched |
| `line` `#RRGGBB` | `LineColor`; `LinePattern` 1 unless it is 1 to 23 already or a pattern master, the value 254 with a `USE` formula; `LineGradientEnabled` 0 unless it is 0 |
| `line` `none` | `LinePattern` 0 |
| `weight` (points, more than 0 and at most 1000) | `LineWeight` = points over 72, on paper whatever the page's scale |
| `pattern` (0 to 23) | `LinePattern`; written after a `line` colour in the same call, so it wins |
| `begin_arrow`, `end_arrow` (0 to 45) | `BeginArrow`, `EndArrow` (254 names a master by `USE` and is not taken as a number) |
| `begin_arrow_size`, `end_arrow_size` (0 to 6) | `BeginArrowSize`, `EndArrowSize` |
| `begin_marker`, `end_marker` (DiaCraft's line ends) | the design's master, and `BeginArrow` or `EndArrow` as `USE` with the value 254 |
| `dash_style` (DiaCraft's dash styles) | `LinePattern`, `LineCap` and the `User` row `DiaCraftDash` |
| `rounding` (paper inches, 0 to 100) | `Rounding` in drawing units: the inches times the page's drawing units per paper inch |
| `font` | `Character` `Font`: the face's `NameU`, by the font rule below |
| `size` (points, more than 0 and at most 1000) | `Size` = points over 72 |
| `bold`, `italic`, `underline` | bits 1, 2 and 4 of `Style`, one at a time, the other bits kept, by the style bits rule below |
| `strike` | `Strikethru` 1 or 0 |
| `color` `#RRGGBB` | `Character` `Color` as `RGB(r,g,b)` |
| `align` `left`, `center`, `right`, `justify`, `distributed` | `Paragraph` `HorzAlign` 0, 1, 2, 3, 4 |
| `valign` `top`, `middle`, `bottom` | the shape's `VerticalAlign` 0, 1, 2 |
| `bullet` (0 to 7) | `Paragraph` `Bullet`: 0 none, 1 to 7 the marks of the bullet table |
| `indent` `increase`, `decrease` | `Paragraph` `IndLeft`, to the next multiple of a quarter inch above or below it, from 0 to 100 inches |
| `case` `normal`, `all_caps`, `initial_caps`, `small_caps` | `Character` `Case` 0, 1, 2, 0, and bit 8 of `Style` for small capitals |
| `direction` `ltr`, `rtl` | `Paragraph` `Flags` 0, 1 ([text direction](#text-direction)) |
| `vertical` `true`, `false` | the shape's `TextDirection` 1, 0: the text is laid out down the block. `TEXTWIDTH` and `TEXTHEIGHT` still measure it as it runs across, in the shape's own axes. |

* A bullet put on a paragraph whose `IndLeft` and `IndFirst` are both 0 also writes `IndLeft` 0.25 and `IndFirst` -0.25
  inch. The mark then stands at the margin and every line of the text at a quarter inch, as the bulleted paragraphs of files are.
  - A bullet taken off a paragraph that has exactly that form takes the form away again. A paragraph with any other indent keeps it.
  - A bullet put on a paragraph that has a mark already (another style) writes only `Bullet`.
  - A bullet and an indent step in one call make 0.5: the step is taken from the form the bullet gave.
  - The paragraphs are the ones `align` takes. A paragraph typed after a bulleted one joins its row, so Enter carries the bullet on.
  - A bullet of 8 or more is `BadParams`: the table has none.
  - The parameters of the Text dialog's Bullets tab write three more cells: `bullet_chars` writes `BulletStr`, `bullet_size` or
    `bullet_points` writes `BulletFontSize`, and `text_position` writes `TextPosAfterBullet`.
  - No parameter writes `BulletFont`. It is read, kept and drawn.
* Increase Indent moves `IndLeft` of each paragraph to the next multiple of 0.25 inch above it (0 to 0.25, 0.3 to 0.5).
  Decrease Indent moves it to the next multiple below it, and never below 0.
  - An indent of 100 inches or more is not increased, and one of 0 or less is not decreased.
  - An indent so large that a quarter inch does not move it (past about 2^51 inches) stays.
  - A step that changes nothing is no undo step. `IndFirst` and `IndRight` are not touched.
  - 0.25 inch is the `IndLeft` most bulleted paragraphs hold in files.
* **Change Case is how the letters show, not an edit of the text.** Normal, All Caps, Initial Caps and Small Caps are the Case
  box of the Text dialog, one at a time, so choosing one clears the others. They write `Case` 0, 1 or 2, and small capitals as bit 8
  of `Style` with `Case` 0. The stored text is never rewritten. The Replace dialog's Match case compares it as typed, so a drawing
  saved with All Caps holds `abc` and draws `ABC`. The layout draws `Case` and small capitals.
* `text.format {align: "distributed"}` writes `HorzAlign` 4, and `shape.formatting` reads 4 back as
  `distributed`. So a distributed paragraph is told from a justified one, and a selection holding both shows two values. The text
  layout stretches the last line for 4, where 3 stretches every line but the last. **No ribbon button and no key**: the Text dialog's
  Paragraph tab offers it. An `.odg` carries 4 as `text-align: justify` with `text-align-last: justify`.
* `shape.format {begin_arrow_size, end_arrow_size}` writes `BeginArrowSize` and `EndArrowSize`. They are whole
  numbers 0 to 6 (very small, small, medium, large, extra large, jumbo, colossal), and other values are refused in words.
  - `shape.formatting` answers both: 2 where a shape holds none, the root style's value.
  - The renderer draws the class. The Format Shape pane's Line section has the two lists beside the arrow lists, and the Format
    Painter carries the sizes.
  - The cells are saved and read back in `.diacraft`, VSDX and `.odg`. A size is a class: the length of an arrowhead is not typed.
* A colour that cannot be seen would be a command that does nothing. So a colour on a shape whose pattern is
  none, is the theme's marker, or is a number with no pattern makes the pattern solid. A colour on a shape that paints a gradient
  turns the gradient off, as the gradient is painted in place of the colour.
  - A hatch (2 to 40 on a fill) stays: the colour is the hatch's foreground. A dash (2 to 23 on a line) stays too.
  - A [pattern master](stencils.md#custom-fill-and-line-patterns) stays, the value 254 with a `USE` formula. On a line the
    pattern takes the colour. On a fill the colour is the shape's foreground, which shows only where the tile cannot be drawn.
  - `none` writes the pattern and leaves the colour, so a colour after it brings the shape back.
  - **This is for a shape the command names.** A member reached through a group keeps a line or a fill it does not draw.
* The face is looked up in the document's font table by its name, exactly and then in any case, and **the table's
  spelling** is what `Font` holds.
  - A face that is not there is added to the table with `NameU` alone, the one attribute VSDX requires, up to 4,096 faces.
  - A name is trimmed, not blank, at most 255 characters, with no control character and no U+FFFE or U+FFFF.
  - `AsianFont` and `ComplexScriptFont` are left alone: a letter of those scripts reads its own cell, so a face for them is not set here.
* A bit that is as asked already, in a `Style` or `Strikethru` that holds a plain number (no formula, not the theme's
  marker), is not written.
  - A `Style` that is the theme's marker is worked out as the renderer works it out. When the theme cannot answer, it reads as 0 for
    the bits kept, so bold on it writes 1, and the theme's bold, if it had one, is not kept.
  - `underline` is bit 4 only: a `DblUnderline` of 1 stays.

### Text direction

`direction` is the paragraph's reading direction. `Flags` 0 is left to right and 1 right to left, and any other value is drawn left
to right. The layout orders the characters by the Unicode algorithm.

* **A right-to-left paragraph is mirrored.**
  - The start indent (`IndLeft`) is on the right and the stop indent (`IndRight`) on the left. The first line's indent is counted in
    from the start indent.
  - Alignment Left (0) puts a line against the right, and Right (2) against the left. Center stays between the indents, and a
    justified paragraph's last line is against the right.
  - A bullet stands at the right, with the text after it.
  - Tab stops are measured from the right edge of the text area, each alignment mirrored: a Left stop puts the text's right edge on
    the stop.
  - The block's margins stay at their own edges, so the start side of a right-to-left paragraph is inside the right margin.
  - A paragraph of any other `Flags` is laid out left to right.
* The buttons write `Flags` and no other cell. So a paragraph turned right to left moves to the other side by itself, and the
  alignment buttons then move it.
* Drawing, SVG, PDF and print follow, as they use the same layout. So does the window's text box while the text is edited.
* In vertical text a right-to-left paragraph mirrors along its column: aligned Left, it stands at the foot of the column.
* `vertical` is the block's `TextDirection`, which runs the text down the block.
  - The underline of a run whose language is Japanese or Korean (`LangID` `ja…` or `ko…`) lies on the **right**
    of the column. Every other run keeps it on the baseline's side.
  - Only the drawing turns. `TEXTWIDTH` is still the widest line with the left and right margins, and `TEXTHEIGHT` the stack of
    lines with the top and bottom ones, as two sample files saved for an empty vertical block.
* The Rotate Text button (`format.rotateText`) is the Text Block tool's rotation, and is no part of `vertical`.

## Groups

* **A group is formatted through its members.** Every shape with no members inside the shapes named, to any depth, is
  formatted once, in the order named. **The group's own cells are left alone**: a group draws nothing of its own.
  - At most 20,000 shapes in one command. An `ID` named more than once is walked once.
  - A shape named and also inside a named group is looked at twice. **Every shape looked at, kept or not, is charged to one budget
    for the call** (80,000, the groups' nodes included), so a list of names cannot cost the names times what they hold. Past it the
    command is `Failed`, and nothing changes.
  - `shape.formatting` answers a group by its first such member, found by going down through the first member at each level. It
    costs the depth, so a group larger than a command formats is answered, and 4,096 names of it cost 4,096 steps.
  - **Five effects are the exception**: `shape.reflection`, `shape.glow`, `shape.soft_edges`, `shape.bevel` and
    `shape.rotation_3d` write the group's own cells. The shadow is not one of them.
* **A group that shows words of its own is a shape with text to `text.format`.** It shows words when its own text, or
  its master's, holds a character or a field. An org chart position that is a group holds its words in its own text.
  - The whole-text form formats the group's own `Character` and `Paragraph` rows, `VerticalAlign` and `TextDirection` as it would a
    shape's, before its members. Still formats each member.
  - A range of it (`start`, `end`) is a range of the group's own characters.
  - `shape.formatting` answers such a group with the group's own runs, paragraph, `VerticalAlign` and `TextDirection`. It answers
    the shape cells (fill, line, shadow) with its first member; its other effects are its own.
  - A group that shows no words is formatted through its members alone, and a range of it is refused.
  - The window's Font group, the Text dialog, the Format Painter's text half, and a text box open on a group that takes typed text
    reach the group's words by these commands.
* **A shape reached through a group keeps the line or the fill it does not draw.** A member is *reached through a
  group* when the command named a group it is in and did not name the member itself. A member that is named too is a shape named,
  whatever else is named.
  - Where its `LinePattern` (or its `FillPattern`) reads 0, **the command writes the colour and leaves the pattern**.
    do not make it solid, and `pattern` (or `fill_pattern`) does not put a pattern on it: 0 is still written.
  - A colour put as `default` does not hand the pattern to the theme. A gradient does not make the pattern solid, and a
    Quick Style does not write the pattern cell as `THEMEVAL()`.
  - So the name of a BPMN event, which is a member that draws no fill and no line, stays text. A line colour on the figure draws no
    square round an event or a gateway, and no second rectangle in a task, and a fill does not cover the figure's markers.
  - The same colour put on the member by its `ID` makes its line solid.
  - Groups a person made with Group are the same: a member that has no line keeps none when the group is given a line colour.
  - A member made without a fill on purpose (the open frame of a combined fragment, which lets the lifelines show) is such a member
    too. A fill put on the figure fills what is filled, and the frame is filled by naming it.
* **A member reached through a group whose `FillForegnd` is the formula `LineColor` is left by every fill setting.** Such
  a mark is filled with its own line colour: the dark markers of the BPMN stencil, a throwing event's marker, a send task's envelope,
  an output's arrow.
  - The fill settings are `fill`, `fill_pattern`, `fill_background`, `fill_transparency`, a fill gradient and a Quick Style's fill
    cells.
  - Its fill is its line, and a line colour put on the group reaches it. So the envelope is as dark as the outline and changes colour
    with it: a throwing event's marker must be dark.
  - Named by its `ID`, the mark is filled as any shape is, and the formula is replaced.

## Tab stops

* **A text holds one list of stops: one `Tabs` row.** `text.format {tabs}` writes the list into the first `Tabs` row the
  shape's text names (row 0 when it names none). It makes every `Tabs` marker of the text name that row, and takes out each other row
  the text named that holds stops. A row of the shape's own is removed; a row a master or a style gives is deleted here with `Del`.
  - A text that names one row is written in place. With no stop every row goes out, and the markers stay.
  - A row that already holds the list, in a text that names one row, writes nothing (no undo step).
* `tabs_add` keeps each row of the text and gives it the stops, as its parameter says.
* **A group has a `Tabs` row of its own.** `text.settings` answers its `tabs` from it: the stops of its own text at its
  first character, none when it holds no row. The other boxes of the Text dialog (Font, Paragraph, Bullets, Text Block) answer the
  group's first member.
  - **`tabs` on a group goes to the group itself and to every shape inside it, at every depth**, groups and shapes with no words
    included. Every other format keeps the shapes.
  - So the group and each member then hold one row with the list alone, in one undo step.
  - The walk's limits hold: 20,000 shapes, a member with `LockFromGroupFormat` passed over with what it holds, and a member on a
    locked layer refusing the call.
  - **`tabs_add` on a group** makes the group's own stops with these the whole list of the group and of every shape inside it. A stop
    at a place the group holds takes that stop's place. It refuses in words that name the group when that is more than 60 stops.
  - A shape named that holds no members keeps. A shape inside two groups named takes the list of the first named.
  - A member that is a group, and a member with no words, take the list as the others do.
* **The Text dialog changes each shape's stops slot by slot.** `text.format {tabs_slots: {from, to}}` is the slot
  law its parameter states: `from` is the list the Tabs tab opened with, `to` the list at OK, and a shape takes `to`'s stop only in a
  slot that changed.
  - Every shape the call reaches is walked as for `tabs`. A shape's own stops are those of the first `Tabs` row its text names, and
    the whole list is then written, so a text with several rows ends with one.
  - Examples: [2 in] to [2 in, 3 in] gives a rectangle that held 1 in the stops 1 in and 3 in. [2 in] to [0.5 in, 2 in] gives a
    rectangle that held 1 in the stops 0.5 in and 2 in. A group's list [] to [5 in] gives the group, its members and a free
    rectangle that held 4 in the stop 5 in alone. A shape holding 1 in and 7 in under [2 in] to [3 in] holds 3 in and 7 in.
  - A Remove, a Modify and an Add of 1 in Right in one OK give every shape the list at OK.
  - A shape with more stops than the dialog's list keeps its stops past the changed slots.
  - The call never passes the longest of the three lists, so 60 stops are never exceeded. A file's row that names more than 60 refuses
    the call in words that name the shape, nothing changed.
  - The stops of each list are checked as `tabs` checks them. `tabs_slots` is refused beside `tabs` or `tabs_add`.
  - One undo step, named by the caller: the dialog's OK sends Character Properties.
* **The Text dialog's list.** For shapes whose stops differ, the list shows the first selected shape's stops (after a rubber band, the
  backmost's). A selected group is one shape whose list is its own stops. OK sends `tabs_slots` whenever its list ended other than it
  opened, and nothing when they are alike. Remove All of shapes whose stops differ, on a list that opened empty, sends `tabs`: the one
  list for every shape.

## The whole text or a range

* **Whole text.** `text.format` without `start` and `end` changes every row the text names: every `cp` for the Character cells, every
  `pp` for the Paragraph cells, or row 0 when it names none.
  - It changes the rows of the master's text when the shape has none of its own.
  - A shape with no text at all gets row 0, for the text typed in it next.
* **A range.** With `start` and `end`, only those characters change. The range is of **one** shape that is not a group, or of a group
  that shows words of its own. The numbers count characters as `shape.set_text` counts them: not the fields, from 0,
  `end` not in the range.
  - A range past the text, `start` above `end`, and a range of several shapes are `BadParams`. So is a range of a group that shows no
    words of its own: "a group holds no characters of its own: name a shape inside it".
  - A point (`start` equal to `end`) formats no character; `align` still takes the paragraph it is in.
* **Formatting a range** splits the runs and paragraphs the range starts or ends in at its ends, and every marker and
  field stays. The rule for typing is another.
  - The part of a run before the range keeps its marker. The part inside gets a `cp` of its own and an added row: a copy of the cells
    the run's row resolves to, with the change.
  - The copy holds formulas as written, values as saved, and units kept. It includes the style chain's and the master's cells, as a
    row of another `IX` inherits nothing by its key.
  - The part after the range gets its own `cp` and an added row, a copy unchanged.
  - A run the range covers whole keeps its row, which is changed in place, and no marker is added.
  - A text with no `cp` has row 0 from its first character. `cp` 0 is written out when a split needs it, first, and `pp` 0 after it
    for a paragraph split.
* **A split writes every row the text names as a row of the shape's own.** A reader that takes the first row of a shape for run 0, as
  LibreOffice does, reads a text wrongly when a style supplies its row 0 and the file holds rows 1 and 2 only. A rectangle of the
  stencil, `Hello world`, with `lo` made bold, showed `Hell` bold.
  - A row that stays where it is, is not in the range and is the shape's own already, is left alone.
  - A row in the range that stays is changed in place.
  - Every other row (added, moved, or one a master or a style supplies) is written whole: a copy of the cells its run's row resolves
    to, with the change.
  - A row that holds a `GUARD` cell the added cells do not hold the same is a refusal: a write of a guarded cell.
  - **A row so written past the first holds every cell of [a whole text row](file.md).** A cell the copy lacks, because nothing on
    its run's way says it, is given the value the renderer assumes. A reader of the file takes nothing for a row of `IX` 1 or more
    from the styles.
* **Numbering, in two cases.** Both write every named row. The unit is a text of `cp` markers; the same holds for `pp` and `Paragraph`.
  - **Text order.** The text's first marker names row 0, and **no master or style holds a row of the section at `IX` 1 or above**
    for the shape. That is about 99 texts in 100. The **rows** are then numbered 0, 1, 2 in the order they first appear in the text,
    and each marker takes the number of its row.
  - Rows are renumbered, not markers. Markers that name one row go on naming one, so 320,000 markers that name one row write one row
    and not 320,000. Every row takes the cells of the run it is on.
  - A split in any run, formatting `lo` then `H` then `w`, keeps `cp` 0, 1, 2, 3 in the order of the text. Rows that were named and
    are past the last number are taken out of the section, all of a section's rows in one pass.
  - Whether a master or a style holds such a row is answered **from the rows the command has found already, with no copy of the
    document**. It looks for a row of the shape's effective rows at `IX` 1 or above with a cell a master or a style would give if the
    shape held none of its own. It also looks for any row of the root style at `IX` 1 or above, which the copy of a row takes for
    every shape. So the answer agrees with the rows that are copied.
  - **Next free**, otherwise. A row a master or a style holds at `IX` 1 or above may be named by a marker, and a row of the shape's
    own at that `IX` is merged with it, so no row is moved.
  - An added row then takes **the next `IX` above every row of the section the shape resolves** and every row the text names, up to
    65,535. That is text order only when the split is in the last run. A reader that follows the `IX` as written reads it right
    whatever the order; one that reads rows by position, as LibreOffice does, does not.
  - A text whose first marker is not row 0 is in this case too: moving its cells to row 0 would merge them with the style's.
  - **No more rows than a section numbers.** A text that names more than 65,536 rows is **refused** where it would be written, in
    the words "the text has too many runs or paragraphs (rows are numbered up to 65535)". A split needs a number above the highest,
    and there is none. A format of the whole text writes a row for each row named. Nothing is planned before the refusal.
* **A row written whole holds every cell the command writes** (`Font`, `Size`, `Style`, `Strikethru`, `Color`, `HorzAlign`, as the
  call names them). Each holds what its source row resolves to, or the cell's default when that is nothing: `Font` 0 (no face),
  `Style` 0, `Strikethru` 0, `Color` 0, `Size` 12 points and `HorzAlign` 1. A reader that carries a cell from one run to the next that
  lacks it, as LibreOffice does, then shows the row as it is. A row left alone or changed in place is not filled in this way.
* A row that a run in the range shares with a run outside it (two markers naming one row) is not changed for both: the run in the
  range is pointed at a copy.
* **Where a marker goes.**
  - A run starts at the first character of the range, after the fields and markers between it and the characters before. A field
    there stays with the run before.
  - A run starts after the range's last character, before the fields and markers after it, unless a marker is there already.
  - A paragraph starts right after the line break that ends the one before, so a field after the break is the next paragraph's.
  - A field at the edge of a range is in the run it is in, whatever the range says. A field inside it is formatted with it.
  - Neighbouring character parts are joined again.

## What `shape.formatting` reads

* **`shape.formatting`** reads what the cells resolve to **as the renderer reads them**: inheritance, then the root style for a shape
  with no style link, then `calc`'s answer for a theme marker, then the root's cell when the theme cannot answer. So the controls
  show what the picture draws.
  - The colours are `#rrggbb`, or `none` for a pattern of 0.
  - `pattern` and `fill_pattern` read **a fraction as 1**. A line pattern of 2.5 is drawn solid, and a fill pattern of 2.5 paints the
    foreground, so the controls show the solid line and the solid fill.
  - `weight` and `size` are in points, and `rounding` in paper inches.
  - `font` is the face of the first run, named by the rule **The face shown**, and never `null`. The first run is the
    row of the text's first `cp` (row 0 when there is none), and the paragraph the row of its first `pp`.
  - `align` is `center` when no cell says. 3 is `justify`, 4 `distributed`, and a number past the list `left`. `valign` 3 and more
    is `top`.
  - It is a query: nothing is changed or journaled.
* **The face shown.** `font` names **the face the renderer draws the run in**, so the window's Font box is never blank
  for a shape with text. **One function reads it for both**: the renderer's own reading of the run's face, which its layout calls
  too. So the query and the picture cannot read different cells.
  - It is the `Font` cell of the run's `Character` row, found through the shape's own cells, its master and the style chain.
  - Where the cell holds the theme's marker, it is the theme's font, which `calc` answers by running the cell's own `THEMEVAL`
    call. A theme that cannot answer, or no theme, leaves the root style's cell.
  - **A `Font` of 0 or empty names no face**, whether the shape, its master, a style or the root style holds it. Neither the
    root style's `Font`, the font table nor the theme stands in for it. The run is drawn, and measured by `TEXTWIDTH` and
    `TEXTHEIGHT`, in the default face described below, and the cell stays 0 on save.
  - A shape with no `Font` cell anywhere inherits the root style's.
* **The name is the document's or the theme's, as written.** `Calibri` stays `Calibri` where Carlito draws it: the cell and the font
  table stay as they are. A name no face on the machine has is still the name.
* **When no cell names a face**, the renderer asks its font database for the default of an unnamed run. That is the first of Carlito,
  Calibri, Liberation Sans, Arimo and Arial the database holds, each open twin before the face it matches. Else it is a face whose
  name says it is sans, else a bundled face. `font` is the family of that face.
  - That is a name of what is drawn, and **depends on the faces the machine has**, as nothing in the document names one.
  - `shape.formatting` asks **the database the application shares with the engine**, the one its renderer draws in, **when it is in
    hand, and never waits for it**. The scan of the machine's faces can take seconds.
  - While the scan goes, and when nothing is shared (a library, a test, the control channel with no window), it asks the **bundled
    faces**, the same on every machine.
  - **A view read while the scan was going names the bundled default (`Ubuntu`), and the window reads it again when the scan
    ends.** While the scan goes, the window asks for a frame every tenth of a second. Its view of the selection's format is read
    again when the faces come in hand, so the Font box names the machine's face (Carlito) as soon as the scan ends, with no
    change of the selection.
  - The default is asked of the database once for all the runs and shapes of a call.
* **Faces compared for `mixed`.** A face is compared in any case, as matches faces. An unnamed run is compared as the default it
  is drawn in. A run that names nothing and one that names the default's family draw alike, and are one value. `null` is answered only
  where even the default has no name: a database with no face at all.

### What a range shows

`shape.formatting` with `start` and `end` answers for **the characters of that range** of one shape that is
not a group, or of a group that shows words of its own. The window's Bold, Italic, Underline, Strikethrough, font,
size and colour boxes show the state of the characters selected by it.

* `ids` names one shape. Several, a repeated one, and a group with no words of its own are `BadParams`, as for `text.format`.
* The offsets are `text.format`'s: counted in characters (not bytes, so no offset falls inside a multi-byte character), fields not
  counted, `end` not in the range. A range past the text or reversed is refused **in the same words and by the same check**.
* A shape with no text of its own has no characters, so only `0` to `0` is within it.
* The entry is the shape's as without a range: id, fill, line, weight, pattern, arrows, rounding, `valign`. It holds the face, size,
  bold, italic, underline, strike, colour and alignment of the **runs and paragraphs the range touches**. It holds a list `mixed`,
  always there with a range, and `[]` when nothing is mixed.
* **Mixed.** A property is `"mixed"` when the runs differ in it, and **one value** when they agree, whatever their rows.
  - Two rows that hold the same face (compared in any case), the same size (to a millionth of a point, as the reply shows it), the
    same colour, strike or alignment are one value.
  - `Style` is read **a bit at a time**. So runs holding 5 (bold, underline) and 6 (italic, underline) are mixed in bold and italic,
    and agree on underline.
  - `mixed` names the mixed ones in the order `font`, `size`, `bold`, `italic`, `underline`, `strike`, `color`, `align`.
  - **A face may be called `mixed`, so a program tells a mixed font by the list and not by the word.** The value that `mixed`
    replaces is not given.
* **Which runs.** A run is read when it holds a character of the range, by `cp` markers as `text.format`'s split reads them. A text
  with none is one run in row 0, and markers that name one row are one row.
  - A run with no character is read only when it holds a **field** and stands strictly inside the range. The field shows text in
    that run's formatting, and `text.format` changes it with the range.
  - A field at the edge of the range is in the run it is in, as, and its run is not read. An empty run with nothing
    in it shows nothing and is not read.
* **A point** (`start` equal to `end`) answers **the run before it**: the run of the character the point stands after. At the start of
  the text it is the run of the first character.
  - That is the run that typing there joins, so the window's controls show what the next character typed
    would be. In `ab|cd`, with the runs `ab` and `cd`, the point 2 is the first run's and the point 3 the second's.
  - A text with no characters takes characters after its leading markers and ahead of any field. So a point there reads the last
    `cp` (and the last `pp`) among the markers that open the text, or row 0 for a kind with none.
  - A shape with no text reads row 0, which is what it reads without a range.
* **The paragraph** is the one `text.format` takes for `align`: the paragraphs from the line break before the range's first character
  to the line break that ends its last.
  - A point is in the paragraph it stands in, which after a line break is the next one. So the point just after `one\n` reads the
    second paragraph's alignment, though the run it reads is `one\n`'s.
  - A point after the final line break of the text, where the paragraph has no characters, reads the row of the last `pp`, or row 0
    with none.
  - The paragraphs are read by their `pp` markers as the runs are by `cp`, and alignment is mixed when they differ.
* **Cost.** One walk of the text's parts stops at the first marker at or after the end of the range; a part's characters are counted,
  not looked at. Each *distinct* row the range touches is read once, so a text of 200,000 markers that name two rows reads two. No row
  is read after every character property is mixed, as the rest cannot change the answer.

## Formatting from the window

The Home tab's Font, Paragraph and Shape Styles groups and the keys send the commands of this page through **the window's own
commands**. They name the selection and the page on view, and send one engine command each: `format.shape` (`shape.format`),
`format.text`, `format.toggle` and `format.size` (`text.format`), `format.options` (opens the Format Shape pane) and `format.painter`.

* They are listed by `engine.commands` with the engine's, and are one undo step each.
* They cannot run while nothing is selected, but for [formatting with nothing selected](#formatting-with-nothing-selected). The word
  of the refusal is the tooltip of the control.
* A control shows the state of the selection from `shape.formatting`, read once for each revision of the drawing and each selection.

### The Format Painter

`format.painter {on?, keep?, to?}` picks up the look of the first shape selected, as `shape.formatting` answers it, and
turns the painter on. The painter is a mode of the drawing area beside the tools: the next press on a shape paints it, and the painter
turns itself off.

* **What it picks up for `shape.format`:** `fill`, `line`, `weight`, `pattern`, `begin_arrow`, `end_arrow`, `rounding`, the
  transparency of the fill and the line, a hatch or stipple with its ground, `line_cap` and `compound`.
* **For `text.format`:** `font` where the cells name one, `size`, `bold`, `italic`, `underline`, `strike`, `color`, `align` and
  `valign`.
* **The gradients** go by `shape.gradient`, and **the shadow** by `shape.shadow`. A source with no shadow takes the shadow away.
* **The reflection, glow, soft edges, bevel and 3-D rotation** go by `shape.reflection`, `shape.glow`, `shape.soft_edges`,
  `shape.bevel` and `shape.rotation_3d`. A source with no effect of one of the five takes that effect away too.
* **A cell of the shadow or of an effect that calls `THEMEVAL()` is painted as a link**, not as a constant: `shadow_theme` and
  `effects_theme` go as the `theme` of each effect's command. A cell held as a constant is painted as a constant.
* **The sketch the source draws** goes by `shape.sketch` with `only`, and its seed never does.
* **One paint is one undo step.** `shape.format`, `text.format`, `shape.gradient`, `shape.shadow`, the five effects' commands and
  `shape.sketch` run as one `command.batch`, labelled "Paste Format".
* `keep: true` (a double click on the button) keeps it on until Escape, the Pointer Tool or another tool.
* `on: false` puts it down.
* `to` paints those shapes of the page on view as a press on each would, and needs the painter on.
* With two shapes or more selected, the first is the source and the others are painted at once. No mode is left on, unless `keep`.
* A shape that is a member of a group is not copied from (refused in words). A press on a member paints the group it is in, as
  `shape.format` formats a group through the shapes inside it.
* A press on the bare page paints nothing and starts no rubber band. Escape before a press puts the painter down, and leaves the tool
  and the selection as they were.
* It is enabled with a shape selected, or while it is on, as it can always be put down. Its key is Ctrl+Shift+P.
* `formatPainter` in the window state is `{keep, from}` while it is on, and null otherwise.
* `format.options {tab?}` opens the Format Shape pane on `Fill & Line` (the default) or `Effects` for the shapes selected. It waits for
  a selection as `format.shape` does. Fill Options..., Line Options... and More Arrows... are this command, so the Fill and Line
  buttons are not woken by them.

### What the controls show

* `shape.formatting` answers for each shape and has no summary of several. So a control that shows a value (the Font and
  Font Size boxes, the swatch under Fill, Line and Font Color) shows it when every shape selected has it. It shows nothing when they
  differ: a blank box, or a bar with a slash through it.
  - A toggle (Bold, Italic, Underline, Strikethrough) and an alignment button are pressed when every shape has it. They are **half
    pressed** (the outline and no fill) when some do, and not pressed when none does.
  - **A press on one that is not pressed in full turns it on for every shape.** A press on one that is pressed in full turns it off
    for every shape.
  - Only the first 1,000 shapes selected are read.
  - A colour that paints nothing (`FillPattern` 0) is shown as a bar with a slash, and chosen again with **No Fill** or **No Line**.
* Increase Font Size and Decrease Font Size (Ctrl+Shift+> and Ctrl+Shift+<) go to the next size of the list 6, 7, 8,
  9, 10, 11, 12, 14, 16, 18, 20, 24, 28, 32, 36, 40, 48, 60, 72. They step above (below) the size of **the shape selected first**,
  and every shape selected gets that size.
  - Past the list the step is a point down, to 1, and 12 points up, to 1,000.
  - The Size list offers the same sizes, and a box that takes any size from more than 0 to 1,000 points.
* **A text box open.** A format applies to the characters selected, or to the whole block when the box was only clicked.
  `format.text`, `format.toggle`, `format.size` and `format.shape` first send what was typed.
  - The characters selected in the box go with the command as `start` and `end`, counted as `shape.set_text` counts them.
  - **A caret with nothing selected formats the whole text of the shape.**
  - The box is opened again on the same characters, so that the person goes on typing.
  - **A press on the ribbon's body, or on a menu, a palette or a list floating over the drawing, does not end the edit.** A press on
    the drawing area, the Shapes window, the status bar or the tabs does.
* **What the controls show with a text box open.** The Font group reads **`shape.formatting` with `start` and `end`**
  for the characters selected in the box. For a caret with nothing selected, it reads the run before it: a point,
  and at the start of the text the first character's run.
  - Bold, Italic, Underline and Strikethrough are pressed when the runs of the range all have the style, and not pressed when none
    does. They are **half pressed when they differ**, by the `mixed` list of the answer, not by the word `"mixed"`, which a face may be
    called.
  - The Font and Font Size boxes show the value, or **nothing when it is mixed**. The Font Color bar shows the colour, or the slash.
  - The alignment buttons show the paragraph's, or none when the paragraphs differ.
  - **A press on a mixed toggle turns it on**, and a press on one that is on turns it off. The value is worked out
    after what was typed is sent, from the same range read again.
  - Increase and Decrease Font Size step from the size the box shows: the first run's when the sizes differ.
  - **A caret shows the run before it, and a press still formats the whole text**, with the value that run gives. This is the one
    place the control and the effect differ.
  - While characters typed have not been sent, the drawing has not the characters the offsets count, so the state read last is kept.
  - With no box open, or a selection of shapes, the controls show the first run of each shape.
* What the ribbon map does not list is DiaCraft's, and its captions are marked as such (`confirmed` false):
  - the palette: ten greys, five rows of ten hues, made in code, and a box for any `#RRGGBB`;
  - the weights: 1/4, 1/2, 3/4, 1, 1 1/2, 2 1/4, 3, 4 1/2 and 6 points;
  - the dashes: the solid line and the 22 patterns, each drawn as it is;
  - the line ends: eight of the 45, for the begin and the end;
  - Align's six items, and Rotate Shapes' five.
  - The Font list holds the machine's families, found **on a thread of its own** the first time it opens. The list says "Loading
    fonts" until they arrive. It takes a name typed in its box that no font has.

### Bullets, indents, Change Case and text direction

The Paragraph group's Bullets, Decrease Indent, Increase Indent and the three text direction buttons, and the Font group's Change Case
menu, send `text.format` through `format.text` and `format.toggle`. Each shows the state of what it acts on, and is one undo
step.

* **Bullets** is a split button. Its icon is `format.toggle {what: bullets}`: `bullet` 1, or 0 when every paragraph has one, and half
  pressed when they differ.
  - Its arrow opens the marks: None, Round Bullet, Circle, Square, Hollow Square, Diamond, Arrow and Check Mark, the seven of the
    bullet table. The ids and the captions are DiaCraft's.
  - The row of the mark the paragraphs have is marked.
* **Decrease Indent and Increase Indent** are `format.text {indent}`.
* **Change Case** is a menu of four rows: Normal, All Caps, Capitalize Each Word and Small Caps. The Text dialog's Case box says
  Initial Caps for the third. The row of the case the letters show is marked.
  - **Ctrl+Shift+A** and **Ctrl+Shift+K** turn All Caps and Small Caps on or off: `format.toggle {what: all_caps}` and
    `{what: small_caps}`, which choose that case or Normal.
* **Left-to-Right and Right-to-Left** are `format.text {direction}`, and show the paragraph's direction. A paragraph turned right to
  left mirrors ([text direction](#text-direction)).
* **Vertical Text** is `format.toggle {what: vertical}`: the block's `TextDirection`, on or off.
* The three direction buttons are always drawn, though they may be shown only for complex-script or Asian text.
* **With a text box open** the buttons act as the others do. The characters selected get the case, and the paragraphs they
  are in the bullet, indent and direction. A caret and no selection formats the whole text. The block gets the vertical text, the text
  is not rewritten, and the box stays open.
* The Text dialog has its Bullets tab and its Case box, and no Vertical Text box: the ribbon is the only way to it. A text box being
  typed in is laid out across, whatever `TextDirection` says, and the page shows it down.

### The Line menu and the Fill & Line tab

* The Line menu's Weight and Dashes lists end in **More Lines...**, which sends `format.options` with the section
  `Line`. The Format Shape pane opens on Fill & Line with the Line section open. No undo step or cell is written.
* The Arrows list begins with thirteen rows, `ArrowPair1` to `ArrowPair13`. Each is one
  `format.shape {begin_arrow, end_arrow}`, so a choice is one undo step and both ends change together. The sizes of the ends stay as
  they are.
  - A row is marked while every shape selected has both of its numbers, and no row is marked when the shapes differ.
  - The pairs (begin, end) are (0, 0), (0, 3), (3, 0), (3, 3), (0, 4), (4, 0), (4, 4), (0, 13), (13, 0), (13, 13), (10, 4),
    (10, 10) and (22, 4), DiaCraft's own thirteen.
  - The two lists of 46 ends stay below them.
* The Fill & Line tab's two sections each have a heading that folds or opens that section, and sends no command. Both
  start open, and the folds last while the program runs, as the Effects sections' do.
* `format.options {section: "Fill" | "Line"}` opens one section and leaves the other as it is. The Line section's
  fields run Color, Transparency, Width, Compound type, Dash type, Cap type, Rounding presets, Rounding size, Begin Arrow type, Begin
  Arrow size, End Arrow type, End Arrow size. The size classes are named Very Small to Colossal.
* A **Transparency** box (fill, line, pattern and gradient stop) and the **Position** of a stop have a minus and a plus
  button. They change the number by 1, to hundredths of a percent, held to 0 and 100: 99.5 and plus is 100.
  - Each press is one command and one undo step.
  - The buttons show only while the shapes agree on the value.
* **Direction** of a linear gradient lists the eight directions and sends `format.gradient {angle}`. In degrees
  clockwise from the right, they are To the right 0, To the bottom right 45, To the bottom 90 and To the bottom left 135. Then come
  To the left 180, To the top left 225, To the top 270 and To the top right 315.
  - Another angle shows Custom.
  - The gradient's Angle box shows degrees with the sign °.
* **Rounding presets** are lengths on paper.
  - Where the page's ruler is in inches, feet or another unit that is not metric, they are None, 1/16, 1/8, 1/4, 3/8 and 1/2 in.
    Where it is metric, they are None, 1, 2, 4, 6 and 10 mm.
  - A choice sends `shape.format {rounding}` in inches of paper to six places. The engine turns it into the drawing's length by the
    page's scale, so 1/8 in at 1/4 in to 1 ft is 6 in in the drawing.
  - The list names the preset the shapes have, and is blank for any other length.

## Formatting with nothing selected

`document.next_format` and `document.next_formatting` set and read what the next shapes drawn take. In a blank drawing, Bold, a fill
colour and a font size are each taken with no shape on the page, each as its own undo step (Undo Bold, Undo Fill Color, Undo Font
Size). The first rectangle drawn after them is red, with its typed "A" bold and 18 pt.

* **The place.** The formatting is a DiaCraft-owned default style held as **ShapeSheet cells in DiaCraft's own data**:
  the child `next_shape` of the `Data` element. It is written as a sheet is: `Cell` elements with `N`, `V`, `U`, `E` and `F`, and
  `Section` elements of `Row`s of them, in DiaCraft's namespace.
  - It holds only what was set: direct cells (fill, line, vertical alignment) and the cells of the rows of the sections a format
    writes. Those are `Character` row 0, `Paragraph` row 0, the `User` row of a dash style, the stops of a gradient, and tab stops,
    at most 512.
  - **It is no style sheet of the drawing**: no other program may list it among the drawing's styles.
  - **No shape is linked to it.** A shape drawn takes a copy of its cells, so a later press never changes a shape already drawn.
  - A file's data is hostile. The read looks at a bounded number of elements, parses the formulas within one budget, and keeps only
    cells a shape takes: no frame cell, no event, no other section.
* **What a press writes.** The press is made on a **probe**: the shape the Rectangle tool would draw, on a page of a copy
  of the drawing. That page has the page's sheet and background page, and no shape. The probe takes the page's theme as a drawn shape
  takes it, and the next-shape style's cells.
  - `format_shapes` and `format_text` format the probe, and every cell of it they changed or added is written into the style.
  - A toggle reads the next shape, and a step of the size or the indent goes from it.
  - A face, or a line end's master, that a press needs is added to the drawing as for a shape.
  - A press that changes nothing on the probe writes nothing, and is no undo step.
* **Which shapes take it.** `shape.draw` (Rectangle, Ellipse, Line, Freeform, Arc, Pencil) gives the drawn shape the cells
  in its own step, after the page's theme.
  - A shape dropped from a stencil, pasted, inserted, or made by the Text, Connector or Text Block tool takes nothing. A path carried
    on with `continue` is no added shape.
  - So after Bold and a red fill set with nothing selected, a Rectangle dropped from Basic Shapes stays white with Regular 10 pt
    text. A rectangle drawn with the Rectangle tool takes both.
* **The undo step's name.** It is the name of the one control the keys belong to:
  - `bold` Bold, `italic` Italic, `underline` Underline, `strike` Strikethrough, `font` Font, `size` Font Size, `color` Font Color,
    `case` Change Case;
  - `align` Align Left, Center, Align Right, Justify or Distributed, and `valign` Align Top, Align Middle or Align Bottom;
  - `bullet` Bullets, `indent` Increase Indent or Decrease Indent, `direction` Left-to-Right or Right-to-Left, `vertical` Vertical
    Text;
  - `fill` Fill Color, `line` Line Color, `weight` Line Weight, `pattern` and `dash_style` Dashes;
  - the arrows, their sizes and the markers Arrows, the transparencies Transparency, `fill_pattern` and `fill_background` Fill
    Pattern, `line_cap` and `compound` Line, and `rounding` Rounding.
  - Keys of several controls make a step named Format, and `label` names it outright.
* **Files.** `.diacraft` holds the whole model. A VSDX file holds the data in DiaCraft's solution part (`solutions/solution1.xml` in a
  file DiaCraft makes), and an `.odg` file in DiaCraft's document file (`DiaCraft/document.xml`). Neither writes a style sheet, a
  common style or anything else another program lists, so another program draws its own shapes as before.
* **From the window.** With nothing selected on the page on view, `format.shape`, `format.text`, `format.toggle` and `format.size`
  send `document.next_format`. `format.size` names its step Increase Font Size or Decrease Font Size.
  - The Font, Paragraph and Shape Styles controls show the next shape's look (`document.next_formatting`): the Font Size box shows 12
    in a blank drawing.
  - Rotate Text, Quick Styles, Effects, the gradients, the shadow, the Format Shape pane and the Text dialog need a selection.

## Transparency, patterns, gradients and shadows

`shape.format` writes the fill's and the line's transparency, the pattern fill, and the cap and compound type of a line.
`shape.gradient` writes the gradient of a fill or a line, and `shape.shadow` the shadow. The renderer draws all of these from the
cells; these commands and the Format Shape pane write them.

* Each is one undo step. A call that would change nothing is none, and does not make the drawing unsaved.
* `shape.formatting` answers, for each shape, `fill_pattern`, `fill_transparency`, `fill_background` (`null` unless the fill is a hatch
  or stipple), `line_transparency`, `line_cap` and `compound`.
* It answers `gradient` and `line_gradient` as `null` or `{direction, kind, origin, angle, rotate_with_shape, stops: [{position, color,
  transparency}]}`, and `shadow` as `null` or `{color, transparency, size, blur, angle, distance, kind}`.

* A transparency is a share on the half-percent steps files hold: 35.3 percent is 0.355. It writes
  `FillForegndTrans` and `LineColorTrans`.
  - Beside a hatch or stipple it also writes `FillBkgndTrans`: the ground has its own.
  - With a gradient on, it writes **the `GradientStopColorTrans` of every stop** of the section the gradient is in, for one
    transparency over the whole shape. That is what the pane's slider does when it shows a transparency for a gradient's stop.
  - A refusal names the key and "from 0 to 100 percent".
* `fill_pattern` writes `FillPattern`. Where the shape had a gradient on, it turns it off (`FillGradientEnabled` 0, its
  rows stay), as a pattern does not paint under a gradient.
  - The gradients 25 to 40 of the old way are `shape.gradient`'s, and refused here in words.
  - `fill_background` is the colour between the marks (`FillBkgnd`); the colour of the marks is `fill`.
* `line_cap` is what files draw: `round` 0, `flat` 1 and `square` 2. The number the file format names square draws a
  flat end, and the one it names extended draws the projecting square.
* A gradient turned on makes the shape paint a fill (or a line) at all: `FillPattern` 0 becomes 1, and `LinePattern`
  0 becomes 1, as a pattern 0 paints nothing whatever else is set.
  - **A member reached through a group that draws none keeps none**.
  - A fill gradient leaves a member filled with its own line colour.
* A gradient turned on with no stops keeps the ones the shape has. When it has none, it is made of two: the colour
  the shape has, and a lighter one (white, or a grey for a colour that is nearly white).
  - Any gradient setting turns it on, unless `on` is false. `on: false` writes 0 where it was on, and leaves the rows.
  - A shape the gradient is not on is left as it is by `on: false`.
* The stops are written **in position order from `IX` 0** as `GradientStopColor`, `GradientStopColorTrans` and
  `GradientStopPosition`.
  - A row of the style or the master that the list does not reach is **deleted here** (`Del`). So a shape that follows the `Theme`
    style, which holds ten rows, keeps no stop it was not given.
  - A row the shape had deleted is brought back when a list needs it.
  - Two to ten stops: a refusal says "from 2 to 10 stops".
  - The layout is `kind` with `origin`, which `FillGradientDir`'s table gives, or `direction` itself.
  - `angle` is degrees clockwise from the right as seen on the page, written in radians.
  - `rotate_with_shape` is a fill's `RotateGradientWithShape`.
  - `target: line` is the same for `LineGradientEnabled`, `LineGradientDir`, `LineGradientAngle` and the rows of `LineGradient`.
* The controls read a gradient section (the shape's, its master's and its styles' rows together) **only when it
  has at most 256 rows**, counted before any row is merged. A file may hold a hundred thousand rows of stops.
  - A longer one reads as a section with no stops, so a gradient fill of such a shape shows the two fill colours. The picture draws
    its first ten rows.
  - A command that writes a gradient writes the stops it is given from `IX` 0, and deletes at most the rows 3 to 9 the shape or its
    style holds.
  - A Quick Style on 5,000 shapes that follow the `Theme` style is one pass and **one commit**, and so are a gradient and a shadow on
    5,000 shapes. One that would change nothing commits nothing.
* **A linear gradient is laid out in the shape's unit box**, and stretched with it.
  - On a box that is not square, the bands lean with the box. At 45 degrees the stops end at half the unit square along the angle,
    and two corners lie past them.
  - A line's gradient is laid out the same way, over the box of the stroked path. A straight line's box, which has no height, runs
    the stops over its length.
  - Radial and rectangular layouts are laid out in the unit box.
  - **Another program's linear or axial gradient read from an `.odg` or a `.fodg` keeps LibreOffice's bands**, square to the angle from
    corner to corner. Its fill cells are as read, and the reader keeps the file's value beside them. An edit of the gradient brings it
    to the unit box, and a save to `.diacraft` or VSDX keeps the look.
  - A gradient of DiaCraft's own read from an `.odg` takes its cells from DiaCraft's data, and is laid out in the unit box. With that
    data lost, the definition's stand-in is laid out as LibreOffice draws it: the same picture.
* **One cell of a hatch is 6 points square on paper.** The spaced hatches (2 to 7) have one line a cell, and the heavy
  and thin close ones (13 to 16, 19 to 23) two. A stipple is one flat mixture, which has no size.
* The pane's Distance (points) and Angle (degrees) are the shadow's offset in polar form. The angle is **clockwise
  from the right as seen on the page**, so 90 is straight down.
  - A theme's own `ShadowDirection` is DrawingML's bearing, clockwise from the right. `ShapeShdwOffsetX` agrees with the distance
    times its cosine, and `ShapeShdwOffsetY` with the negated distance times its sine. So what a theme gives and what the pane shows
    agree.
  - The offset is paper inches along the page's axes, with y up. The blur is paper inches.
* Any shadow setting turns the shadow on, unless `on` is false. `on: false` writes `ShdwPattern` 0, which deletes the
  shadow; the other cells stay.
  - A shadow that is off is made whole from the starting one, with what is given.
  - The starting shadow is black, 60 percent clear, the size of the shape, blurred 4 points, and 4 points away at
    45 degrees.
  - A shadow that is on has **only what is given written**, so a shadow that follows its theme goes on following it for the rest.
  - `on` false and the preset `none` write `ShdwPattern` 0 on the shape even where no shadow shows, so a theme's shadow does not show
    there.
  - A `size` outside 0 to 200 percent and a `blur` outside 0 to 100 points are held to the range. The other numbers outside their
    ranges are refused.
  - A shadow of the page's default (`ShapeShdwType` 0) is given the shape's own type 1, with its offsets and size as it shows them.
* The ten presets are `none`, the starting shadow in each of the eight directions, and `center` (no distance,
  blurred 8 points).
* **A shadow can follow the theme cell by cell.** A cell of the eight of the shadow (`ShdwForegnd`, `ShdwForegndTrans`,
  `ShdwPattern`, `ShapeShdwType`, `ShapeShdwOffsetX`, `ShapeShdwOffsetY`, `ShapeShdwScaleFactor`, `ShapeShdwBlur`) may hold the call
  `THEMEVAL()`. The shape's own, a master's or a style's call is answered by the theme's entry that the shape's
  `QuickStyleEffectsMatrix` names.
  - That entry is in the colour its `QuickStyleShadowColor` names, through the scheme cells it reads (`ThemeIndex`,
    `ColorSchemeIndex`, `EffectSchemeIndex` and the five others).
  - `shape.formatting` says so of a shadow it draws, and of one it does not draw whose `ShdwPattern` is the call (the theme switches
    it off). Its `shadow_theme` is `{cells, quick}`.
  - Its `cells` are the names of those of the eight that hold the call, in the order above. Its `quick` holds the whole numbers the call reads
    on the shape, by the name of the cell: `QuickStyleEffectsMatrix`, `QuickStyleShadowColor` and the eight scheme cells the shape
    finds, from 0 to 65535.
  - It is left out of a shadow that is constants, and of a shadow that is not drawn and whose `ShdwPattern` is not the call.
* **`shape.shadow` takes it back as `theme`**, an object of the same two keys, each optional, and writes it as its parameter says.
  - A cell or number that is not one of those named is refused in words. So are a number that is not whole or is outside 0 to 65535,
    more than 16 of either, and `theme` with `on` false or the preset `none`.
  - It **turns the shadow on**. A cell written as the call holds the marker `Themed` as its value.
  - It **writes no setting a call also gives for a cell named**, so the constants the Format Painter sends go to the cells the theme
    does not answer. The shape then draws the shadow the source draws, and follows later theme changes as the source does. Neither
    draws one once the theme's entry holds none.
  - The same call again is no step. A group is formatted through its members, as for any shadow.
* **The Format Painter passes every effect cell that follows the theme on as a cell that follows the theme.** The cells
  a theme can answer are:
  - the shadow's eight;
  - the glow's three (`GlowColor`, `GlowColorTrans`, `GlowSize`), and the reflection's four (`ReflectionBlur`, `ReflectionDist`,
    `ReflectionSize`, `ReflectionTrans`);
  - `SoftEdgesSize`, and the bevel's eight (`BevelTopType`, `BevelTopWidth`, `BevelTopHeight`, `BevelContourColor`,
    `BevelContourSize`, `BevelMaterialType`, `BevelLightingType`, `BevelLightingAngle`);
  - four of the sketch's (`SketchAmount`, `SketchLineChange`, `SketchFillChange`, `SketchLineWeight`).
* `shape.formatting` gives the ones that call `THEMEVAL()` in `effects_theme`. That is an object with a `{cells, quick}`, like
  `shadow_theme`, for each of `glow`, `reflection`, `soft_edges`, `bevel` and `sketch` that has one, whether or not the effect is
  drawn.
  - The first four of a group are the group's own. It is left out of a shape none of whose cells calls the theme.
  - `shape.glow`, `shape.reflection`, `shape.soft_edges`, `shape.bevel` and `shape.sketch` take their entry back as `theme`. It is
    written and refused as `shape.shadow` writes and refuses its own. A cell of another effect is refused, and `theme` alone is
    enough to call. `shape.sketch` refuses it with `on` false.
* **What a link does to a cell it names.** Where the shape reads the theme in the cell already, nothing. Where the shape holds a value
  of its own and its master or a style calls `THEMEVAL()` there, **the shape's own value is taken out**, as the reference application
  does: the saved file holds no cell of it. Elsewhere the cell is written as the call. A cell that holds `GUARD` is not taken out: the
  call is refused in words, and nothing changes.
* The Format Painter sends each link with its constants, so **a cell the source holds as a constant is painted as a constant**. So are
  the bottom bevel, the depth and the 3-D rotation, which no theme answers.
  - A source whose theme gives no effect leaves the shape painted asking the theme too. Nothing is written where it asks already, and
    both draw what a later theme gives.
* **The sketch.** `SketchEnabled`, though a theme cell, is written as the value the source draws with. **`SketchSeed` is not the
  source's**: the shape painted keeps the seed it holds, or is given the first seed made for it where it holds none.
  - Each of the four amounts goes as the source takes it. One that calls `THEMEVAL()` goes in the theme link. One the source holds
    itself, or through its master, goes as that value.
  - One the source takes from a style goes as that value, named in `from_style`. `shape.sketch` writes it only where the shape
    painted holds a value of its own there, or its master or styles give another.
  - So after a paint on a drawing switched on with `document.sketch`, the shape painted goes on following the drawing's amounts.
  - The switch is the shape painted's own constant, so it stays sketched when the drawing's switch or theme gives no sketch.
  - A source that draws no sketch sends only the sketch cells it holds (`sketch_held`: a switch held as off, its amounts, no seed).
    One that holds none writes none, so the shape painted keeps its own sketch.
* **The shadow of a line with marks at its ends follows the line as it is drawn.** The shadow of the line stops where the
  line stops under each mark, and the marks cast too: their solid parts, their outlines, and the shapes of a custom or decorative end,
  with the widths the line draws them with.
  - The inside of a hollow mark casts where the shape has a fill (`FillPattern` not 0, however see-through). On a shape with no fill
    only the mark's outline casts.
  - The marks are moved, sized, leaned (an oblique shadow) and blurred with the line's shadow, and a blurred shadow counts them in
    what it costs.
  - A line with no marks, and a closed path, cast as before. The shadow of a dashed or patterned line is one solid stroke.
* **What is not painted is not shown** by `shape.formatting`.
  - A shape that paints no fill reads no fill transparency, ground or gradient. One that draws no line reads no line transparency,
    cap, compound type or gradient. One that paints neither reads no shadow.
  - So the look of a text box does not change in a theme variant for what the picture does not draw.
  - A fill of the old way, `FillPattern` 25 to 40, reads as the gradient it stands for.

## Quick Styles

`shape.quick_style` puts a Quick Style of the page's theme on shapes, and `shape.quick_styles` reads the gallery.

* **A Quick Style is two numbers.** One is an entry of the theme's lists: `QuickStyleLineMatrix`,
  `QuickStyleFillMatrix` and `QuickStyleEffectsMatrix`. The other is a colour: `QuickStyleLineColor`, `QuickStyleFillColor` and
  `QuickStyleShadowColor`.
  - The gallery is two grids. The four **Variant Styles** are entries 100 to 103 (the first to fourth of the page's style variant) in
    colour 100.
  - The **Theme Styles** are six rows of seven: row `r`, column `c` is entry `r` in colour `99 + c`, the seven colours of the page's
    colour variant.
  - The font cells are not written.
* A shape without members, inside the shapes named, follows the page's `Theme` style for a family that has no style
  of its own or the root style, as `theme.apply` makes it. An instance follows it through its master's shape.
  The six cells are written.
* Every cell of the line, fill and shadow families **that does not read the theme's marker is written as the call
  `THEMEVAL()`, with the marker as its value**, as the shapes of files the reference application saved hold them. The ten stop rows of
  the fill gradient count, and so do the scheme cells that send a shape to its page (65534).
  - So **choosing a style replaces the colour a person set**, and a shape with a style of its own takes its fill from the theme.
  - A shape that follows the `Theme` style has nothing but the six cells written.
  - A page with no theme, or a drawing with no `Theme` style, is a failure in words: "apply a theme first (Design, Themes)".
  - **The 21 effect cells a theme answers** (glow, reflection, soft edges, top bevel and sketch) are put back on the
    theme the same way. Only those a sheet of the shape holds already with another value are written: a cell held nowhere is not
    added.
  - So No Glow, then a Quick Style, brings a theme's glow back. A shape of a drawing whose styles hold no effect cell gains none.
  - At most 5,000 shapes, the shapes inside the groups named counted. Past it the command is refused in words, and changes nothing.
  - A connector's list holds three entries, so a row past 3 reads the no-theme table.
  - **A member reached through a group keeps the line or fill it does not draw**: its `LinePattern` or `FillPattern` cell is not
    written as `THEMEVAL()`. One filled with its own line colour keeps its fill cells.
* `shape.quick_styles` gives each tile what the first shape selected **looks like in a copy of the document** with
  that style put on it. It uses the same planning as `shape.quick_style`, and no recalculation: a cell that holds the marker is asked
  of the theme as it is read.
  - So a tile shows what a press makes, and the drawing is not changed.
  - It is 46 copies of a document, which is a handful of pointers each, and 46 readings of one shape.

## Files of the look

* The cells ride in VSDX and `.diacraft` as they are.
* In an `.odg` the opacity of a fill and a line is `draw:opacity` and `svg:stroke-opacity`, and a solid fill and a stroke are native.
  **What the ODF styles do not hold natively is carried in DiaCraft's namespaced extension, and named in the save note.** Each effect
  saved in the three formats reads back as it was.
* **An `.odg` says a gradient, a hatch, a stipple and a shadow in ODF's own markup.** It does so for a drawing DiaCraft makes
  and for a shape it adds to a file, and for a gradient or a shadow set on a shape of a file. The cells ride in DiaCraft's data beside
  it, so the drawing reads back as it was.
* **A gradient** is a `draw:gradient` of DiaCraft's own in `office:styles`, named by its layout, its angle and its stops
  (`DiaCraft_20_gradient_20_...`), so the element is made from the name.
  - `draw:angle` is 90 degrees less the cell's angle. LibreOffice turns it counterclockwise from a start at the top, and reads a
    number with no unit as degrees.
  - **A linear gradient is written for the box of its shape.** `draw:angle` is 90 degrees less `atan2(W sin a, H cos a)`,
    and each stop sits at `0.5 + (p - 0.5) / (|cos a| + |sin a|)`. So LibreOffice draws the unit box.
  - A resize that changes the name writes the gradient again under its name. 0, 90, 180 and 270 degrees are written as the cells say.
  - The colours of a radial or rectangular gradient run from the outer edge in: the last stop is `draw:start-color`.
  - The stops beyond two, or not at 0 and 1, are `loext:gradient-stop` children, the one form LibreOffice reads. It reads no
    `svg:linearGradient`.
  - The path layout (13) is written as the rectangular one from the centre.
  - A layout from a corner or the middle of an edge has its stops at twice or 1.58 times their places. LibreOffice ends such a
    gradient at half the distance to the far corner.
* **A hatch** (patterns 2 to 7, 13 to 16 and 19 to 23) is a `draw:hatch` named by the pattern and the colour of its marks, over the
  ground of `draw:fill-color`.
  - `draw:rotation` and `draw:distance` follow the lines the renderer draws, in the cell of 6 points.
  - LibreOffice draws every hatch line hairline thin, so the heavy bars of 13 to 16 are lighter there.
  - **A stipple** (8 to 12, 17, 18 and 24), which the renderer draws as one flat mixture of its two colours, is that colour.
* **One `draw:opacity` is the share of the marks.** The reader gives `FillBkgndTrans` the same share only where the fill is a hatch
  over its ground. A solid, an empty and a gradient fill read back with the ground's cell the style gives. So a `FillBkgndTrans` the
  model holds beside such a fill rides in DiaCraft's data and comes back, equal to the marks' share or not.
* **A shadow** is `draw:shadow`, its colour, `draw:shadow-opacity` (the complement of the share), its offsets, and `loext:shadow-blur`.
  - The offsets' y runs down in the file and up in the cell.
  - The blur written is four thirds of the cell's blur: DiaCraft's deviation is the blur over 1.5, and LibreOffice's about half its
    blur.
* **The shadow said is the one the shape shows.** Each of its cells comes from the shape's own cell, else its master, else a style
  sheet. Where `ShapeShdwType` is 0, the offsets are the page's. A shadow that is inner by any of them is written hidden.
  - A style sheet's cells reach another program as the file's styles do. A shape written without a link to the sheet takes them as
    its own, and they come back as its own cells. A sheet that stays the parent of the shape's style says them itself.
  - A shadow read from an `.odg` and not edited is written again as the file had it.
  - DiaCraft's data keeps the shape's own cells, and names as gone a cell the markup gives and the shape does not hold. So DiaCraft
    reads its file back as it was, and a shape that follows its master still does.
  - **A shadow another program changes wins on reopening.** Each of these items is stamped by the shadow the markup says, lengths on
    a grid of 0.01 mm, and is dropped when that shadow changed.
  - A save into a file writes a shape's shadow again when the shape's own shadow cells changed.
* **What ODF has no form for stays in the data:** a stop's transparency, a shadow's size and any type but 1,
  `RotateGradientWithShape`, a line's gradient, the exact angle, a cap and a compound line.
* **Another program's gradients, hatches and shadows stay as they are.** A hatch or a stipple set on a shape of a file is not written
  as a display form until the file is saved from the model: the shape's fill stays the marks' colour.

## The Format Shape pane

* **Fill** has **No fill, Solid fill, Gradient fill and Pattern fill**, and under the kind the shapes have:
  - for a solid fill, the colour and a transparency: a number box in percent over a slider;
  - for a gradient, the layout, the angle or the place it starts from, a bar with a handle for each stop, Add stop, Remove stop, the
    colour, position and transparency of the stop selected, and Rotate with shape;
  - for a pattern, the grid of the 23 patterns (DiaCraft's own artwork: lines, grids and dots), the colour of the marks, the colour
    between them and the transparency.
* **Line** has No line, Solid line and Gradient line, the colour, transparency, width, compound type, dash type, cap type, rounding
  and ends.
* **Effects** has the Shadow section: Presets, Color, Transparency, Size,
  Blur, Angle and Distance, quiet while the shapes have no shadow. It has the Reflection, Glow and Soft Edges sections,
  and the 3-D Format and 3-D Rotation sections.
* The window's commands are `format.gradient`, `format.shadow` (also `shadow_color`) and `format.quickStyle`, each the engine's command
  with the shapes selected on the page on view.
  - `format.gradient` also takes the edits of one stop: `stop`, `stop_color`, `line_stop_color`, `stop_position`,
    `stop_transparency`, `add_stop` and `remove_stop`, which send the whole list of stops.
* **A slider that is dragged shows its value on the page as it goes, and is one undo step.** Each frame of the drag
  takes back the step the last frame made, and makes it again with the value, while the drawing is as the last frame left it.
  - A frame whose value changes nothing (a drag back to where it began) makes no step, and the step it took back is not kept to redo.
    The next frame then has none to take back. So a drag that ends where it began leaves nothing to undo and nothing to redo.
  - A change in the frame the pointer lets go belongs to the drag.
* Home's Quick Styles opens the two grids. The tile the first shape has is marked, and the page shows a tile while the pointer rests on
  it.
* Fill has Gradient, Pattern and Transparency submenus, and Line a Transparency one. Effects has six sub-menus.
* The Format Painter carries all of these, the theme links and the sketch included.

## Reflection, glow, soft edges, bevel and 3-D rotation

The five effects of the Effects menu beside the shadow. The commands write the cells. The page, PNG, SVG, PDF and print draw them
([how effects are drawn](#how-effects-are-drawn)). In the window, the Effects menu's "No ..." items send all five,
and the sections of the Format Shape pane send each of the five.

| Command | Cells written | Undo step |
|---|---|---|
| `shape.reflection` | `ReflectionTrans`, `ReflectionSize`, `ReflectionBlur`, `ReflectionDist` | Reflection |
| `shape.glow` | `GlowColor`, `GlowSize`, `GlowColorTrans` | Glow |
| `shape.soft_edges` | `SoftEdgesSize` | Soft Edges |
| `shape.bevel` | the thirteen `Bevel...` cells | Bevel |
| `shape.rotation_3d` | `RotationType`, `RotationXAngle`, `RotationYAngle`, `RotationZAngle`, `Perspective`, `KeepTextFlat`, `DistanceFromGround` | 3-D Rotation |

Each takes `ids` and an optional `page`, and is one undo step. A call that would change nothing is none. A call that gives nothing to
set is refused in words.

* A field writes its own cell as a constant.
  - Lengths are in inches on paper, and transparency and size are shares of 1.
  - The angles of the rotation and `Perspective` are in radians. `BevelLightingAngle` is in degrees with no unit: a `DEG` left on the
    cell would read the number as radians.
  - Colours are `RGB(r,g,b)`.
  - A cell `theme` names is the call `THEMEVAL()` in place of the field's constant.
  - A number outside its range is **held to the range**. A value of the wrong kind, or a name that is not in the list, is refused in
    words, and nothing changes.
  - A field of an effect that is off writes its cell and nothing else.
* The bevel names are `none` (0), `round` (1), `relaxed_inset` (2), `cross` (3), `slant` (4), `angle` (5),
  `soft_round` (6), `convex` (7), `divot` (9), `riblet` (10) and `hard_edge` (11).
  - Cutout and Round Convex are the numbers 8 and 12, but no source says which is which, so neither name is taken.
  - The materials `matte`, `warm_matte`, `plastic`, `metal`, `dark_edge`, `soft_edge`, `flat`, `wireframe`, `powder`,
    `translucent_powder` and `clear` are 1 to 11.
  - The lights `three_point`, `balance`, `soft`, `harsh`, `flood`, `contrasting`, `morning`, `sunrise`, `sunset`, `chilly`,
    `freezing`, `flat`, `two_point`, `glow` and `bright_room` are 1 to 15.
  - The order is inferred from the pane's lists, and waits for a measurement.
* `perspective` above 0 on a shape whose `RotationType` is not 2 also writes `RotationType` 2, an oblique type
  (3 to 6) included. A `perspective` of 0 changes no type. A write of a type that is not 2 writes `Perspective` 0.
* `preset: none` writes what takes the effect away.
  - For a reflection, a glow and soft edges it writes the size 0, and the other cells stay. For the rotation it writes the type, the
    three angles and the perspective.
  - No Bevel is `top: none` with `bottom: none`, which writes the two types 0.
  - `reset: true` writes every cell of the 3-D Format or the 3-D Rotation to none: the bevel's depth colour white, and its contour
    colour black.
  - Both write their constants on a shape that holds nothing, so a theme effect of that kind does not show there.
  - Fields given in the same call replace what was written. A Quick Style puts the cells back on the theme.
* Some cells may hold the theme's marker: `GlowColor`, `GlowColorTrans`, `GlowSize`, the four `Reflection` cells,
  `SoftEdgesSize`, the top bevel's three, `BevelContourColor`, `BevelContourSize`, `BevelMaterialType`, `BevelLightingType`,
  `BevelLightingAngle`, and the five sketch cells. Such a cell is worked out from the theme.
  - The entry is the one `QuickStyleEffectsMatrix` picks of the effect list, the connector scheme's for a connector. For a sketch, it
    is the `vt:lineStyle` of the same number, whose `vt:sketch` turns it on.
  - A cell the entry says nothing of reads the root style's, as do the bottom bevel, the depth, `SketchSeed` and the seven 3-D rotation
    cells.
  - A local value beats the theme. A colour that names the placeholder takes `QuickStyleShadowColor`'s.
  - So `shape.formatting` shows a theme's glow or bevel.
  - DiaCraft's own `Theme` style holds the 16 effect cells that are not the sketch's, so this reaches every shape that follows it. The
    page draws a theme's glow, soft edges, reflection and bevel.
* **Presets.** The only preset word is `none`. A gallery tile will be taken when its values are measured; no tile ships with values
  of DiaCraft's own making.
* The five commands write the group's own sheet, not its members'. No member's cell changes, so a member on a
  locked layer, or one with `LockFromGroupFormat`, does not stop the call. `shape.shadow` formats a group through its members,
  so Shadow and No Shadow on a group are seen on the page. Which of the two the reference application does is not
  measured, and all six are to follow it once it is.
* **Locks.** A shape on a locked layer refuses the whole call. A shape with `LockFormat` is passed over and listed in `locked`, and a
  call of only such shapes is refused.
* **What `shape.formatting` says.** `reflection`, `glow`, `soft_edges`, `bevel` and `rotation_3d` are `null` unless the effect is
  active: a size above 0, a top or a bottom bevel other than 0, or a `RotationType` other than 0. Else they are:
  - `{transparency, size, blur, distance}`, `{colour, size, transparency}` and `{size}`;
  - `{top, top_type, top_width, top_height, bottom, bottom_type, bottom_width, bottom_height, depth_colour, depth_size,
    contour_colour, contour_size, material, lighting, lighting_angle}`;
  - `{type, x, y, z, perspective, keep_text_flat, distance_from_ground}`.
  - They are in percent, points and degrees. A bevel, material or light number with no name has `null` for the name.
  - A shape that paints no fill and no line shows no glow, soft edges or bevel. It shows a reflection and a rotation only when it has
    words.
  - A group answers these five with its own cells.
* **Files.** The cells ride in VSDX and `.diacraft` as they are.

### A bevel and a 3-D turn in an `.odg`

ODF has no bevel, but a custom shape can be extruded: given a depth, turned, projected and lit. DiaCraft writes a bevel and a 3-D turn
that way too, beside the effect cells it keeps in its own data, so that another program can show the depth and the turn.

* A shape written as a `draw:custom-shape` with a bevel (`BevelTopType` or `BevelBottomType` not 0) or a
  `RotationType` not 0 gets `draw:extrusion="true"` on its `draw:enhanced-geometry`.
  - The depth is `BevelDepthSize` plus the height of each bevel that is on. The two rotation angles are `RotationYAngle` and
    `RotationXAngle`.
  - `RotationType` 2 with a `Perspective` is a perspective, with a viewpoint made from the shape's larger side. Every other view is
    parallel, straight on but for the oblique types 3 to 6.
  - The sides' colour is `BevelDepthColor`, as the style's `draw:secondary-fill-color`.
  - The lighting and the material give ODF's light and surface attributes by DiaCraft's own tables. A shape that names none writes
    none.
* A save into the file writes the extrusion again only when a cell that makes it changed, or the size of a shape
  seen in perspective. A change of anything else leaves the geometry element as it was.
  - Taking the bevel and the turn away writes `draw:extrusion="false"`, and keeps the other attributes.
  - In an extrusion the file already had, an attribute that no cell of the shape speaks of stays as the file had it. So does every
    attribute of a part (depth, turn, side color, light, material) whose cells did not change.
  - So do the attributes no cell can say, `draw:extrusion-origin`, `-allowed` and `-number-of-line-segments` among them. Save As does
    the same.
* A line, a connector, a one-dimensional shape, and an element of the file that is not a custom shape
  (`draw:rect`, `draw:ellipse` and the like) get no extrusion: their effect cells are in DiaCraft's data only. So are the bevel's
  profile and width, the contour, `KeepTextFlat`, `DistanceFromGround` and `RotationZAngle` of every shape.
* The bevel and the turn are what the shape shows: its own effect cells, or those its theme, its master or its style
  sheet give it, worked out as the drawing is drawn.
  - The shape holds none of them after the save, and DiaCraft's data carries none, so it goes on following them.
  - A change of theme on a drawing read from an `.odg` writes the extrusion again at the next save. A change to a theme that gives
    none writes `draw:extrusion="false"`. A save of nothing changes nothing.
* A custom shape of another program with `draw:extrusion="true"` opens with the effect cells its attributes give:
  `RotationType` from the projection and the skew, the two angles, `Perspective` from the viewpoint, and `BevelDepthSize` from the
  depth.
  - Both bevel types are 0. `BevelDepthColor` comes from `draw:secondary-fill-color`, or the fill colour. `BevelMaterialType`,
    `BevelLightingType` and `BevelLightingAngle` come from their attributes.
  - An attribute the file leaves out has ODF's default. The attributes no cell takes stay as the file has them. A save with no change
    writes nothing.
* In a file DiaCraft wrote, each cell of DiaCraft's data stands while the attributes it made are as DiaCraft wrote
  them.
  - A part another program changed is read from the attributes, with the warning "DiaCraft's data on a shape is left out". The four
    turn cells go together; the depth is the depth read less the bevel heights; the side colour, the light and the material each go
    alone.
  - An extrusion another program turned off sets `RotationType`, both bevel types and `BevelDepthSize` to 0.
  - A length written in another unit is no change.
* An extrusion made from a theme, a master or a style sheet has a record in DiaCraft's data
  (`diacraft:inherited-extrusion`). While it matches, the shape opens with no effect cell of its own, and goes on following them. A
  part another program changed becomes the shape's own cells, and the other parts still follow.
* A drawing that went through a `.diacraft` file writes back the geometry element its `.odg` had. An extrusion written there from an
  inherited bevel is written from the shape's own cells, or turned off, when the shape takes nothing of it from elsewhere. That holds
  also when the theme or the style went away before the last save of the `.diacraft` file: the record says the extrusion is
  DiaCraft's.

### How effects are drawn

* **Glow and soft edges.** Both are worked from the shape's silhouette: its fill whatever its transparency, the visible
  part of its picture, and its line with its ends.
  - A **glow** is that silhouette grown by half of `GlowSize` and blurred by a quarter of it. It is kept outside the silhouette, over
    the shadow and under the shape.
  - **Soft edges** fade the fill, the picture and the line over `SoftEdgesSize` inward from the silhouette's edge. The text stays
    whole, and a bevel or a 3-D rotation leaves them out.
  - A shape that paints no fill and no line has no silhouette, and draws neither.
  - A sketch stands alone: while `SketchEnabled` is on, no shadow, glow, soft edges or reflection are drawn.
  - A PDF, and a printed page, which is written as a PDF, draw both. **An EMF draws neither.**
  - A group's own glow or soft edges are not drawn when the group has no geometry of its own.
* **Bounds.** A size whose blur would reach past 320 pixels is drawn narrower. A frame holds a bounded number and area of such layers,
  one layer at most half of that area. A shape whose outline has more than 20,000 pieces gets neither.
  - While a layer with a blur is made, its mask and the blur's buffers hold about three times the layer's pixels. That too is held to
    the frame's area, so a blurred glow, soft edges or inner shadow is left out from a layer of about 11 million pixels. A glow over the
    whole canvas of a 5K screen is past it.
  - Every one of these is counted in `skipped`: `Glow`, `SoftEdges`, `Reflection`, `Bevel`, `Rotation3d`, `ShadowInner`,
    `BlurFlattened`.
* **Reflection and inner shadow.** A **reflection** is the fill, the picture, the line and the text mirrored across the
  bottom edge of the shape's box on the page, and moved `ReflectionDist` down. That edge does not turn with the shape.
  - It fades from an opacity of 1 less `ReflectionTrans` at that line to nothing at `ReflectionSize` times the height of the box.
    It is then blurred by `ReflectionBlur` over 1.5.
  - It lies behind the shadow, the glow and the shape, and carries no shadow, glow or reflection of its own. Soft edges fade the copy
    as they fade the shape.
  - A shape with no fill, line or picture reflects its text alone. A box of no height has no reflection.
  - An **inner shadow** (`ShapeShdwType` 3) paints, inside the silhouette, what lies outside the silhouette moved by the shadow's
    offsets. It is in the shadow's colour at an opacity of 1 less `ShdwForegndTrans`.
  - That outside is scaled about its centre by `ShapeShdwScaleFactor`, and blurred by `ShapeShdwBlur` over 1.5. It lies over the fill
    and the picture and under the line and the text, and soft edges fade it too.
  - A sketch stands alone here as well. A PDF and a printed page draw both; **an EMF draws neither of the two**.
  - The bounds on a frame's soft layers hold: the mirrored layer and its blur count against them.
  - A group with no geometry and no text of its own draws no reflection.
  - What is left out or drawn narrower is counted in `skipped` as `Reflection` or `ShadowInner`. An effect drawn in full adds no row.
* A PDF, exported or printed, draws a blurred shadow, a glow, soft edges, a reflection and an inner shadow.
  - PDF has no blur, so **a blur is a soft mask made from a picture of it at 300 dots to the inch of paper**. That is the paper of the
    sheet, whatever scale a page prints at, cut to where the blur reaches.
  - For a shadow or a glow it is a grey picture of the cover, whose colour is painted through it. For soft edges and an inner shadow
    it is a picture of the mask.
  - A blurred reflection, which has the shape's own colours, is a picture of them with a soft mask of its own.
  - **Everything else stays vector**: the shape and its text, an unblurred shadow, an unblurred inner shadow, and an unblurred
    reflection, whose fade is a soft mask of an axial shading.
  - The words in a reflection are outlines (inside a blur, pixels), so a search or a copy finds a shape's words once.
  - The bounds on a blur are counted in the pixels of those pictures, so they come sooner than on a screen. A
    blur that would reach past 320 of them (about 77 points of paper) is drawn narrower. That is a shadow's blur past about 38
    points, or a glow or soft edges past about 102.
  - One layer holds at most 16 million pixels (about 180 square inches), and a page, or a sheet of a print, 32 million in all. A layer
    with a blur is left out from about 11 million (about 125 square inches), as making it holds about three times its pixels. Past
    these an effect is left out, and a shadow drawn hard-edged. Each is said in `skipped`.
  - A print counts a byte for each eight bytes of a picture's samples against the most a print may hold.
* **A turned shape is a solid.** A shape whose `RotationType` is 1 (parallel), 2 (perspective) or 3
  to 6 (oblique toward the top left, top right, bottom left or bottom right) is drawn as a **solid**.
  - Its silhouette (fill, picture and line with its ends) is the front face, extruded backward by `BevelDepthSize`. The heights of an
    active top and bottom bevel count in the depth, and their edges are drawn.
  - The solid turns about the pin: `RotationXAngle` about the vertical axis, then `RotationYAngle` about the horizontal, then
    `RotationZAngle` about the view. Each is counterclockwise as a right-handed turn, with x right, y up and z toward the viewer.
  - An oblique view shows the depth toward its corner, at 45 degrees and half length.
  - The walls and the back are `BevelDepthColor`, lit. The front face takes the shape's fill, picture, inner shadow and
    line, lit too. The line keeps its weight on paper, and is unlit.
  - The shadow, glow and reflection are those of the solid, and soft edges are off.
  - Selection, handles, snapping and glue keep the 2-D frame. Faces are plain paths in SVG, PDF and EMF.
  - The solid is built by `craft-effects`, which orders the faces back to front.
  - A shape whose turn and depth change nothing seen is drawn as before: no angle in a parallel view, or nothing deep or lifted in any
    view.
  - `rotation-3d` is said, once a shape, for what is not drawn as the cells say: an unknown type (the shape is flat), and a field of
    view past 120 degrees (drawn as 120). It is said for a solid that comes too near the eye in perspective (flat), and a picture on a
    face seen in perspective. It is said for a depth past 2000 points, and an outline too large to build (flat).
  - A contour is drawn.
* `RotationType` 2 with a `Perspective` above 0 is a view from the eye on the view axis through the pin. 0
  draws exactly as the parallel view, and any other type draws a `Perspective` as 0.
  - The eye is at the distance from which the sphere about the pin that holds the shape's frame and its depth fills the field of
    view: the sphere's radius over the sine of half the field.
  - A point of the solid, inches from the pin with z toward the viewer, is turned about the pin as. It is seen at
    its turned x and y times `eye / (eye - z)`.
  - A straight edge stays straight, so the outline is flattened and each point projected. The front face moves by a homography.
  - The walls are the quadrilaterals of the outline's edges that face the eye: the eye sees a wall from the outer side of its edge.
    The back face shows when the eye is behind the shape.
  - The fill's and the line's outlines are carried by the homography itself. The gradient and the pattern follow the straight map
    that fits the face best at the middle of the frame. So does a picture, which says `rotation-3d`.
  - A field of view past 120 degrees is drawn as 120, and says `rotation-3d`. A solid with a point within a tenth of the eye's
    distance of the eye, or past it, is drawn flat and says so.
  - Faces are plain paths in SVG, PDF and EMF. `craft-effects` is not used, as it turns about the middle of the solid's thickness.
* The text of a shape drawn as a turned solid goes with the front face. In a parallel or oblique view it goes by the
  face's straight map, and in perspective by its homography. So the letters are narrowed as the face is: a 60 degree turn about the
  vertical axis gives half the width.
  - The letters are then outlines, in SVG and PDF too.
  - `KeepTextFlat` leaves the text unturned and at its size, moved to where the middle of its text block is seen, and its letters stay
    text.
  - A face that is seen edge on or from behind shows no text, but kept flat text is still drawn.
  - A reflection copies the text as it is placed.
  - A shape with no fill, no line and no picture has no solid, and its text still goes with the turn.
* `DistanceFromGround` lifts the solid toward the viewer along the shape's own z axis, before the turn about the pin on
  the ground plane. The front face is at that height plus the height of the top bevel, and the back is the depth behind it.
  - Face on in a parallel view, a lift shows nothing. Turned, it moves the face.
  - In an oblique view it moves the face away from the corner by half its length along the diagonal, and in perspective it enlarges
    it.
* **A bevel.** A shape with a bevel type other than 0 on its top or bottom, with a width and a height above 0, is drawn
  as a solid whether or not it is turned. `RotationType` 0 is a parallel view with no turn, in which only the front face and the top
  bevel's bands are seen.
  - **Twelve profiles**, one for each type 1 to 12: DiaCraft's own cross-sections from the outer edge to the flat face, also what the
    pane's tiles draw. A type above 12 is drawn as 12, and a fraction is rounded.
  - The top bevel slopes in from the shape's outline up to a smaller flat face, standing the bevel's height above the shape's plane.
    So a bevel never makes the shape bigger, and the selection frame is unchanged.
  - The bottom bevel slopes the back face's edge in, past the depth.
  - `craft-effects` builds one bevel to a solid, so a shape with two is built as two solids stacked: the bottom one upside down, the
    nearer painted last.
  - In perspective, `craft-effects` builds each part as triangles, unturned. DiaCraft turns and projects their
    corners from the same eye, leaves out those turned away, and paints the rest from the farthest. The line stands on the shape's
    plane, carried by that plane's homography.
  - **Light:** a bevel's faces are the shape's colour (the middle of a gradient's stops, the foreground of a pattern). The front face
    keeps the shape's own paint. Each is lit.
  - **Contour:** `BevelContourSize` is a band of `BevelContourColor` outside the outline of the whole solid, joined round and painted
    behind it. It counts with a bevel or a 3-D turn, and a flat shape with neither has none.
  - The shape's line stands on the outline at the foot of the bevel, and the front face's paint is cut to the front face.
  - `bevel` is said once a shape for a lighting or a material of a number there is none of (drawn as Three Point and Matte). It is
    said for a bevel or a contour on a shape whose `RotationType` is of no known kind (drawn flat).
  - Soft edges stay off under a bevel. Faces are plain paths in SVG, PDF and EMF.
* **Light.** Every face of a solid is lit by where it faces, flat per face.
  - The light is fixed to the viewer, so a turned face is lit by where it then faces. An oblique view lights each face as it is, not
    as its shear.
  - A face shows its colour by `ambient + diffuse × key × max(0, n·l)` for each key light of the rig. It adds a highlight
    `specular × key × (n·h)^shininess`, with h half way between the light and the viewer, in white, or in the face's own colour for
    metal.
  - **Lighting** 1 to 6 are neutral rigs: key 0.75, 0.6, 0.5, 0.9, 0.8 and 0.85 over ambient 0.35, 0.45, 0.55, 0.15, 0.3 and 0.2.
    Each key comes from the upper left, 45 degrees above the face.
  - Lighting 7 to 9 are warm and 10 and 11 cool: key 0.7, ambient 0.35, tinted by DiaCraft's factors 1, 0.94, 0.84 and 0.86, 0.93, 1
    for red, green and blue.
  - Lighting 12 is flat (no key, ambient 1). 13 adds a second key from the upper right, 0.5 each, ambient 0.3. 14 is glow (0.3 over
    0.8), and 15 bright room (0.4 over 0.7).
  - `BevelLightingAngle` turns every key clockwise about the view axis, by degrees. A cell whose unit is `DEG` holds radians.
* **Material** 1 to 11, as (diffuse, specular, shininess):
  - matte (1, 0); warm matte, matte tinted warm; plastic (0.9, 0.4, 20); metal (0.7, 0.8, 40);
  - dark edge, matte whose faces are darkened by up to half as they turn from the front (a wall by half); soft edge, matte whose walls
    show half; flat, no shading and no tint;
  - wireframe: the edges of the faces stroked 0.75 pt in the shape's colour (black with no fill), no face filled, the shape's own line
    drawn;
  - powder (0.95, 0.1, 5); translucent powder, powder at 70 percent opacity; clear (0.5, 0.9, 60) at 40 percent.
* Lighting 0 and material 0 draw as 1 does.
  - The light, material and angle cells count with a bevel type or a 3-D turn. Only a flat shape with neither is lit as lighting 1,
    material 1 and angle 0.
  - The front face is lit where a top bevel is drawn or the shape is turned. Seen face on with neither it is exactly the flat shape,
    so a bottom bevel changes nothing there.
  - The shape's line, its shadow, glow and contour are not lit.
  - A picture on a lit face is darkened or lightened by the share alone, with no tint or highlight, and is not made translucent.
  - Faces are plain paths in SVG, PDF and EMF, a translucent or faded one with its alpha.
  - A curved bevel is lit flat per facet: 8 steps on a quarter round.
* **A sketch.** A shape whose `SketchEnabled` is on is drawn by hand on the canvas, in thumbnails, and in PNG, SVG, PDF,
  EMF and print.
  - Its fill outline (by `SketchFillChange`) and its line (by `SketchLineChange`) are each wobbled on their own, corners rounded first.
    Corners and ends stay on their true places.
  - `SketchAmount` is the number of points each segment gets.
  - The line is `LineWeight` plus `SketchLineWeight` wide, the second in drawing units. Dashes and compound lines follow the wobbled
    path.
  - Line ends keep their shape, their true end points and their true end tangent. They are sized by the whole drawn width, the
    sketch's extra weight included.
  - A gradient or a pattern is laid over the true outline's box, and cut to the wobbled one.
  - A picture, the text and an effect are not wobbled. No shadow, reflection, glow, soft edges, bevel or 3-D rotation is drawn with a
    sketch, which is not counted as a skip.
* **The wobble's seed.** The seed the drawing reads, whoever holds the cell (the shape, its master, a style or the default), is mixed
  with the shape's ID. So equal shapes under one style, equal shapes that hold one seed themselves, and a copy and its source each
  wobble their own way. One shape drawn again draws the same path. No cell is written for the mix.
  - A segment shorter than 0.05 inch on paper stays straight.
  - A shape that would move more than 2,000 points, line and fill together, or one the frame has no work left for, is drawn plain
    with no added weight. It is counted in `skipped` (`Sketch`: `points-cap` or `budget`).
  - Hit-testing, selection, snapping, glue, the Shapes window's pictures and the outline that follows a drag keep the true path. A
    guide is never sketched.
  - The values are written by a file, a theme, `sheet.set_cell`, `shape.sketch`, or, for a whole drawing, `document.sketch`
    ([the hand-drawn switch of a drawing](draw.md#the-hand-drawn-switch-of-a-drawing)). The window has no menu or pane for the sketch.

## The sketch of single shapes

`shape.sketch` sets the hand-drawn look of shapes. The window has no button or pane for the sketch of one shape. The ShapeSheet window
(the six cells of Additional Effect Properties) and this command are how it is set. How a sketch is drawn.

* Any setting turns the sketch on, unless `on` is false. A call with nothing to set is refused, and so is `seed` with
  `new_seed`.
* **`theme` and `from_style`** serve the Format Painter, as their parameters and say. `theme` is refused with `on`
  false.
* **Turned on**, each of `SketchAmount`, `SketchLineChange`, `SketchFillChange` and `SketchLineWeight` gets the value given.
  - A value not given is kept where the shape holds it itself. Else DiaCraft's default is written: 5 points a segment, 20 percent, 20
    percent and 0 points.
  - A value that only a master or a style holds is not the shape's own, so the default is written over it.
  - All are written as constants.
* **Seed.** A shape that holds no seed of its own, or a 0, gets `1 + (splitmix64(page ID * 2^32 + shape ID) mod 65535)`. So the same
  call on the same drawing writes the same bytes.
  - `new_seed` gives `1 + (splitmix64(old seed) mod 65535)`, and for a shape that holds none the first seed.
  - The seed a cell holds is not the whole of the wobble. The drawing mixes it with the shape's ID, so two shapes
    that hold the same seed, and a duplicate, draw different outlines.
* **Turned off**, `SketchEnabled` is written as 0, and nothing else.
* **`only`** writes the cells of the settings given and no other: no default, and `SketchEnabled` only if `on` is given.
  - **No seed either, except with `on` true.** The shape is then sketched, and keeps the seed it holds of its own (a 0 is none), or
    is given its first seed, as the Format Painter needs.
  - A `seed` given is written.
* **Units.** The two changes are stored as a share from 0 to 1, and the weight in inches (points / 72). On a page with a drawing
  scale, the extra weight is drawn at that scale.
* **Groups and locks.** A group is formatted through its members, each with its own seed, and its own sheet is not written. Locks are
  as for `shape.shadow` ([the format locks](shapes.md), locked layers). One call is one undo step, and a call that changes
  nothing makes none.
* **What `shape.formatting` says.** `sketch` is `null` unless `SketchEnabled` is on and the shape paints a fill or a line. Else it is
  `{on, amount, line, fill, weight, seed}`, as the drawing reads the cells.
  - `sketch_held` is there only when the shape holds one of the six cells itself or through its master. It names those cells alone,
    by the same keys.
  - A group answers with its first member.
* **Format Painter and Quick Styles.** The Format Painter sends the sketch, from `sketch` and `sketch_held`.
  A Quick Style gives the five themed sketch cells that a shape holds back to the theme, and leaves `SketchSeed`.

## The Effects menu and the Effects tab

* Home, Shape Styles, **Effects** has six sub-menus: Shadow, Reflection, Glow, Soft Edges, Bevel and 3-D Rotation.
  Each holds its "No ..." item, the names of its groups, and its options item, in that order.
  - The "No ..." items send `format.shadow`, `format.reflection`, `format.glow`, `format.softEdges` and `format.rotation3d` with
    `preset: none`. No Bevel sends `format.bevel` with `top` and `bottom` `none`. Each is the engine's command for the shapes selected.
  - A group's name is a label: it takes no press and no focus.
  - Only Shadow has presets, the nine of DiaCraft's own under **Outer**. **Inner** and **Perspective** are empty. The other groups
    are empty until the reference application's tiles are measured.
  - **Shadow Options...**, **Reflection Options...**, **Glow Options...**, **Soft Edges Options...**, **3-D Options...** and **3-D
    Rotation Options...** open the pane at their section.
  - With nothing selected, every item is quiet.
  - The six rows that open the sub-menus have KeyTips (`S`, `R`, `G`, `E`, `B`, `D`), and so does each sub-menu's options row. The
    presets have none ([KeyTips](window.md)).
* An options item sends `format.options` with `tab: Effects` and its `section`: `Shadow`, `Reflection`, `Glow`,
  `Soft Edges`, `3-D Format` or `3-D Rotation`.
  - The tab holds those six sections in that order. `section` with any other name is refused in words.
  - A press on the section's name opens or closes it. Asking for it opens it, and scrolls as far as it must to show it.
  - Whether it is open is view state of the window, not of the drawing: a drawing opened or made keeps it. A start of the program
    begins with Shadow open, as nothing is kept across starts.
* **Reflection, Glow and Soft Edges.** Each section has **Presets**, whose one choice so far is the "No ..." tile.
  - Glow then has **Color**, the palette of the shadow's colour (`format.glow` with `glow_colour`, also through More Colors...).
  - Then come the numbers: Transparency, Size, Blur and Distance of a reflection; Size and Transparency of a glow; Size of soft edges.
  - Each number is a box (percent, or points; a length may be typed with its unit) over a **-** button, a slider and a **+** button.
    The buttons step by 1, and are quiet at the end of the range.
  - A number past its range is held to it by the engine, and text that is no number is refused in words.
  - A drag of a slider is one undo step. A value that is only shown is never rounded or written.
  - The boxes show what the cells hold, whether or not the effect is active. `shape.formatting` answers as for any shape.
  - Presets says the "No ..." name while no shape selected has the effect, **Custom** while all have it with the same settings, and is
    blank otherwise.
  - Where the shapes differ, a box is blank and its buttons are quiet. A value typed or dragged to writes all of them.
  - The element names are `pane.format.reflection.*`, `pane.format.glow.*` and `pane.format.soft_edges.*`: `presets`, `colour`,
    `transparency`, `size`, `blur` and `distance`, and for a number also `.down`, `.slider` and `.up`.
* **3-D Format and 3-D Rotation.** **3-D Format** has, top to bottom, the **Top bevel** gallery with Width and Height,
  and the **Bottom bevel** gallery with Width and Height. Then come **Depth** with Color and Size, **Contour** with Color and Size, the
  **Material** and **Lighting** galleries by their groups, the lighting's **Angle**, and **Reset**.
  - A bevel gallery offers No Bevel and the ten bevels whose numbers are known. Cutout and Round Convex are not offered.
  - A tile writes its type alone: no width or height of a ready-made bevel is measured, so none is made up.
  - No Bevel in one gallery clears that face only.
  - The pictures of the tiles are DiaCraft's own. A bevel's is a cross-section with one of the twelve profiles, every tile as wide
    and high as the next. A material's or a light's is a lit ball.
* **3-D Rotation** has **Presets**, whose one choice so far is No Rotation. It has X, Y and Z Rotation, each with two buttons (Left
  and Right, Up and Down, Counter-clockwise and Clockwise). It has **Perspective** with Narrow field of view and Widen field of view,
  **Keep text flat**, **Distance from ground** and **Reset**.
  - Angles are shown and typed in degrees, and lengths in points.
  - The buttons of the three rotations and of the lighting's angle step by 10 degrees, and go round the circle. From 0, Left, Up,
    Counter-clockwise and **+** give 10 degrees, and Right, Down, Clockwise and **-** give 350.
  - Which way each button of the reference application turns is not read, and its step is not either.
  - Narrow and Widen step by 10 degrees, and are quiet at 0 and 120. A length's **-** and **+** step by 1 point, and are quiet at
    the ends of its range.
  - Perspective above 0 makes the rotation a perspective one. The other fields write their cell and nothing else.
  - Where the shapes differ, a box is blank, its buttons are quiet, no tile is marked, and the check box is neither ticked nor clear.
    A press ticks it for all of them, and a value typed then writes all of them.
  - Presets says No Rotation while no shape selected has a rotation, **Custom** while all have the same one, and is blank otherwise.
    A gallery says **Custom** for a number it has no tile for.
  - **Reset** writes the cells of the reset in one undo step.
  - The commands are `format.bevel` and `format.rotation3d`. The two colours also go through More Colors... (targets `depth_colour`
    and `contour_colour`).
  - The element names are `pane.format.bevel.top.*`, `.bottom.*`, `.depth.*`, `.contour.*`, `.material`, `.lighting`, `.angle` and
    `.reset`. They are `pane.format.rotation.presets`, `.x`, `.y`, `.z`, `.perspective`, `.keep_text_flat`, `.ground` and `.reset`.

## Line ends and dash styles

DiaCraft has 30 line ends and 20 dash styles of its own, from the connector boards of the decorative sets (provenance: [the build
notes](../design/decorative-sets/0.2.6/implementation.md#connector-line-ends-and-dash-styles)). The numbered line ends 1 to 45 and the
line patterns 2 to 23 are as they were.

* `shape.line_styles` lists the designs, with the geometry of each end and the array of each style. `shape.format` selects one.
* The window's Home > Line menu offers them under Arrows (**Decorative Begin**, **Decorative End**) and under **Decorative Dashes**
  (`format.shape`). The Format Shape pane's boxes name them, and the Format Painter carries them. Each press is one undo step.
* A design is selected by `begin_marker` or `end_marker` with its id, not with `begin_arrow` or `end_arrow`.
  - The command copies the design's master into the drawing when it holds none of that identity: a fixed GUID in the line ends'
    series.
  - It writes `BeginArrow` or `EndArrow` as `USE("<the master's NameU>")` with the value 254.
  - A master of the same name that is not the design's is left alone: the copy is named with a suffix (`Reed Spear (DiaCraft)`).
  - The master is hidden, `PatternFlags` 2, with a square alignment box and the pin on its tip. It is a group whose members hold the
    design's fills, strokes, widths, caps and colours as ordinary cells, with geometry rows that follow the member's box.
  - A numbered end chosen later replaces the `USE`.
* DiaCraft draws a master whose top shape holds the `User` row `DiaCraftLineEnd` with **each member's own outline
  width**: its `LineWeight`, scaled with the drawing, never narrower than the target can show.
  - A member holding `User.DiaCraftEndPaint` = `own` keeps **its own fill and line colours**, under the line's transparency. Every
    other member takes the line's colour. A layer's colour paints the whole end.
  - Size, orientation, the cut of the shaft and the size classes are as for any custom end: a recipe's 24 pixel arrow is 12 line
    weights long at Medium.
  - A design faces out of the line at both ends, so the begin shows it turned half a turn. An open form is open inside.
  - A design whose figure the shaft would not reach carries a short piece of shaft of its own.
* `dash_style` (not with `pattern`) writes `LinePattern` as the style's **stand-in** (one of the numbered line
  patterns), `LineCap` as the style's cap, and the `User` row `DiaCraftDash` with the id.
  - The style's array is marks and gaps in line weights, starting with a mark at the first vertex and carried through corners. A round
    cap adds half a weight past each end of a mark.
  - **The cells win.** DiaCraft draws the style only while `LinePattern` reads the stand-in. `pattern` clears the row, even for the
    stand-in's own number, and `line` none or default ends it likewise.
  - A changed `LineCap` keeps each mark's seen length. The dash-count limits of any pattern apply.
* **What the file stores.** Each dash style has a standard fallback pattern, and custom ends have a line-colour representation.
  - An `.odg` writes marker number 4, and a `draw:stroke-dash` using the fallback.
  - DiaCraft carries the original marker and dash information in its own data, and restores the chosen designs when it reopens
    native, VSDX and OpenDocument drawings.
  - Other readers' rendering of these files awaits observation.
* A person cannot add dash styles or designs of their own, and a line end's secondary colours do not follow a theme.
* **The inside of a hollow line end takes the shape's own fill.** A mark whose closed part is an outline is painted inside,
  **before its outline**, with the fill of the shape that holds the line.
  - The hollow marks are the numbers 14 to 22, 29 to 34, 40 and 41. Each has one closed part for each disc, triangle, square or
    diamond, at most two in a mark. The number 38 is a solid disc and a hollow diamond, and its diamond is painted inside too.
  - The fill is its colour and `FillForegndTrans`, its pattern (`FillPattern`, with `FillBkgnd` between the marks), or its gradient
    (`FillGradientEnabled`, the `FillGradient` stops, the layout and the angle). The same code paints the shape's own fill.
  - **The outline keeps the line's colour, transparency and one line weight.** A solid mark keeps the line's colour, and an open mark
    has no closed part.
  - A custom end (254) is drawn as it was: its outline-only sections stay empty inside. A shape with no fill (`FillPattern` 0) stays
    transparent inside.
  - **A gradient is measured over the mark's own box in the shape's frame**, by the rule of the shape's own fill, with the mark's
    closed part for the path. So the gradient turns with the shape, unless `RotateGradientWithShape` is 0. It then runs in the page's
    frame over the mark's box.
  - A mark stays whole on a dashed line, and so does what is inside it.
* **A connector DiaCraft makes has No Fill.** `connector.add` writes `FillPattern` 0 on the shape it makes, as a cell of its own. So do
  the Connector tool, a drag from a connection point, AutoConnect, and the Organization Chart's connectors. Every one-dimensional
  master of the stencils does too, but for the closed bodies.
  - The root style's solid white and a theme's connector fill are left as they are, as shapes need them. So its hollow end is
    see-through, over what lies behind it, until a person picks a fill colour.
  - **The dynamic connectors of Brainstorming, Marketing, Gantt, PERT and Timeline keep their masters' fill cell**, so a drop of one
    writes no `FillPattern` of its own.
  - A colour, a pattern or a gradient from Home > Fill, the Format Shape pane or `shape.format` gives it one, and the inside takes it.
    No Fill takes it away again.
  - Use Default gives it its style's fill back: solid white in a plain drawing. So the inside is white, and a centred square or disc
    covers the edge of the box it ends on.
  - The fill controls act on a connector as they do on a box.
  - **A connector of a file from another app keeps the fill the file gives it**, and shows it inside its hollow ends as the file
    says. DiaCraft's own `.diacraft`, VSDX and `.odg` files keep `FillPattern` 0 and a fill picked later. No cell is added.
* **The work is counted.** `WORK_PER_END_FILL` is 4 units for each closed part, and the 24 bands of a rectangular gradient, charged
  before the fill is painted. A page of 10,000 connectors with hollow ends and gradients stays inside the preview's budget. A mark
  wholly outside the view is not painted.
* **The SVG and PDF writers write the inside as one more path**, filled by the odd-crossings rule, before the mark's outline. A mark is
  a path in both files, so there is no marker to reuse. Each closed part of a gradient fill has a gradient of its own in an SVG file.
* A line end casts a shadow, and the inside of a hollow one casts where the shape has a fill.
* **The Shapes window's tiles and the Arrows menu's pictures** paint a hollow mark's closed part with the tile fill of both themes,
  before its outline. It is transparent, as a tile has no body fill, and a theme that gave tiles one would fill the marks too.
* The `.odg` form is in the last sentences of [the line ends of an `.odg`](file.md).
