---
id: whats-new
title: What's New
summary: The release notes of DiaCraft 0.3.0 and of the versions before it.
keywords: what's new, new, release, release notes, changes, changelog, version, update, updated
unlisted: yes
site: no
---
These are the notes of DiaCraft 0.3.0 and of the releases before it. [All release notes](https://diacraft.dev/changelog) are on the website.

## New in 0.3.0 {#v0-3-0}

DiaCraft 0.3.0 is in preparation. Its release notes come with the release.

## New in 0.2.8 {#v0-2-8}

Opens Mermaid, Graphviz DOT, GraphML and BPMN files and the legacy XML drawings, saves a page as an Excalidraw scene and exports slides, all ported from contributed pull requests. Connectors go round the shapes in their way. The main controls read in seven more languages, spelling is checked, and arranging gains Distribute, Auto Align, Array Shapes and more snap targets.

### Files from other programs {#v0-2-8-files-from-other-programs}

- **Mermaid flowcharts.** `.mmd` and `.mermaid` files open, and Mermaid text pastes, as drawings of DiaCraft’s flowchart shapes with glued connectors (contributed by Djelli96, [pull request 51](https://github.com/intergrado/diacraft/pull/51)).
- **Graphviz DOT.** `.dot` and `.gv` graphs open as editable drawings, with their labels, colours, arrowheads and compass points. A graph with a layout keeps it, and any other is laid out in the direction it asks for (contributed by Djelli96, [pull request 79](https://github.com/intergrado/diacraft/pull/79)).
- **GraphML.** `.graphml` files open with nodes as shapes, groups as containers, edges as connectors glued to their shapes, and data as Shape Data (contributed by Djelli96, [pull request 84](https://github.com/intergrado/diacraft/pull/84)).
- **BPMN 2.0.** `.bpmn` process models open with a page for each diagram, pools with their lanes, and glued connectors. A model with no diagram is laid out (contributed by Djelli96, [pull request 85](https://github.com/intergrado/diacraft/pull/85)).
- **Legacy XML drawings.** `.vdx`, `.vsx` and `.vtx` files open as new drawings and stencils, and DiaCraft says what it left out (contributed by Djelli96, [pull request 54](https://github.com/intergrado/diacraft/pull/54)).
- **Refusals in words.** A DOT, GraphML or BPMN file that DiaCraft cannot open says why, in place of calling the file damaged. A loop that leaves and returns at one point keeps its arrowhead.

### Excalidraw and presentations {#v0-2-8-excalidraw-and-presentations}

- **Excalidraw scenes.** Save As and Export write a page as an Excalidraw scene, alone or inside a PNG or SVG picture. Copy puts shapes or a page on the clipboard as Excalidraw. Rectangles, ellipses and diamonds stay shapes, connectors stay arrows glued to them, and labels stay on their shapes (contributed by Djelli96, [pull request 53](https://github.com/intergrado/diacraft/pull/53)).
- **Paste from Excalidraw.** Shapes copied in Excalidraw paste into a drawing as shapes, and Paste Special lists them as an Excalidraw Scene. A pasted GIF is kept as a picture.
- **Slides.** Export writes the pages as a `.pptx` presentation: one slide for each page, with the page’s name as its title (contributed by Djelli96, [pull request 80](https://github.com/intergrado/diacraft/pull/80)).

### Languages and spelling {#v0-2-8-languages-and-spelling}

- **Seven more languages.** The ribbon, the mini toolbar, the drawing’s right-click menus and parts of Options read in Brazilian Portuguese, Danish, French, German, Italian, Spanish or Swedish. Choose one in File → Options → Language, or with `diacraft --lang` for one start. The rest of the window stays English.
- **Spelling as you type.** A misspelled or repeated word is marked while you edit a shape’s text. Its right-click menu offers suggestions, Ignore All and Add to Dictionary.
- **The Spelling window.** Press F7 to go through the misspelled and repeated words of a drawing, with Ignore, Change, Add and Delete. Keep dictionaries of your own in File → Options → Proofing.
- **The language of text.** Review → Language, or the language on the status bar, sets the proofing language of text, shapes or the drawing. Choose your editing languages in Options → Language.
- **Dictionaries.** Every desktop download carries spelling dictionaries for 18 languages besides English. The browser version checks English, and takes a dictionary file of yours for the visit.

### Connectors {#v0-2-8-connectors}

- **Round the shapes in their way.** A right-angle or curved connector goes round other shapes, with its label kept clear. A shape dropped or moved onto a connector sends it round, and one moved away straightens it again, in the same undo step (contributed by Djelli96, [pull request 44](https://github.com/intergrado/diacraft/pull/44)).
- **Ends and curves.** A connector between shapes side by side ends on the outline of a diamond, a circle, a triangle or a BPMN gateway. A curved connector is one smooth curve, and a line with a hollow arrowhead stops at the head’s corner.
- **Glued ends.** An end glued to the whole of a shape takes its place at once when you let go of the other end or split the connector.
- **Splitting.** A shape dropped on a connector splits it only when the line passes near the shape’s middle. The shape goes onto the line, and both parts glue to it.

### Arranging and snapping {#v0-2-8-arranging-and-snapping}

- **Distribute.** Home → Arrange → Position has Distribute Horizontally, Distribute Vertically and More Distribute Options…, which space three or more shapes evenly in eight ways. An option adds guides that hold the spacing.
- **Auto Align and Auto Align & Space** line up connected shapes and space them one gap apart, chain by chain.
- **Array Shapes and Move Shapes** repeat the selected shapes in rows and columns, or move them or a copy by a distance and an angle.
- **The pin.** Point at a shape’s rotation handle to see its pin, and drag the pin to change the point the shape turns about. It snaps to the corners, the middles of the sides and the centre.
- **Snapping.** Shapes snap to extension lines, isometric angle lines and more targets, and each snap strength sets how far its kind reaches. Inside a container, the dynamic grid lines shapes up with its margins and middles, and a connection point snaps to a guide and stays on it.
- **Live previews.** Rest the pointer on Align, Distribute, Auto Align, Auto Space, Quick Styles, Container, Callout or Re-Layout Page to see the result on the page before you choose.
- **Update Alignment Box** fits the box of a shape or a group to what it draws, without moving anything.

### The window {#v0-2-8-the-window}

- **The mini toolbar.** A right click on the drawing shows a toolbar of fonts, styles, alignment and order above the menu. A right click on text you are typing opens a menu and a toolbar for the words.
- **Drawing Explorer** lists each page’s shapes and layers, selects a shape, and renames pages, shapes, layers, masters and styles with F2.
- **Panes and windows.** Every task pane but Help floats over the drawing and docks again. View → New Window opens another view of the drawing as a tab, and Ctrl+F6 or Ctrl+Tab switches between them.
- **Touch.** One finger moves the page and two zoom it. Tap a shape for its handles, its mini toolbar and its text, and drag shapes from the Shapes window with a finger.
- **Behavior.** Developer → Behavior sets a shape’s handles, how it resizes, whether it splits connectors and prints, and how a group selects, takes dropped shapes and edits its text.
- **Formatting.** Format Shape’s Fill and Line sections fold, and a linear gradient has a Direction list. Home → Line’s Weight, Dashes and Arrows menus offer more choices.
- **Shapes and pages.** A shape’s own menu commands from a file run, in one undo step. Convert to Group turns an EMF or WMF picture into shapes you can edit. Page Setup has an Apply button, and a page tab’s Insert asks for the page’s setup first.

### For programs {#v0-2-8-for-programs}

- **The master editor and your own stencils** work from the command line and the MCP server. Make and edit stencils, add masters from shapes, copy and reorder them, and keep My Shapes. Edit a master, and every shape that uses it follows. Their window comes in 0.3.1.
- **Spelling.** The command line and the MCP server check the spelling of a drawing or a text, correct words, keep custom dictionaries and add Hunspell dictionaries.

### Data, shapes and reports {#v0-2-8-data-shapes-and-reports}

- **Linked data.** Link Data, Quick Import and Autolink match texts without regard to letter case or blanks at the end. A `.vsdx` file keeps a data set’s link rules and Shape Data dates, and workbook dates of 1900 and of Chinese, Japanese, Korean and Thai formats come in as dates.
- **Reports and lists.** The Inventory report counts the shapes that come from a master and the connectors you draw. The Valve list shows a valve’s tag when it has no text, and the process lists sort by Displayed Text.
- **BPMN and org charts.** BPMN events, flows and messages look like their kind, and an activity’s markers stand in the usual order. An org chart card keeps a title of several lines when you change the chart’s style.
- **Formulas and links.** Formulas read names with spaces or points, a shape by its master’s name and ID, and rows by number, and follow a shape that changes its ID. A link to a page follows the page when it is renamed.
- **Finding shapes.** The Shapes window’s search lists the stencils you have open first and shows every match at once.

### Fixes {#v0-2-8-fixes}

- **.drawio files.** A file with thousands of BPMN library shapes opens, where 0.2.7 refused it, and a page of 2,000 opens in half the time and memory. A hidden shape or connector saved or copied as .drawio keeps its outline, fill, line and route.
- **Saving and opening.** `.vsdx` files keep their comments whole and the linked data DiaCraft has no field for. Save As keeps the data sets of a file whose second data list it could not read. An `.odg` drawing keeps a connector glued to another connector, also across rings of connectors.
- **Linked file names.** A linked text file whose name has a `#` after its last point, or a `#` and no point, keeps its name when a `.vsdx` drawing is saved and opened again.
- **Pattern pictures.** An `.odg` save writes the tiles of up to 256 fill patterns as pictures that other programs show. It stopped at 128, as it counted each pattern twice.
- **Nothing lost.** My Shapes and Favorites stay in their folder, or the browser’s storage, after you open a file. In the browser, a save the window gave up on cannot write an older drawing over a newer save of the same file. A recovery copy that cannot be read for a moment is kept for a later scan.
- **Crafted files.** Very long part names, many pictures, long chains of connectors and GraphML files of many namespaces no longer take memory or time without bound. Nor do comments parts, dictionary archives and large UTF-16 `.vdx` files.
- **Memory and folders.** An `.odg` drawing that would need more memory than is left is refused in words, as a `.vsdx` drawing is. With `--automation-read-root`, a program cannot open a stencil outside the folders you granted, even one you have open.
- **Imports.** A DOT file with a stray word after its graph opens, and a DOT font keeps its whole family name. A GraphML label in HTML starts each block on one new line. A `.vdx` page keeps its size, and the labels of connectors side by side on an imported loop no longer overlap.
- **Editing.** The Pencil draws on from either end of a line. Remove Theme keeps a shape’s line weight. Deleting a pool’s frame takes its free lanes with it. Changing a shape data set in Define changes the shapes that use it.
- **Shape operations.** Union, the other shape operations and the EMF picture of a copy no longer fail on a fill whose curve runs straight past its end and back. In the browser, such a fill could end the page.
- **Numbers and pictures.** `CEILING`, `FLOOR` and `TRUNC` give the right whole number for very large values. A PNG of a page on white paper has no pale last row or column.
- **Undo names.** The Undo list names Define Shape Data, Group, Apply Background, Lay Out Shapes, Apply Theme to Page and Size & Position 2-D as the ribbon does.
- **Spelling.** A shape with a long text and many misspelled words no longer slows the window while you type. A spelling check that fails, or a dictionary change that cannot be saved, says so.
- **File choosers.** A file chooser that fails says so, in place of looking as if you cancelled. This holds in Open, Save, Export, Print, Insert Picture, Insert Link, Compare Drawings and Reports, and for stencil and dictionary files.
- **Dialogs and panes.** A refused field in Define Shape Data keeps the dialog and what you typed. Page Setup’s custom size follows the orientation of its boxes. In Refresh Conflicts, Delete All Listed Shapes and Keep All Listed Shapes act only on the shapes listed.

### Known issues {#v0-2-8-known-issues}

- **No window for masters and stencils yet.** Their controls in the Shapes window are greyed: use the command line or the MCP server until 0.3.1.
- **Languages.** The rest of the window, the help and the command line stay English. Spanish of most American regions is checked with one Latin American dictionary, and Austrian German with German.
- **Dictionaries in the browser.** A dictionary file you add lasts for the visit.
- **Excalidraw scenes.** A scene holds one page. Save the drawing as a `.diacraft` file too when it has more.
- **DiaCraft’s own looks.** Shape effects, bevels, 3-D rotations, the hand-drawn look, and the icon sets and text styles of data graphics are drawn by DiaCraft’s own rules, and may change.
- **No hand-drawn button yet.** Turn the sketch on in the ShapeSheet or with a command.
- **Stencils in the browser.** The first time you open a stencil other than the two built in needs a network connection. The browser version writes no recovery copies.
- **Link rules from 0.2.7.** A Never or Always link replace rule set in DiaCraft 0.2.7 has to be chosen once more.
- **Touch and pen.** Touch was tried by hand only in the browser version on a phone, where dragging and placing shapes worked. The desktop app’s touch and pen were not tried on a touch screen for this release.
- **Save As on a Mac with an accessibility tool.** If you open the Save As format list with VoiceOver or another accessibility tool and press Escape, the Save panel can disappear while it is still open. Press Escape once more to get DiaCraft back.

## New in 0.2.7 {#v0-2-7}

Brings data into drawings. Import a text file or a workbook and see its rows in the External Data window. Link them to shapes, refresh them, and show them with data graphics of your own.

Adds shape effects and bevels, theme effects and colours of your own, a hand-drawn look, and a Help pane with F1 help, ScreenTips, KeyTips and a search box. It also adds recovery copies of unsaved drawings, printed headers and footers, document properties, Check Diagram, Compare Drawings and Save as Web Page.

Edit Points, guide points, Rotate Diagram and four new cross-functional flowcharts come too. .drawio library shapes open as DiaCraft’s own, and the browser version fetches its stencils when you open them.

### Data in your drawings {#v0-2-7-data-in-your-drawings}

- **Import.** Data → Quick Import brings a text file (`.csv`, `.tsv`, `.txt`) or a workbook (`.xlsx`, `.xlsm`) into the drawing as a data set. It links the rows to the shapes whose text matches. Custom Import chooses the sheet or a range, the columns, the rows and the key, and marks the key it suggests “(Recommended)”.
- **Files it reads.** Files in the Windows Western encoding, short lines, dates and formulas that were never calculated are read too. Blank or repeated headings get names of their own, and the file box offers the files you imported before.
- **The External Data window.** Data → External Data Window shows each data set’s rows on a tab, below the drawing or at the right, with a mark on linked rows. Click a heading to arrange the rows. Set the columns’ names, order, widths and types, and manage the data sets from the right-click menus.
- **Data sets and linked shapes.** With no data, the window offers Quick Link Data to Shapes. Rename lets you type a new name in the tab, and Linked Shapes names each shape and its page. Show Linked Row finds a shape’s row in each data set it is linked to.
- **Link.** Link Data links rows to shapes by their text, name or a Shape Data field, and Unlink from Row takes a link away. Drag rows onto a shape to link them, or onto the page to make a linked shape for each, with a data graphic of a flag and a progress bar.
- **Linked shapes and refresh.** A shape you link gets the data graphic of a shape already linked to the same row. Refresh All reads the files again and updates the linked shapes, keeping what you typed. Configure Refresh sets the key and how often, and a pane settles shapes whose row went away.
- **Data graphics of your own.** Show a field as a text callout, a data bar, an icon set or a colour by value. Use the Data Graphics gallery, Data Graphic Fields, Edit Item and the Create New and Edit Data Graphic dialogs. All 24 text styles, 13 data bar styles and 18 icon sets draw.
- **Placing data graphics.** Position offers six ready-made places, and Insert Legend explains the page’s data graphics. They sit on a layer of their own, and Ungroup takes apart a group that you gave a data graphic.
- **Saved with the drawing.** `.vsdx`, `.diacraft` and `.odg` files keep the data sets, the links and the data graphics. A drawing with data graphics saved as `.vsdx` opens whole in other programs: its shapes, bars, callouts, icons and borders. DiaCraft reads the external data of a `.vsdx` file without contacting its source.
- **Shape data.** Shape Data Sets… gives a named set of fields to many shapes at once, and stops with a message when a shape is protected against it. When a shape uses the same row name for a field with another label, it keeps its own field and value, and gets the set’s field as well.
- **Define Shape Data.** The dialog follows the field’s type, shows its formats as examples and lists every language. Run in developer mode (File → Options → Advanced) adds Name, Sort key and Move Up and Down. The Shape Data window has a calendar for dates.

### Cross-functional flowcharts {#v0-2-7-cross-functional-flowcharts}

- **Four ways to start.** File → New → Cross-Functional Flowchart offers lanes and phases ready to name, and Horizontal, Shared Process and Vertical flowcharts with a sample.
- **Right to left.** On the Cross-Functional Flowchart tab, Direction → Right to Left mirrors a flowchart or a BPMN pool. It mirrors lane titles, phases and shapes, and the routing direction when the lanes lie across the page. A side title, or a pool’s name strip, moves to the right with the frame.
- **Pages, menus and pools.** Page gives the new page the same lanes and one phase. Shift+F10 and the Menu key open the right-click menu, where a lane has Insert ‘Swimlane’ Before and After. Deleting a BPMN pool’s frame removes the pool even when something in it is locked, and keeps the locked lanes.

### .drawio diagrams {#v0-2-7-draw-io-diagrams}

- **Library shapes.** .drawio’s flowchart, basic, block arrow, BPMN, C4, cloud and Kubernetes shapes open as DiaCraft’s own shapes, with the file’s colours and text. They are saved back as the same .drawio shapes. The older Or and Summing Function shapes open with their own pictures.
- **Flowchart annotations.** They open as Text Annotations, also when they are turned. They are saved with the same direction and with their note on its side of the bracket ([Issue 32](https://github.com/intergrado/diacraft/issues/32)).
- **Saving.** Shapes that take their look from the theme are saved with their colours, lines, shadows and gradients, where 0.2.6 wrote them blank. One-dimensional groups keep their look, a connector’s extra labels stay attached to it, and a diagram you open and save gains no data fields.
- **Connector labels.** A label turned within 3 degrees of its connector is laid along it and follows it ([Issue 21](https://github.com/intergrado/diacraft/issues/21)). A flipped shape keeps its label where the file puts it. A label stays where it was, or where you drag it, when the connector is routed again.

### Groups and comments {#v0-2-7-groups-and-comments}

- **Groups.** Add to Group and Remove from Group work, and the group you select first takes the others. Group works on a single shape, also one inside a group, and Ctrl+G groups too. Convert to Group turns plain shapes into groups, and a drawing from an `.odg` file saves after Group, Ungroup, Add to Group and Remove from Group.
- **The Comments pane.** Review → Comments Pane has Reveal Tags for the markers. Filter by lists All, Page, Recent, Collapsed, Expanded and each author, comments are listed page by page, and a card has Expand Comment.

### Recovery, properties and printing {#v0-2-7-recovery-properties-and-printing}

- **Recovery copies.** The desktop app keeps copies of drawings with unsaved changes, every 10 minutes at first (File → Options → Save), and offers them again after an unexpected close. Saving a drawing, or closing it without saving, removes its copy (contributed by Djelli96, [pull request 83](https://github.com/intergrado/diacraft/pull/83)).
- **Properties.** File → Info shows and edits a drawing’s title, author and other summary fields. Custom Properties… adds properties of text, number, date and yes or no kinds, kept in `.vsdx` and `.odg` files (contributed by Djelli96, [pull request 82](https://github.com/intergrado/diacraft/pull/82)).
- **Headers and footers.** File → Print → Edit Header & Footer prints text at the top and bottom of every sheet. Its fields give the sheet number, the page and file names, the date and the time (contributed by Djelli96, [pull request 81](https://github.com/intergrado/diacraft/pull/81)).
- **Saving in the browser.** Your drawing stays open until the browser confirms the save, which gives up after 30 seconds so that you can save again (contributed by Djelli96, [pull request 87](https://github.com/intergrado/diacraft/pull/87)). If you answer the browser’s question about the file after that, the file stays as it was, so an older drawing cannot replace a newer one.

### Effects, themes and a hand-drawn look {#v0-2-7-effects-themes-and-a-hand-drawn-look}

- **Shape effects.** Home → Effects and the Format Shape pane set reflection, glow, soft edges, bevel and 3-D rotation. DiaCraft draws them on the page, in PNG, SVG and PDF files and in print.
- **Bevels and 3-D rotation.** Bevels of ten kinds are lit by the lighting and material you choose, and 3-D rotations draw as solids in a parallel, oblique or perspective view. The Format Painter copies every effect, keeps what comes from the theme linked to it, and leaves a hand-drawn shape its own wobble.
- **Theme effects and colours.** Design → Variants has Effects, Connectors and Embellishment, with twelve new schemes, and a theme’s effects reach every shape that follows it. Create New Theme Colors… makes colour sets of your own. Allow Themes and Remove Theme work.
- **Hand-drawn look.** A shape with its sketch on is drawn as if by hand on the page, in exports and in print. Sketch Paper is a new background, and the desktop app carries Caveat, a handwriting font.

### Help and the keyboard {#v0-2-7-help-and-the-keyboard}

- **The Help pane.** Help, or F1, opens topics beside your drawing, offline in the desktop app ([Issue 29](https://github.com/intergrado/diacraft/issues/29)). F1 opens the help of where you are, and every dialog has a help button. The same topics are on the website’s [help pages](https://diacraft.dev/help/).
- **The Help tab.** Help, Contact Support, Feedback, Show Training, What’s New and About DiaCraft. Feedback opens a new issue on the public repository with your version filled in; DiaCraft sends nothing itself. File → New → Sample Diagrams has five example drawings.
- **ScreenTips, search and KeyTips.** ScreenTips say what a control does, its key and why it is greyed. Alt+Q (Option+Command+F on a Mac) searches commands and help from the title bar. Alt or F10 shows KeyTips on Windows and Linux, Alt+Period in the browser; on a Mac, turn them on in File → Options → Advanced. Ctrl+F1 folds the ribbon.
- **Ribbon tabs in your language.** The tab names and four ribbon controls can read in Danish, French, German, Italian, Spanish or Swedish. Set `display_language` in the settings file (contributed by Djelli96, [pull request 42](https://github.com/intergrado/diacraft/pull/42) and [pull request 43](https://github.com/intergrado/diacraft/pull/43)). The About panel links to the public repository (contributed by Djelli96, [pull request 48](https://github.com/intergrado/diacraft/pull/48)).

### Review, reports and exports {#v0-2-7-review-reports-and-exports}

- **Check Diagram** checks a drawing against rule sets and lists the issues in the Issues pane, with fixes. **Compare Drawings** lists what changed between two drawings, also on the command line.
- **Reports and exports.** Shape Reports can write a CSV file, and the new Inventory report counts shapes by master ([Issue 40](https://github.com/intergrado/diacraft/issues/40)). Save as Web Page writes a drawing as one web page, and Copy Page as Picture on a page tab’s menu copies a whole page.
- **Formatted words.** Copied words of a shape’s text keep their font and formatting in other programs, and Home → Copy and Cut work on selected words while you edit.

### Drawing and editing {#v0-2-7-drawing-and-editing}

- **Lines you draw.** The Line, Arc and Freeform tools and a Pencil stroke draw lines with two ends that you can drag and glue to connection points, also with Alt held. A connector glued to two whole shapes takes one bend when they stand on a slant.
- **Edit Points.** With the Pencil, drag, add and delete a shape’s vertices and bend its segments, with the mouse or the keyboard.
- **Guide points and Rotate Diagram.** Drag a guide point from the rulers’ corner for shapes to snap to, and select every guide at once with Select by Type. Rotate Diagram and Flip Diagram turn a connected diagram, keep the gaps between its shapes and keep every connector glued.
- **Text.** Vertical Text Box works, and Change Case reads Normal, All Caps, Capitalize Each Word and Small Caps.
- **Pages with the pointer.** Drag shapes onto another page’s tab to move them there, or hold Ctrl to copy them (contributed by Djelli96, [pull request 77](https://github.com/intergrado/diacraft/pull/77)). Hold Ctrl and drag a page’s edge or corner to resize it (contributed by Djelli96, [pull request 78](https://github.com/intergrado/diacraft/pull/78)).
- **ScreenTips and the grid.** Insert → ScreenTip gives a shape a tip that shows under the pointer and is not printed (contributed by Djelli96, [pull request 76](https://github.com/intergrado/diacraft/pull/76)). The drawing area’s right-click menu has a Grid submenu (contributed by Djelli96, [pull request 86](https://github.com/intergrado/diacraft/pull/86)).
- **Pages.** A new page shows at once and takes the size, scale, units and background page of the page you were on. Insert on a page tab puts the page after that tab, and a copy is named like a new page.
- **Page sizes in the page’s unit.** Page Setup reads a custom page size in the page’s measurement unit, so 250 on an A4 drawing is 250 mm and not 250 inches. It takes a unit you type, such as 10 in or 25 cm.
- **Layers, links and the status bar.** New Layer is a dialog, and the Hyperlinks dialog can browse to a page or a shape. The status bar shows the language, a line’s length and a shape’s angle.

### Shapes and stencils {#v0-2-7-shapes-and-stencils}

- **Find shapes by subject.** The Shapes window’s search lists results by stencil, A to Z, in place of the stencil list. It finds the built-in shapes by what their stencil is about, such as `plumbing`, `valve` or `flower`, without opening it ([Issue 40](https://github.com/intergrado/diacraft/issues/40)).
- **More Shapes and templates.** More Shapes stays open while you choose, also from the minimised Shapes window, where its rows no longer shift. You can copy a shape from the Shapes window, and each template shows a picture of its own. File → New has a box that searches the templates (contributed by Djelli96, [pull request 75](https://github.com/intergrado/diacraft/pull/75)).
- **Stencils on demand.** The browser version holds Basic Shapes and Basic Flowchart Shapes, and fetches each other stencil from its own site the first time you open it. The web download holds them in `stencils/`. The desktop downloads read their stencil files when you first use one.
- **UML, BPMN and Crow’s Foot.** UML actors are stick figures, names sit in their headings, Alternative fragments have two operands and Deployment and Component shapes show their keyword line. A BPMN Task becomes a collapsed sub-process from Activity Type. Crow’s Foot entities are lists of attribute shapes.
- **Masters.** Valves, process equipment, pipelines and instruments drop with empty fields; equipment, pipelines and instruments take numbered tags, and valves keep the tag of their stencil. The Valve, Equipment, Pipeline and Instrument lists have columns of their own ([Issue 40](https://github.com/intergrado/diacraft/issues/40)). One-dimensional masters drop at their catalogued sizes.

### Files, pictures and fonts {#v0-2-7-files-pictures-and-fonts}

- **Scene JSON drawings.** `.excalidraw` and scene `.json` files open as new drawings of editable shapes, close to how they were drawn. This came from [pull request 33](https://github.com/intergrado/diacraft/pull/33), contributed by Asàd Al-Badi.
- **OpenDocument.** 3-D shapes from other programs open with their depth, turn, light and material. A bevel or 3-D rotation is written as an extrusion, and shadows and gradients are kept as you see them.
- **Pictures and fonts.** 32-bit BMP pictures keep their transparency ([Issue 38](https://github.com/intergrado/diacraft/issues/38)). Text with no font set is drawn in DiaCraft’s default font, so labels no longer wrap ([Issue 39](https://github.com/intergrado/diacraft/issues/39)). Liberation fonts stand in for Arial, Times New Roman and Courier New, and text falls back past a system’s last-resort font ([Issue 20](https://github.com/intergrado/diacraft/issues/20)).

### Fixes {#v0-2-7-fixes}

- **Drawings from other programs.** A page that holds deleted master members takes new shapes again. Values a `.vsdx` file keeps only as cell text show, and a save keeps the cells in their order. Old `.vsd`, `.vss` and `.vst` files are refused with a whole sentence.
- **Editing.** Undo of a Delete or a Cut selects again what was selected. Undo names a drawn line Add 1-D Shape, a rectangle Add Rectangle, and a page by how you added it.
- **Formulas and the ShapeSheet.** A save records its time for `DOCLASTSAVE()` and date fields. In the ShapeSheet, Delete clears a cell, and the sketch changes are percentages. The BOUND function no longer loops on a value that is not a number.
- **Data, formulas and the command line.** Formatted blank cells of a worksheet no longer count as data, and a power such as `3 IN^1e2` is read whole. The command line and the MCP server handle unusual line ends (contributed by Djelli96, [pull request 87](https://github.com/intergrado/diacraft/pull/87)).
- **Dimensions and fields.** Dimension and measure lines show the new length as soon as a shape they are glued to moves or changes size. So does any other field that reads a value the edit changed.
- **Crafted files.** Opening or saving some crafted `.odg`, `.vsdx` and .drawio files, and the Refresh Conflicts list, are now bounded in time and memory.
- **Accessibility and size.** On Linux, DiaCraft’s window has a name for screen readers. The browser version is a smaller download.

### Known issues {#v0-2-7-known-issues}

- **DiaCraft’s own looks.** Shape effects, bevels, 3-D rotations, the hand-drawn look, and the icon sets and text styles of data graphics are drawn by DiaCraft’s own rules, and may change. An EMF picture shows no glow, soft edges, reflection or inner shadow.
- **No hand-drawn button yet.** Turn the sketch on in the ShapeSheet or with a command.
- **Data in `.vsdx` files.** Data graphics and data links are saved with a few formulas and connection details of DiaCraft’s own; another program may not show them in every detail.
- **Stencils in the browser.** The first time you open a stencil other than the two built in needs a network connection.
- **Lines you draw.** Their ends glue only to connection points.
- **Ribbon languages.** The rest of the window stays English, and the language is set in the settings file, not yet in File → Options.
- **Recovery copies.** The browser version writes none.
- **Matched icons.** .drawio cloud and Kubernetes icons are matched to DiaCraft’s shapes by name; a few may open as a related shape.
- **Large BPMN diagrams from .drawio.** A .drawio file with about 4,000 to 5,000 BPMN shapes is refused with a message, where 0.2.6 opened it with plain boxes.
- **EMF copies.** How another program places the text of an EMF copy made by this version, after it ungroups the picture, is not checked yet.
- **Save As on a Mac with an accessibility tool.** Open the Save As format list with VoiceOver or another accessibility tool and press Escape: the Save panel can disappear while it is still open, and DiaCraft does not respond. Press Escape once more to get DiaCraft back.
- **Drawings from earlier versions.** DiaCraft no longer reads what only older DiaCraft builds wrote, such as files of builds before 0.2.0. Files of other programs are not affected.
