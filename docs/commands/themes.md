# Theme commands

<!-- generated: commands themes -->
| Id | Label | Menu | Shortcut | Parameters | Kind |
| --- | --- | --- | --- | --- | --- |
| `page.design_background` | Background Design | Design > Backgrounds |  | design: text, the id of a background design in page.designs, or none to take the page's background design off; page: whole number, optional, the id of the page (default: the first page that is not a background) | edit |
| `page.design_background_color` | Background Color | Design > Backgrounds |  | color: text, the colour of the ground of the page's background design. It is #RRGGBB, a colour of the theme of the page the design is drawn on as theme:accent1, or default for the design's own colour. A theme colour may have a shade as theme:accent1:40 lighter or theme:accent1:-25 darker, and it follows that theme; page: whole number, optional, the id of the page (default: the first page that is not a background) | edit |
| `page.design_border` | Borders and Titles | Design > Backgrounds |  | design: text, the id of a border design in page.designs, or none to take the page's border and title off; page: whole number, optional, the id of the page (default: the first page that is not a background) | edit |
| `page.design_title` | Border Title | Design > Backgrounds |  | text: text, the words of the title of the page's border design (a line break is `\n`, and an empty text clears them); page: whole number, optional. The id of the page (default: the first page that is not a background) | edit |
| `page.designs` | Page Designs | Design > Backgrounds |  | none | query |
| `shape.allow_themes` | Allow Themes | Home > Shape Styles |  | ids: array of whole numbers, the shapes to clear or tick Allow Themes for. A shape with LockFormat is passed over and listed in the answer's locked, with says, the words of why. A call of only such shapes is refused in words; allow: true or false, false clears Allow Themes and true ticks it again. Clearing writes on each shape, as plain values with no formula, 1 in LockThemeColors, LockThemeEffects, LockThemeConnectors, LockThemeFonts, LockThemeIndex and LockVariation. In ThemeIndex, ColorSchemeIndex, EffectSchemeIndex, ConnectorSchemeIndex, FontSchemeIndex, VariationColorIndex and VariationStyleIndex it writes the numbers the shape shows at the call (the page's where it reads the page). So it looks as before, and a later theme, variant or colour set leaves it. Ticking takes the six locks and the seven numbers away from a shape that reads as cleared, where they are plain values, so that it follows its page again. A lock its master gives is answered with a 0 of its own. One undo step named Allow Themes, and none when nothing changes. Answers {page, allow, changed, kept?, locked?, says?}, kept the shapes a GUARD formula kept as they were; page: whole number, optional, the id of the page (default: the first page holding all the shapes) | edit |
| `shape.remove_theme` | Remove Theme | Home > Shape Styles |  | ids: array of whole numbers, the shapes to take the theme off, each with the shapes inside it. A shape with LockFormat is passed over and listed in the answer's locked, with says, the words of why. A shape whose Allow Themes is cleared is passed over and listed in cleared, and a call of only such shapes is refused in words. Each of them that shows a theme is given, as plain values with no unit and no formula, 0 in ColorSchemeIndex, ConnectorSchemeIndex, EffectSchemeIndex, EmbellishmentIndex, FontSchemeIndex, ThemeIndex, VariationColorIndex and VariationStyleIndex, so that it is drawn with the look of no theme. Nothing else is written, and its own LineWeight stays. A later theme, variant, effects or connectors of the page takes the eight cells away again and the shape follows its page. A colour set takes ColorSchemeIndex alone, so the shape keeps the look of no theme until a later choice takes the other seven. One undo step named Remove Theme, and none when no shape named has a theme to remove. Answers {page, changed, cleared?, kept?, locked?, says?}, kept the shapes a GUARD formula kept a cell of; page: whole number, optional, the id of the page (default: the first page holding all the shapes) | edit |
| `theme.apply` | Apply Theme | Design > Themes |  | theme: text, the id of a theme in theme.list (tidepool, fernwood, ...), or none for no theme; variant: whole number, optional, 0 to 3. The variant of the theme's colours and styles (default 0); scope: text, optional, page (the default) or all; page: whole number, optional. The id of the page (default: the first page that is not a background), and not given with scope all. A call that changes nothing at all because a locked layer or a theme lock passed shapes over fails | edit |
| `theme.apply_to_new_shapes` | Apply Theme to New Shapes | Design > Themes |  | on: true or false, optional, whether a shape added on a page with a theme takes the theme, and left out the setting is told and not changed. It is the person's setting and not the drawing's, with no undo step, and a program that keeps settings keeps it | query |
| `theme.color_set` | Theme Color Set | Design > Variants |  | set: text, the id of a colour set in theme.list's color_sets (brine_ledger, fennel_bank, ...), or custom:&lt;name> of its custom_sets, which only a page with a theme takes; scope: text, optional, page (the default) or all; page: whole number, optional. The id of the page (default: the first page that is not a background), and not given with scope all. A call that changes nothing at all because a locked layer or a theme lock passed shapes over fails | edit |
| `theme.colors` | Theme Colors | Home > Shape Styles |  | page: whole number, optional, the id of the page whose theme's colours are told (default: the first page that is not a background) | query |
| `theme.colors_delete` | Delete Theme Colors | Design > Variants |  | name: text, the name of a set in theme.list's custom_sets that no page, shape or style of the drawing uses | edit |
| `theme.colors_duplicate` | Duplicate Theme Colors | Design > Variants |  | name: text, the name of a set in theme.list's custom_sets, of which the drawing takes a copy under the next free name | edit |
| `theme.colors_edit` | Edit Theme Colors | Design > Variants |  | name: text, the name of a set in theme.list's custom_sets; colors: object, optional, any of accent1 to accent6, dark, light and background as #RRGGBB text; new_name: text, optional, the name the set takes (give colors, new_name or both) | edit |
| `theme.colors_new` | New Theme Colors | Design > Variants |  | name: text, 1 to 64 characters, no control characters. It is the name of the set made, which no master of the drawing has; colors: object, the nine colours as #RRGGBB text: accent1, accent2, accent3, accent4, accent5, accent6, dark, light and background; scope: text, optional. It is page (the default) or all, and it passes over the pages with no theme; page: whole number, optional. The id of the page that takes the set (default: the first page that is not a background), and not given with scope all | edit |
| `theme.connectors` | Theme Connectors | Design > Variants |  | scheme: text, the id of a scheme in theme.list's schemes (tidepool, moonhalo, switchback, ...) whose connectors the page takes; scope: text, optional, page (the default) or all; page: whole number, optional. The id of the page (default: the first page that is not a background), and not given with scope all | edit |
| `theme.effects` | Theme Effects | Design > Variants |  | scheme: text, the id of a scheme in theme.list's schemes (tidepool, moonhalo, barkprint, ...) whose effects the page takes; scope: text, optional, page (the default) or all; page: whole number, optional. The id of the page (default: the first page that is not a background), and not given with scope all | edit |
| `theme.embellishment` | Embellishment | Design > Variants |  | level: text, automatic (the level of the page's style variant), low, medium or high; scope: text, optional, page (the default) or all; page: whole number, optional. The id of the page (default: the first page that is not a background), and not given with scope all | edit |
| `theme.list` | Themes | Design > Themes |  | page: whole number, optional, the id of the page whose theme is told (default: the first page that is not a background) | query |
| `theme.preview` | Preview Theme | Design > Themes |  | theme: text, optional, the id of a theme in theme.list, or none for no theme, as theme.apply takes it; variant: whole number, optional, 0 to 3. With theme it is the variant of the theme's colours and styles, and without it a variant of the theme the page has; colors: whole number, optional, 0 to 3. A variant of the colours alone (without theme); styles: whole number, optional, 0 to 3. A variant of the styles alone (without theme); color_set: text, optional. The id of a colour set in theme.list's color_sets or custom_sets, alone (without theme, variant, colors or styles); effects: text, optional, the id of a scheme in theme.list's schemes, as theme.effects takes it, alone; connectors: text, optional. The id of a scheme in theme.list's schemes, as theme.connectors takes it, alone; scope: text, optional, page (the default) or all; page: whole number, optional. The id of the page (default: the first page that is not a background), and not given with scope all; ids: array of whole numbers, optional. Shapes of the page whose fill, line and text colour are told as the preview shows them | query |
| `theme.variant` | Theme Variant | Design > Variants |  | variant: whole number, optional, 0 to 3, the variant of both the colours and the styles of the theme the page has; colors: whole number, optional, 0 to 3. A variant of the colours alone; styles: whole number, optional, 0 to 3. A variant of the styles alone (give variant, colors or styles, and variant not with the others); scope: text, optional, page (the default) or all; page: whole number, optional. The id of the page (default: the first page that is not a background), and not given with scope all. A call that changes nothing at all because a locked layer or a theme lock passed shapes over fails | edit |
<!-- end generated -->

## Results

| Command | Result |
|---|---|
| `page.design_background` | `{page, background_page, background, border, title, ground}`: the design put on the page or taken off. `ground` is the colour the ground of the page's background design shows, its first ink as `#rrggbb`, and null when the page shows none. One step, "Apply Background" |
| `page.design_background_color` | The same answer. One step, "Background Color"; the colour the ground has already is no step |
| `page.design_border` | The same answer. One step, "Borders and titles"; a border has one title area |
| `page.design_title` | The same answer, with the words of the title of the page's border design set. One step, "Border title"; a page with no border design is refused in words |
| `page.designs` | `{backgrounds, borders}`: two lists in board order of `{id, name, board, row, column, inks}`. Sketch Paper, the last background, was drawn from no board and has no `board`, `row` or `column` |
| `shape.allow_themes` | `{page, allow, changed, kept?, locked?, says?}`: how many shapes had a cell written or taken away, the shapes a `GUARD` formula kept as they were, and the shapes locked against formatting that were passed over, with the words of why |
| `shape.remove_theme` | `{page, changed, cleared?, kept?, locked?, says?}`: how many shapes named had a cell written or taken away. Then come the shapes passed over because their Allow Themes is cleared, the shapes a `GUARD` kept a cell of, and the shapes locked against formatting, with the words of why |
| `theme.apply` | `{theme, variant, scope, pages, changed_pages, shapes_linked, cells_rewritten, theme_added, style_added, locked}`. See [what the commands do](#what-the-commands-do) |
| `theme.apply_to_new_shapes` | `{on}`: the setting, after `on` when it was given |
| `theme.color_set` | `{color_set, scope, pages, changed_pages, shapes_linked, cells_rewritten, theme_added, style_added, locked}`, as `theme.apply` answers; `color_set` is `custom:<name>` for a set of the drawing |
| `theme.colors` | `{page, themed, theme_colors, variant_colors, standard_colors}`: ten columns of `{column, slot, label, swatches}`, `column` 1 to 10, each the colour and its five shades; seven variant colours; ten standard colours as `{label, hex}`. A swatch is `{label, tooltip, hex, pick, tint, formula}`. With no theme on the page `themed` is false and the colours are those `THEMEVAL` gives with no theme. Nothing is changed |
| `theme.colors_delete` | `{name}`. One step, "Delete Theme Colors". Refused while a page, a shape, a master or a style uses the set |
| `theme.colors_duplicate` | `{name, id}` of the copy. One step, "Duplicate Theme Colors"; no page changes |
| `theme.colors_edit` | `{name, id, changed_pages}`. One step, "Edit Theme Colors"; values the set holds already make no step |
| `theme.colors_new` | `{name, id, scope, pages, changed_pages, shapes_linked, cells_rewritten, theme_added, style_added, locked}`. One step, `New Theme Colors` |
| `theme.connectors` | `{scheme, scope, pages, changed_pages, shapes_linked, cells_rewritten, theme_added, style_added, locked}`, as `theme.apply` answers; `shapes_linked` is 0 and `style_added` false |
| `theme.effects` | As `theme.connectors` |
| `theme.embellishment` | `{level, scope, pages, changed_pages, shapes_linked, cells_rewritten, theme_added, style_added, locked}`. No shape is written into, so the counts are 0 and `theme_added` and `style_added` false. One step, "Embellishment" |
| `theme.list` | `{themes, variants, color_sets, custom_sets, schemes, pages, page}`, and `page` null with no document. See [what `theme.list` tells](#what-themelist-tells) |
| `theme.preview` | What the command it stands for answers, with `preview: true` and nothing changed. For `ids`, `shapes: [{id, fill, line, color}]` as the copy shows them |
| `theme.variant` | As `theme.apply`, for the theme the page has, an id or `custom` |

## Themes

The Design tab's Themes and Variants galleries apply a theme to a page or to every page, take it off, and pick its variants. The
format is the VSDX theme part, and the cells are the page's theme cells, the scheme and variation cells, and the Quick Style
cells.

**The themes are originals**: their names, colours, typefaces and lists are DiaCraft's own ([provenance](../provenance.md)). The
five are Tidepool, Fernwood, Cinderglow, Inkstone and Plumline.

### What the commands do

`page` is optional and is the first page that is not a background. `scope` is `page`, the default, or `all`: every page of the
drawing, backgrounds too, for pages in one file can differ.

* **`theme.apply`** takes `theme`, an id of `theme.list`'s `themes`, or `none`. The id of a scheme that is no theme is refused.
  `variant` is 0 to 3, by default 0.
* Its answer gives the pages worked on and those that changed, and how many times a shape began to follow the `Theme` style. It
  gives how many scheme cells of shapes were given the page's numbers, and whether the theme's part and the style were added.
  The style also counts as added when a `Theme` style with no cell, which another program's save of an `.odg` leaves, is filled
  in.
* `locked` counts the shapes passed over, whole or in part, for a locked layer (no link and no
  cell is written into them) or for a theme lock that keeps a number of their own. **When nothing at all changes and that count is above
  0, the command fails.**
* **`theme.variant`** takes `variant`, or `colors` and/or `styles`, each 0 to 3, for the theme the page has. `variant` picks the
  colours and the styles together, and `colors` and `styles` one of them.
* A page with no theme is a failure. With `scope` `all`, the pages that have none are left out, and it is a failure only when
  none has. `theme.preview` of a variant takes the same pages.
* **Each is one undo step**, all the pages of `scope` together, the part and the style with it. One that would change nothing, a
  theme and variant a page has with every shape following it, is no step and does not make the drawing unsaved.
* A call that fails, such as for a page that is not there or a drawing at the cap of themes, changes nothing.

### What `theme.list` tells

`theme.list` works with no document. Its parts are:

* `themes: [{id, name, scheme, in_drawing, colours, fonts, variants}]` is the Themes gallery.
  * `colours` is `{dark1, light1, dark2, light2, accents: [6], hyperlink, followed_hyperlink, background}`, as `#rrggbb`.
  * `fonts` is `{heading, body}`.
  `variants` are the theme's four, `[{index, name, monotone, colours: [7]}]`, `monotone` marking the one of a single hue.
* `variants`: the variants' names.
* `color_sets: [{id, name, scheme, in_drawing, motif, colours, variants}]`, with `colours` `{accents: [6], light_background,
  dark_background, text_on_light, text_on_dark, hyperlink, followed_hyperlink}`.
* `custom_sets: [{id, name, colours: {accents: [6], dark, light, background}}]`, the drawing's own sets.
* `schemes: [{id, name, number, kind}]`, the 17 schemes offered, in their order. `kind` is `theme` for the lists of a theme and
  `scheme` for a scheme that is no theme.
* `pages: [{page, effects, connectors, embellishment}]` holds every page of the drawing, and is empty with no document.
  * `effects` and `connectors` are the page's two numbers, 0 on a page that selects none. `embellishment` is `automatic`, `low`, `medium`,
  `high`, or `custom` for another number of a file.
* `page: {page, theme, colors, styles, selection: [{cell, value}], color_set, layout_theme, custom_colors}`.
  * `theme` is an id of the list, `none`, or `custom`: a number of a theme the file brought, or a page that is no one theme of the
    list. `colors` and `styles` are the variants picked.
  * `color_set` is the id of the set whose number the page's colour scheme holds, else null. `layout_theme` is the theme whose
    number `ThemeIndex`, `EffectSchemeIndex`, `ConnectorSchemeIndex` and `FontSchemeIndex` all hold, else null.
  * `custom_colors` is the name of the drawing's set the page uses, else null.

### The theme part and the page's cells

A theme of the catalogue joins the drawing's themes when the drawing holds no part with its number as a theme
and as each of its four schemes. `ThemeIndex` is found by `schemeEnum`, never by a part's place.

* A part the drawing holds under that number already is used as it is, whoever made it.
* A copy that keeps a colour set's colours or another scheme's effects or connectors holds the
  theme's number and not all of its schemes. So a drawing that holds only such a copy is given the theme's own part when the theme
  is applied again.
* The part is named `theme<n>.xml` for the least `n` no theme of the model has, a neutral name. **The writer names it again** when
  it adds it to a package, for the least `n` no part has.
* A model that holds the same bytes under another name is the same part, so a save of a drawing that was saved does not take a
  part out and put it back.
* A drawing holds at most 256 theme parts and 4 MiB of them, as many as the reader keeps. Past that the command fails and a save
  refuses.

The five components of a theme carry **one number**: 1001 (Tidepool), 1002 (Fernwood), 1003 (Cinderglow), 1004
(Inkstone) and 1005 (Plumline), as the pages of real files hold one number in all five cells. Real parts carry 33 to 60, so a
drawing that holds both never selects the wrong part. Whether the reference application takes a number that no theme of its own
has is not known.

`ThemeIndex`, `ColorSchemeIndex`, `EffectSchemeIndex`, `ConnectorSchemeIndex` and `FontSchemeIndex` of the
**page sheet** take the theme's number. `VariationColorIndex` and `VariationStyleIndex` take the variant's place, 0 to 3, counted
from 0.

* **No theme** writes 0 to all seven, which sends every themed cell back to the root style. The part and the style stay in the
  drawing.
* A page that holds none of the cells and is given none is not written to.

The style a shape follows to take the theme's values is the one named `Theme`. It is made when the drawing has
none, and used as it is when it has one.

* It is made at the first free `ID`, based on the root style through all three links.
* **In a drawing opened from an `.odg` whose file has a style named `standard`**, LibreOffice's default drawing style, it is based
  on that style. So a program that draws the style as an empty common style draws the shapes that follow it with the drawing's
  face, not its own defaults (a serif, in LibreOffice).
* A file with no such style, a blank drawing's package among them, gets the style on the root, and an `.odg` that names no parent
  for it.
* It holds what a file's does: the call `THEMEVAL()` with the marker `Themed` in each line, fill, shadow, effect and gradient
  cell the theme answers. That is the 16 effect cells that are not the sketch's, the ten rows of `FillGradient`, and `Color` and
  `Font` of `Character` row 0.
* It holds 65534 in the scheme cells, which sends a shape to its page, and the Quick Style cells.
* **The Quick Style numbers are DiaCraft's own**: 100 in the four matrices and in the fill, line and shadow colours, which is the
  first style of the page's style variant and the first colour of its colour variant. That is what makes a variant one click. The
  font colour holds 0 (`dk1`).
* A shape of type `Shape`, to any depth of groups, follows `Theme` for a family (line, fill or text) whose style is **none or the
  root style**, of its own and from the master shape it stands for. A group, a guide and a picture are left alone.
* A master that links a style gives its instances that style, and a link of the instance would outrank it. So **an instance
  follows through the master's shape it stands for**.
* A shape with a style of its own keeps it, and **a cell a person set stays set**: a fill chosen with `shape.format` is not changed
  by a theme. Standard colours stay put.

**A theme reaches an instance through its master.** The files the reference application writes link their masters'
shapes to the `Theme` style and leave the instances with none.

* An instance linked to the style itself drew wrong: an application reads an instance's own link before its master's cells of
  that family. The instances of the notation connector masters read a solid line with no ends from
  `THEMEVAL()`.
* **So a theme links the master's shape an instance stands for** to the `Theme` style, for each family that has no style or the
  root, of the instance's own and the master shape's. That is the master's first top-level shape, and for a member of an instance
  the shape its `MasterShape` names.
* **The instance keeps no link of its own**: a link to the root, or to the `Theme` style, is taken off.
* `theme.apply`, a shape put on a page that has a theme, and a theme colour or a Quick Style
  do it.
* **A shape with no master**, such as a box the tools draw, a text box or a connector of `connector.add`, links the style itself.
* **One master serves every page.** The style's cells are worked out on the instance, and their scheme cells hold 65534, which
  reads the instance's own page. So pages of two themes or two variants share a master, and on a page with no theme its instances
  read the root's cells. No master is copied.
* **A master is left as it is where linking it would change a shape the theme does not reach.** That is an instance that reads the
  family through it, with no link of its own for the family, in one of three places. It is on a locked layer of the page,
  on another page that selects a theme the instance does not follow, or under a sheet of its own that
  selects one.
* The instances the theme reaches then link the style themselves, so nothing draws otherwise than it did. That is found by one walk
  of the drawing, made only when a master's shape is still to be linked, of at most 4,000,000 shapes. Past them no master is
  linked by the command.
* **A shape read from an `.odg`** follows the theme by links of its own, for the file holds no master another program reads. A save
  to VSDX takes off the copy a link of such a shape that is its master shape's.
* **"No theme" and `theme.variant`** write no link, and the masters stay linked as the shapes' own links did. **Undo and redo**
  take a master's links back and forward with the rest of the command's step.
* A file's own masters and instances are as the file has them until a theme is applied.
* **The files.** The model writer, the splice and a Save As from a `.diacraft` and from an `.odg` drawing write the master's shape
  linked to the `Theme` style, and the instance with no `LineStyle`, `FillStyle` or `TextStyle`. The splice patches the master's
  part at the shape's start tag and leaves the page part as it was. An unedited save is the file's bytes.
* That the reference application then reads the master's line ends, pattern and fill with the theme's line colour is DiaCraft's
  reading, not checked.

With no theme selected, a cell holding the marker reads the root style's cell of its name.

* **Where the root holds no such cell**, `THEMEVAL()` gives no value (`#N/A`), and each reader takes its own default, as for a cell
  found nowhere. A blank drawing's root holds no `BeginArrowSize` or `EndArrowSize`, where every file's root holds every line
  cell.
* So a shape that follows the `Theme` style on a page with no theme draws as a shape that follows no style does. A connector's ends
  are drawn at the readers' medium size, not the smallest.
* A call that names its property (`THEMEVAL("ConnectorEndSize")`) gives the root's cell or the default for the property.
* **That is for the cells every root holds**: those directly under the sheet, and row `IX` 0 of `FillGradient` and
  `LineGradient`.
* **A stop row past the first** (`IX` 1 and up) is no such cell, for a root holds row 0 and no more. It reads the root's cell of
  its own row where the root holds that row. Where it holds none, it reads **the cell's own default**: 0 for a transparency and a
  position, and black for a colour. It never reads the root's row 0, and never `#N/A`, with the root's section there or not.

A shape that holds a scheme cell of its own with a plain whole number, not 65534, not 65535 and not a formula,
takes the number the page selects. That holds unless the `Lock...` cell that matches is set on the shape or inherited by it.

* The locks are `LockThemeIndex` for `ThemeIndex`, `LockThemeColors` for `ColorSchemeIndex` and `VariationColorIndex`,
  `LockThemeEffects` for `EffectSchemeIndex` and `VariationStyleIndex`, `LockThemeConnectors` and `LockThemeFonts`.
* **`LockVariation` holds both variant cells.** A variant chosen for the page, or the variant of a theme applied, skips a shape that
  holds it even when the colour and effect locks are off. A colour or effect lock alone still holds its own variant cell.
* A cell the page does not change is not written.

**The theme of a shape put on a page.** The setting `Apply Theme to New Shapes` is on by default, and the person can
turn it off. A shape put on a
page that selects a theme follows the `Theme` style as the shapes of `theme.apply` do, an instance through its master's shape, in
the same undo step.

* It applies to `shape.drop` from a built-in stencil and from a stencil file (the instance and the members it lists), `text.box`,
  `connector.add`, the drawing tools, and the shape and connector of `connector.autoconnect`.
* It applies to callouts, containers, swimlanes and a data graphic legend too, and to a picture, text or link pasted from another
  program.
* `text.box` keeps the no fill and no line it is made with, and its text takes the theme's colour and face.
* **A drop whose edit makes more than the shape dropped**, such as a Gantt chart's rows and columns, a timeline's parts or
  instances of other masters of the stencil, gives it to every top-level shape it made, in one pass. So each follows it through
  its master, and a later drop of one of those masters finds none of them unthemed.
* Nothing is done when the page selects no theme, or the drawing has no `Theme` style. A page of a file that selects a theme and
  holds none is left as the file has it.
* A shape that a paste of DiaCraft's shapes or a duplicate makes keeps the links its source had, with the setting on or off.
* **A colour that the shape's master gives by a formula of `THEMEVAL`**, such as a C4 element's accent, **is the theme's as the
  shape is linked**. The cells of the master's shape, and of the members the instance lists, whose formula calls `THEMEVAL` or
  `THEMEPROP` are worked out for the instance.
* Each is worked out in the one evaluator with the default budget, at most 256 shapes and 64 cells of each master shape. A colour
  that differs from the master's cached colour is held on the instance as `Inh`.
* A cell whose result is no colour, a line pattern or weight such as the UML classifier's parts, is worked out by the
  recalculation of the edit. That holds it the same way, and leaves a `Themed` value as the file's.
* So a shape dropped on a themed page shows the theme's colour at once. A budget that runs out refuses the drop in words, and the
  document is as it was.
* **In an `.odg`** the shape's three links to the `Theme` style are saved, its own or, for an instance on a page that selects a
  theme, its master shape's. Its own automatic style names `Theme` as its parent.
* The cells the shape has from that style, and from no cell of its own or of its master's, are not written as constants. So the
  file a session of its own opens holds the shape on the style, and `theme.variant` moves it.
* A program that draws the style as an empty common style draws such a shape from the style's own chain, not with the theme's
  colours. A shape whose three links are not all that style is saved on the root with its look as constants, and the save says
  the link is not written.

The **whole page** is worked out again after a change, for what `THEMEVAL` reads of the sheet's theme cells is
not followed.

* A cell holding the marker is not written by a recalculation: the renderer asks the theme each time it draws, so the theme shows
  at once.
* A cell that holds a number under a theme formula, as a file from another application has, is written with what the theme gives.
  So is every other formula of the page whose result differs from the number the file saved. That is why a theme on a foreign page
  may write more than a move does.
* **The connectors glued to the shapes the pass resized are routed again**. A theme that gives
  the text another face makes a compartment wrap another way, and the class is taller.
* **An instance is given a cell it inherits and does not hold only where the theme changed what the cell works out to on it.** An
  instance that follows its master's style keeps every cell as its file left it.
* One the theme reaches, by links of its own or through its master's shape, holds the cells its master's theme formulas give it
  another value for than its master's, as `Inh` with the theme's value. That is how it shows the theme.

Each theme has **four colour variants** and **four style variants**.

* The colour variants are the accents in their own order, one place on, one hue in seven tones (`monotone`: every variant colour is
  the first), and three places on. The seventh colour of each is the theme's second dark colour.
* The style variants are:
  * Original: a pale fill with the colour's outline, a dark fill with white text, a plain colour with dark text, and white with a
    heavy outline.
  * Gradient: soft gradients and a soft shadow.
  * Outline: white or pale, thick outlines, no shadow.
  * Raised: the first variant's fills with a deeper shadow.
* **Words read on their fill.** The six font entries are the colour the shape's font colour cell picks (1 and 2), the theme's `dk1`
  (3), and white (4 to 6, 6 bold).
* A style whose fill is the shape's colour, plain or a gradient that reaches it, takes entry 3. That is the third style of Original
  and Raised, the fourth of Outline, and the first and third of Gradient.
* A master's fill and font colour cells usually pick one colour, so entry 1 would draw the words in the fill's own colour. The pale
  and white fills keep the shape's colour for their words, and the dark ones white.
* **The variants pick lines 1 to 3 only.** A connector's list holds three entries, and an entry past a list reads the no-theme
  table.
* The theme's look gives each its character. Tidepool and Plumline round corners (`vt:lineEx` `rndg`) and use wide soft shadows,
  Cinderglow heavy lines and hard shadows, Inkstone fine lines and no shadow, and Fernwood thin lines.

Fonts are open families: Liberation Sans and Serif, and DejaVu Sans and Serif. A face is named in a drawing and
never embedded. `THEMEVAL` answers `Font` with the theme's body face (`a:minorFont`); the heading face is in the part and is read
by nothing.

A theme part is written as the sample files' are: `a:theme` with `a:themeElements` (`a:clrScheme`,
`a:fontScheme`, `a:fmtScheme`), `a:objectDefaults` and `a:extraClrSchemeLst`.

* Every extension is under its URI, with the `vt:` namespace declared by the child, and the declaration has `standalone="yes"`.
* There are six entries in each list of the effect scheme and three in the connector scheme's, one more `vt:lineStyle` than lines,
  and four variants of each kind.
* A part written reads back as the definition it was made from, and no colour, modifier or list the reader would cut is written.

A package may list a theme part in its content types and leave out the relationship that names it.

* When the document part has **no theme relationship at all**, the reader takes as the drawing's themes the parts whose content
  type is the theme's, in the order of their names. Failing that it takes the part `theme/theme1.xml` beside the document part.
* Only a part that reads as an `a:theme` is taken; any other part stays an unknown part, held as the bytes it is. The report says
  each (`theme_without_relationship`).
* A document part that has a theme relationship is read as before, a part beside the one it names staying unknown.
* A save that changes no theme keeps the file's own way: the part, its content type and the document part's relationships are the
  original's. So does one that only rewrites the part's bytes.
* A save that gives the document another theme relationship, a theme added beside the part, gives the part one too. The model
  writers always write a relationship, and a saved file reads with the themes the drawing had.

**What it costs.** A theme works the page out once and no more.

* The first `theme.apply` on a page of 800 shapes and 2,400 links is one commit, the steps of the recalculation of the whole page.
  The same theme again works out nothing. Another theme, `theme.variant` and "no theme" are one commit each.
* A page of 10,000 shapes that each hold five scheme cells and a lock is one commit, and the locks are looked up through **one
  resolver for the page**.
* The writer pairs themes by hashing: each theme's bytes at most twice, whatever the parts share.
* A page of more than 200,000 shapes to change is refused whole.

### In the window

* **Themes.** "No Theme" (`theme.apply {theme: "none"}`), then one item for each theme of `theme.list`. Its `colours` give the
  thumbnail, the accents on the dark and light colours, and its `fonts` the sample text.
* The gallery marks the page's theme, `page.theme`. A theme the file brought, `custom`, is marked by no item. The gallery's menu
  chooses the page or every page: `scope` `page` or `all`.
* **Variants.** The four of the theme, or of the colour set the page has: `variants[i].colours` is the thumbnail and `name` the
  tooltip, and a press sends `theme.variant {variant: i}`.
* The variant marked is `page.colors`, with `page.styles`. `colors` and `styles` can differ after a `colors` or `styles` call, and
  then no variant is marked.
* A theme applied shows at once, the renderer asking the theme each time it draws.
* **Not built:** swapping a theme's fonts for another's, the theme's background colour, and custom themes.

### Cells with no saved value

A cell with a formula and **no value saved anywhere on the way to it** is worked out where it is read, on the
sheet that asked, with the cells it reads worked out as well. Examples are a style's `THEMEVAL()` with no `V` beside it, or a
shape's formula alone. It is not read as a default, such as the root style's white fill and black line.

* The cell is not written: a save adds no `V` to a cell that had none, and the answers are kept beside the model, never in it.
* A cell with a saved value of its own, `Themed` or not, stands as saved. When an inherited value is not the
  shape's.
* A cycle of such cells is cut.

**Every reader that draws, shows, edits or picks a cell reads it so.**

* **The renderer**: every cell of a shape's frame, look and text, and the cells of the rows of its geometry. So the picture, the
  PNG, SVG and PDF exports and the print agree.
* **`shape.formatting` and the planners of the format commands.** A Quick Style leaves alone a cell that follows the theme by a
  call of `THEMEVAL` and no saved value, as it does one that holds the marker, and a scheme cell that works out to the page's.
* A colour turns off a gradient that a formula with no saved value turns on, and keeps a pattern one works out to. A run cell that
  holds a formula is no plain number.
* **The ShapeSheet window and `sheet.cell`**: the value shown is what the formula works out to, in the unit the cell shows in, and
  an error shows as the error.
* **The copy an `.odg` save makes** of a shape the file does not hold, for the writer reads values.
* **The commands' reader**: `shape.placement` (Size & Position), `shape.move`, `shape.resize` and every command that reads a
  shape's pin, size, turn, flips, ends or connection points.
* **The snap's reads**: the box, the handles, the connection points, the outline of a shape and the line of a guide. Also the
  shape operations, the pen, the connection edges and a shape's text block. A row's `X` of `Width` and no value is the width.
* **The table of layers**: `layer.list`, and the layers the pointer's scene passes over. A layer whose `Visible` is `0` by a formula
  and no value is hidden, and one whose `Lock` is `1` is locked.
* **The window's scene**: a shape's frame, its geometry rows, its ends, its `SelectMode` and its connection points. So a click, a
  rubber band and a drag find a shape pinned, sized or turned by a formula where it is drawn.
* **The group's `IsTextEditTarget`**: `=FALSE` sends the text to the member on top.
* So **a shape pinned at `=1+1` with no `V` is picked, moved, snapped to and shown at 2 inches**. A move writes the cell it moves,
  as a value, and nothing else gains a `V`.
* **The readers of what is not a place or a size.**
  * Shape data: every cell of a row, the label, type, value, format, prompt, the two flags and the language. The picture a field
    shows (the row's `Format`), and hyperlinks (address, description and the three flags).
  * The cells of a container (its type, style and role). A stencil's master: the size and kind its listing shows, the size and the
    pin a drop is made from, and the page scales that decide whether a drop is scaled.
  * The rows of a connector's route, `X` and `Y`, so a route a file leaves the values out of is a route to edit.
  * A layer's colour, where `RGB(255,0,0)` is that colour and a number an index of the table, and a shape's `LayerMember` list.
  * A geometry row's constructor text, `PolylineTo`'s `A` and `NURBSTo`'s `E`: the text the formula gives.
  * A selection by role, a shape operation's container test, the accessibility check's hyperlinks and the connection points of an
    outline's edges.
* **The remaining readers.**
  * The lock test of a walk. That is a replace, a group edited through its members, a shape a container or a callout takes along,
    and a container on a locked layer. It is also a connector's reroute, line jumps and page style, a theme, a format of a group
    and the connection edges.
  * A shape's list of layers wherever it is read: the Assign to Layer dialog's ticks, `select.by_type`, `select.by_region` and
    `select.choices`, a shape operation's lock test and the glue test. Also the obstacle rules that `shape.behavior`, the
    accessibility check and the route scene read.
  * A shape's `Lock...` cells under a theme or a variant.
  * Find's `Value` cells that a formula works out, searched by what it works out to, never by the formula's words, and never
    replaced.
  * The window's page settings and scale (its grid, rulers and Fit, read once for a drawing and revision), a connector label's
    background (kept when its formula paints one), and the unit a scale cell shows in.
* A list over the most one may be, or a formula that gives none, is on no layer. `layer.assign` of the layers a formula names
  already writes nothing and keeps the formula.
* **Not read this way, on purpose:** the cells a command copies as they are (a formula and its saved value are copied), and Find's
  search of a literal formula, which reads the string as written.

**A result that is no value is read by one rule in every reader.** A formula that gives none leaves the cell reading as a cell that
holds no value anywhere on the way. That is an error, a function the evaluator lacks, steps that ran out, or a formula that needed
more than its share of them.

* Such a cell reads **the root style's value, for a shape's cell that the root style holds**, and the reader's own default for any
  other. So a cell is not drawn one way and picked, moved or reported another.
* A number a reader wants is not read from a text, a colour or `#N/A`, and nothing stands in for those. `#N/A` is the answer "no
  value", as the theme gives it for a stop past its list.

**The work is bounded and paid once.**

* **The theme answers once for a look.** Two shapes with the same scheme, variation and Quick Style numbers, both
  lines or both not, have the same answer in the same cell. So a `THEMEVAL()` that names nothing is worked out for the first of
  them and kept for the rest, in at most 262,144 answers. A page of thousands of boxes of one style costs a few steps a box.
* **For drawing, the themed cells.** A frame of the window has 32,000,000 steps for the cells whose saved value is the theme's, the
  preview a save writes 4,000,000, and **an export 1,000,000,000, which is more than its minute allows**. One shape has at most
  4,000,000 of them, because the clock is looked at between shapes.
* Past them a themed cell reads the root style's value: the shapes that are left are drawn as white boxes with black lines. The
  window's list of findings says "drawn with plain colours where the file uses a theme", and an export's `skipped` names
  `ThemeUnanswered`.
* **For drawing, the cells with no saved value.** A frame has a budget of its own beside the themed cells': as many steps again, at
  most 32,000,000 for one shape. A read of a window of the ShapeSheet has 1,000,000.
* **A walk shared out among threads gives each share a part** of the steps of both kinds, of the memory they may take (1 GiB for
  each kind) and of the answers and cells it keeps. When a part is too small the page is walked again on one thread, with the whole.
  So the picture is the same on any number of threads.
* The formatting commands, `shape.formatting` and an `.odg` save have 32,000,000 for the command, and **one for the whole gallery of
  Quick Styles**, which lends it to the readers of its 46 tiles in turn. For the themed cells they have as many for the theme's own
  answers, and 4,000,000 for any other formula, because they have no clock.
* Cells past the budget read as they did before, and the frame says so (`UnsavedUnanswered`, "cells left at their defaults").
* **The answers are kept from one frame to the next.** The window's drawer makes a cache for each document value it draws, held with
  the document. The frames of that value, a pan, a zoom, the rough picture and the full one, work out only what an earlier frame
  did not, in at most 64,000,000 steps and 400,000 answers in all.
* An edit makes another document value, and the next frame is drawn with a cache of its own. So no answer is ever out of date, and
  nothing is kept for a document that is gone.
* A page of 30,000 shapes that follow a style of such cells is drawn themed whole, and its second frame works nothing out.
* **For the readers of one operation.** A reader makes one evaluator when it meets the first such cell, and keeps it with its
  answers for its life. So a cell is worked out once for a reader, and the lists of the page's shapes are built once, not for each
  cell.
* The scene is kept for a revision and reads at most 5,000 shapes. The snap's page is kept for a revision, and its index reads at
  most 10,000. So **a click, a rubber band or a frame of a drag works out no cell**. A query a drag sends (`snap.at`) works out the
  cells of the few shapes it looks at, and no page.
* The steps are one budget for all the readers of an operation: 8,000,000 for a command in all, a batch sharing its own, and the
  same for a scene's build and the connection points it reads later.
* A reader takes 50,000 steps at a time and gives them back when it ends, so a reader made while another is alive still finds
  some. A formula that needs more than 50,000 is given up on, read as saved and not tried again by that reader. A reader that gives
  up on four stops working cells out.
* The evaluator's memory is capped at about 160,000 cells, and one that fills it is let go of and made again. A reader keeps
  400,000 answers at the most, and past them the rest is read as saved.
* A reader keeps at most 64 KiB of one answer's text and 16 MiB of text in all. A text past the first is no answer, and past the
  second the reader works no more cells out.
* **Cells past the steps read as saved: nothing fails and nothing hangs.**
* A print draws its sheets with one cache of what they work out for the document, so a page of twenty sheets works each cell out
  once. An export of a page (a PNG, an SVG or a PDF) draws one frame, whose 1,000,000,000 steps are its whole budget. So does a
  print for all its sheets, and the thumbnail an `.odg` save makes with 32,000,000.
* A walk reads with **one reader**, so a page of thousands of such lists works each cell out once, with an evaluator or two and not
  one for each shape.

A `THEMEVAL` call that a shape takes from a style or a master answers under the shape's own scheme and Quick Style
cells. So the value that sheet saved beside it is not the shape's.

* Take a cell that holds **no value of the shape's own**, whose nearest saved value is a master's or a style's, and whose formula
  calls `THEMEVAL`. It is worked out on the shape where it is read, with the cells it reads worked out as well. That holds with or
  without arguments, guarded or inside another call.
* The same rule covers a value beside `DOCLASTSAVE` or `CONTAINERSHEETREF`, and the cells that read such a cell.
  `SHAPETEXT` is not one of them.
* **The saved value stands** where the shape has no answer. That is where the call gives an error other than `#N/A`, a function the
  evaluator lacks, the steps run out, or the file holds no theme part. For `THEMEVAL` alone it is also where the shape selects no
  theme: `ThemeIndex`, `ColorSchemeIndex` or `FontSchemeIndex` of 0.
* A value of the shape's own (`F="Inh"` with a `V`) and the marker `Themed` read as before.
* The readers are those: the renderer and its exports, `shape.formatting` and the format planners, the
  ShapeSheet view, the commands' reader and the window's scene. Nothing is written to the document, so a save keeps the file as it
  was.
* `FillBkgnd` answers as `FillColor2`: `#4D4D4D` beside a solid `phClr` entry.
* `FillBkgndTrans` answers as `FillForegndTrans` does, from the fill entry the Quick Style matrix picks.

**A cell whose formula reads a cell that is worked out on the shape is worked out on the shape as well.**

* It is a cell that holds no value of the shape's own, whose nearest saved value is a master's or a style's. It is worked out where
  it is read when its formula reads, through any chain of such cells, a cell that calls `DOCLASTSAVE` or `CONTAINERSHEETREF`.
* That cell may be on the same shape, or on another shape of the same instance: a member that names its group by `Sheet.N!` reads
  the instance's group.
* The chain goes on through cells that hold no value of their own and have a formula. It stops at a cell that holds a value of its
  own, the file's or the one a drop gave the instance, and at a cell with no formula. `THEMEVAL` starts none.
* So the gauge of a book file shows the number of the day in its text and its needle at the end of its travel. A phase's heading
  cell follows its text, in the picture and every export of it, in the ShapeSheet, in Shape Data and in the reads the edit
  commands make.
* **One question for every reader.** The chain is walked once for a cell, over the cells its formula names, within the reader's
  steps, and a walk the steps cannot pay for gives no. The readers are the renderer, the commands', the formatting reader, the
  ShapeSheet's read, and the text a field shows.
* **The cells a reader's working out reads are read as the reader reads them**: as saved, unless the rule above works them out.
* So `CONTAINERSHEETREF(1,"Phase")!User.Title` reads the container's cell as the container holds it, its own row's value or its
  master's cache. A separator that holds no `User.Title` row of its own reads `Stage`, its master's cache, and not its heading
  member's text, until an edit of the text works the cell out.
* **`SHAPETEXT` is no call that answers for a shape.** The calls that do are `THEMEVAL`, `DOCLASTSAVE` and `CONTAINERSHEETREF`.
  An inherited cell of an opened file that calls `SHAPETEXT` holds its own row's value or its master's cache.
* An edit of the text works it out and gives the instance its own cell, `F` `Inh` with the `V` worked out, by the commit's rule
  for the cells an instance inherits.
* **A drop holds the answers it worked out.** Each cell whose answer differs from its master's cache is the instance's own cell,
  `F` `Inh` with the `V` worked out, as a reference file holds it.
* So a Save writes the five cells of the gauge (`Prop.Tenure`, `User.Shown`, `User.Share`, the field's `Value` and the needle's
  `Angle`), and the reference application reads the same on opening it.
* **Not read this way:** the text the editors, Find, Copy as Text and the text measure read of a field, which keeps the field's
  saved text.
* Nothing is written by a read: the drawing is as it was opened, and a save adds no `V` to a cell that had none.

## Theme colour sets

A **theme** gives a page its formats, its fonts and its own colours. A **colour set** gives it colours only. DiaCraft ships 24
colour sets of its own, the rows of two palette boards; each design's attribution is in [the design
notes](../design/decorative-sets/0.2.6/implementation.md#theme-colour-sets).

* **`theme.color_set`** takes `set`, an id of `theme.list`'s `color_sets` matched without regard to case, or `custom:<name>` for a
  set of the drawing. It takes `scope` and `page` as `theme.apply` does.
* **`theme.preview`** takes `color_set` alone, not with `theme`, `variant`, `colors` or `styles`.

A set is a colour scheme with a number of its own, 1101 to 1124 in board order, away from the themes' 1001 to
1005 and the 33 to 60 of the sample files' parts. The catalogue holds it as a theme part whose five components carry that number,
with Liberation Sans fonts and the plain formats of the theme Fernwood.

* **On a page with no theme**, that part joins the drawing and is the page's whole theme. A part the drawing holds already, with
  the set's number as all five components, is used as it is.
* **On a page that selects a theme**, the set is kept in **a copy of the page's theme part**. Its `a:clrScheme` is
  the set's, whole, with its number, background and colour variants. The theme's `vt:themeScheme` number, its typefaces, style
  lists and style variants stay.
* A copy the drawing holds already with the same five numbers is used again, so pages of one theme and set share one.
* When the drawing holds no part of the page's theme and the catalogue has none either, the set's own part joins the drawing
  instead. A custom set keeps a part of its own.
* No part of the drawing is rewritten or taken out, and the caps on a drawing's themes hold.
* **A drawing in the older form**, with the set's own part beside the theme's, opens with the colours it had and is not converted.
  A save keeps its parts as they are, and the same set chosen again adds nothing. Such a page moves to the one-part form only when
  an edit asks for a part: another set, effects or connectors.

**On a page that selects a theme**, with its `ThemeIndex` and `ColorSchemeIndex` above 0, a set writes
`ColorSchemeIndex` with its number and `VariationColorIndex` with 0, the set's own order of accents. Nothing else is written: the
theme's numbers for the effects, connectors and fonts, and its style variant, stay.

* **On a page with no theme**, it writes its number in all five scheme cells and 0 in both variants. So the set's own plain formats
  and fonts come with its colours, and the shapes follow the `Theme` style.
* On a themed page no shape begins to follow the style, but one made with `Apply Theme to New Shapes` off. So a shape
  that follows nothing keeps its look, its line weight among it.
* Either way, a shape that holds a colour scheme or colour variant of its own takes the page's, unless `LockThemeColors` or, for the
  variant, `LockVariation` is set. No other scheme cell of a shape is rewritten.
* A shape on a locked layer is passed over, a colour chosen as a fixed colour stays, and the page is worked out again with its
  connectors routed.
* One undo step. A set the pages have already, with every shape following it, is no step.
* A theme applied afterwards gives the page the theme's colours.

A strip of the boards has ten colours, and a theme part twelve slots.

* The six accents are `accent1` to `accent6` in order.
* `dk1` is the text on light, a shape's text colour under the theme's own matrices. `lt1` is the light background, `dk2` the dark
  background (the seventh colour of the variants) and `lt2` the text on dark. The theme's background, `vt:bkgnd`, is the light
  background.
* The light pair is therefore `dk1` on `lt1`, and the dark pair `lt2` on `dk2`. Every pair of the 24 sets is at least 4.5 to 1.

`hlink` is the accent of the set with the highest contrast against its light background, and `folHlink` the next,
ties in accent order, so no colour is invented. Nothing in DiaCraft draws a text with a theme's link colour, and some of these
contrasts are below 4.5 to 1.

Design, Variants, Colors lists a row for each set under the four colour variants and under **Built-In**: its
name, its landscape, its six accents, and the two pairs as "Aa" on each background.

* The landscape is drawn from polygons and ellipses in the set's inks, never from a picture.
* A press sends `theme.color_set` for the page on view, the set the page has is marked, and the pointer on a row shows the set on
  the page. The list scrolls in a short window.
* The Variants gallery opens on any drawing, so that the list can be reached. Its variant tiles and rows stay quiet until the page
  has a built-in theme or a colour set.
* The window offers the page on view only; the command takes `scope: all`.
* After a set, a themed page reports `custom`, and its Variants strip and Colors rows show the set's four colour variants.
* Nothing switches a page to its dark pair: it is held in the part.

**Kept by a save.** `.diacraft`, `.vsdx` and `.odg` drawings keep the parts and the page's cells, and a set read back is the set it
was: the exact colours, selectors and looks.

## Custom theme colours

A drawing can hold sets of theme colours of its own. A set has nine colours: six accents, dark, light and background. The window's
Colors menu and its dialog send these commands.

* **`theme.colors_new`** takes `name`, `colors` (all of `accent1` to `accent6`, `dark`, `light` and `background`, each `#RRGGBB`),
  `scope` and `page`. It makes the set and gives it to the pages.
* **`theme.colors_edit`** takes `name`, `colors` (any of the nine) and `new_name`.
* **`theme.colors_duplicate`** and **`theme.colors_delete`** take `name`.
* `theme.color_set` and `theme.preview` take a set as `custom:<name>`.
* Set names are matched without regard to case. A name is 1 to 64 characters, has no control characters, and is no other master's
  name. A drawing is given at most 1,000 sets.

A set is a hidden master (`Hidden` 1, `MasterType` 2) and a theme part.

* The master's one shape has 18 `User` rows: the nine colours, seven variant colours, `msvThemeInfo` 16 and `msvThemeType` 0.
* The part is a copy of the theme part of the page that takes the set. Its colour scheme holds the nine colours, number 65535 and
  the master's `UniqueID`, and no colour variants. Every other element of the copied part stays.

A page that takes a set holds `ColorSchemeIndex` with the formula `USE("<name>")+65281`, value 65535, and
`VariationColorIndex` 0. `USE` alone gives 254, so the sum keeps the number in any program that follows the function. DiaCraft also
reads a bare `USE` call in that cell as 65535.

The seven variant colours are accent 1 to accent 6 and dark. An edit changes a variant colour only where the
colour it follows changed.

An entry of the theme's fill, line or font lists that names `tx1` or `bg1` takes the set's dark or light, as
`dk1` and `lt1` do. The slots `dk2`, `lt2`, `tx2` and `bg2` keep the theme part's colours, for a set has none of them. It is a rule of how a
colour is worked out, so nothing is written for it, and drawings open and save as before.

Only a page with a theme takes a set. A single page with no theme is refused in words, and with `scope: all`
pages with no theme are left as they are. A shape's own colour scheme takes the page's unless its theme colour lock is on, and a
shape on a locked layer is passed over, as for a built-in set.

A page that names a set the drawing does not hold is drawn with its theme's own colours. `file.open` says so in
`warnings`, and the cells stay as read until a person picks other colours.

* **Which masters are sets**: a master with a `UniqueID` whose first shape has all nine colour rows as `#RRGGBB`. Older custom colour
  masters, of fourteen rows, are not listed.
* **Kept by a save.** `.diacraft`, `.vsdx` and `.odg` drawings keep the master, the part and the page's formula.
* `theme.variant` colour variants do not change a custom set, which has none. A set belongs to its drawing and is not offered in
  others.

Design, Variants, Colors lists the drawing's sets under **Custom**, above **Built-In**, in the drawing's order.
With none there is no heading.

* A row shows a sample (the background, "Aa" in dark and a shape in accent 1), the name, the six accents, and the pairs dark on
  light and light on dark. A name that does not fit is cut with an ellipsis.
* A press gives the page the set, the page's set is marked, and the pointer previews it.
* A right click shows rows under the set's row, for a context menu cannot open inside a menu: Apply to All Pages, Apply to Current
  Page (ticked when the page has the set), Edit..., Duplicate and Delete.
* A row chosen closes the menu, and a refusal, such as Delete of a set in use, is said in the window's notice. The Variants
  gallery's menu stays open until a row is chosen or a click lands outside it.

The menu's row that creates theme colours opens a dialog of the nine colours.

* The name proposed is "Custom Colors" and the least number no master of the drawing has, and the nine colours start at the page's.
* A colour button opens the window's palette without Use Default and No Fill. Its swatches give plain colours, and its More
  Colors... opens the Colors dialog (`window.colorsDialog {target: "theme_<slot>"}`).
* **Apply** makes the set and gives it to the page, and later changes the same set. **OK** does the same and closes. **Cancel** and
  Escape send nothing, and what Apply made stays.
* An empty name, or the name of another set or master, keeps OK and Apply quiet and says why. A command's refusal stays in the
  dialog.
* **Edit Theme Colors** changes the set. When the page has a theme and does not hold the set, it gives it to the page in the same
  undo step; on a page with no theme it changes the set alone.

## Theme effects and connectors

A page selects its effects and its connectors with scheme numbers of their own, `EffectSchemeIndex` and `ConnectorSchemeIndex`,
apart from its theme and its colours. Design, Variants, Effects and Design, Variants, Connectors change one of the two and nothing
else.

* **`theme.effects`** and **`theme.connectors`** take `scheme`, an id of `theme.list`'s `schemes` matched without regard to case,
  and `scope` and `page`.
* **`theme.preview`** takes `effects` or `connectors` alone: not both, and not with `theme`, `variant`, `colors`, `styles` or
  `color_set`.

Seventeen schemes are offered. First come those of the five themes, by the ids `tidepool`, `fernwood`,
`cinderglow`, `inkstone` and `plumline` and the numbers 1001 to 1005. Then come twelve of DiaCraft's own, numbered 1201 to 1212 in
this order:

`moonhalo`, `barkprint`, `mistpane`, `thistledown`, `fenlight`, `brookpebble`, `riverglass`, `fogmeadow`, `switchback`,
`honeydusk`, `pewtermark` and `dewbead`.

* Each holds six fills, lines and effects for shapes, and three for connectors. It names no colour of its own, for a shape's colours
  stay the page's. It keeps the themes' fonts and the connectors' own line ends, and only sizes the arrowheads.
* **A scheme is no theme**: it has no colours, fonts or variants, and the Themes gallery does not list it.
* `theme.apply` and `theme.preview {theme}` refuse its id in words, changing nothing: "Moonhalo is an effect and connector scheme,
  not a theme: use theme.effects or theme.connectors".
* **Drawn:** the fills, lines, corners, arrowhead sizes and outer shadows, the glow of `fenlight` and the soft edges of `fogmeadow`,
  and the reflection of `riverglass`.
* The bevels, materials and lights of `brookpebble`, `pewtermark` and `dewbead` are written into the theme part and not drawn.

`theme.effects` writes the page's `EffectSchemeIndex`, and `theme.connectors` its `ConnectorSchemeIndex`.
`ThemeIndex`, the colour and font schemes and the two variants stay.

* A shape that holds a plain number of that one selector takes the page's, unless `LockThemeEffects` or `LockThemeConnectors` is
  set. A shape on a locked layer is passed over.
* No shape begins to follow the `Theme` style, and the page is worked out again with its connectors routed.
* One undo step. A page that selects the scheme already is not touched, so a call that changes no page is no step.
* A page with no theme is a failure. With `scope` `all` the pages that have none are left out, and it is a failure only when none
  has.

A page's theme is read from the parts that carry its numbers. So a page that takes another scheme's effects or
connectors, or a colour set, is kept in **one theme part that keeps the theme's number and carries what is chosen**.

* That part is a copy of the page's own part, with the donor's lists or colour scheme put in place of its own, each with its
  scheme's number.
* The effect lists are `a:fmtScheme`, `vt:fmtSchemeEx`, `vt:fillStyles`, `vt:fmtSchemeLineStyles` and `vt:fontStyles`. The
  connector lists are `vt:fmtConnectorScheme`, `vt:fmtConnectorSchemeEx`, `vt:fmtConnectorSchemeLineStyles` and
  `vt:connectorFontStyles`.
* **The XML is copied, not written again from what was read.** What DiaCraft does not keep, such as a backdrop, a camera's zoom or
  another program's extension, goes with its list. Everything else of the page's part stays: its typefaces, style variants and
  unknown XML, and its colours unless a set replaces them. The copy spells an element with nothing in it as one tag.
* A copy the drawing holds already with the same five numbers is used again, and no part of the drawing is rewritten or taken out.
* Of several parts of the page's theme that carry the lists wanted, the one that carries the page's colour scheme number answers.
  So a list entry that names a colour of the scheme (`lt1`, `dk1`) shows the set's colour on a page with a colour set.
* The caps on a drawing's themes hold. `.diacraft` and `.vsdx` keep the part and the cells.

The engine makes the small drawing a tile of those two menus shows. It is a function of the engine and no
command, and the window's tiles are drawn from it.

* It is one page of 1.0 by 0.75 inches with the page's theme, colours, fonts and variants. A custom colour set of the drawing is
  included: its hidden master and its theme part go into the sample.
* It holds the scheme's number in the one selector of its menu, and the theme part the command would give the page, made in memory.
* An Effects sample is one rectangle of 0.6 by 0.4 inches. Its soft edges are limited to one eighth of its shorter side, 0.05 inch,
  while a press gives the scheme's full size.
* A Connectors sample is two squares of 0.18 inches, and the connector the connector tool makes between them, with two bends.
* The drawing it comes from is not changed, a page with no theme has no sample, and the sample's recalculation is held to the steps
  of a preview.

## Embellishment and `Apply Theme to New Shapes`

* **`theme.embellishment`** takes `level` (`automatic`, `low`, `medium` or `high`, matched without regard to case), `scope` and
  `page`.
* **`theme.apply_to_new_shapes`** reads the setting, or sets it with `on` (true or false).

The level is the page sheet's `EmbellishmentIndex`: low, medium and high are 1, 2 and 3.

* `automatic` writes 0 where the page holds the cell, and writes nothing where it does not. It reads as the level of the page's
  style variant.
* A shape that holds a level of its own keeps it. The page is worked out again with its connectors routed.
* One undo step. A page that has the level is not touched. A page with no theme is a failure, and with `scope` `all` the pages that
  have none are left out.
* No sample file holds the cell, so the values and the undo label are provisional.
* **What changes:** only shapes whose formulas read `THEMEPROP("Embellishment")`. In DiaCraft's stencils those are the UML Class
  classifier shapes.

`Apply Theme to New Shapes` is the person's setting, `[themes] apply_to_new_shapes` of the settings file, on at
first. That holds in the window, in `diacraft-cli run` and in a headless MCP session, and in the browser it is in local storage.

* A program that opens no settings starts with it on.
* It is in no drawing. A change of it is no undo step and does not mark the drawing unsaved, and a file opened in the window keeps
  it.
* **With it off**, the commands that give a shape its page's theme write no link on it. They are `shape.drop`, `text.box`,
  `connector.add`, the drawing tools, `connector.autoconnect`, callouts, containers, swimlanes, a data graphic legend, and a
  picture, text or link pasted from another program.
* Each shape and member they make that stands for a master shape, where neither holds a `ColorSchemeIndex`, holds its own 0. Its
  master may follow the theme already, and 0 reads as no theme for colours, formats and fonts.
* A master is never linked for such an instance. A colour the master gives by a formula of `THEMEVAL` takes the formula's default.
  A shape with no master gets nothing.
* A group whose master's shape holds the page's number 65534, to read the theme for itself as the three classifiers of UML Class
  do, counts as holding none and holds its own 0 too. A later theme, variant or colour set writes 65534 into it, so it reads the
  page's again, and it follows no style.
* **A later theme, variant or colour set**, a custom set of the drawing among them, gives the waiting shapes of masters the page's
  numbers again. They follow the `Theme` style, through the master or by links of their own
  says, also where the master was never themed.
* A shape on a locked layer or with `LockThemeColors` keeps its 0. A shape with no master takes a theme from `theme.apply` only.
  Shapes on a page already do not change.
* **What the setting does not touch.** A paste of DiaCraft's shapes and a duplicate keep what the source had, and so does an
  AutoConnect copy while the setting is off.
* A theme colour or a Quick Style chosen for a shape still makes it follow the theme. A container
  drawn again in another design follows the theme only if it did before.
* Commands that build shapes and never apply, such as `orgchart.import`, still follow what their master links.
* **In the window.** Design, Variants, Embellishment has the four levels, and Design, Themes ends with the check item
  `Apply Theme to New Shapes`. A page whose level is `custom` marks no row.

## Allow Themes and Remove Theme

**Allow Themes cleared.** Home, Shape Styles, Quick Styles, **Allow Themes** is the check item that keeps a theme
off the shapes selected. `shape.allow_themes` with `allow` false writes, on each shape named, in **one undo step named "Allow
Themes"**, as plain values with no formula:

* **1** in `LockThemeColors`, `LockThemeEffects`, `LockThemeConnectors`, `LockThemeFonts`, `LockThemeIndex` and `LockVariation`;
* in `ThemeIndex`, `ColorSchemeIndex`, `EffectSchemeIndex`, `ConnectorSchemeIndex`, `FontSchemeIndex`, `VariationColorIndex` and
  `VariationStyleIndex`, the numbers the shape **shows**.

Nothing else is written, so the shape is drawn as before and keeps its style links. A later `theme.apply`, `theme.variant`,
`theme.color_set`, `theme.effects` or `theme.connectors` passes over it, for each of the seven numbers is guarded by its lock.
A cell that holds the value already is not written, and a call that writes nothing is no step.

* **What the shape shows** is the number its own cells, master and styles give, as the scheme cells are read.
* Where that is 65534, the `Theme` style's "the page's", it is the nearest enclosing group's number if the shape holds none of the
  five scheme cells and the group holds all five, else the page's.
* It is 0 where no cell is found, so a shape that follows no theme is pinned to none. On a page with no theme every number written
  is 0.
* A shape that holds numbers of its own, such as a shape pasted from a drawing with another theme, keeps them. A shape that shows a
  custom colour set holds the page's formula that names the set's master in `ColorSchemeIndex`; a bare 65535 names no master.
* **Ticking it again** (`allow` true): on each shape that reads as cleared, with any of the six locks on, **the six locks and the
  seven numbers are taken away** where they are plain values. So the shape holds none of them, follows its page again, and the page
  is worked out again.
* The look does not change while the page keeps the theme the shape shows.
* A lock a formula holds, a `GUARD` among them, is kept, and the shape is named in `kept`. A lock that the shape's master or a style
  gives cannot be taken away from the shape, so the shape holds its own 0 for it. A shape with no lock on is left as it is.
* **The check item** reads **ticked** while no shape selected holds one of the six locks, so one cleared shape clears the box.
  Developer, Protection shows the five theme boxes ticked for a cleared shape, for they read these cells.
* The window's `format.allowThemes {allow?}` sends `shape.allow_themes` of the shapes selected on the page on view. Without `allow`
  it is the check item's press, which sends the state the box is not in.
* **Locks.** A shape with `LockFormat` is passed over and listed, as the other format commands do. A shape
  on a locked layer refuses the call whole.
* A group is written itself: its members read the group's numbers when they hold none of the five scheme cells. A theme applied
  to the page passes over those members too, whatever numbers the group holds; a member with a scheme cell of its own follows its
  own cells.
* A shape whose Allow Themes is cleared keeps its theme: Remove Theme passes over it.
* `.vsdx` and `.diacraft` keep the thirteen cells as any cells, and `.odg` keeps them in DiaCraft's own data.

Home, Shape Styles, Quick Styles, **Remove Theme** takes the theme off the shapes selected, and the page and its
other shapes keep theirs. On each shape named that shows a theme, it writes in **one undo step named "Remove Theme"**:

* **0**, as a plain value with no unit and no formula, in `ColorSchemeIndex`, `ConnectorSchemeIndex`, `EffectSchemeIndex`,
  `EmbellishmentIndex`, `FontSchemeIndex`, `ThemeIndex`, `VariationColorIndex` and `VariationStyleIndex`.

Nothing else is written: the style links, the fill and line cells, and the shape's own `LineWeight` stay. 0 reads as no theme, so
the shape is drawn with the look of no theme.

* **A later choice for the page.** A theme, "no theme" included, takes the eight cells away from each shape that Remove Theme left.
  So do `theme.variant`, `theme.effects` and `theme.connectors`, and the shape follows its page again.
* A colour set (`theme.color_set`, a custom set or `theme.colors_new`) takes `ColorSchemeIndex` alone, so the shape keeps the look
  of no theme. A later theme takes the other seven.
* **A shape that Remove Theme left** holds a plain 0 in the seven cells other than `ColorSchemeIndex`, and in that one a plain 0 or
  no cell. `theme.preview` shows such a shape as a press of the command would.
* A shape with any theme lock on, or on a locked layer, keeps its cells. A page that has the theme or the variant already is changed
  too. A colour set the page has, with no cell to take, is no step.
* After a colour set the shape reads the page's colour scheme again, so Remove Theme can write that one 0 once more.
* **Which shapes.** The shapes named, and the shapes inside them, each that **shows a theme**: one of its five scheme numbers reads
  other than 0, as Allow Themes reads them.
* A shape that shows none, on a page with no theme or after Remove Theme, is left as it is, and a call that changes nothing is no
  step.
* A shape whose Allow Themes is cleared is passed over and listed in `cleared`, and a call of only such shapes is refused in words.
  A shape with `LockFormat` is passed over and listed, and a shape on a locked layer refuses the call whole.
* **The menu item** is greyed where no shape selected, nor one inside it, shows a theme with Allow Themes ticked. A mixed selection
  with one such shape enables it. The window's `format.removeTheme` sends `shape.remove_theme` of the shapes selected on the page on
  view.
* `.vsdx` and `.diacraft` keep the eight cells as any cells, and `.odg` keeps them in DiaCraft's own data.

## Page designs

The Design tab's Backgrounds and Borders & Titles galleries hold **25 page backgrounds and 24 borders with titles of DiaCraft's
own**. Each is drawn as ordinary shapes on a background page, so a person edits it, a save holds it, and a change of page size draws
it again.

* They are original designs. The first 24 backgrounds and the borders come from the specimens listed in [the design
  notes](../design/decorative-sets/0.2.6/implementation.md#page-backgrounds-and-borders). The 25th background, Sketch Paper, is.
* A design is one group of its shapes, and a border has a footer of the page number and the date.

**The commands.** `page` is the first page that is not a background when it is left out.

* **`page.design_background`** takes `design`, an id of `page.designs`' `backgrounds`, or `none`. **`page.design_border`** takes an
  id of `borders`, or `none`.
* **`page.design_background_color`** takes `color`: `#RRGGBB`, a colour of the theme as `theme:accent1` or `theme:accent1:40`, or
  `default`.
* **`page.design_title`** takes `text`, the words of the title of the page's border design.
* Each call that changes the drawing is one undo step. Taking away what is not there, setting the title words it has, and giving the
  ground the colour it has make none.
* Choosing the design the page shows already draws it again, which takes back edits to that design's shapes. The title words stay.
* **A change that would remove or rewrite a design shape on a locked layer is refused whole**, in
  words that name the shape and the layer. A design group on a locked layer bars its title words and its ground's colour too.

**In the window.** The Backgrounds gallery has a blank No Background tile over the 25 designs, and Borders & Titles a blank No
Border and Title tile over its 24. The tile the page shows is marked.

* The Down key moves through the tiles, and Enter chooses the tile with the focus. That tile is outlined, and the mark of the design
  the page shows stays when the focus is on another tile.
* A tile is drawn by the renderer from the design on a sample page of 4 by 3 inches.
* To edit a title, open the background page's tab and double-click the words, or send `page.design_title`.

The design page is a background page (`VBackground-N`) that holds at most one background and one border of the
pages that name it. It is found by the marks of its shapes. A person's own background page, and a design page whose design shapes
were all deleted, is not one.

A design is drawn on a logical page of 400 by 300 units, where `U` is `MIN(PageWidth/400, PageHeight/300)`.
Shares of the page's width and height stretch with the page, and a number of units keeps its look: a stroke, a title band, a cut
corner. Strokes and title letters are lengths on paper, with the drawing scale divided out.

Every length of a design's shapes is a formula of the page's own cells (`ThePage!PageWidth`), and every colour is
the literal ink of the design: a theme does not replace it. A save into VSDX or `.diacraft` keeps the formulas, so a reopened
drawing resizes. An `.odg` or `.otg` save writes the design page as any background page.

Every shape of a design holds `User.DiaCraftDecor`: `background:<id>`, `border:<id>`, `title:<id>` or
`ground:<family>:<id>`. The page number and the date, which are members of a border's group, hold `footer:<id>` with the border's
id. The ground lies under the background, the background under the border and the title, and a person's own shapes over all of
them.

A design page takes the size and drawing scale of the largest page, by area on paper, that names it directly or
through other backgrounds. It does so in the same undo step as the change that made it.

A person's own background page is kept: the design page names it as its own background.

* A design page over one leaves out the plain paper ground, which would hide it. Folio Seam's mist and the gradients of Estuary
  Wash and Silt Halo are the design, and are drawn.
* Taking every design off gives the page that background again, and removes a design page left with no shape that no other page
  names. A person's shapes on a design page stay.

A design page that another page also names is copied before a change for one page, a design or its title words,
so that the other page keeps what it had. A change made on the design page's own tab changes it for all.

A change of one family leaves the shapes of the other as they are, and so a person's edits to them. The title
words, characters and fields, go to the next border; the formatting runs of the old words do not.

**Background Color.** Design, Backgrounds, the last row of the Backgrounds menu, sends `page.design_background_color`,
as the window's `format.backgroundColor` does. It writes the colour picked into the **ground** of the page's background design.

* A solid ground's `FillForegnd` becomes the colour. A gradient ground's first ink, `FillForegnd` and the first stop's
  `GradientStopColor`, becomes it while the second stays.
* The design's other shapes keep their inks, and no background page is made.
* A theme colour writes what writes: a formula that follows the theme **of the design page the ground is drawn on**.
  A theme given to every page (`theme.apply {scope: all}`), or to the design page on its own tab, changes it. A theme given to one
  foreground page alone does not reach its background page.
* A colour typed, standard or recent is fixed, `RGB(r,g,b)`, and stays through a theme change. `default`, **Use Default**, gives back
  the design's own first ink.
* A pick is one undo step, "Background Color", and a pick of the colour the ground has is none.
* **Refused in words, with nothing changed**, on a page that shows no background design ("no background design"), and on one whose
  design has no ground ("no ground"). A design over a background page of the drawing's own leaves its paper out.
  `none` is refused, for No Background is the gallery's own tile.
* **Which pages.** A pick for a page whose design page another page names copies it first. A pick on the
  design page's own tab changes it for all. This is provisional.
* **With the gallery.** A tile chosen afterwards, the same one included, draws the design again with its own ground. A change of
  the border leaves the ground as it is.
* **The window.** The row is enabled while the page on view shows a background design of DiaCraft's that has a ground. Otherwise it
  is quiet, its arrow opening nothing and its tooltip saying why.
* It opens the Fill menu's palette beside it: Use Default, the ten theme columns with their shades, the variant, standard and
  recent colours, and More Colors..., which opens the Colors dialog with `target` `background_color`. There is no No Fill and no
  Fill Options. Its theme colours are those of the design page.
* A save into `.diacraft`, VSDX or `.odg` keeps the colour with the design page, and it can be changed again after a
  reopen.

**Sketch Paper.** **Sketch Paper** (`sketch-paper`) is the last background. Its group holds the ground, in the paper ink
`#EFE9DC`, one shape of 140 fibres and one shape of 160 specks, both in the ink `#D9CFBC`.

* A fibre is a `MoveTo` and an `ArcTo` row: 3 to 9 units from end to end, bowed by a fifth of its length at most, 0.35 units wide
  on paper, 40 % see-through. The 140 stand in one `Geometry` section.
* A speck is a dot of a radius of 0.25 to 0.6 units, 25 % see-through. Each is the one `Ellipse` row of its own `Geometry` section,
  because that row stands alone in a section.
* The places come from `splitmix64` of a fixed number, so every page of one size gets the same paper.
* The group and its three shapes hold `SketchEnabled` 0 of their own, so the sketch of a style or a theme leaves the texture plain.
* Everything else is as for any background design. Over a person's background page the paper ground is left out,
  and Background Color colours the ground.
* The window command `format.paper {on?}` adds the paper to the page on view, or takes it off, with `page.design_background`. It is
  the row that reads **Add Paper**, or **Remove Paper** on a page that has the paper. It takes off only the paper: a page with
  another design is left as it is. No menu holds that row.

**Not built:** a page added does not take the latest background or border by itself, and a theme or variant applied to a design page
does not change the designs' inks.

## The colour palette and the theme preview

The Fill, Line and Font Color menus offer the theme's colours, its variant colours, the standard and recent colours, and the Colors
dialog. A theme shows on the page while its tile is under the pointer.

* **`theme.colors`** lists the palette of a page.
* **`theme.preview`** takes `theme` (an id of `theme.list`, or `none`), `variant`, `colors`, `styles`, `scope`, `page` and `ids`. It
  is **worked out on a copy of the drawing: the session is not touched**.
* A page of more than 5,000 shapes, or one that takes more than a tenth of the steps of a recalculation, is refused in words.
* **`shape.format {fill, line}`** takes `#RRGGBB`, `none`, `default` or `theme:<colour>[:<shade>]`.
  **`text.format {color}`** takes the same, but for `none`, for the text's `Color` of the shapes or of the characters of `start` to
  `end`.
* The window's `window.colorsDialog {target, close?}` opens the Colors dialog. `target` is `fill`, `line`, `color`, `stop_color`,
  `line_stop_color`, `fill_background` or `shadow_color`.
* A `<colour>` is `light`, `dark`, `background`, `accent1` to `accent6`, or `variant1` to `variant7`. The names `THEMEVAL` answers
  also work, such as `AccentColor2`.
* A `<shade>` is a whole number from -100, darker, to 100, lighter: the `delta` of `MSOTINT`.
* A word that is neither is refused in words that name what is taken. The answer to a refused word is short, however long the word
  was.

**A theme colour is a formula, so that it follows the theme.** The cell holds `THEMEGUARD(THEMEVAL("AccentColor2"))`,
or with a shade `THEMEGUARD(MSOTINT(THEMEVAL("AccentColor2"),40))`.

* `THEMEVAL` answers the colour of the page's theme, and `VariantColor1` to `VariantColor7` those of its colour variant.
* `MSOTINT` gives the shade. Above 0 the lightness rises by that share of the room to the top; below 0 it falls by that share of
  itself.
* `THEMEGUARD` marks the cell as following the theme. It evaluates to its argument, and a later format replaces the formula, as it
  does a `THEMEVAL()`.
* The cell's value is the colour it works out to on the page. A theme applied afterwards (`theme.apply`, `theme.variant`) works the
  page out again, and the value follows.
* **A colour from Standard Colors, Recent Colors or the Colors dialog is `RGB(r,g,b)`**, and no theme changes it.
* A pick on a shape that reads no theme, such as a shape with its own style or a pasted one, makes it read the page's. It follows the
  page's `Theme` style for the families that have no style of their own, an instance through its master's shape.
  The scheme cells that send a shape to its page are written 65534 where it does not read them so, as a Quick Style does.
* A page with no theme needs neither. The formula answers the no-theme table (`#9DBB61` for the second accent), and a theme applied
  later links the shape and works the formula out again.
* A fill or a line colour is as the Format page says for [a fill](format.md) and [a line](format.md): a solid pattern, with a gradient turned off.
* **Bounded.** A colour of the theme, or `default`, is put on at most 10,000 shapes in one command, groups opened. More are refused
  in words before any work is done. A plain colour is held to the 20,000 shapes any format takes.
* The shapes named are made to follow the theme **in one pass over their places**, with one planner and one resolver.
* **The shapes named are themselves found in one walk of the page**, which stops at the last one found, and the page a command works
  on is found by walking each page once for all the names.
* A shape not on the page is refused in the same words as before ("page 1 has no shape 999"), in the order the shapes are named.

Each column is the colour and five shades.

* An accent and a variant colour are lightened by 80, 60 and 40 percent, and darkened by 25 and 50.
* The light colour, the first and third columns, is darkened by 5, 15, 25, 35 and 50. The dark colour, the second and fourth, is
  lightened by 50, 35, 25, 15 and 5.
* A swatch's tooltip is the colour's name, its theme name and its shade, such as "Turquoise, Accent 6, Darker 25%". The colour's
  name is a hue word, with `Light` or `Dark` in front, and the greys go by lightness.

**The palette has ten columns.** **The first four are white, black, white and black in every theme state, and the
last six are Accent 1 to 6.**

* **The third and fourth columns repeat Light and Dark.** A pick of one writes the same formula as the same swatch of the first two,
  such as `THEMEGUARD(THEMEVAL("Light"))` or `THEMEGUARD(MSOTINT(THEMEVAL("Dark"),25))`.
* `theme.colors` answers each column with its `column`, 1 to 10, for two columns name the same colour.
* Background is no column of the palette, and `theme:background` is still a colour a command can name.
* The window names a repeated column's swatches `palette.fill.theme:light:-25@3`, the place after an `@`, so that no two elements of
  the menu share a name.
* Its Use Default row shows the swatch of the column that picks Accent 1 for a fill, or Dark for a line and text, whichever place
  it is in.

The ten standard colours are DiaCraft's own: Dark Red, Red, Orange, Yellow, Light Green, Green, Light Blue,
Blue, Dark Blue and Purple. `theme.colors` lists them.

`default` hands the cells to the theme. For a fill those are `FillForegnd`, `FillPattern` and
`FillGradientEnabled`, for a line `LineColor` and `LinePattern`, and for text `Color`. Each becomes the call `THEMEVAL()` with the
marker `Themed`, what the `Theme` style holds. So the shape has the colour its theme gives it and follows a theme applied later.

A colour chosen in the Colors dialog, or picked from the recent row, is the latest of ten that the three
controls and the pane share. The ten Standard Colors are always on the menu and are not added, and a theme colour is not a colour to
remember, for it follows the theme. **They are kept while the window is open, and not between runs.**

The Colors dialog's Custom tab has a colour field, hue across and saturation down, and a
lightness bar.

* It has a Color model of two, **RGB** (Red, Green, Blue) and **HSL** (Hue, Saturation, Lightness), and the swatches of the colour
  chosen and the colour in use.
* Its Hex box takes `#RRGGBB` and is refused in words when it is no colour. It takes the keyboard with its text selected.
* The Standard tab is a grid of twelve hues in six lightnesses and a row of greys.
* OK sends one `format.shape`, `format.text`, `format.gradient` or `format.shadow`, with the colour as `#rrggbb`. Cancel and Escape
  change nothing.
* For the text colour, with a text box that was open, OK sends **the characters that were selected in it**. The box closes while the
  dialog is up, what was typed is sent, and the box opens again over the same characters when it ends.

**A preview is made on a copy of the drawing** by the code `theme.apply` and `theme.variant` run. So the session
is not touched: no command, no undo step, no revision, no unsaved mark, and the redo stack is kept.

* **Budget.** The pages of the copy hold at most 5,000 shapes, counted before anything is copied and stopping at the cap. Their
  recalculation takes at most a tenth of the steps of a document's, where a rectangle is about 180 steps.
* A page past either is refused in words ("apply the theme to see it"), and the window says so once for the tile.
* The window asks for the copy when a tile is under the pointer, and makes it once for the drawing, revision, page and tile. It
  draws it on a render worker of its own in place of the page's picture, and **lets it go in the first frame with no tile asked
  for**.
* Moving to another tile stops the picture being drawn, and the picture of the one before stays until the next arrives. A tile that
  is the page's theme and variant already is not previewed.
* **The copy is made on a thread of its own.** The window goes on drawing, **shows nothing different until the copy comes**, and
  drops a copy for a tile the pointer has left.
* The preview of the tile before stays at most 150 ms while the next is made, so that quick tiles do not flicker. Where no thread can
  be had, on the web, the copy is made in the frame that asks.
* `theme.preview` takes no Quick Style, layout or Embellishment; the menus of these preview the command of their press.

**The other menus and galleries that preview.**

* **What:** the Align rows, Auto Align, Auto Space, Auto Align & Space, Distribute Horizontally and Vertically, the Quick Styles
  tiles, the Container styles and designs, the Callout tiles and the Re-Layout Page gallery. A row that opens a dialog or is greyed
  previews nothing.
* **How:** the engine runs the same command with the same parameters on a copy of the drawing, from a named list of commands, none
  of which opens a file or a dialog. So the page shows what a press makes.
* Nothing of the drawing moves: no undo step, no revision, no unsaved mark, and the redo list is kept.
* **Budget:**, 5,000 shapes on the page and a tenth of the recalculation's steps. Past it the status bar says so,
  and the press still works. What a press would refuse shows no preview and no words.
* **Where:** the copy is made and the command run on the preview worker's thread. So a page of a thousand shapes and as many
  connectors, on which Align takes seconds, shows its preview when it is made, and does not stop the window meanwhile.
* A copy still being made when the pointer goes to another row is finished and dropped, and the next row's follows it.
* **When:** the pointer has moved onto the row or tile and rested for a tenth of a second. A menu opened by the keys under a still
  pointer shows nothing.
* The page goes back when the pointer leaves, the menu closes or the row is pressed. The selection's box and handles are hidden
  while a command's preview shows.
* No preview is made while a text is open, and the view does not move.

**Every drawing saved as `.odg` keeps the shape's own formulas of the cells the writer has an attribute
for.** The value is in the file's attribute, and the formula is carried in DiaCraft's data on the shape's style.

* So the colour a theme pick gives (`THEMEGUARD(...)`, `THEMEVAL(...)`) follows the theme when the file is read again.
* So does **a fixed colour's `RGB(r,g,b)`**: a colour from Standard Colors, Recent Colors or the Colors dialog, and the fill and line
  the swimlane, pool and container stencils write.
* So do **a formula a person types in the frame or style cells** in the ShapeSheet window, and **the pin of `shape.pin`**
  (`Width*0`).
* A formula that names another shape (`Sheet.2!PinX+2`) comes back naming it, the shapes a formula names keeping their `ID`s.
* **So does a formula the copy takes from the shape's master.** `Sheet.5` for the master's group is written as the `ID` of the group
  instance, in the geometry, the text and the style cells. A structure read back from an `.odg` is worked on as one read back from a
  `.diacraft` file.
* **What the reader works out stays said.** The frame of a line, worked out from its ends, is written as its value. The check after
  a save names it, and the save of a drawing from a VSDX file says how many.
* **A group's members keep the formulas of their place and size, their own and their master's**: the shares of the group's frame
  `shape.group` writes, a page design's formulas of the page's size, and an org chart position's parts.
* A group keeps the formulas of its own frame in its entry of DiaCraft's document file. The formulas of a flat `.fodg`'s group frame
  are values, for a flat drawing has no document file.
* **A connector's line look from its master stays inherited**. An ERD relationship's
  `IF(Prop.Identifying,1,2)` for its pattern, and its line ends' formulas of its Shape Data, run from its master again.
* **Any other formula a style cell has from its master or a style sheet stays too**, for the fill, line, line-end, alignment and
  margin cells the writer has an attribute for. It is carried in DiaCraft's data, like the shape's own, while the attribute says the
  value it works out to.
* An inherited formula that is a bare number is a constant. One that names the theme, or is longer than 1,024 bytes, or is a style
  sheet's and names a shape, stays the constant it works out to.
* **One that the master holds and that names another shape of the master (`Sheet.N`) is kept naming the shape of the instance that
  stands for it.** An example is a member's line pattern that follows its group's shape data. It is the constant when nothing of the
  instance stands for that shape.
* A shape that follows the `Theme` style and holds a dash of its own holds the cap it resolves to, so the dash is named for that cap.
* **A text colour that is a formula is kept too**, by Save As and by a save in place into a drawing opened from an `.odg`. So are the
  size and the alignment of a text.
