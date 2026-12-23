# Diagram commands

<!-- generated: commands diagrams -->
| Id | Label | Menu | Shortcut | Parameters | Kind |
| --- | --- | --- | --- | --- | --- |
| `calendar.configure` | Configure Calendar | Insert > Calendar |  | id: whole number, the shape: a calendar of Calendar Shapes (Month, Week, Multiple week, Day, Thumbnail month or Year), an Appointment or a Multi-day event; page: whole number, optional. The id of the page (default: the first page holding the shape); month: whole number, optional, 1 to 12, the month of a Month or a Thumbnail month; year: whole number, optional, 1 to 9999. The year of a Month, a Thumbnail month or a Year; start: text, optional, a date as YYYY-MM-DD, the first day of a Week, a Multiple week or a Multi-day event; end: text, optional. A date as YYYY-MM-DD, the last day of a Multiple week or a Multi-day event (a range holds at most 371 days); date: text, optional, a date as YYYY-MM-DD, the day of a Day or an Appointment; first_weekday: text, optional. The day weeks begin on, monday to sunday; shade_weekends: true or false, optional, whether Saturdays and Sundays are tinted; title: true or false, optional. Whether the title band shows; language: text, optional, the language of the day and month names, English, Deutsch, Español, Français, Italiano, Nederlands or Português; subject: text, optional. What an Appointment or a Multi-day event is; location: text, optional, where it is; start_time: text, optional, an Appointment's start as hh:mm, 24 hours; end_time: text, optional, its end as hh:mm. What is left out keeps what the shape holds, and a shape built before is built again in the place of its old cells, all in one undo step | edit |
| `gantt.chart` | Gantt Chart Options | Gantt Chart > Manage |  | id: whole number, the shape: a Gantt Chart frame; page: whole number, optional. The id of the page (default: the first page holding the frame); tasks: whole number, optional, 0 to 200. It is how many tasks the chart has (default: 5 on a frame with no chart, else the ones it has, adding or taking away the last); start: text, optional. The timescale's first day as YYYY-MM-DD (default: today, or the chart's); finish: text, optional, the day after the timescale's last as YYYY-MM-DD (default: two weeks after the start, or the chart's); working_days: array of text, optional. The days people work, monday to sunday (default: monday to friday); day_start: number, optional, the hour a working day starts, 0 to 24 (default: 8); day_end: number, optional, the hour it ends (default: 16); minor: text, optional. The unit of the timescale's lower row, days, weeks, months or years (default: days); major: text, optional, the unit of its upper row (default: weeks); duration: text, optional. The unit durations are written in, days or weeks (default: days). The chart is built again from the frame's top-left corner in one undo step, its tasks and links kept, with at most 400 cells in a row of the timescale | edit |
| `gantt.task` | Gantt Chart Task | Gantt Chart > Tasks |  | action: text, link, unlink, outdent, indent, `new`, delete, scroll_to_task, scroll_to_start, scroll_to_finish, scroll_left or scroll_right; ids: array of whole numbers, task bars, milestones, rows or text entries of one Gantt chart. With link each task is linked to the next named, finish to start, and the other actions take the first. A frame or a scale cell names the chart for the scrolls and for `new`, which then adds a task at the end; page: whole number, optional, the id of the page (default: the first page holding the shapes). The chart is built again in one undo step | edit |
| `garden.repeat` | Repeat Plants |  |  | id: whole number, the shape of the plant, which has the word plant in its User.DiaCraftPart row and a Spacing; rows: whole number from 1 to 50, the rows of the block. The plant's own row is the first and the others are below it; columns: whole number from 1 to 50, the columns of the block. The plant's own column is the first and the others are to its right, and rows times columns is at most 400; page: whole number, optional, the id of the page of the plant (default: the first page with it). Places a block of plants of the same variety, with the same data, whose centres are one spacing apart, as one undo step. It answers {page, block, ids, rows, columns, spacing, message?}: block is the number of the block, ids are the copies in the order of the block. Refused in words, with nothing changed: no plant at id, no Spacing, a count out of range, or a block past the page's shape limit | edit |
| `orgchart.arrange` | Arrange Subordinates | Org Chart > Layout |  | id: whole number, the shape that is the manager (a position, or any member of one); arrangement: text, one of horizontal (its reports side by side under it), vertical_right, vertical_left or inherit (the page's layout again). With vertical_right or vertical_left the reports are in a column to the right or the left of its middle line, or for a chart that flows across the page below or above it; page: whole number, optional. The id of the page. The choice is written into the position's ShapePlaceStyle and the chart is laid out again, in one undo step | edit |
| `orgchart.change_family` | Change Family | Org Chart > Shapes |  | family: text, one of outline, shaded, round, tab, stack, raised, spacious, side-bar, underline, split or compact (an org chart stencil's id is taken too). The page keeps the family as its choice (its user row DiaCraftOrgFamily, saved with the drawing), so a position dropped on it later takes that family, and a page with no position takes the choice alone. Every position of the page moves to the master of the same kind in that family's stencil, keeping its Shape Data, text, picture and reporting lines. It takes that master's size round its pin, so its centre stays, in one undo step, Apply Style (none when nothing changes). The kind is the position's marker: a family with no master of that kind takes its Staff card, and the next change gives the kind back. A style of orgchart.styles the page wears is put on again over the family given. A picture moves to the frame of the master it takes: on a Vacancy, whose frame has no size, it is kept and not drawn (pictures_held), and a Compact card, which has no frame, keeps none (pictures_dropped). The answer is {page, family, positions, changed, stood_in, style, pictures_held, pictures_dropped, layout, steps, layout_refused}. Its steps names the undo steps made, in order. Its layout_refused says why the chart refused the layout, the family change done (null when it did not); layout: true or false, optional, default true (Change Style's Apply Automatic Layouts to Shape Styles). True lays the chart out again after the change, as a second undo step, Layout, when a position changed and the layout moves one. False leaves every position where it is; page: whole number, optional, the id of the page (default: the first page that holds a position) | edit |
| `orgchart.change_style` | Change Style | Org Chart > Shapes |  | style: text, an id of orgchart.styles, or default to take the family off and give the positions back what they had. Every position of the page and every connector that links two of them is styled, in one undo step (none when nothing changes). Text, Shape Data, picture, links and places are kept, and a family with no photo slot holds a picture and does not show it. A tall family makes a card as wide as it is high or wider into one four wide to five high (its height times 1.25, its width the old height) with the pin kept. The next family gives the size back unless it was resized. It is refused whole, with nothing changed, for a chart of more than 5000 positions, and for a position or connector on a locked layer, with LockFormat or holding a GUARD formula in a cell the style writes. LockWidth, LockHeight and LockAspect stop a tall family. The answer is {page, style, positions, connectors, made_tall, pictures_not_shown}, and orgchart.styles lists the families, each {id, name, board, row, column, inks, tall, photo}; page: whole number, optional, the id of the page (default: the first page that holds a position) | edit |
| `orgchart.import` | Import Employee Data | Org Chart > Organization Data |  | path: employee file, CSV, TSV or XLSX; format: csv, tsv or xlsx (optional for matching extensions); choice: zero-based worksheet or named range, default 0; headers: use first row as headings, default true; fingerprint: optional file fingerprint from the selection step. It rejects changed input; mapping: column indices identifier, reports_to, name, optional title and properties (array); disconnected: reject (the default), yes, no or cancel. With yes the rooted branches are placed, and no or cancel leave the drawing alone; page: optional foreground page. An occupied page is kept and pages are added. Returns positions, links, page ids and zero-based data row to shape mappings. At most 512 employees, 32 selected properties and 64 executive pages. | edit |
| `orgchart.info` | Organization Chart | Org Chart |  | page: whole number, optional, the id of the page (default: the first page that holds a position); ids: array of whole numbers, optional, shapes to say more of (the selection), at most 1024; quick: true or false, optional. Stop looking for positions at the first page that holds one: the answer's pages and document_positions are then that page's, and complete is false. The answer is {page, positions, links, in_loops, roots, layout, spacing, pages, document_positions, complete, style, family, chosen, selected}. It says how many positions the page has, how many connectors link two of them, how many positions are in a reporting loop and the first positions nothing reports to. Then come the page's layout (one of the six of orgchart.layout, or null), the spaces in paper inches, how many positions each page holds, and how many the drawing holds (and whether every shape was looked at). Its style is the style family the page's positions wear: an id of orgchart.styles, default when none, or mixed. Its family is the chart's: an id of orgchart.change_family, the family a position dropped on the page takes (the page's choice, else the family its positions of the ten families share, else outline). Its chosen says whether the page holds a choice (true once orgchart.change_family ran on it). For each shape named it says whether it is a position or a member of one (position_id: the position), its kind, its manager, how many reports it has, how its reports are arranged, what its picture is and its style | query |
| `orgchart.layout` | Org Chart Layout | Org Chart > Layout |  | layout: text, one of top_to_bottom, bottom_to_top, left_to_right, right_to_left (each manager's reports side by side under it) or hanging_right, hanging_left (each manager's reports in a column to one side). It is the layout of the whole chart, and it also clears each manager's own arrangement; spacing: number, optional, more than 0, paper inches. The space between positions both ways (default: the page's); page: whole number, optional, the id of the page. The positions move (their sizes are kept), the connectors are glued at the points that face each other and routed again, and the choice is written into the page's PlaceStyle, in one undo step. A chart of more than 20000 positions is refused in words, and so is one whose every position is on a locked layer | edit |
| `orgchart.link` | Link Position to Manager | Org Chart > Layout |  | id: whole number, the shape that is to report (a position, or any member of one); manager: whole number, the position it reports to (or any member of it); page: whole number, optional, the id of the page. A connector is made from the manager to the position, the connector that linked it to another manager is taken away, and the chart is laid out again, in one undo step (shape.drop of a position onto another does this). A manager that reports to the position, directly or through others, is refused in words: it would close a loop | edit |
| `orgchart.picture_delete` | Delete Picture from Position | Org Chart > Picture |  | id: whole number, the shape (a position, or any member of a position that is a group); page: whole number, optional, the id of the page. Takes the picture away and gives the text the whole position again | edit |
| `orgchart.picture_hide` | Hide Picture on Position | Org Chart > Picture |  | id: whole number, the shape (a position, or any member of a position that is a group); hidden: true or false, optional (default true). It hides the picture and keeps it, or shows it again; page: whole number, optional, the id of the page | edit |
| `orgchart.picture_set` | Insert Picture on Position | Org Chart > Picture |  | id: whole number, the shape (a position, or any member of a position that is a group); path: text, the picture file. PNG, JPEG, BMP, EMF or WMF is drawn, GIF and TIFF are kept and drawn as a placeholder, and the budgets are those of insert.picture; page: whole number, optional, the id of the page. The picture goes in a square at the left of a position that is one shape, its proportions kept, and the text moves to the right of it. On a position that is a group it goes in the group's picture frame member, its proportions kept, and the text stays where it is. A frame of no size keeps it undrawn (the answer's note says so), and a group with no frame is refused. A picture the position has is replaced (Change Picture) and shown. The answer's id is the position's, and its held is true when the picture is kept undrawn on a frame of no size | edit |
| `orgchart.relayout` | Re-Layout Org Chart | Org Chart > Layout |  | spacing: number, optional, more than 0, paper inches (default: the page's); page: whole number, optional, the id of the page. Lays the chart out again keeping the layout options already applied: the page's layout and each manager's own arrangement. A call whose every position is on a locked layer and that changes nothing fails | edit |
| `orgchart.styles` | Org Chart Styles | Org Chart > Shapes |  | none | query |
| `page.avoid_page_breaks` | Avoid Page Breaks | Home > Arrange > Position |  | on: true or false, the page's AvoidPageBreaks: with it on, Auto Space does not leave a shape across a page break; page: whole number, optional, the id of the page (default: the first page that is not a background) | edit |
| `page.breaks` | Page Breaks | View > Show |  | page: whole number, optional, the id of the page (default: the first page that is not a background) | query |
| `page.layout` | Layout Settings | Design > Layout |  | page: whole number, optional, the id of the page (default: the first page that is not a background) | query |
| `page.relayout` | Re-Layout Page | Design > Layout |  | style: text, optional, flowchart, hierarchy, compact_tree, radial or circular (default: the page's own, which is a flowchart where it holds none); direction: text, optional. For a flowchart or a hierarchy it is top_to_bottom, bottom_to_top, left_to_right or right_to_left. For a compact_tree it is down_right, right_down, right_up, up_right, up_left, left_up, left_down or down_left: the first word is the way the shapes of a parent run, the second the way each level is set off; alignment: text, optional. For a hierarchy it is start, center or end (left, middle, right, top and bottom are taken for them): where a parent is over its children; spacing: number, optional, paper inches. The space between shapes both ways (AvenueSizeX and AvenueSizeY of the page); spacing_x: number, optional, the space along x; spacing_y: number, optional, the space along y. These win over spacing; block_x: number, optional, BlockSizeX in paper inches; block_y: number, optional, BlockSizeY; depth: whole number, optional, 0 to 3, PlaceDepth; flip: whole number, optional, 0 to 15, PlaceFlip. These are kept in the page for a file and the layout does not read them; connector_style: text, optional, right_angle or straight. It is the style of the connectors, written only with apply_routing; appearance: text, optional, straight or curved, written the same way; apply_routing: true or false, optional (default false). It writes the style and the appearance, each the one given or the page's. On the whole page they go to the page's RouteStyle and LineRouteExt, so that the connectors follow it and a connector that holds a style of its own keeps it. With ids they go to the cells of the connectors of the selection (those named and those joining shapes named) and not to the page. With it false nothing of the routing style is written; enlarge_page: true or false, optional, the page's ResizePage. The page is enlarged to take the drawing in, by whole sheets of its paper; ids: array of whole numbers, optional, the shapes to lay out (default: every shape of the page); page: whole number, optional. The id of the page (default: the first page that holds the shapes named, else the first page that is not a background). The shapes keep their sizes and none overlaps another, the corner of the diagram stays where it was, the connectors glued to the shapes are routed again, and the choice is written into the page's cells (PlaceStyle and the others). A shape on a locked layer is left where it is and said in the answer's locked, and a call that changes nothing because every shape is on one fails. At most 20000 shapes and 10000 connectors are laid out at once, and a page with more is refused in words | edit |
| `page.spacing` | Spacing Options | Home > Arrange > Position |  | horizontal: number, optional, more than 0, paper inches. It is the page's AvenueSizeX: the space Auto Space and Re-Layout Page leave between shapes along x; vertical: number, optional, more than 0. It is AvenueSizeY, the space along y (give horizontal, vertical or both); page: whole number, optional, the id of the page (default: the first page that is not a background) | edit |
| `page_breaks.set` | Page Breaks | View > Show |  | on: true or false, the Page Breaks box of the drawing (View, Show, Page Breaks): on draws the lines where the page passes the printer paper | edit |
| `page_breaks.settings` | Page Breaks Setting | View > Show |  | none | query |
| `panel.inspect` | Inspect Panel |  |  | page: whole number, optional, the id of one page (default: every page). Answers {enclosures: [{id, page, spaces, used: [{space, part, kind, circuit, load}], free}], symbols: [{id, page, circuit, spaces, ambiguous}], conflicts: [{id, space, taken_by}], cut}. Its enclosures are the shapes of the drawing that are enclosures, each with its spaces (8, 12 or 24), what is in each and which are free. Its symbols are the circuit symbols with the spaces of the breakers they name, and its conflicts the parts on a space that another holds. It reads at most 64 enclosures and 4,096 parts, and cut says whether a limit stopped it. It changes nothing | query |
| `process.check_diagram` | Check Diagram | Process > Diagram Validation |  | none | edit |
| `process.ignore_issue` | Ignore This Issue | Process > Diagram Validation |  | issue: whole number, the id of the issue as process.issues lists it. The issue is hidden until Show Ignored Issues is on, and a later check keeps it ignored. One undo step | edit |
| `process.ignore_rule` | Ignore Rule | Process > Diagram Validation |  | issue: whole number, the id of an issue, whose rule is ignored: every issue the rule raises is hidden. One undo step | edit |
| `process.import_rules` | Import Rules | Process > Diagram Validation |  | from: text, flowchart for the Flowchart Rule Set, diacraft for the DiaCraft Rule Set, or the path of a drawing whose rule sets are all imported. A set whose universal name the drawing holds replaces it, so the same import twice leaves one set. Answers {imported, rule_sets}. One undo step | edit |
| `process.issue_shapes` | Issue Shapes | Process > Diagram Validation |  | issue: whole number, the id of an issue. Answers {page, shape, shapes}: the page and the shape of the issue and the shapes its fix works on, which for an overlapping shape are the shape and every shape it overlaps as the page stands, in the page's order | query |
| `process.issues` | Issues | Process > Diagram Validation |  | show_ignored: true or false, optional, whether ignored issues are listed (default the drawing's own setting, Show Ignored Issues). Answers {issues, ignored, show_ignored, last_validated, rule_sets_active}. Each issue is {id, rule_set, rule, name_u, category, description, page, shape, ignored, ignored_by, note, fix}. Its ignored_by is issue or rule or null, and note says shape not found, page not found or not checked by DiaCraft where that is so. Its fix is {action, command, params} for the issue's one fix button (delete_connector, select_both) or null. The order is the pane's: the rules in order, and each rule's issues in order | query |
| `process.rule_set_enable` | Rules to Check | Process > Diagram Validation |  | rule_set: whole number, the id of the rule set as process.rule_sets lists it; enabled: true or false, whether the set is checked. One undo step | edit |
| `process.rule_sets` | Rules to Check | Process > Diagram Validation |  | none | query |
| `process.show_ignored` | Show Ignored Issues | Process > Diagram Validation |  | on: true or false, whether the issues that are ignored are listed. A setting of the drawing, saved with it. One undo step | edit |
| `process.stop_ignoring_issue` | Stop Ignoring This Issue | Process > Diagram Validation |  | issue: whole number, the id of an issue that was ignored on its own. An issue that is not, one whose rule is ignored instead, is refused in words. One undo step | edit |
| `process.stop_ignoring_rule` | Stop Ignoring Rule | Process > Diagram Validation |  | issue: whole number, the id of an issue whose rule is ignored. An issue whose rule is not ignored is refused in words. One undo step | edit |
| `shape.autospace` | Auto Space | Home > Arrange > Position |  | ids: array of whole numbers, optional, the shapes selected. When one of them is joined to another shape by a connector, the chains of the joined ones are spaced (every shape joined to them through connectors, directly or through others, selected or not). A column or a row that holds a shape named closes its gap however wide, any other keeps its gap, and the loose shapes named are left. When none of them is joined, the shapes named are spaced and every gap closes. By default it is the shapes of the page that a connector joins to another shape, where a gap of at most 4 times the space closes and a wider one is kept. Loose shapes are left; horizontal: number, optional, paper inches. The space between one column of shapes and the next (default: the page's AvenueSizeX); vertical: number, optional, the space between one row and the next (default: AvenueSizeY); page: whole number, optional, the id of the page. The leftmost column and the topmost row stay, a gap that closes becomes the space, and a column or a row that keeps its gap moves as far as the one before it. The shapes of a column or a row keep their places in it, each shape is measured with its data graphic, and with the page's AvoidPageBreaks on a shape is not left across a page break. A call that moves nothing is no undo step, and one whose every shape is on a locked layer fails | edit |
| `shape.move_off_page_breaks` | Move off Page Breaks | Home > Arrange > Position |  | ids: array of whole numbers, optional, the shapes to move (default: every shape of the page). A shape that a page break runs across goes along that axis to the side of the break it is nearer, until it is a twentieth of an inch from it. A shape too large for one sheet is left and counted, page: whole number, optional, the id of the page. A call whose every shape is on a locked layer fails | edit |
| `shape.rotate_diagram` | Rotate Diagram | Home > Arrange > Position |  | how: text, rotate_right, rotate_left, flip_horizontal or flip_vertical. The places of the shapes that connectors join turn a quarter turn or are mirrored, and no shape turns, flips or changes size. Each pair of joined shapes keeps the gap between their edges; ids: array of whole numbers, optional, the shapes selected. By default it is every joined set of the page, each turned about the middle of the box that holds its shapes, and each one that would cover a shape that stays pushed on until it is clear of it. A shape named turns about the shape it hangs from (a connector leads from that one's begin to it). A shape not named that hangs below a turned one goes along without turning, and a turned part that would cover a shape that stays goes on until it is clear of it too. A shape named with nothing upstream of it keeps its place; page: whole number, optional, the id of the page. A loose shape never moves. A connector whose two shapes turned about each other takes the sides that face each other. No end is glued again: an end glued to a connection point stays on the same point, and an end glued to the whole of a shape stays so. The glued connectors are routed again, and every call is one undo step, Rotate Diagram or Flip Diagram, even when nothing moves. A call that names nothing on a page whose every joined shape is on a locked layer fails | edit |
| `timeline.configure` | Configure Timeline | Insert > Timeline |  | id: whole number, the shape: a timeline, a milestone or an interval of Timeline Shapes; page: whole number, optional. The id of the page (default: the first page holding the shape); start: text, optional. A date as YYYY-MM-DD, the timeline's or the interval's start or the milestone's date; finish: text, optional, a date as YYYY-MM-DD, the timeline's or the interval's finish; scale: text, optional. The unit of a timeline's interim marks, days, weeks, months, quarters or years (at most 100 marks); first_weekday: text, optional, the day a timeline's weeks begin on, monday to sunday; fiscal_start: whole number, optional, 1 to 12. The month a timeline's fiscal year starts in, which its quarters and years count from; description: text, optional, what a milestone or an interval shows under its date. A timeline places its interim marks again and moves the milestones and intervals on it to their dates, in one undo step | edit |
<!-- end generated -->

## Results

| Id | Answer and effect |
|---|---|
| `calendar.configure` | `{page, id, kind, days, first, last}`: builds the calendar again in the place of the cells it had, or dates an appointment or a multi-day event |
| `gantt.chart` | `{page, frame, tasks, links, parts, primary_cells, secondary_cells, non_working}`: builds the chart again from the frame's top-left corner, with the options given over what it holds |
| `gantt.task` | The answer of `gantt.chart`: links, unlinks, outdents, indents, adds or deletes tasks, or scrolls the timescale, and builds the chart again |
| `garden.repeat` | `{page, block, ids, rows, columns, spacing, message?}`: a block of plants of the same variety and data, their centres one spacing apart. The plant is first, the columns go to its right and the rows below it. `block` is its number, and `ids` the copies in its order. One undo step. Refused in words, with nothing changed: no plant at `id`, no Spacing, a count out of range, or past the page's shape limit or 1,024 blocks a page |
| `orgchart.arrange` | The answer of `orgchart.layout`, with `id` and `arrangement`. `id` is the position's, whichever member was named. Writes the manager's `ShapePlaceStyle` and lays the chart out again |
| `orgchart.change_family` | `{page, family, positions, changed, stood_in, style, pictures_held, pictures_dropped, layout, steps, layout_refused}`: moves every position of the page to the family, keeping each centre, in one undo step, "Apply Style". With `layout` true it lays the chart out again as a second step, "Layout". `steps` names the steps made |
| `orgchart.change_style` | `{page, style, positions, connectors, made_tall, pictures_not_shown}`: styles every position of the page and the connectors between them, in one undo step |
| `orgchart.import` | `{positions, links, pages, rows, omitted}`: the positions and links made, the pages, and `rows`, each placed zero-based data row as `{row, page, id}`. `omitted` counts the employees left out of a cycle. A `no` or `cancel` on the disconnected prompt answers `{cancelled: true, positions: 0, links: 0}` and keeps the drawing ([Importing an employee table](#importing-an-employee-table)) |
| `orgchart.info` | A query, `{page, positions, links, in_loops, roots, layout, layouts, arrangements, spacing, pages, document_positions, complete, style, family, chosen, selected}`. See [the chart's account](#the-charts-account) |
| `orgchart.layout` | `{page, positions, layout, spacing, moved, joins, routed, not_reglued, locked, locked_connectors, followers, enlarged}`: the layout of the **whole chart**. It clears every manager's own arrangement, moves the positions (their sizes are kept), glues the connectors at the points that face each other, routes them again, and writes the choice into the page's `PlaceStyle`. A call that changes nothing because every position is on a locked layer fails. Enabled when the drawing has a position |
| `orgchart.link` | The answer of `orgchart.layout`, with `id`, `manager`, `connector` and `replaced`. Makes `manager` the manager of `id`: a connector from the one to the other, the connector that linked `id` to another manager taken away, and the chart laid out again. Linking again to the same manager is no step. A manager that reports to `id`, directly or through others, and a position that is its own manager are refused in words |
| `orgchart.picture_delete` | `{page, id, deleted}`: takes the picture away. A position with none is no step |
| `orgchart.picture_hide` | `{page, id, hidden}`: hides the picture and keeps it, or shows it again. A position with no picture is refused in words |
| `orgchart.picture_set` | `{page, id, format, drawn, shared, replaced, bytes, held, note?}`: Insert Picture and Change Picture. The budgets and the formats are those of `insert.picture`: PNG, JPEG, BMP, EMF and WMF are drawn, and a GIF and a TIFF are kept and drawn as a placeholder, which `note` says. On a group the picture goes on its frame member. A frame of no size keeps it undrawn, with `held` true and a `note`. A group with no frame is refused |
| `orgchart.relayout` | The answer of `orgchart.layout`. Lays the chart out again **keeping the layout options already applied**: the page's layout and each manager's own arrangement |
| `orgchart.styles` | A query, `{styles}`: the twelve families in board order, each `{id, name, board, row, column, inks, tall, photo}` ([Org chart style families](#org-chart-style-families)) |
| `page.avoid_page_breaks` | `{page, on}`: writes the page's `AvoidPageBreaks` |
| `page.breaks` | A query, `{page, units_per_inch, x, y}`: the places along x and along y, in paper inches from the page's lower left corner, where the page passes the printer paper |
| `page.layout` | A query: the settings `page.relayout` answers, read from the page's cells. It is what the Configure Layout dialog opens with |
| `page.relayout` | `{page, style, direction, alignment, place_style, spacing, block, depth, flip, enlarge_page, avoid_page_breaks, connector_style, appearance, nodes, joins, moved, routed, not_reglued, locked, locked_connectors, inside_groups, followers, cells, enlarged}`: lays out the shapes. It **writes the choice into the page's cells** and routes the connectors again. One undo step, **Lay Out Shapes**, and none when nothing changes. A call that changes nothing because every shape is on a locked layer fails. Enabled when a drawing has a shape |
| `page.spacing` | `{page, horizontal, vertical}`: Spacing Options. Writes `AvenueSizeX` and `AvenueSizeY` (more than 0). A value the page holds is no step |
| `page_breaks.set` | The settings as `page_breaks.settings` gives them. **No undo step** |
| `page_breaks.settings` | A query, `{on, held}`: whether the drawing shows its page breaks, and what its data holds (`null` for nothing) |
| `panel.inspect` | A query, `{enclosures, symbols, conflicts, cut}`. Each enclosure is `{id, page, spaces, used, free}`, with what its spaces hold (`{space, part, kind, circuit, load}`) and which are free. Each circuit symbol is `{id, page, circuit, spaces, ambiguous}`, with the spaces of the breakers it names. `conflicts` (`{id, space, taken_by}`) are the parts on a space that another holds. At most 64 enclosures and 4,096 parts are read, and `cut` says when a limit stopped it. Changes nothing |
| `process.check_diagram` | `{issues, ignored, checked_targets, cut, cut_reason, notes, rule_sets, imported, last_validated}`: checks every foreground page against the rule sets that are active, and replaces the issues of the rules it ran. A drawing with no active rule set is given the DiaCraft Rule Set first, in the same undo step |
| `process.ignore_issue` | Hides an issue until Show Ignored Issues is on |
| `process.ignore_rule` | Hides the rule of the issue: every issue it raises |
| `process.import_rules` | `{imported, rule_sets}`: imports `flowchart`, `diacraft`, or every rule set of a drawing at a path. A set whose universal name the drawing holds is replaced, so the same import twice leaves one set |
| `process.issue_shapes` | A query, `{page, shape, shapes}`: the shapes the issue's fix works on. For an overlap, that is the shape and every shape it overlaps as they lie |
| `process.issues` | A query, `{issues, ignored, show_ignored, last_validated, rule_sets_active}`. Each issue is `{id, rule_set, rule, name_u, category, description, page, shape, ignored, ignored_by, note, fix}`. See [the issues' account](#the-issues-account) |
| `process.rule_set_enable` | Turns a rule set on or off: only an active set is checked |
| `process.rule_sets` | A query, `{rule_sets}`, each `{id, name, name_u, description, enabled, hidden, rules}`. Each rule is `{id, name_u, category, description, target, ignored, filter, test, runs, why, issues}`. `runs` is false, with `why`, for a rule DiaCraft does not run |
| `process.show_ignored` | Lists the ignored issues or not. It is a setting of the drawing, saved with it |
| `process.stop_ignoring_issue` | Brings an ignored issue back. A stop for an issue that was not ignored on its own is refused in words |
| `process.stop_ignoring_rule` | Brings back the issues of the rule of the issue |
| `shape.autospace` | `{page, shapes, moved, columns, rows, spacing: {x, y}, locked, inside_groups}`: spaces the shapes ([Auto Space](#auto-space)). A call whose every shape is on a locked layer fails |
| `shape.move_off_page_breaks` | `{page, shapes, moved, too_large, locked, inside_groups}`: moves shapes off the page breaks. A call whose every shape is on a locked layer fails |
| `shape.rotate_diagram` | `{page, how, shapes, moved, locked, locked_connectors, inside_groups, followers}`: turns or mirrors the places of the joined shapes, in one undo step, **Rotate Diagram** or **Flip Diagram** ([Rotate Diagram and Flip Diagram](#rotate-diagram-and-flip-diagram)) |
| `timeline.configure` | `{page, id, kind, start, finish, timeline, marks}`: a timeline's dates and its interim marks, or a milestone's or an interval's dates and description |

### The chart's account

`orgchart.info` answers for the page:

* `style` is the style family the page's positions wear: an id of `orgchart.styles`, `default` when none, `mixed` when they
  differ.
* `family` is the chart's family a drop takes, an id of `orgchart.change_family`, and `chosen` whether the page
  holds a choice.
* `positions` is how many positions the page has, `links` how many connectors link two of them, and `in_loops` how many positions
  are in a reporting loop or report to one.
* `roots` are the first positions nothing reports to, and `layout` the layout the page holds (one of the six, or `null`).
* It gives the spaces, and how many positions each page and the drawing hold.
* For each shape named (the selection), `selected` holds
  `{id, position, position_id, style, kind, manager, reports, arrangement, picture: {has, hidden}}`. A member of a position that is a group answers for its position, with `position_id`.
* `quick` stops at the first page that holds a position. It is what the window asks, to know whether the Org Chart tab shows.

### The issues' account

* `ignored_by` is `issue`, `rule` or `null`.
* `note` is `shape not found`, `page not found` or `not checked by DiaCraft` where that is so.
* `fix` is `{action, command, params}` or `null`.
* The order is the pane's: the rules in order, and each rule's issues in order.
* Ignored issues are listed only with `show_ignored`, whose default is the drawing's own setting.

## Diagram validation

Process, Diagram Validation checks a drawing against **rule sets** it holds, and lists what breaks them as **issues**.

* A rule set is a list of rules.
* A rule names the things it looks at: its **target**, which is the top-level shapes of every foreground page, every foreground
  page, or the document.
* It says when it applies (its **filter**), and what must be true of a target (its **test**), as two expressions of DiaCraft's
  formula language. A target that fails the test raises an issue.
* DiaCraft ships two rule sets, and runs the rules of a file when it can.
* The reference application was never taken apart, so how a check works is DiaCraft's own.

Every command that writes is one undo step, and one that is refused changes nothing. The window has four commands of its own
(`window.checkDiagram`, `window.showIssue`, `window.ignoreIssue`, `window.showIgnoredIssues`), and the pane is
`window.pane {pane: issues}`.

### A check

A check reads the drawing and works on a copy of its validation. The command puts the result in the model in one
undo step.

* **Which rules run.** Every rule of every active rule set runs whose expressions are not both empty, and use only functions the
  evaluator has or functions that only act. Functions that only act answer TRUE and do nothing, as `DOCMD` does. A rule
  of a file that uses any other function is **kept and not run**, with its issues as they are, and `process.rule_sets` says why.
* **Which targets.** A shape target is a top-level shape of a foreground page that is neither a guide nor a deleted-member marker.
  A background page and the masters are looked at by no rule. A shape on a locked or hidden layer is checked. A group answers for
  itself.
* **What a target does.** The filter is worked out in the target's own sheet. Only TRUE (or a number that is not 0) makes the rule
  apply. A filter that cannot be worked out says the rule does not apply, and an empty filter says nothing against the target.
* The test is worked out next. FALSE (or 0) raises an issue, and so does a test that cannot be worked out. An empty test raises
  none.
* **Cost.** Each rule has one evaluation with its own step budget. So a rule that loops stops at its budget (counted as failed for
  a test, and as not applying for a filter), and says so in `notes`.
* The check as a whole stops at 10,000 issues, at 400,000 targets (a rule counts one target at least), and when it has spent five
  times one evaluation's work, giving each rule what is left. It says so.
* A page's overlapping shapes are measured once in a check, however many rule sets serve the rule.
* An issue raised takes the next number no issue has, and a check with no number left raises no more.
* **What it keeps.** An issue raised again for the same rule, page and shape keeps its number, its Ignored and what the file kept on
  it. An issue of a rule that ran and does not raise it again is gone. The issues of a rule that was not run, of a set that is not
  active, and of a rule the drawing does not hold any more stay. So does an issue of a target that a rule did not come to, because the
  check raised all the issues it raises, the rule ran out of work, or a page has more pairs of shapes than are measured.

### The functions of a rule

Twelve functions are the vocabulary of the rules of a file and of the Flowchart Rule Set: `ROLE`, `ONLAYER`,
`GLUEDSHAPES`, `CONNECTEDSHAPES`, `CONTAINERMEMBERS`, `LISTMEMBERS`, `CALLOUTS`, `PARENTCONTAINERS`, `ONBOUNDARYOF`,
`SHAPESONPAGE`, `AGGCOUNT` and `FILTERSET`.

* They work **only in a check**. In a cell's formula, the formula bar and the oracle each is an unknown function, so a saved value
  stands.
* A function that answers a collection answers a **set** of shapes, which only `AGGCOUNT`, `FILTERSET` and the other set functions
  take. A set never reaches a cell or a file.
* `ROLE()` is 0 for an element, 1 a connector, 2 a container or list, and 4 a callout.
* `GLUEDSHAPES` and `CONNECTEDSHAPES` read the page's `Connect` records, indexed once for a page and charged by their count.
* The container, list, callout and on-boundary functions follow the shape's `Relationships` ties (codes 1 to 10).
* `FILTERSET(set, "expression")` works the expression out in each shape's own sheet, within the rule's budget.

### The rule sets DiaCraft ships

**The Flowchart Rule Set** has the 11 rules of the reference application's set by name and category:
`Unglued or Connect`, `StartWithoutTerminator`, `EndWithoutTerminator`, `NoStartTerminator`, `NoEndTerminator`,
`UnconnectedShape`, `TerminatorinMiddle`, `TooFewOutConns`, `NonFlowchartShape`, `NoShapeText` and `OutsideCFF`. Their
descriptions and expressions are DiaCraft's own, written from the words of the specification.

* A *flowchart shape* is one on the layer `Flowchart`, or with the category `Flowchart` (and no connector).
* A start or end shape has the category `Start/End`, or a master name that begins `Start/End` or `Terminator`.
* A decision shape has the category `Decision`, or a master name that begins `Decision`.
* The names are compared with `STRSAME`, without regard to case. The language's `=` turns two texts into numbers first, so any two
  texts with no digits are equal.
* The Basic Flowchart and Cross-Functional Flowchart templates hold it, active.

**The DiaCraft Rule Set** has two rules: `LooseConnector` (a connector not glued at both ends) and `OverlappingShapes`, which code
serves.

* A drawing with no active rule set is given the DiaCraft Rule Set by Check Diagram.
* The rule that flags a shape with no alt text is not here: Check Accessibility is the check for it.

### Overlapping shapes

Two shapes overlap when both are top-level, two-dimensional and on the same foreground page, and the areas
their filled outlines cover share more than 0.01 square inches.

* An outline is read as the shape operations read it: its shown `Geometry` through its pose, so a turned or flipped shape is
  measured where it lies. The shared area is the path library's.
* Open paths, connectors, guides, deleted-member markers and shapes on layers that are all hidden take no part.
* A container or list never overlaps a shape it holds or has as a member, nor a callout its target.
* The boxes are sorted and swept, so two shapes whose boxes share less than the least are never measured. A page that needs more
  than 200,000 measured pairs is cut, and the check says so.
* Each shape of an overlapping pair raises an issue, and the fix of an issue is Select Both.

### The validation in files

The validation is part of the drawing.

* A `.vsdx` file's validation part is read into it and written back. It is written byte for byte while the model is as it was
  read, and as a rewritten part (or an added one, with its relationship and content type) once it is not.
* `.diacraft` holds it in the `validation` element (`diacraft-format.md`, 3.10).
* An `.odg` holds it in the `validation` item of DiaCraft's document file.
* **Everything a file holds survives**: every rule set with its rules, expressions and flags, every issue, and what a rule set, a
  rule or an issue holds beside the fields the model has. An attribute or element it does not know is kept on the record it was on.
* **A part the model cannot hold exactly stays held as the bytes it is**, with a warning on open. That is:
  * a root that is not `Validation`;
  * a number or flag that is not one, or a number used twice;
  * an `IssueTarget`, `RuleInfo`, `RuleFilter` or `RuleTest` with an attribute or element the model has no field for;
  * a part over the size of a small part;
  * a count past the model's caps: 1,000 rule sets, 20,000 rules, 100,000 issues, and 64 KiB for an expression.
* Such a drawing has no rule set in the model, so Check Diagram gives it the DiaCraft Rule Set. A save writes that set as a part of
  its own beside the held bytes, which stay.
* The check's own limit of 10,000 issues is separate from these caps.

### The Issues pane

The **Issues** pane (`window.pane {pane: issues}`) is a table of the issues `process.issues` lists, with the
columns Rule and Category. While ignored issues are shown it has Ignored too, and an ignored row is shaded, its words dimmer.

* A status line says when the drawing was last checked, as the local date and time in the short form of the system's region, and
  how many issues are listed and ignored.
* **A click on a row** goes to the issue's page and selects its shape (`window.showIssue {issue}`). An issue of a page selects
  none. An issue whose shape or page the drawing does not have selects none, and is dimmed with the words `shape not found` or
  `page not found`.
* The row selected shows its one fix button: **Delete Connector** (`shape.delete` of the connector, one undo step) or **Select
  Both** (the shape and every shape it overlaps as they lie).
* The right-click menu has Ignore This Issue, Ignore Rule, Stop Ignoring This Issue, Stop Ignoring Rule, Show Ignored Issues
  (`window.showIgnoredIssues {on?}`) and Arrange By (the order of the rules, rule, category or page).
* **The pane never checks by itself.** The check is `window.checkDiagram` (Check Diagram, or the button at the top of the pane),
  which runs `process.check_diagram`. It opens the pane when it found an issue. When it found none it shows a box that says "No
  issues were found." with OK, and opens no pane.
* `window.ignoreIssue {rule, on}` ignores or stops ignoring the issue selected in the pane (`rule` true for its rule). It is quiet,
  with the reason, when no issue is selected, or the issue is in the state the choice leads to.
* **Rules to Check** lists the drawing's rule sets that are not hidden, each ticked while it is checked, and a row turns one on or
  off.
* **Import Rules From** lists the two sets DiaCraft ships. DiaCraft keeps one drawing open in a window, so the reference
  application's other open drawings have no rows; `process.import_rules {from: <path>}` imports the sets of a file.
* Ignoring is never stopped by a locked layer, as it changes no shape.

## Re-Layout Page

Design, Layout, **Re-Layout Page** and More Layout Options lay out the shapes of a page or of a selection. Home, Arrange,
Position holds **Auto Space**, **Spacing Options**, **Avoid Page Breaks** and **Move off Page Breaks**, and View, Show holds
**Page Breaks**.

* The reference application publishes no placement algorithm, so every rule of the placement is DiaCraft's own.
* Every command is one undo step but the Page Breaks box, and one that is refused changes nothing.
* Lengths are paper inches, as in the other editing commands. The page's cells hold drawing units.

### The layout's cells

The style is written the way the reference application writes it, in the page's own cells, so it rides in VSDX
and in `.diacraft`.

* `PlaceStyle` holds the style. 1, 2, 4 and 5 are a flowchart top to bottom, left to right, bottom to top and right to left. 3 is
  radial, 6 circular, 7 to 14 the eight compact trees, and 16 to 27 the hierarchies by direction and alignment.
* `AvenueSizeX` and `AvenueSizeY` hold the spacing box's "space between shapes". The dialog's one Spacing field sets both.
* `ResizePage` holds Enlarge page to fit drawing, and `BlockSizeX`, `BlockSizeY`, `PlaceDepth` and `PlaceFlip` hold what the
  dialog's other fields hold.
* The routing style goes where says. A cell that holds what it is given is not written.
* `PlaceDepth`, `PlaceFlip` and `BlockSize` are **kept and not read**: the placement reads the spaces and the style.

### The placement

The placement is DiaCraft's layout library's.

* **A flowchart** is layers along the flow. A shape's layer is the longest path to it from a shape nothing points at. A cycle is
  broken by turning the connectors that point back.
* A connector across layers is a chain of stand-in points, counted before any is made. Sweeps order each layer, keeping the order
  with the fewest crossings. A weighted least-squares pass sets the shapes across so that connectors run straight where they can.
* **A connector across layers takes no room in the layers it skips**. The shapes are set across by the
  connectors between neighbouring layers, so they keep the column, or the row, those give them.
* **A hierarchy** is a spanning forest: each shape is reached once, by the first connector that came to it. A parent stands over
  its first, middle or last child (start, center, end). That is left, middle or right for a flow down or up, and top, middle or
  bottom for one across. Each subtree is as wide as its own children need.
* **A compact tree** is an outline, named `run` then `level`. `down_right` is a list read down the page with each level indented
  to the right. The first word is the way the shapes of a parent run, and the second the way each level is set off.
* **Radial** puts a root at the middle, its children on a ring and theirs on the next, each in the arc its subtree needs.
* **Circular** puts every shape on one circle, in the order a walk down the forest meets them.

What every style keeps:

* Shapes keep their sizes, and **no two boxes overlap**.
* The space between shapes is at least `AvenueSizeX` and `AvenueSizeY`, along the flow and across it as the direction says. For a
  flow across the page, the space across is `AvenueSizeY`.
* Separate parts of the diagram are laid out each by itself, and set in rows in the order of their places before the call.
* **The top-left corner of the diagram stays where it was.** An org chart is the exception, and keeps each root position's centre
  instead.
* The graph is the shapes and the connectors **glued at both ends** to two of them. A connector glued to a shape inside a group is
  glued to the group. A flow follows the way the connectors point, from the begin to the end.
* The order the shapes have before the call is the order the layout starts from. So a diagram laid out twice comes out the same,
  and one that is laid out changes little.

### What a layout moves

The scope is "the selected part of the diagram, or the whole page when nothing is selected".

* A shape of the scope is at the top of the page's list, and is not a guide and not one-dimensional. A group is one shape.
* A shape named that is inside a group is the group's, and is counted in `inside_groups`.
* **A shape on a locked layer is left where it is**, as [the locked-layer rule](page.md) has it for the shapes a layout does not name.
  The call lists them in `locked`, and one named in `ids` is refused by the lock rule every command follows.
* **A shape that moves with another** of the scope is left too: a member of a container and a callout tied to a shape go with it.
  `followers` counts them.
* A data graphic is no shape of the scope either. It follows the shape it shows by its own place formulas (`User.DiaCraftDataHost`,
  [its place](data.md)), so the layout places the shape and the graphic goes along untouched.
* A connector between shapes that move with other shapes is not part of the graph, and is routed again.
* **A connector on a locked layer keeps its glue, its cells and its route**. The layout writes
  none of them, its ends follow their shapes by their formulas, and it still joins its shapes for the placing.
  `locked_connectors` counts them.

**One edit.** The shapes move, and the connectors of the scope are routed again once. A route made by hand
(`ConFixedCode` 3) is made again, as a route made for places that are no more cannot be kept. The cells are written. A page that
grows does so in the same edit: Auto Size, or `ResizePage` ("Enlarge page to fit drawing"), by whole sheets of its paper as Auto
Size grows it.

### The connectors' style

`apply_routing` (**Apply routing style to connectors**) says where the style and the appearance go. The style
is `RouteStyle` or `ShapeRouteStyle` (right angle 1, straight 2). The appearance is `LineRouteExt` or `ConLineRouteExt`
(straight 1, curved 2). Each is the value given, else the page's own.

* **True, the whole page:** the page's `RouteStyle` and `LineRouteExt` take them. `LineRouteExt` is not written for straight where
  the page reads 0. No connector gets cells of its own, and **a connector's own `ShapeRouteStyle` and `ConLineRouteExt` stay as
  they are**: one set to Straight Lines keeps it, and the others follow the page.
* **True, a selection (`ids`):** the connectors of the selection take them in their own `ShapeRouteStyle` and `ConLineRouteExt`.
  These are a connector named in `ids`, and one with both ends glued to shapes of the selection. The page's `RouteStyle` and
  `LineRouteExt` are not written, and every other connector keeps its cells.
* **False, the default:** neither the page's cells nor any connector's are written, and `connector_style` and `appearance` are
  only checked. The connectors are routed again in the style they have.
* **The imports that lay a drawing out** (DOT, GraphML, BPMN) write the page's cells and every connector's.

A connector glued at both ends to two shapes of the scope is **glued again at the pair of connection points that
face each other**. It is glued as a connector drawn between the two shapes is,
 so that a flow down the page leaves a shape by its bottom and comes to the next by its top.

* A connector whose shape has no connection point, whose layers allow no glue, or whose points are past the rows a call reads is
  left as it is. It is **counted in the answer's `not_reglued`**.
* The connection points of each shape are read once for the call, within 65,536 rows for all of them, as the routing reads them.
  A shape with ten thousand points and ten thousand connectors glued to it is a few reads of its ten thousand rows.
* The reference application's connectors choose their sides again when a page is laid out again. This is the nearest DiaCraft's
  glue comes to it.

### Limits of a layout

A page is **refused in words** that name the limit and say to select part of the diagram when it has more
than:

* **20000 shapes to lay out**;
* **10000 connectors to route**, the routing of one edit;
* **60000 shapes at its top**, or **100000 glued ends**.

The counts are checked as each shape is found, before a list of them is any longer than the limit.

* A flowchart whose connectors would cross more than 400000 layers between them is refused too. A hierarchy or a radial layout of
  the same drawing is made.
* A layout that would put a shape more than a million drawing units from the page's origin is refused.
* The layout's own work is charged before each pass, at most 200 million steps. A walk of a chain or a ring of a hundred thousand
  shapes uses no stack.
* A page of 2,000 shapes and 1,999 connectors is laid out with a handful of walks of the page, and no search for a shape from its
  top.
* A session's routing past 10,000 connectors in one edit names the connectors it left, as for any other edit.

## Auto Space

### The columns and the rows

The shapes are taken in **columns** and **rows**. A column is the span of a chain of shapes whose own boxes
overlap along x, and a row the same along y. Add to this rule.

* The leftmost column and the topmost row stay. Each next one is moved so that the gap to the one before is the horizontal or the
  vertical space: `horizontal` and `vertical`, else the page's `AvenueSizeX` and `AvenueSizeY`.
* The shapes of a column or a row keep their places in it, which is "keeps their alignment as it is". A shape moves by its own
  column's change along x and its own row's along y.
* With the page's `AvoidPageBreaks` on, a shape that would land across a page break is moved off it, by the shape's own box.
* Connectors glued to the shapes follow and are routed again. Callouts and a container's members go with their shapes, and a
  shape on a locked layer is left.
* A data graphic is no shape of the scope. It follows its shape by its own place formulas, which are left as they are.
* Which gaps close is. That every gap closes holds for a selection of loose shapes only.

### What it spaces

Auto Space spaces the shapes selected. A selection that holds a joined shape spaces its chains instead.
**With nothing selected, it spaces only the shapes that a connector joins to another shape.**

* A shape is joined when it is glued to one end of a connector at the top of the page whose other end is glued to a different
  shape. A shape inside a group is its group.
* A connector with both ends on one shape, one with an end free and one with no end glued join nothing. A page of loose shapes
  does not move.
* **Before 0.2.6, Auto Space with nothing selected spaced every shape of the page.**
* **A call that moves nothing is no undo step.** A page of loose shapes, or shapes spaced already, leave the drawing, the undo
  list and the revision as they were. The reference application adds an undo step even then.

### A data graphic in a shape's extent

**A shape's data graphic counts in its extent.** The box Auto Space measures for a shape is the shape's own box
joined with the box of its data graphic. The graphic is the one at the top of the page whose `User.DiaCraftDataHost` names the
shape, or a shape inside it.

* The gaps go between these joined boxes: from the right or bottom edge of one column or row, graphics counted, to the left or top
  edge of the next, graphics counted.
* Which shapes make a column or a row is read from their own boxes. So a graphic that reaches over the next shape does not join the
  two into one column.
* The graphic is not spaced on its own, and moves with its shape by its own formulas. A shape with no data graphic is measured by
  its own box.
* This holds with nothing selected and for a selection alike.
* Three 1-inch squares centred at 2, 3.5 and 6.5 inches are joined in a chain, each graphic reaching 1.3125 inches past its
  square's right edge. The squares go to 2, 4.6875 and 7.375: 0.375 inch from each graphic's end to the next square.
* **Before 0.2.6 the graphics were not counted.**

### Which gaps close

The groups are the columns and rows, grouped by the shapes' own boxes and taken in order along the axis,
left to right and top to bottom.

* A gap is measured between the boxes joins with the data graphics, as they are before the call. It is below zero
  where they overlap.
* The first group stays in every case. **A group that keeps its gap moves as far as the group before it**, so the shapes after a
  kept gap move along with the shapes before it.
* Each axis has its own spacing: `AvenueSizeX` along x, `AvenueSizeY` along y.

**(i) Nothing selected**, the joined shapes:

* A gap of **at most 4 × the spacing**, the boundary included, closes to the spacing. A gap within 1e-9 drawing units of the
  boundary counts as on it. Smaller gaps and overlaps grow to the spacing, and a wider gap is kept.
* At 0.375 inch the line is 1.5 inches. Three 1-inch squares centred at 2, 3.5 and 6.0 go to 2, 3.375 and 4.75. At 2, 3.5 and 6.5
  (a 2-inch gap) they go to 2, 3.375 and 6.375.
* The line does not grow with the shapes' size.

**(ii) A selection that holds a joined shape:** the scope is **the chains** of its joined shapes. That is every shape joined to them
through connectors, directly or through other shapes, selected or not.

* A group that holds a selected shape closes its gap, however wide. Any other keeps its gap, however narrow, and moves along. With
  the whole chain selected every gap closes.
* Loose shapes selected with the chain are left where they are. A group that holds selected and unselected shapes counts as
  selected.
* Four 1-inch squares in a chain at 2, 3.5, 6.5 and 8 with the middle two selected go to 2, 3.375, 4.75 and 6.25. At 2, 3.5, 5 and
  6.5 with the first and third selected, they go to 2, 3.5, 4.875 and 6.375.

**(iii) A selection that holds no joined shape** is spaced: every gap closes, the leftmost column and the
topmost row staying. The reference application moved nothing for such a selection in a fresh drawing. It kept the rightmost
after Ctrl+A in a drawing whose shapes had once been joined. Both stay recorded differences.

**As written, not measured:**

* A column's gap wider than 4 × the spacing is kept, as along x.
* A chain whose connectors run against its order along the axis is spaced in the order along the axis.
* A branched chain is spaced by its groups in order along each axis.

**Unchanged:** a data graphic counts in its shape's extent, and a call that moves nothing is no undo step
(the reference application adds one even then). **Before 0.2.6**, Auto Space closed every gap, and a selection of
part of a chain spaced only the shapes selected, as a set.

### Spacing Options

The Spacing Options dialog's box **Use same spacing for both** starts ticked when the page's two spaces are
equal, and clear otherwise.

* While it is ticked, the Vertical box shows what Horizontal holds and is greyed, and OK sends one `page.spacing` with both values.
* With it clear, the two boxes are independent.
* Either way OK is one undo step, a refused value changes nothing, and Cancel sends nothing.

## Page breaks

### Where the breaks are

The breaks are where the next sheet of a print of the page begins. They are the tiles the print plan works out
from the page's paper, its way, its margins, its print scale and its centring. So what the window marks is what Print Preview and
Print give.

* Neighbouring sheets share a band as wide as both margins, so a line stands at the start of the later sheet's strip.
* A page that is one sheet has none.
* A page that cannot be printed as it is (no printable area, too many sheets) has none drawn, and `page.breaks` says why.

A shape that a break runs across goes, along that axis, to the side of the break it is nearer, until the
break is 0.05 inch from it.

* It goes only when the shape then lies on one sheet: not across another break, and not past the sheets' outer edges.
* A shape too large for one sheet is left, and counted in `too_large`.
* A shape whose edge only touches a break is not across it.

### The Page Breaks box

The Page Breaks box is the drawing's own setting, **off for a drawing that holds nothing**.

* It is **no undo step**, as the other visual aids are. The drawing is unsaved, no revision moves, and undo
  and redo carry the setting across.
* **The box is a fifth flag of the drawing window, `ShowPageBreaks`**, read and written as the grid and the rulers are. The
  window's value is read first, then the extension data's.
* In a drawing that keeps the box in its extension data (below), `page_breaks.set {on: true}` writes `<page_breaks on="1"/>`
  there, as the AutoConnect box does, and off takes it out. The extension data is VSDX's solution part, `.odg`'s DiaCraft document file
  and the model of a `.diacraft` file. A flat `.fodg` keeps it too.

**A drawing from a VSDX file**, and one whose drawing window holds the flag already, keep the box in the window.

* `page_breaks.set` sets the flag where the window holds it. Otherwise it puts the flag in at its place in the windows part's order,
  after `ShowGrid` and before `ShowGuides`. It makes the windows part or its drawing window as a turned grid does.
* It takes the extension data's setting out, so the box has one place and a VSDX file's DiaCraft data holds nothing the format can
  say.
* A file whose box was not turned keeps its windows part byte for byte.

**Every other drawing** keeps the box in the extension data: an unsaved one, an `.odg`, a flat `.fodg`, and a `.diacraft` of no
VSDX file. A flat drawing keeps that data and not a windows part.

* A drawing first saved as VSDX writes `ShowPageBreaks` 1 in the window of the windows part it makes, when the box is on.
* A file saved by an earlier build reads its box from the extension data, and the first turn moves it into the window.

## The layout in the window

* **Design, Layout, Re-Layout Page** opens a gallery of 14 tiles under the headings Flowchart, Hierarchy, Compact Tree, Radial and
  Circular. Each tile is a picture drawn from the engine's own layout of a small sample diagram, so a tile cannot show a placement
  the command does not make.
* The page shows a tile's layout while the pointer rests on it. The Down key moves through the tiles,
  and Enter runs the tile with the focus, which is outlined in the theme's accent. A tile under the pointer keeps its hover ring.
* **More Layout Options...** is the **Configure Layout** dialog: Style, Direction (greyed for radial and circular), Alignment
  (greyed unless a hierarchy), and Spacing in inches.
* The dialog has the connectors' Style (Right Angle, Straight) and Appearance (Straight, Curved), and the boxes **Apply routing
  style to connectors** and **Enlarge page to fit drawing**.
* **Apply settings to** is Selection (greyed with nothing selected) or Current page. A Preview picture, and OK, Cancel and Apply,
  end the dialog. It works on a draft: nothing is sent until OK or Apply.
* **Home, Arrange, Position** holds **Auto Space**, **Auto Align & Space**, **Spacing Options...**, **Move off Page Breaks**,
  **Avoid Page Breaks** (a check box that shows the page's cell) and the rotations.
* **Spacing Options...** is a dialog of the two spaces and the box **Use same spacing for both**, from the page's own answer.
* **View, Show, Page Breaks** is a check box. With it on, a dashed line in the theme's `page_break` colour crosses the page at each
  break.
* The tiles and the items send the window's commands: `window.relayout {style?, direction?, ...}`, `window.autoSpace`,
  `window.spacingOptions`, `arrange.moveOffPageBreaks`, `arrange.avoidPageBreaks` and `view.pageBreaks`.
* These send the engine's commands for the shapes selected on the page on view, or for the whole page when none is. For Auto
  Space that is the shapes of the page joined by connectors, and for a selection that holds a joined shape, its
  chains.
* **Data, Data Graphics, Auto Space** (`SmartSpace`) runs `window.autoSpace` too, the same command as Home's.

**Files.** The layout is cells and moved pins, so **`.diacraft`**, **VSDX** and **`.odg`** hold it and read it back, from the model
writer and from a save into the file or package. A save into a flat `.fodg` refuses a change of the page's cells in words
(`saving does not yet write this change ... use Save As`), which Save As `.diacraft` gets round.

## Rotate Diagram and Flip Diagram

Home, Arrange, Position, **Rotate Diagram** holds **Rotate Right**, **Rotate Left**, **Flip Vertical** and **Flip Horizontal**.
The four move the shapes that connectors join so that a diagram runs another way. No shape turns, flips or changes size.

A rule marked "seen" is what was read of the reference application, in words and numbers. The others are DiaCraft's own, and may
change when more is read.

### What moves

Seen. Only a shape that a connector joins to another shape moves. A loose shape never moves,
selected or not, and neither does a connector or a line with a free end. With nothing selected (no `ids`), every set of joined
shapes turns.

### A pair keeps its gaps

Seen. Each pair of joined shapes keeps the gaps between their edges: the gap across
the page and the gap up or down it.

* A quarter turn turns the gaps with the diagram. The gap across becomes the gap up or down, and the gap up or down becomes the gap
  across, each on the side the turn puts it.
* The distance between the two middles along each direction is then that gap and half of each shape's size along it.
* Shapes whose edges touch have a gap of 0 there, and keep touching (DiaCraft's own).
* Shapes do not turn. So four quarter turns the same way, or a turn and the opposite one, put every shape back where it was (seen).
  That includes a pair whose shapes are not square and lie apart on both axes.
* Shapes in line stay in line. A flip mirrors each pair, which keeps every distance.
* Along a direction in which the two shapes overlap, the offset between their middles is kept as it is, and turns with the pair
  (seen, one turn).

**The limit of that rule.** An offset across a pair can be longer than half the two shapes' sizes added up along the other
direction. Two 2 by 1 inch shapes 1.5 inches apart across a pair that runs up and down are such a pair. A turn puts those shapes
apart along that direction, and the next turns keep that gap, so four turns put such a pair 1 inch further out.

### The pivot

With nothing selected, each joined set turns about the middle of the box that
holds its shapes, which stays.
That was seen for one set; DiaCraft turns each of several sets about its own middle.

* A set pushed clear of a shape is the exception: the middle of its box moves with the push (seen).
* **With shapes selected**, each selected shape turns about the shape before it, the one its connector begins at. The first shape
  of a chain, which no connector leads into, stays (seen).
* A shape that is not selected and comes after a turned one goes as far as it, without turning (seen).
* **One shape selected** is a selection like any other. When a connector leads into it, it turns about the shape before it, and what
  comes after it goes along without turning (seen).
* When no connector leads into it, it keeps its place and so does what comes after it, and the call is still one undo step. The
  flips mirror one shape about the shape before it in the same way (DiaCraft's own).
* DiaCraft's own: a shape that two connectors lead into goes with the one reached first from the first shapes. A ring starts at its
  first shape in the drawing.

### Clear of other shapes

Seen, with shapes selected and with nothing selected. When a turned part would cover a shape
that stays, the whole part moves on, the way its first turned pair runs after the turn, until their edges are 0.125 inch clear.

* A part is the shapes selected with what goes along with them, or, with nothing selected, each turned joined set.
* The shapes that stay are those the call does not move: loose shapes and shapes on a locked layer.

DiaCraft's own, where nothing was read:

* A set is not pushed off another set that turns in the same call.
* A shape the part already lay on (a frame, a background) does not count.
* A set's first turned pair is the first pair of the walk from its first shape. A chain's first shape is the first one in the
  drawing that no connector leads into.

### What stays, what follows

DiaCraft's own. The shapes are read as a layout reads them. A group is one shape, the
members of a container and the callouts go with the shape they follow, and a guide stays.

* A shape on a locked layer stays, and is listed under `locked`. A connector on one keeps its glue, its cells and its route, and
  `locked_connectors` counts them.
* A call that names no shape, on a page whose every joined shape is on a locked layer, fails. A call that names a shape on one is
  refused, as by every command.
* A move lock is not read, as the other layouts read none.
* The glued connectors stay glued, to the same points, and are routed again.
* No `Angle`, `FlipX`, `FlipY`, `Width` or `Height` of a shape is written (seen).

Undo; seen. Every call is one undo step, even when nothing moves: **Rotate Diagram** for the
two turns and **Flip Diagram** for the two flips. A place past the coordinate limit refuses the whole call.

### The connectors

**No turn and no flip glues an end again**, with or without a selection. Rotate Right and Rotate
Left with nothing selected were seen to keep every glued end. The flips and a selection's turn do the same, DiaCraft's own until
the reference application's case is read.

* An end glued to a connection point stays on the same point of the same shape: the same `Connect` row and the same connection
  point, at the shape's place after the turn. That holds even when the shape faces the other way.
* An end glued to the whole of a shape stays glued to the whole of it. It is placed on the side that faces the other shape, as
  after any move (seen).
* A connector whose two shapes turned about each other, so that the direction from one to the other changed, is routed again from
  where its ends are. A route edited by hand is routed again.
* A connector whose shapes did not turn about each other follows its shapes, as it does after any move.
* Re-Layout Page is not changed: it still glues the ends of its connectors again, at the points that face each other.
  The answer has no `not_reglued`.

**The window.** `arrange.rotate_diagram {how}` sends `shape.rotate_diagram` for the shapes selected, or for the page when none is.
The four rows are live whenever the drawing has shapes, with a selection or without, and the selection stays.

## The Organization Chart

The Organization Chart template, the Organization Chart Shapes, dropping a position on its manager, the layouts of a whole chart,
Arrange Subordinates, Re-Layout and the picture on a position.

* **The specifications give this feature in sentences and not in cells.** They name the controls of the Org Chart tab and say in a
  line what each does. So the stencil, the cells, the layouts and the arrangement choices below are DiaCraft's own.
* Every command is one undo step but `orgchart.change_family` with `layout`, which makes two: "Apply Style", then "Layout". One
  that is refused changes nothing.
* Lengths are paper inches.

### Importing an employee table

`orgchart.import` reads a CSV, TSV or XLSX employee table, and makes positions, Shape Data and glued reporting connectors in one
undo step. Give the same input to the Organization Chart Wizard through `file.new`:

```json
{"template":"organization_chart_wizard","units":"metric","wizard":{"input":{"path":"people.csv","mapping":{"identifier":0,"reports_to":1,"name":2,"title":3,"properties":[0,2,3,4]}}}}
```

* The column and table indices start at zero. `choice` selects a worksheet or a named range, the first table by default.
  `headers` defaults to true.
* A .txt file uses commas by default. Give `format` as `tsv` for tab-separated text.
* **The table is read as DiaCraft reads every table.** A text file that has no byte order mark and is not UTF-8 is read as
  Windows-1252. Blank lines are skipped. A short record is filled with blank fields, and a long one is refused with its line
  number.
* An empty heading is `F<n>`, and a repeated one gets `1`, `2` after it (`Cost1`, `Cost2`).
* In a workbook, a number whose cell style shows a date is a date (1900 or 1904 system), and a formula with no saved result is
  blank.

The reporting lines:

* A single compound column cannot supply the two relationship keys.
* A blank supervisor starts an executive page. A duplicate or empty employee key is an error.
* Missing supervisors and cycles need a decision, and the default rejects the import. With `disconnected` set to `yes`, each missing
  supervisor starts a branch at the employee, and employees in cycles and their descendants are left out.
* On the disconnected prompt, `no` and `cancel` keep the drawing as it is.
* The limits are 64 KiB of mapping parameters, 512 records, 32 selected properties and 64 executive pages, within the budgets
  every table intake shares.
* The answer maps every placed zero-based data row to its page and shape ID.

The words of a position that is a group:

* A position that is a group takes the Shape Data on the group. Its fields show it, on the group and on a nested
  `name` member alike.
* **A word's home that is a member and holds no field of that data row**, as Compact's `name` and `title` members, gets the word as
  its text as well. That is at most 512 characters each, and a longer one is refused in words.
* No plain text is ever written into a home that shows its word by a field.
* With one column for the name and the title, the title's field, found by its formula in the title's home, reads the name.

### Positions are groups

The position masters of the eleven families are **groups of 2 to 4 members**, as in the reference application, not single shapes
with several Geometry sections. Compact holds its words on two of its members.

* The chart commands, the style families, the Organization Chart Wizard and an `.odg` save work on a group, and an
  `.odg` save of a group does not break.
* The rules below describe positions that are single shapes, which keep working unchanged and are never converted unasked.
  Each gives its group form beside them: on a group, and the
  wizard.

### The Organization Chart Shapes

**The Organization Chart Shapes** (`orgchart`, category `Business`) are six masters: **Executive**
(`orgchart.executive`), **Manager**, **Position**, **Assistant**, **Consultant** and **Vacancy**.

* They are plain rectangles told apart by size, tint and the weight of the line. Every line is solid: a dashed outline can leave a
  gap where a connector meets the shape.
* Each has the four middles of its sides as connection points.
* Each has **five Shape Data fields**: Name, Title, Department, Telephone and E-mail, in that order, each a string. The row of
  E-mail is `E_mail`.
* **The text is two lines, the name over the title**, each a field that shows its Shape Data field (`Prop.Name`, `Prop.Title`). A
  name typed in the Shape Data window or by `shapedata.set` shows in the text.
* Each holds the marker below. Name and Title start as placeholders: `Name`, and the kind as the title (`Vacant` for a vacancy).
* A shape dropped from a master has a text of its own to keep what the fields show, and a copy of the marker.

### What a position is

A **position** is a shape at the top of a page that holds the user cell `User.DiaCraftOrgPosition`, of its own
or through its master. The cell's value is the kind of position.

* The shape dropped from the stencil holds it on the shape as well as on the master. So a format that keeps no masters (`.odg`)
  still knows the shape.
* A position inside a group is not one.

**The group form and the reference application's rows**. A shape at the top of
a page that holds no marker is a position too, in two cases.

* It holds, of its own or through its master, **the reference application's own pair**: `User.msvReplaceClass` whose value is
  `visOrgChart`, and `User.ShapeType` a whole number.
* The kind is read from that code: 0 Executive, 1 Manager, 2 Position, 3 Consultant, 4 Vacancy, 5 Assistant, 6 Staff, and any
  other whole number Position.
* Or it is a group that holds **Compact's category**, `User.msvShapeCategories` whose value is `OrgChart` (kind Position).
* The marker comes first, then the pair, then the category. Each value is read with the blanks around it and the case of its
  letters aside.
* Both are read only: DiaCraft never writes the marker onto such a shape, so a drawing from the reference application saves back
  as it was opened.
* A group is a position when the group holds them. A member never is one, whatever it holds.

**The group form.** A position is of the **group form** when it is a group with at least one member, and of the **single form**
otherwise. It is read from the shape each time, with no stamp and no conversion.

* Each member of a position group names its part in `User.DiaCraftOrgPart`: `frame`, `name`, `title` or `look`.
* The parts are read on the position's tree to 4 levels in pre-order, at most 64 shapes and 16 direct members. The reference
  application's Belt family nests its name three levels down.
* The `frame` is a direct member only, and a deeper `frame` row is a `look`.
* A member with no part row is a `look`, but the first one holding a picture is the frame of a group that names none.
* An unknown value, or a second `frame`, `name` or `title`, is a `look`.

**A position's two words have a home each**.

* The name is on the `name` member if the tree has one, else on the position. The title is on the `title` member if it has one,
  else on the position.
* Belt's title is the group's own text, the field `Prop.Title`, and its name is on the nested `name` member, the field
  `Sheet.<group>!Prop.Name`.
* Compact's are both on members, as plain words. A single shape's are both on it.
* Each home is read with whether it holds its word as a field, found by the formula of its `Field` row.

**An edit that writes a position group's Shape Data brings the shown form of every field of its tree up to date**, in the same edit
and undo step.

* A Shape Data edit of the name shows on the nested `name` member at once. Refreshes a shape's own fields only.
* At most 1,024 shapes are refreshed for one edit, and the rest at `text.update_fields`.
* A shape, or any member of it at any depth, finds the position at the top of the page that holds it. A shape whose top is no
  position is refused in words.

### Links and drops

**The hierarchy is the glue.** A connector whose begin is glued to one position and whose end is glued to another makes
the first the *manager* of the second.

* `orgchart.link` keeps a position to one manager (the old connector goes), and refuses a loop in words. An old connector on a
  locked layer stays: the link is refused in words, with nothing changed.
* A drawing from a file may hold more than one manager or a loop. The layout takes each position once, by the first connector that
  reaches it, and `orgchart.info` says how many positions are in a loop.

**A position dropped inside the box of another position becomes its report.**

* The shape, the connector and the layout are one undo step, and the drop's answer adds `reports_to` and `connector`.
* A position master of the ten families is dropped as the master of its kind in the chart's family. The answer adds
  `family` when that is not the master asked for.
* The report dropped goes **last** among its manager's reports: it is set past the others in the layout's frame before the layout
  reads the order.
* A drop on bare paper, a drop of another master and a drop inside a shape that is no position link nothing.
* Dragging a position that is on the page onto another is not a gesture of the window: `orgchart.link` does it.

### The layout of a chart

The reference application publishes no placement algorithm. DiaCraft's layout library lays the chart out as a
tree of **blocks**. Each position owns a rectangle that holds its own box and, along the flow below it, the blocks of its reports.
So **no two boxes overlap by construction**.

A manager's **spread** says how its reports sit:

* **Across**: side by side under it, the manager over the middle of the row. The shapes of a row are on one line, and the row after
  them starts below the thickest.
* **Hanging**: in a column under it, one under the other. Their left edges, or their right edges, are a space from the manager's
  middle line.

How the chart is walked:

* Reports keep the order they have on the page: across the flow for a row, along it for a column.
* Roots stand in a row, and separate charts are laid out apart.
* A reporting loop and a second manager are harmless: each position is taken once.
* Each root position's centre stays where it was, with the chart set about it.
* The walks are loops over lists, so a chain of a hundred thousand uses no stack. Each pass is charged to a work counter before it
  runs.

**The choices are cells**, so Re-Layout keeps "layout options already applied, such as a vertical layout", and they ride in VSDX
and `.diacraft`.

* The page's `PlaceStyle` holds the layout of the whole chart. 17, 20, 23 and 26 are the four directions, a hierarchy with the
  parent over the middle of its children. 7 and 14 are the two hanging layouts, the compact trees down and to the right or to the
  left.
* A manager's own `ShapePlaceStyle` holds its arrangement. 0 or 15 is the page's, 1 to 6 and 16 to 27 across, and 7 to 14
  hanging: to the right for levels that go right or down, else to the left.

**The six layouts** of the menu are DiaCraft's own, as the set is not listed on a page that was read:

* top to bottom, bottom to top, left to right and right to left, each manager's reports side by side;
* hanging, to the right and to the left, each manager's reports in a column.

**The four arrangements** of Arrange Subordinates are horizontal, vertical to the right, vertical to the left and the page's own.
For a chart that flows across the page, right is below the manager's line and left above it. A layout for the whole chart clears
every manager's own arrangement.

What a chart layout takes:

* The scope is the positions of the page and the connectors glued to them.
* A position on a locked layer is left, and listed in `locked`. The callouts and the members of a container go with their shape,
  and a group is one shape.
* The connectors are glued again at the points that face each other and routed again once. A page that
  grows (Auto Size, `ResizePage`) does.

### Where a layout leaves the chart

Seen in the reference application. An org chart laid out again keeps **each root position's centre** where it
was, and sets the rest about it. That holds for Change Style's `layout` step, Re-Layout (`orgchart.relayout`) and a layout choice
(`orgchart.layout`) alike.

* A root is a position no link makes a report.
* The chart is handled in its parts: the positions joined by a link, either way. A part moves whole by the one place that keeps the
  middle of its roots where the page had them.
* A part with one root moves by that root's centre exactly, and a part with several roots by the middle of those roots.
* A chart that is a ring has no root, and keeps the corner, as a diagram that is no org chart does.
* In the reference application, three Belt positions at (3.25, 5.375), (3.8125, 4.15) and (3.8125, 3.05) were changed to Coin with
  Apply Automatic Layouts to Shape Styles checked. The top stayed at (3.25, 5.375), and its two reports went side by side under it
  at (2.4519, 3.65) and (4.0481, 3.65).
* DiaCraft keeps the top's centre, and puts the reports in one row centred about it, the page's own spaces between them.

### Where a chart's connectors are glued

DiaCraft's own: the specifications say nothing of it. After a layout of a chart, **each connector is glued out of
the manager along the flow, and into the report from the side it is set off**.

* For a flow down the page, a manager's bottom goes to a report's top. Up the page it is top to bottom, to the right right side to
  left side, and to the left left side to right side.
* A manager that hangs its reports goes from its bottom (for a flow across the page, its bottom or top). It goes to the left side
  of each report in a column to its right, and to the right side of one to its left.
* **A point is chosen by its place on the box**, never by its row's number. It is the point that stands at the middle
  of that side, the side whose outward normal points that way however the shape is turned.
* Of two points at one place, as an org chart family's `Top` and `Float`, which have no direction, the first in the list is taken.
* A shape with no point at that place is glued by the point that faces that way, and one with neither at the nearest pair, as
  Does.
* The other layouts keep the nearest pair. The reglue takes the two sides as part of its plan.

### The picture on a position

The tab's commands insert, change, delete or hide a picture in the selected position. This rule is the one for a
position that is one shape; the next is for a group.

* **The picture is the position's own.** The shape takes the picture as its `ForeignData`, and becomes a shape of `Type`
  `Foreign`: a VSDX reader takes `ForeignData` of that type only.
* It keeps its geometry, its text, its data and its glue. So it moves, resizes, copies and is laid out as one shape.
* The picture goes in **a square at the left** of the shape, a twelfth of the height in from the edges and 84 hundredths of the
  height across. **Its proportions are kept** inside it: the longer side fills the square.
* The square is the cells `ImgOffsetX`, `ImgOffsetY`, `ImgWidth` and `ImgHeight`. The text block moves to the right of the square:
  `TxtWidth` is `Width-Height`, never less than a quarter of the width, and `TxtPinX` its middle.
* All are formulas of `Width` and `Height`, so they follow a resize.
* **Hide** is the user cell `User.DiaCraftOrgPictureHidden` (1 hides), which the box's size and the text block read. The picture is
  kept, its box is 0 and the text has the whole shape.
* **Delete** takes the `ForeignData`, those cells and the user cell away, and the shape is a shape again.
* The same bytes are one picture however many positions show them. The budgets are `insert.picture`'s.

**On a group**. On a position that is a group, **Insert and Change Picture put the picture on
the group's `frame` member** (`User.DiaCraftOrgPart`).

* The member takes the `ForeignData` and `Type` `Foreign`. It is a picture shape that **draws no frame of its own**: its master's
  outline is `NoShow` 1 in every state, so an empty position shows no frame.
* **The picture fills the shorter side of the member's box and is cropped.** For a picture `a` wide to 1 high, `ImgWidth` is
  `MAX(Width,Height*a)` and `ImgHeight` `MAX(Height,Width/a)`.
* It is centred: `ImgOffsetX` is `(Width-ImgWidth)*0.5`, and `ImgOffsetY` `(Height-ImgHeight)*0.5`.
* **A portrait picture** (taller than wide) **is cut one to three**: a quarter of what passes the member above it and three quarters
  below. Its `ImgOffsetY` is `(Height-ImgHeight)*0.75`.
* On Belt's 0.5417 in member, a picture 1 wide to 2 high gives −0.4063 in, and one 2 wide to 1 high an `ImgOffsetX` of −0.2708 in.
* The two sizes are `IF(Sheet.<group>!User.DiaCraftOrgPictureHidden=1,0,...)`. The renderer cuts a picture to its shape's frame.
* Insert writes the group's flag 0 first. So a member the masters shrink to nothing while the flag is 1 takes its shown size before
  its box is worked out.

Hiding and deleting on a group:

* The group holds `User.DiaCraftOrgPictureHidden`. **The text block is not written**: the words stay where the master puts them.
* **Hide** writes the group's flag. The picture is kept and not drawn, and **the words widen to the whole card by the master's own
  formulas**.
* The group's `TxtPinX`, `TxtWidth` and `TxtLocPinX` are `IF(User.DiaCraftOrgPictureHidden=1,...)` over the family's own text block.
  On Belt's 1.625 by 0.875 in card they are 0.7448, 0.8802 and 0 in shown, and `Width*0.5`, `Width` and `TxtWidth*0.5` hidden.
* The command writes the flag only. So a reference drawing's group, whose cells do not read the flag, does not widen.
* **On Hide the picture member shrinks to nothing** by its master's formulas on the group's flag: `Width` and `Height` 0, at the
  card's left edge half way up. Show gives back its size and place.
* **Delete looks like Hide.** It takes the member's `ForeignData` and its own picture box away (the master's is inherited again),
  and the member goes back to `Type` `Shape`.
* Delete **writes the group's flag 1**, so the member is 0 × 0 and the words stay widened. `orgchart.info` reports `hidden` only for
  a position that holds a picture.

Frames that cannot show a picture:

* A frame of **zero size in its master** (the Vacancy's), with the flag at 0, keeps a picture and draws nothing of it. The answer's
  `note` says so.
* A frame whose size is no number is refused.
* **A group with no frame** (Compact's) refuses Insert Picture in words that name the position. Change, Delete and Hide work on a
  member that holds a picture: a reference drawing's, the first member with a picture of a group that names no frame.
* `orgchart.info`'s `picture` reads the frame and the group's flag.

**Every `orgchart.*` command takes the `ID` of a position or of any of its members**, at any depth, and acts on the position.

* A shape in a group that is no position is refused in words that name the group.
* `orgchart.info`'s `selected` entry for a member is its position's account, with `position_id`.
* **Change Position Type and Change Family** carry the picture through the change of master. It goes from the old frame, or from a
  single shape (whose square and text block cells go), to the frame of the master it changes to.
* Onto a zero-size frame the picture is held undrawn, and a master with no frame keeps none.

### The template

**The Organization Chart template** (`organization_chart`, category `Business`) is Letter, landscape, no theme,
with the Organization Chart Shapes and then the Basic Shapes open.

* **An Executive stands at the top of the page** in the middle, a `Seed` of the template. The drawing has a chart, so the tab shows,
  and a manager to drop positions on.
* A template may seed its page. The position is dropped by the same function `shape.drop` uses.

### Limits of a chart

Hostile drawings. A page is read once.

* **At most 60000 shapes at its top** and **100000 glued ends** are read, and a page past either is refused in words before any is
  read.
* A chart of **more than 20000 positions** or **10000 connectors to route** is refused in words by the layout's scope.
  Every lookup is by a map.
* A chart of 100,000 positions, a manager with 3,000 reports, a chain 9,000 deep and a ring of positions each managing the next are
  each laid out or refused in words.
* The manager with 3,000 reports is counted: the page is walked a handful of times and no shape is found by a search from its top.
  The chain takes no recursion.
* The layout library alone lays out a chain of 100,000 and a manager with 10,000 reports.
* **The window asks `orgchart.info` once for each revision of the drawing, page and selection.**

### The Org Chart tab

* The **Org Chart tab** shows after View (and Developer) and before Help while the drawing holds a position. It goes, with the
  ribbon back on its first tab, when the drawing does not.
* **Layout** is a menu of the six layouts, the one the page holds marked. **Re-Layout** lays the chart out again.
* **Arrange Subordinates** is a menu of the four arrangements for the position selected, its own marked.
* **Insert Picture, Picture...** shows the file chooser Insert, Pictures uses, and puts the file on the position selected.
  **Change Picture** does the same.
* **Delete Picture** and **Hide Picture** (a check box that shows the state) work on the picture.
* They send `window.orgChartDo {op, value?, path?}`, which adds the page on view and the position selected, and sends the engine's
  command. With none selected it says `select a position of the org chart first`, and with several `select one position`.
* A position dropped from the Shapes window onto its manager is `shape.drop` at the pointer, and the chart reflows in the drop's
  step.

**A position that is a group**:

* The first click on any of its members selects the group, and a second click the direct member under the pointer.
* One more click reaches each level below, as the `name` member inside the band (`SelectMode` 1).
* A click where the frame of a hidden picture is meets the card under it: its outline's `NoShow` reads the flag.
* The tab reads the position from the selection by `orgchart.info`'s `position_id`. So its controls work on the position with the
  group or a member of it selected, and the group and a member selected together are one position.
* A right click on the position gives the position's own menu.
* A picture put on a frame of no size (the Vacancy's) is kept and not shown. The status bar says "The picture is kept and not shown:
  this position's picture frame has no size."

### Charts in files

The positions, the data, the marker, the links (the glue), the page's `PlaceStyle` and a manager's `ShapePlaceStyle` are cells and
rows, and the picture is `ForeignData` of the shape.

* **`.diacraft`** and **VSDX** hold them and read them back, from the model writer and from a save into the file. The check after a
  save names no class.
* **An `.odg`** holds the positions, their data (in DiaCraft's own data), their text, the layout cells and the links. It holds the
  picture of a position that is a group, as the picture is on the group's `frame` member, which has no text. That
  is from the model writer, and by Save As from a `.diacraft` file.
* A save **into** an opened `.odg` holds a chart laid out again, with its connectors glued anew, and a picture hidden or shown.
* The two fields are written as the text they show, and a save into a file says so in a warning.
* The check after a save names no class for an `.odg` either, but one for a picture hidden in an opened `.odg`: the formatting of
  the position's text.

A position that is **one shape with a picture** is a picture in the `.odg`, with the words in its image.

**One thing an `.odg` does not hold, said in words and never dropped silently:**

* A save **into** an opened `.odg` after a position's picture is added, changed or deleted is refused. Save As `.diacraft` or VSDX
  holds the change, and Save As to another `.odg` is refused too. The words are:

  ```text
  saving does not yet write this change: a change of a shape's style or of another cell
  ```

### Org chart style families

The Org Chart tab's **Card Styles** gallery (control `OrgChartCardStyles`) puts one of **twelve families of DiaCraft's own** on the
chart. They are Tide Ledger, Shell Locket, Reed Post, Folio Stack, Harbor Caps, Pebble Ledge, Kelp Clip, Ink Lantern, Estuary Pair,
Weathered Sail, Quay Badge and Salt Pillar.

* The gallery's label and id are DiaCraft's own. The reference application's Change Style is the families' gallery,
  and "a Shapes gallery on the tab restyles all position shapes together".
* The families' recipes are in [the design manifest](../design/decorative-sets/0.2.6/MANIFEST.md), and their record in
  [the implementation record](../design/decorative-sets/0.2.6/implementation.md#org-chart-style-families).
* **The specifications give the gallery one sentence and no cells**, so everything below is DiaCraft's own, and whether it
  matches the reference application is unknown.
* **On a group**. The rules are those of a position that is one
  shape, and a group gets the same cells.

The commands are `orgchart.styles` and `orgchart.change_style`. The first is a query of the families, each id the name in lower
case with a dash, such as `tide-ledger`. The second takes `style`, an id or `default`, and `page`. It is one undo step,
`Change Org Chart Style`, and none when nothing changes. The window's `window.orgChartDo {op: "style", value}` sends it for the
page on view.

### What a family writes

A family is **cells of each position's own**, over its master's.

* The shape keeps its `ID`, text, Shape Data, picture, connection points, glue and the layout cells (`PlaceStyle`,
  `ShapePlaceStyle`), and a position keeps its pin.
* A card is its `Geometry` sections: the silhouette, the portrait slot and the tick.
* Its fill is one ink, or a `FillGradient` whose stops meet to make hard-edged bands.
* It has **one line**, as a shape has one line colour and weight: the outline, the slot and the tick use it. `NoLine` takes the
  card's own outline away.
* It has a shadow for the sheet behind Folio Stack, and a text block with zero margins.
* It sets the colour of each `Character` row, the alignment of each `Paragraph` row, and the size of the name and the title.
* Every length of the drawing is a formula of the card's `Width` and `Height` through the user cell `User.DiaCraftOrgUnit`, and
  `User.DiaCraftOrgRound` for a capsule. So a resize keeps the proportions.
* Lines and the shadow are paper lengths (`ThePage!PageScale/ThePage!DrawingScale`).
* The family is named in `User.DiaCraftOrgStyle`.

**What the connectors take.** The connectors that link two positions of the page take the ink bus.

* That is `LineColor` ink, and `LineWeight` 1.5 units of the 1.8 by 0.8 inch Position card (about 2.3 pt).
* It is `LinePattern` 1, square corners (`Rounding` 0) and no arrowheads.
* The `IDs` and the glue are not touched.
* A connector that links two positions after the change is plain until the family is chosen again.

**The default.** Before a family first writes over a cell of the shape's own, the cell is kept in a user row
`User.DiaCraftOrgKept_<cell>`.

* `default` gives the kept cells back, and lets an inherited cell be inherited again.
* It takes the family's own rows away: `Geometry`, `FillGradient` and user rows. So a chart given a family and then the default is
  as it was.
* A `FillGradient` section the shape held of its own is kept the same way, and comes back.
* A formatting change a person made **after** a family was chosen is replaced by the next family or the default. A text size of
  their own is the exception.
* Some positions are made a plain rectangle: one that held an outline of its own, and one with no master (a drawing read from a
  file that keeps none). So is one of an `.odg` drawing, as a save into it must find an outline.

**The picture.** A position's picture is its own, and stays (`ForeignData`).

* A family with a slot draws the picture inside the slot, its proportions kept. Shell Locket and Salt Pillar have a disk, Pebble
  Ledge a square, Quay Badge a diamond, and Estuary Pair a filled disk.
* A family without a slot holds the picture and shows nothing of it (`ImgWidth` 0), and the window says so in the status bar.
* Insert, Change, Hide and Delete Picture keep the family: the box is drawn again, and Hide shows the empty slot.
* Estuary Pair's disk is not drawn while a picture is shown in it.

**Reed Post is tall.** A card as wide as it is high or wider becomes four wide to five high: its height times 1.25,
its width the old height, the pin kept. The chart is not laid out again.

* `User.DiaCraftOrgTallWidth` and `...TallHeight` remember the size given.
* The next family, or the default, gives the old size back **only if the card still has that size**, so a person's resize is
  kept.
* A card already taller than wide keeps its size, and drawing a card again for its picture never changes its size.
* An `.odg` drawing is given the old size back as values.

### When a family is refused

The change is refused whole, with the drawing as it was, in words that name the shape, for:

* a position or connector on a **locked layer**, with **`LockFormat`**, or holding a **`GUARD`** formula in a cell the change
  writes: the geometry's cells, those of its sections such as `NoShow`, and the `FillGradient` stops among them;
* a tall family, also on `LockWidth`, `LockHeight` or `LockAspect`;
* a page with no position, and more than **5,000 positions**;
* a position whose outline holds more than **256 `Geometry` sections** or **4,096 `Geometry` rows**, its master's counted, as a
  style reads them all;
* a change that would write over a `FillGradient` section of more than **256 rows**, its master's counted. A style reads and keeps
  no more, so the rows past them would be lost.

**The page.** The change is for the chart of **one page**: the page named, else the first page that holds a
position. A position dropped on a styled chart keeps its master's look, and the page then reads `mixed` until a family is chosen
again.

### The name and the title

The recipes' live name and role text is 11 px on the nominal 84 by 34 card, which is **8.25 pt on paper** at 96 px
to the inch. A family makes each `Character.Size` it sets **8.25 pt at the most**, whatever the card's size. Page zoom and screen
scale apply as to any text.

* Where the card's text does not stand in the family's text block with every word whole at that size, the family takes the largest
  size at which it does, in quarter points **down to 5 pt**.
* The text is laid out as the renderer draws it, and in the faces the engine measures text in.
* Both runs a family sets on a card take that one size.
* Where no size does, they take 5 pt, or 8.25 pt on a card that holds a size of a person's own, whose other words are not made
  small for it.
* Nothing is cut, hidden or changed. A word longer than a line is broken within itself, and text longer than its card at 5 pt is
  drawn past the card.
* A text of more than 512 characters or 1,024 parts is not measured. One change lays out a million characters at the most, and the
  cards left take 8.25 pt.

**The size is written as a number, not a formula.** It is worked out when the family is chosen: after a rename or a resize, choose the
family again. No pin, size or link of the chart changes for the words. Reed Post's own resize is.

**A size is a family's to set** in three cases:

* when the shape inherits it;
* when it is the number a family wrote, kept in `User.DiaCraftOrgText`;
* or, on a card with no family, when it is the size a position drops that run with: **its master's**.

The master's size is the master's row of that `IX`, else the master's row for the same line (the name's or the title's), else the
master's row 0. That is 8 pt for both lines on the families' masters, and 8 pt for a shape with no master size at all, as an
`.odg` that keeps no masters.

* **Any other size is a person's own.** No family and no default changes it, and a `GUARD` on it stops nothing. A `GUARD` on a size
  a family would write refuses the change.
* A size a person set that equals the dropped size of its line, or the size the family wrote, cannot be told from those, and is
  the family's.
* The default gives back the sizes of before. A run split off after a family, or a row its master holds none of, takes the
  master's size for its line, and never no size at all.
* The text, the fields, the fonts, the weights and the other formatting of a run are not changed by this rule.

### A family on a position that is a group

`orgchart.change_style` keeps its parameters, its answer, its one undo step and to.

* The **group** gets what a single shape gets: the family's `Geometry`, the master's group outline hidden, its fill, line, shadow,
  text block, `Character` colours and fitted sizes, `Paragraph` alignment and user rows.
* Measures the group's own text in the group's text block.
* Each **`look` shape of the tree, at every depth,** is hidden while the family is on: every `Geometry` section's `NoShow` 1,
  `HideText` 1 and `ShdwPattern` 0.

**The `frame` member** is posed in the family's slot.

* Its `PinX`, `PinY`, `Width`, `Height`, `LocPinX` and `LocPinY` are formulas of the group's size through
  `Sheet.<group>!User.DiaCraftOrgUnit`: the slot's middle and its picture's side.
* Its own outline is hidden, and the picture fills it.
* A family with no slot gives the frame no size, so the picture is held and not shown.

**The `name` and `title` members** (Belt's nested name, Compact's two) are posed in the family's words block.

* The name is in its upper half. The title, the group's own text or a `title` member, is in its lower half. Both are formulas of
  the group's size.
* A member nested in another subtracts each ancestor's place: `Sheet.<a>!PinX-Sheet.<a>!LocPinX`, and the same in Y. A turned or
  flipped shape in that chain refuses the change in words.
* They take a text block of their own size and zero margins, the family's ink and alignment, and **one fitted size**.
* Measures both homes' words as one card's: the group's own text in its half of the block, and a member's, each in its
  own text block.

What a group keeps:

* Every cell a member held of its own is kept in its own `User.DiaCraftOrgKept_<cell>` rows, a `Geometry` section's cell named
  with its `IX`.
* The member carries `User.DiaCraftOrgStyle`, and **the default gives every member back as it was**. A section left empty goes.
* The name and the title are found **by the formulas of their fields** (`Prop.Name`, `Prop.Title`), never by the `Character` row's
  number. The left and right connection points are found by their place on the box.

Refusals on a group:

* The refusals of a change cover the members' cells. A member with `LockFormat`, on a locked layer, or holding a `GUARD` formula
  in a cell the change writes refuses it whole, in words that name the position.
* A position of **more than 16 direct members, more than 64 shapes in its tree, or a tree deeper than 4 levels** is refused in
  words.
* The cells of members a change writes are budgeted. One position takes **at most 4,096**: 64 for each of the 64 shapes its tree
  is read to. A change takes **at most 320,000 in all**: 64 for each of the 5,000 positions a style takes.
* Past either budget, the change is refused in words before anything is written.
* Reed Post's resize resizes the group, and its members follow by their ties.

**In an `.odg`** a styled position's posed members keep the formulas of their place and size, the
`frame` and the `name` member's `PinX` and `PinY` among them. The check after the save names no class.

### The gallery

* The default comes first, then the twelve in board order, four across. Each tile's picture is a chart of three cards put through
  the command and drawn by the renderer.
* The tile of the family the page wears has the accent's ring and a tint. The tile the keyboard is on has a second ring, in the
  text colour, outside it.
* The arrow keys walk the tiles, and Enter and Space apply one. The menu scrolls and follows the focus in a short window.

**Files.** The cells are the model. `.diacraft` and VSDX keep them: formulas, stops, shadow and the user rows. An `.odg` keeps a
position's look as OpenDocument can say it: see [file-format-parity.md](../file-format-parity.md#org-chart-style-families).
