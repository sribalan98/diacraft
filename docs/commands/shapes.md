# Shape commands

<!-- generated: commands shapes -->
| Id | Label | Menu | Shortcut | Parameters | Kind |
| --- | --- | --- | --- | --- | --- |
| `document.properties` | Document Properties | File |  | none | query |
| `document.set_properties` | Set Document Properties | File |  | title: optional text; subject: optional text; author: optional text; manager: optional text; company: optional text; category: optional text; keywords: optional text; comments: optional text; custom: optional array of up to 256 operations, add {name,type,value}, change {index,name,type,value}, or remove {index,remove:true}. The index is zero-based in the original document.properties response. Types are text, number, date or yes_no | edit |
| `select.by_region` | Select in a Region | Home > Editing > Select |  | polygon: array of [x, y] pairs, inches from the page's left and bottom edges, at most 2048 of them. It is the region, the last point joining the first; rect: array of four numbers [x0, y0, x1, y1], inches. The corners of a rectangle in any order, instead of polygon (give polygon or rect, not both); partial: true or false, optional (default false). A shape is taken only when it lies wholly inside the region, and with partial also when the region touches, crosses or lies inside it; page: whole number, optional, the id of the page (default: the first page). The answer is {page, ids, count, partial, looked_at, work, unread?, locked?, protected?, coarse?}: the ids of the page's top-level shapes in its order (back to front), and nothing is changed. A shape on a locked layer is never taken, nor is one whose LockSelect is set while the drawing's Protect Document protects shapes (protected counts them). Its coarse counts the shapes taken by their box because their paths could not be paid for | query |
| `select.by_type` | Select by Type | Home > Editing > Select |  | types: array of words, optional, any of shape, group, guide, ole, metafile, bitmap and ink: the shapes of any of these types (a connector or a container is a shape too); roles: array of words, optional, connector and container. It takes the shapes that are any of these (a list is a container too); layers: array of layer names or numbers, optional, the numbers being the IX of the page's layers. It takes the shapes on any of them; page: whole number, optional, the id of the page (default: the first page). The three lists are put together by and, an empty one asks nothing, and at least one must be given. The answer is {page, ids, count, looked_at, unread?, locked?, protected?}: the ids of the page's top-level shapes in its order (back to front) that the query takes, and nothing is changed. A shape on a locked layer is never taken, and locked says how many that left out, nor is a shape whose LockSelect is set while the drawing's Protect Document protects shapes, and protected says how many that left out | query |
| `select.choices` | Select by Type Choices | Home > Editing > Select |  | page: whole number, optional, the id of the page (default: the first page). The answer is {page, types, roles, layers, looked_at, unread?}: what the Select by Type dialog offers. Each type and role is {word, label, count}, and each layer of the page {ix, name, locked, count}, count being how many of the page's shapes it holds | query |
| `shape.actions` | Shape Actions |  |  | id: whole number, the shape; page: whole number, optional, the id of the page (default: the first page with the shape). Answers {page, id, items}: the items of the shape's shortcut menu in the order it shows them, those of its own Actions rows and its master's. Each is {row, label, menu, access_key, access_at, enabled, checked, begins_group, at_bottom, effect, why, children}. Its row is the name of the row (what shape.run_action takes), label the text the menu shows and menu the cell's text with its marks, which the label lacks. A leading % puts an item at the bottom, a _ first or after it puts a separator above, and an & before a letter makes it the access key. Its access_key is that letter and access_at its place in the label from 0 (null for none). Its children are the items of the item's submenu, each as an item of the menu is and with none of its own: an item that has some opens them, runs nothing itself and has the effect null. Its checked and begins_group (a separator goes above) are as the row says. Its effect is what the item does when DiaCraft can run it: set_cells for a formula whose SETF calls write cells, shape_data, flip_horizontal, flip_vertical, bring_forward, bring_to_front, send_backward or send_to_back. It may also be an effect the built-in master of the shape declares for the row (restore_default_size, choose, toggle, step, ask_shape_data, line_ends or a stencil's own word), else null. Its why is the words that say why it cannot be chosen (null when it can). It is a disabled or read-only row, a call of an add-on, a macro or a function DiaCraft does not run, a formula that sets nothing, or an item with no formula, whose effect is unknown. No formula is worked out to list the items. Invisible rows and rows with no text are left out, and a shape with more than 256 Actions rows is refused in words | query |
| `shape.add_to_group` | Add to Group | Home > Arrange |  | group: whole number, the id of the group that takes the shapes; ids: array of whole numbers, the shapes to add. They are all in the same list as the group (the page's drawing, or the members of the group that holds both). They become its front members in their drawing order and draw where they did, and the group keeps its place and its frame is fitted to its members. An instance among them is given a local copy of its master's geometry and holds its width, height and pin as formulas of the group. A container or a list takes what it holds along, at every depth. It refuses in words a group with LockGroup or inside one, a container of a design, and a member of a locked container that stays on the page. It also refuses a connector or a line into a flipped group, and a shape or a member of the group on a locked layer; page: whole number, optional. The id of the page (default: the first page holding the group and the shapes) | edit |
| `shape.align` | Align Shapes | Home > Arrange |  | ids: array of whole numbers, the shapes to align. The first one named stays and the others move to it. When the move locks hold all that is left to move, it fails in the words that say why; how: text, left, center, right, top, middle or bottom; page: whole number, optional. The id of the page (default: the first page holding all the shapes) | edit |
| `shape.array` | Array Shapes | Home > Arrange |  | ids: array of whole numbers, the shapes to repeat in a grid, each with everything inside it, the first one named being the primary shape; rows: whole number, 1 or more. It is how many rows the array holds, the shapes named being in the first; row_spacing: number, inches, from row to row. Above 0 is up and below 0 down (the size of the number is the distance); columns: whole number, 1 or more, how many columns (rows and columns are not both 1); column_spacing: number, inches, from column to column. Above 0 is right and below 0 left; between: text, centers or edges, what a spacing measures. It is from one centre to the next, or from an edge to the nearest edge of the next (the upright box of everything named is then added to the spacing); match_rotation: true or false. With true, rows run along the primary shape's own x axis and columns along its y axis, the box measured in those axes (the copies keep their angle either way); page: whole number, optional. The id of the page (default: the first page holding all the shapes). The shapes named stay, a copy of them all is made at every other place as shape.duplicate makes one, and the answer's ids are the copies, and selected names the copies alone | edit |
| `shape.autoalign` | Auto Align | Home > Arrange > Align |  | ids: array of whole numbers, optional, the shapes selected (default: every shape of the page that a connector joins to another shape). Each one that a connector joins to another shape is lined up with the shape its connector begins on. A shape before it in the chain stays, a shape after it that is not named goes along as it is, and the loose shapes named are left; page: whole number, optional, the id of the page. A shape beside its parent is moved up or down, and one over or under its parent left or right, when their boxes overlap across the link. It moves until the middles of the two shapes are in line, whatever the connector is glued to. A shape on a slant from its parent keeps its offset, and so does one more than four times the page's space from its parent when nothing is selected. The children of one parent that stand in a column or a row take the line of the one on a straight link. A shape that a lock or a locked layer holds stays, one that would come to lie on another keeps its offset, and with the page's AvoidPageBreaks on none is left across a page break. A call that moves nothing is no undo step, and one whose every shape is on a locked layer fails | edit |
| `shape.autoalign_space` | Auto Align & Space | Home > Arrange > Position |  | ids: array of whole numbers, optional, the shapes selected, as `shape.autoalign` and `shape.autospace` take them. A selection that no connector joins is left (default: every shape of the page that a connector joins to another shape); horizontal: number, optional, paper inches. The space between a shape and the one before it across the page (default: the page's AvenueSizeX); vertical: number, optional. The space between a shape and the one before it up and down (default: AvenueSizeY); page: whole number, optional, the id of the page. The shapes are lined up as `shape.autoalign` does it and each is put one space from the shape its connector comes from, along the connector, in one undo step. A shape on a slant is put one space along both axes. With nothing selected a gap of more than four spaces is kept, and with a selection each shape selected is put one space from its parent however long the link. The answer is that of `shape.autospace`, with no columns and no rows. A call that moves nothing is no undo step, and one whose every shape is on a locked layer fails | edit |
| `shape.behavior` | Show Shape Behavior | Developer > Shape Design |  | ids: array of whole numbers, the shapes to describe, up to 5000; page: whole number, optional, the id of the page (default: the first page holding all the shapes) | query |
| `shape.change` | Change Shape | Home > Editing |  | ids: array of whole numbers, the shapes to change, at most 512. Each changed shape takes another ID, the next free on the page, in the order ids lists them. What named it by its old ID (the connectors glued to it, the formulas of its page, containers, lists, callouts and comments) names the changed one, and a formula of another page becomes its value. It keeps its place in the drawing order, its pin, its turn and its size, except that a shape at its old master's size takes the size of the master it is changed to. It keeps its text, its own formatting and its shape data, and takes the master's outline and connection points. A one-dimensional shape is changed only to a one-dimensional master and a two-dimensional shape only to a two-dimensional one. A shape that cannot be changed is listed with its reason in `skipped` while the others are changed. A selection with nothing to change is refused; master: text, the id or the name of a master of a built-in stencil, or of the stencil named by `stencil`. For a stencil opened from a file it is the master's id, a whole number or its text, or its name (see stencil.list); stencil: text, optional. The id of a stencil in stencil.list, a closed bundled one too, as shape.drop takes it (the built-in stencils are searched when it is left out); page: whole number, optional. The id of the page (default: the first page holding all the shapes) | edit |
| `shape.convert_to_group` | Convert to Group | Home > Arrange |  | ids: array of whole numbers, the shapes to convert, one at least. Each SVG, EMF and WMF picture among them is replaced by one group of the shapes it draws, where the picture showed them. The group takes the picture's place, layers, Shape Data, user and hyperlink rows, tooltip, text and locks, and what reached the picture (glue, formulas, containers, callouts, comments) reaches it. An object is converted by the picture of such a kind it shows, and goes with it, and notes says so. With no such picture among them, each plain shape becomes a group with no members of its own in place, keeping its id, name, place, cells, geometry, text and style. A plain shape is no picture, no group, no connector and in no group, and a line drawn with a drawing tool among them stays one-dimensional. It is listed in converted with its own id as picture and group and 0 shapes. A shape made from a master is such a shape only with break_master, as converting it breaks its link to the master (it keeps what the master gave it). Any other shape that is no such picture, one locked against deletion and one in a group locked against changes to its parts are left as they are, and a picture on a locked layer is passed over. Each is listed in skipped, and with nothing converted the call is refused in the words of the first. An SVG with content that has no editable form, a file its reader does not read and a picture that draws nothing refuse the whole call, and nothing changes. What a metafile holds that shapes cannot show is counted in notes; break_master: true or false, optional (default false). True converts a shape made from a master and breaks its link to it; page: whole number, optional. The id of the page (default: the first page holding all the shapes). One undo step, Convert to Group. Answers {page, converted: [{picture, group, shapes}], skipped: [{id, says}], notes} | edit |
| `shape.delete` | Delete Shapes | Home > Shape | `Delete` | ids: array of whole numbers, the shapes to delete. A shape with LockDelete, and a member of a group with LockGroup, are not deleted and are listed in the answer's locked, with says, the words of why. A delete of only such shapes is refused in words and changes nothing (a group goes whole, its members with it. A container goes with its members that have no LockDelete, and the locked ones stay and are listed. A list with a locked item and a free one stays with the locked items and loses the free ones. A flowchart's list of lanes with no locked lane, a locked shape standing in one lane and another lane holding none, stays and loses its lanes, and the locked shape stays. Any other list that holds a locked shape stays whole. A cross-functional flowchart asked by its frame alone, or whole as Select All names it, loses everything but what is locked. A locked lane, phase or shape in a lane stays, and a locked lane keeps all it holds with the frame alone and its locked shapes with Select All. Lock Container on the frame changes nothing (the cases no rule reads stay as before). A BPMN pool asked by its frame alone goes whatever it holds: a locked lane stays with all it holds, every other lane goes, and a locked shape in a lane that goes stays alone. A pool with something locked in it stays whole only for Lock Container or a locked layer on its frame or its list of lanes, or LockDelete on that list. Any other container that holds a list with a locked shape goes with that list and its free items, and the locked items stay. That is when the list stands in the container itself and is one that would lose its free items, no locked item holds a shape and no list of the container is named. Else the container stays whole. A flowchart's list of lanes with no locked shape takes the flowchart's frame, its list of phases and its phases with it, unless a lock, a layer or something else the frame holds keeps the frame. A container that is no flowchart's or pool's frame, deleted alone round a list and each of its items with one locked item, answers selected, the item to select after); connectors: true or false, optional (default true). True takes along the connectors glued to the shapes (and to the shapes inside them), as Delete does in the window, and says them in connectors_deleted. A connector on a locked layer or on hidden layers only stays, and at most 4096 connectors are taken, more is refused. False leaves each connector with the end that was glued a plain point where it was; page: whole number, optional, the id of the page (default: the first page holding all the shapes) | edit |
| `shape.distribute` | Distribute Shapes | Home > Arrange |  | ids: array of whole numbers, three or more shapes. The first and the last along the way stay and the others move between them. When the move locks hold all that is left to move, it fails in the words that say why. A group counts as one shape, and a shape named with its group is left to it. A guide, and a connector or a line glued at both ends, are not counted and not moved; how: text, what is made even. Across the page it is space_across (the gaps between the shapes), left, center or right (the edges or the middles), and down it space_down, top, middle or bottom; guides: true or false, optional. With true a guide is made for each shape and the shape glued to it, so that moving the first or the last guide spaces the others again. The answer's guides are the guides in the order of the shapes, held the shapes glued to them and loose those that could not be. Those are a turned or flipped shape, a line, a member of a group or a shape a move lock kept off its guide, and they stay where they are; label: text, optional. The name of the one undo step (default Distribute Shapes, and the window's Distribute Horizontally and Distribute Vertically give Distribute Horizontal Spacing and Distribute Vertical Spacing); page: whole number, optional. The id of the page (default: the first page holding all the shapes) | edit |
| `shape.drop` | Drop Shape | Home > Shape |  | master: text, the id or the name of a master of a built-in stencil, or of the stencil named by `stencil`. For a stencil opened from a file it is the master's id, a whole number or its text, or its name (see stencil.list); stencil: text, optional. The id of a stencil in stencil.list: basic, flowchart, an opened file's such as file-1, or a bundled stencil's such as crops-flowers. A bundled one may be open or closed, and its file is then read and the stencil not opened. It may also be `document` for a master the drawing holds, hidden or not, none brought in (the built-in stencils are searched when it is left out); page: whole number. The id of the page, whose drawing scale is compared with the master's (its page sheet's PageScale over DrawingScale). Within a factor of 8 the shape keeps the master's size in drawing units and nothing is written. Beyond it the shape keeps the master's size on paper: its Width and Height are the master's times the ratio and its DropOnPageScale the ratio (a one-dimensional master has its length so scaled), and the result adds drop_on_page_scale. A ratio that cannot be used drops the master unscaled, and the result's notes say why; x: number. Where the shape's centre goes, in inches from the page's left edge; y: number, in inches from the page's bottom edge; snap: true or {zoom, scaling, view}, optional. Snap the dropped shape by the document's Snap & Glue settings (snap.settings). Its zoom is the screen points to an inch, default 96, and scaling the screen's device pixels to a point, default 1 (1.25 at 125% display scaling), which the grid's lines depend on. Its view [x0, y0, x1, y1] is the visible part of the page in inches, which a drop has no use for and the window sends with every snapping command. A shape pulled to a guide with glue to guides on is glued to it and follows it (the result's snap.held). A position of the orgchart stencil dropped with its centre inside another position becomes that position's report: a connector is made, the chart is laid out again in the same step, and the result adds reports_to and connector. A position master of the ten org chart families (not Compact's) is dropped as the master of the same kind in the page's chart family. That is orgchart.info's family: the page's choice made by orgchart.change_family, else the family its positions share, else outline. Where that family has none of that kind it is the family's Staff card, in the same step. The result adds family when the master dropped is not the one asked for. The Pool of the bpmn stencil makes a structure of swimlanes, a frame with its name in a strip on the left and one lane, centred on the point, and answers the frame's id with master null. Its Lane is put into the pool under the point, before or after the lane it is dropped on (the lane's id with master null), and anywhere else is the shape the Lane master draws. A master that stands for a group a rule builds (the Planting Key) places that group, answering master null and built with the group's word. A report master (Door schedule, Equipment list and the other report masters) places no shape of its own. It runs its report on the page as report.run does and places the table centred at the point as one undo step, answering the run with the table's id and master null. A run that matches nothing places nothing, records no undo step and answers matched 0 and message. A valve of the Valves and Fittings stencil dropped with its centre on a pipeline splits it in the same step. The valve turns to the line, the pipeline ends at the valve's inlet and a second pipeline of the same master runs from its outlet to where the first ended. The result adds split with cut and added, the two pipelines' ids. Any other two-dimensional shape dropped with its middle on a connector splits it in the same step when the page's PageShapeSplit, the shape's ShapeSplit and the connector's ShapeSplittable allow it. A ShapeSplit that nothing holds allows it, and so does the ShapeSplittable of a connector. The connector ends at the shape, a copy of it without its text runs from the shape to where it ended, glued there as it was, and the shape stays where it fell. The result adds split with cut and added, the two connectors' ids; into_group: whole number, optional, the id of the group the shape was let go over (the window sends it). The shape becomes its member as Add to Group adds it when the group's IsDropTarget and the shape's IsDropSource both read 1. A shape that cannot join only lands, with the words of why in notes, the answer adding group and joined | edit |
| `shape.flip` | Flip Shapes | Home > Arrange |  | ids: array of whole numbers, the shapes to flip; axis: text, horizontal (left to right) or vertical (top to bottom): the picture is mirrored, several shapes as one about the middle of their joint box. A shape with LockRotate, or a line with LockWidth, LockBegin or LockEnd, is not flipped (its box still counts in the joint box) and is listed in the answer's locked, with says, the words of why. A flip of only such shapes is refused in words; page: whole number, optional, the id of the page (default: the first page holding all the shapes) | edit |
| `shape.group` | Group Shapes | Home > Arrange | `Cmd+Shift+G` | ids: array of whole numbers, the shapes to group, one at least, all in the page's drawing or all members of one group (not of a group with LockGroup, which is refused in words). A container or a list takes what it holds along, at every depth, and a member of a locked container that stays on the page is refused in words. The group is an added shape whose frame is the box that holds them, in the place of the topmost. An instance among them is given a local copy of its master's geometry and holds its width, height and pin as formulas of the group, as a file's nested instance does. One shape alone makes a group that holds it, and is refused in words when it is a group or a guide (a shape named with the group it is in counts once). One member of a group named alone is taken out of its group as shape.remove_from_group takes it, with the same refusals. A group that holds it alone is then made one level up, in front of everything there (a group left with no member goes with it), in one undo step named Group; page: whole number, optional. The id of the page (default: the first page holding all the shapes) | edit |
| `shape.members` | List Group Members |  |  | id: whole number, the group shape; page: whole number, optional, the id of the page (default: the first page with the shape). The answer is {page, id, members, count, unread?}: members is the shapes directly inside the group in its order (back to front), each {id, group}. In each, group says the member is itself a group, whose members another call with its id lists. At most 50,000 members are read, the number of top-level shapes select.by_type reads, and unread says how many were left. A shape that is not a group is refused in words, and nothing is changed | query |
| `shape.move` | Move Shapes | Home > Shape |  | ids: array of whole numbers, the shapes to move. A move that the move locks hold to nothing fails in the words that say why; dx: number, inches to the right; dy: number, inches up; page: whole number, optional. The id of the page (default: the first page holding all the shapes); keys: true or false, optional, true for a press of an arrow key (the window sends it). It names the undo step Move Objects and not Move Object (several shapes keep Move shapes), unless a classifier's list changes; snap: true or {zoom, scaling, view, lock, nudge}, optional. Snap the box of the shapes by the document's Snap & Glue settings (at most 512 shapes, see shape.drop). One shape turned by other than whole quarter turns also lines up its own sides with the like sides of shapes turned alike and with slanted guides parallel to them. With lock, "x" or "y" keeps the move to that page axis, so the other axis moves not at all and the free axis snaps. With nudge, {tick} makes the move one press of an arrow key, dx and dy giving the direction (one of them is 0 and the other's sign is the way). The shapes then go to the next place they can snap to that way however far, or by tick inches (the ruler's tick at the zoom when it is left out) when nothing is ahead. Its view [x0, y0, x1, y1] is the visible part of the page in inches, which a move has no use for. One two-dimensional shape moved with its middle onto a connector splits it in the same step, as shape.drop does. The result adds split with cut and added, while a move of several shapes splits nothing; into_group: whole number, optional, the id of the group the shapes were let go over (the window sends it). The shapes with IsDropSource 1 become its members in their drawing order, as Add to Group adds them, when the group's IsDropTarget reads 1, in the same undo step as the move. The others only move, with the words of why in notes, the answer adding group and joined. A move with no into_group joins nothing | edit |
| `shape.move_by` | Move Shapes | Home > Arrange |  | ids: array of whole numbers, the shapes to move; dx: number, optional, inches to the right (give dx and dy, or distance and angle); dy: number, optional, inches up, see dx; distance: number, optional. Inches along angle (a negative one goes the other way), see dx; angle: number, optional, degrees counterclockwise from the right, see dx; duplicate: true or false, optional (default false). True moves a copy of the shapes as shape.duplicate makes it and leaves the originals; page: whole number, optional. The id of the page (default: the first page holding all the shapes). Without duplicate it moves as shape.move does, with its locks, glued connectors and containers, and a move of nothing is no undo step | edit |
| `shape.order` | Change Drawing Order | Home > Arrange |  | ids: array of whole numbers, the shapes to move in the drawing order; to: text. It is front or back (the end of the shape's band, as Bring to Front and Send to Back), or forward or backward (one place). To the front or forward, a container, a list or a UML class takes what it holds along; page: whole number, optional. The id of the page (default: the first page holding all the shapes) | edit |
| `shape.pin` | Set Pin Position | Home > Arrange |  | ids: array of whole numbers, the shapes whose pin moves; at: text or object, where the pin goes in the shape's own frame, before its turn and flips. It is one of top-left, top-center, top-right, middle-left, center, middle-right, bottom-left, bottom-center or bottom-right (held as a formula of the size, so the pin keeps its place on the box when the shape is resized). Or it is {x, y} in inches from the corner at (0, 0) of the shape's own frame (held as a value). The shape stays where it is on the page while its pin position follows; page: whole number, optional, the id of the page (default: the first page holding all the shapes) | edit |
| `shape.place` | Set Position | Home > Arrange |  | ids: array of whole numbers, the shapes whose pin goes to the place (a member of a group is placed on the page, not in its group's frame), up to 5000 of them; x: number, optional. Inches from the page's left edge to the pin; y: number, optional, inches from the page's bottom edge to the pin (give x, y or both, and an axis left out does not move); page: whole number, optional. The id of the page (default: the first page holding all the shapes); snap: true or {zoom, scaling, view}, optional. Snap the box of the shapes where they land by the document's Snap & Glue settings (at most 512 shapes, see shape.drop), and the pull is added to the place of every shape. A place that the move locks hold to nothing fails in the words that say why | edit |
| `shape.placement` | Show Size and Position | Home > Arrange |  | ids: array of whole numbers, the shapes to describe; page: whole number, optional, the id of the page (default: the first page holding all the shapes) | query |
| `shape.protect` | Protection | Developer > Shape Design |  | ids: array of whole numbers, the shapes to set, up to 5000; locks: object, each key a lock and each value true (locked) or false (free), at least one. The keys are width, height, aspect, move_x, move_y, rotate, begin, end, text_edit, format, select, delete, from_group_format, replace, theme_colors, theme_effects, theme_fonts, theme_connectors, theme_index (the Protection dialog's boxes), calc_wh, crop, cust_prop, group, variation and vtx_edit. A key may also be the name of the lock's cell (LockWidth). A lock a shape reads already is not written, and a guarded one is kept and named in the answer; page: whole number, optional, the id of the page (default: the first page holding all the shapes) | edit |
| `shape.protection` | Show Protection | Developer > Shape Design |  | ids: array of whole numbers, the shapes to describe, up to 5000; page: whole number, optional, the id of the page (default: the first page holding all the shapes) | query |
| `shape.remove_from_group` | Remove from Group | Home > Arrange |  | ids: array of whole numbers, the members to take out of their groups: each goes one level up, just above the group it left, and draws where it did, and the group's frame is fitted to the members left. A container or a list takes what it holds along, at every depth. A group that loses every member it has is deleted in the same undo step, as shape.ungroup takes it away. Its own text, geometry and cells go, and a connector glued to it keeps a plain point where its end was. Its members stand in its place in their order, and the answer's deleted lists it. A member of a group with LockGroup, or of a group inside one, is not taken out and is listed in the answer's locked, with says, the words of why. A call of only such members is refused in words. It refuses in words a shape in no group, a shape that stands for a shape of a master and a member of a container of a design. It also refuses a connector or a line out of a flipped group, and a group holding a shape on a locked layer; page: whole number, optional. The id of the page (default: the first page holding all the shapes) | edit |
| `shape.rename` | Shape Name | Developer > Shape Design |  | id: whole number, the shape to rename; page: whole number, optional, the id of the page (default: the first page that holds the shape); name: text, the name it takes, trimmed, 1 to 255 characters with no control character. No other shape of the same level (the page's top level or one group's members) holds it in any case, and it reads Sheet.&lt;number> only with the shape's own id. Name and NameU are written and marked as given by a person, and ID and text stay. A formula or link that read the shape by its old name reads it by Sheet.&lt;ID>, so no value changes. One undo step named Special Properties | edit |
| `shape.resize` | Resize Shape | Home > Shape |  | id: whole number, the shape (give id or ids, not both); ids: array of whole numbers, instead of id: several shapes resized as one. Then x, y, width and height are the box on the page that the joint box of the shapes (the box that holds their boxes, a connector counting by its two ends) is made, x and y its lower-left corner. Every shape is carried by the stretch that takes the old box to the one asked for: its place by the stretch, its width and height by the lengths the stretch gives its own axes, and its turn kept. A connector's free ends go by the stretch, and a group is one shape whose members follow it. A shape with LockHeight set keeps its height and is sized along its width, and one with LockWidth the reverse. A shape with both locks or with one of them and LockAspect is left alone and listed in the result's locked, with says, the words of why, and so is a connector with either lock. The resize is refused when every shape is left alone or nothing at all changes for it, and a shape with LockAspect alone is stretched by the same factor on both axes. With id the locks are read too. A shape with LockWidth or LockHeight keeps that length and takes the other. One with LockAspect alone is sized by one factor (the factor of the axis that changes, else the mean of the two), the side or corner pulled moving. Both size locks or either with LockAspect refuse a size that differs, and a lock that leaves nothing to change refuses it. The answer lists under locked the shape a lock held, with says, the words of why; x: number, with id. It is inches from the page's left edge to the corner of the box that is at (0, 0) of the shape's own frame. That is the box's lower-left corner for a shape that is not turned or flipped, but its lower-right corner for one flipped left to right (FlipX) and its upper-left corner for one flipped top to bottom (FlipY). It is a corner that turns with the shape (after a quarter turn counterclockwise it is the lower-right corner on the page); y: number, with id. Inches from the page's bottom edge to that same corner; width: number, more than 0. The box's size along the shape's own x axis (with ids, the width of the joint box asked for); height: number, more than 0, along its own y axis (with ids, its height); page: whole number, optional. The id of the page (default: the first page with the shape); snap: true or {zoom, scaling, view, keep}, optional. Snap the edges the resize moves by the document's Snap & Glue settings (with ids, the edges of the joint box, which is square to the page, at most 512 shapes). Its view [x0, y0, x1, y1] is the visible part of the page in inches, and a width or height stops at that of a shape in it (all shapes when it is left out). With keep, "proportions" keeps the shape's own proportions: from a corner the opposite corner stays, and from a side the opposite side stays and the other axis grows about its middle. A shape that is turned or flipped is snapped along its own axes, its sides meeting the like sides of shapes turned alike and its corners and side middles meeting lines of the page. One whose corners on the page are no rectangle is not snapped. A shape too thin or too flat for its proportions to fit the page is refused with keep | edit |
| `shape.restore_default_size` | Set to Default Size |  |  | id: whole number, the shape; page: whole number, optional, the id of the page (default: the first page with the shape). Sets Width and Height back to the User.DefaultWidth and User.DefaultHeight of the shape (a constant times its DropOnPageScale), the pin kept, for a shape whose built-in master declares this effect, whether or not its menu shows the row. It is refused in words, with nothing changed, where the row is disabled, read only or holds a formula of its own. So is a call on a locked layer, against a size lock or GUARD, and for a default size that is missing or not more than 0. Answers {page, id, effect, changed} (notes: in words, the containers on locked layers that were not fitted). A shape at its default size is no undo step. Opens nothing | edit |
| `shape.rotate` | Rotate Shapes | Home > Arrange |  | ids: array of whole numbers, the shapes to turn; angle: number, optional, degrees counterclockwise, the angle each shape is turned to about its own pin (give angle or by, not both); by: number, optional, degrees counterclockwise added to the angle. One shape turns about its pin, and several turn as one about the middle of their joint box; about: {x, y}, optional, with by. It is the point of the page in inches that each shape's pin turns about, instead of the pin or the middle of the joint box. A set (a selection, or a group's box) then turns about the point the caller names. A shape with LockRotate set, or a line with LockWidth, LockBegin or LockEnd, is left alone and listed in the result's locked, and the turn is refused when every shape named is locked; snap: {zoom, radius, view}, optional, with angle and one shape. The angle is the pointer's, and radius is how far the pointer is from the pin in inches (it is needed). The angle comes to the angle of another shape within a pull of 6 points at the pointer. Else it comes to the step of the rotation handle for radius times zoom points (15, 5, 1 and 0.1 degrees, finer the farther out). The result's snap.angle is where it came to, and view [x0, y0, x1, y1] is the visible part of the page in inches, which a turn has no use for; page: whole number, optional. The id of the page (default: the first page holding all the shapes) | edit |
| `shape.run_action` | Run Shape Action |  |  | id: whole number, the shape; row: text, the name of a row shape.actions lists, in any letter case; page: whole number, optional, the id of the page (default: the first page with the shape). Chooses the item. A behaviour the shape's built-in master declares for the row runs while the row holds no formula or the master's own. It writes cells of this shape alone, all or nothing and one undo step, and answers changed (false for a choice already made, which is no step). Or it writes nothing and answers opens with the dialog's word (ask_shape_data with rows, line_ends, or a stencil's own), which a window opens and a program does not. Otherwise a formula that calls SETF runs (effect set_cells). It is worked out once on the shape, and the cells its SETF calls name are then written in the order the calls were reached, whatever GUARD or a Protection lock says. What reads them is worked out, all in one undo step named Shape Action. A cell that is not there and a shape on a locked layer are left as they are and counted in notes, and the item is refused when nothing it asks for can be done. At most 64 writes are made, the others counted in setf_dropped. A formula that is the one call DOCMD(n) of an application command DiaCraft has a command for runs too (1045 to 1048 the order of the shapes, 1057 and 1058 the flips, 1312 the Shape Data window). Beside SETF calls it runs after their writes in the same step. A flip or a change of order is one undo step, as that command is, and the Shape Data item writes nothing and answers opens shape_data, which a window opens and a program does not. No code of a file is run: an item that calls an add-on or a macro anywhere in its formula is refused. Answers {page, id, row, effect} (with opens, changed, notes in words, or the command's own answer under result). An item that cannot be chosen, and one that opens a submenu, is refused in words and changes nothing | edit |
| `shape.screen_tip` | Read ScreenTip | Insert > Text |  | id: whole number, the shape; page: whole number, optional, the id of the page (default: the first page with the shape). Answers the effective Comment text, cut to at most 4096 bytes with truncated true when cut | query |
| `shape.set_behavior` | Behavior | Developer > Shape Design |  | ids: array of whole numbers, the two-dimensional shapes to set, up to 5000 (a connector, a line or a guide is refused); placement: text, optional. It is auto (let the application decide: placeable once a connector is glued to the shape), route_around (always placeable) or none (neither: a route does not go round it); route_through_x: true or false, optional. A level leg of a route may go through the shape; route_through_y: true or false, optional, an upright leg of a route may go through the shape; do_not_move: true or false, optional. A layout leaves the shape where it is; allow_on_top: true or false, optional, a layout may put placeable shapes on top of the shape; plow: text, optional, as_page, never or always. It says whether dropping the shape moves other shapes away; show_handles: true or false, optional, NoObjHandles. The sizing, turning and end handles of the selected shape are shown (any shape but a guide); show_control_handles: true or false, optional, NoCtlHandles: the control handles are shown (any shape but a guide); show_box: true or false, optional, NoAlignBox. The thin line round the selected shape is drawn (any shape but a guide); in_group: text, optional, ResizeMode, for a two-dimensional shape. It is group (use the group's setting), reposition (reposition only) or scale (scale with the group); can_be_split: true or false, optional, ShapeSplittable. Shapes dropped on the connector may cut it, for a connector or a line; splits: true or false, optional, ShapeSplit. The shape may cut a connector it is dropped on, for a two-dimensional shape; non_printing: true or false, optional, NonPrinting: the shape is left out of a printout (any shape but a guide); joins_groups: true or false, optional, IsDropSource. The shape becomes a member of a group that accepts drops when it is dropped on it (any shape but a guide); select: text, optional, SelectMode, for a group. It is group_only, group_first or members_first: what a click on a group picks; own_content: text, optional, DisplayMode, for a group. It is hide, behind or front: where the group's own drawing stands among its members; edit_group_text: true or false, optional, IsTextEditTarget. Typing on the group goes to its own text and not to a member, for a group; snap_to_members: true or false, optional, IsSnapTarget. The members of the group are snap and glue targets, for a group; takes_drops: true or false, optional, IsDropTarget: the group accepts shapes dropped on it, for a group. A box that does not fit a shape named is refused in words and nothing changes; page: whole number, optional, the id of the page (default: the first page holding all the shapes) | edit |
| `shape.set_end` | Set Line End | Home > Arrange |  | id: whole number, the line or connector; end: text, begin or end; x: number, optional. Inches from the page's left edge to the place the end goes; y: number, optional, inches from the page's bottom edge (give x, y or both: a coordinate left out keeps its place). An end whose LockBegin or LockEnd is set, and either end of a line whose LockWidth is set, is not moved: refused in words; page: whole number, optional, the id of the page (default: the first page with the shape) | edit |
| `shape.set_length` | Set Line Length | Home > Arrange |  | id: whole number, the line or connector; length: number, more than 0, inches between its ends, which keep their direction. The end that is not glued moves, and is not moved when its LockBegin or LockEnd, or the line's LockWidth, is set (refused in words); page: whole number, optional. The id of the page (default: the first page with the shape) | edit |
| `shape.set_screen_tip` | Set ScreenTip | Insert > Text |  | id: whole number, the shape; text: text, at most 4096 bytes, an empty text clears the tip; page: whole number, optional, the id of the page (default: the first page with the shape). Changes only the Comment cell as one undo step | edit |
| `shape.set_text` | Set Shape Text | Home > Shape |  | id: whole number, the shape; text: text, the text the shape takes (empty takes the text away); start: whole number, optional, and with end. It replaces only the characters from start up to end of the shape's text, counted in characters from 0 and not counting its fields, and keeps its runs and fields. The text is then what goes in their place, and a start equal to end inserts it. The shape's text is the text it shows, its master's when it holds none of its own, which the shape then holds as its own with the change made; end: whole number, optional, see start; page: whole number, optional. The id of the page (default: the first page with the shape) | edit |
| `shape.size` | Set Size | Home > Arrange |  | ids: array of whole numbers, the shapes that are given the size, each keeping its pin; width: number, optional, more than 0. Inches along each shape's own x axis; height: number, optional, more than 0, inches along each shape's own y axis (give width, height or both). A shape with LockWidth or LockHeight keeps that length, and one with LockAspect alone takes the factor of the length given on both axes. A shape the locks leave nothing to change is passed over, and the answer lists under locked the shapes a lock held, with says, the words of why. A call that sizes nothing for the locks fails in those words; page: whole number, optional, the id of the page (default: the first page holding all the shapes) | edit |
| `shape.ungroup` | Ungroup Shapes | Home > Arrange | `Cmd+Shift+U` | ids: array of whole numbers, the shapes to ungroup. Each one that holds members is taken apart, one level, and its members take its place and draw where they did. A shape with no members is left alone, and an ungroup that finds only such shapes, one of them a group with no members, is refused in words. A shape whose only members are its data graphic's is left as it is, with nothing taken apart, and makes one undo step named Ungroup. One that holds members of its own besides the graphic's is taken apart with them. The members of its graphic stay shapes of the page, each an instance of its style's master that shows what it showed and is on the Data Graphic layer. The shape's Shape Data and its graphic go with it, and the step is named Ungroup. A group with LockGroup, and a group inside one, is not taken apart and is listed in the answer's locked, with says, the words of why. An ungroup of only such groups is refused in words; page: whole number, optional, the id of the page (default: the first page holding all the shapes) | edit |
| `stencil.list` | List Stencils |  |  | page: whole number, optional, the id of a page of the open drawing (default: its first page that is not a background, and US with no drawing). A master with a US and a metric size (its units and variants) is listed in the size of the units that page's drawing scale shows; document: true or false, optional. With true the Document Stencil is listed too, first: the drawing's own masters that are not hidden, in the drawing's order (its id is `document`, and with no drawing it is not listed) | query |
| `style.rename` | Rename Style | Developer > Show/Hide |  | id: whole number, the id of the style sheet to rename; name: text, the name it takes, trimmed, 1 to 255 characters with no control character, which no other style holds in any case. A built-in style (No Style, Text Only, None, Normal, Guide, Theme, Connector) keeps its name. Name is written and NameU too where the two were equal and no formula reads the style by NameU. Shapes hold a style by its ID, so none changes. One undo step named Rename Style | edit |
<!-- end generated -->

## Results

| Id | Answer and effect |
|---|---|
| `document.properties` | `{title, subject, author, manager, company, category, keywords, comments, custom, custom_total, readonly}`: the summary fields, and the first 256 custom properties a person gave the drawing, as `{index, name, type, value, editable}`. `custom_total` counts all of those, and `readonly` names a field too long to edit ([Drawing properties](#drawing-properties)) |
| `document.set_properties` | What `document.properties` answers, after the summary text and the custom operations given. Each accepted edit is one undo step, and a property the command cannot safely edit stays unchanged |
| `select.by_region` | What `select.by_type` answers, with `partial`, `work` (the tests made), `steps` (the pieces a curve was cut into) and `coarse?`. A shape with `LockSelect` is left out while the drawing protects shapes, and counted in `protected` |
| `select.by_type` | `{page, ids, count, looked_at, unread?, locked?, protected?, read?, overlong?}`: the page's top-level shapes of the types, roles and layers given, in its order, back to front. `protected` counts the shapes a `LockSelect` left out while the drawing protects shapes |
| `select.choices` | `{page, types, roles, layers, looked_at, read, lookups, unread?, overlong?}`: each type and role as `{word, label, count}`, and each layer of the page as `{ix, name, locked, count}` |
| `shape.actions` | `{page, id, items}`: the shape's shortcut menu, each item as `{row, label, menu, access_key, access_at, enabled, checked, begins_group, at_bottom, effect, why, children}`, with the items of its submenu in `children` |
| `shape.add_to_group` | `{page, group, added, ids}`: the shapes, in the same list as the group, become its front members in their drawing order, and draw where they did. One undo step, **Add to Group** |
| `shape.align` | `{page, moved, locked?, says?}`: the shapes move to the first one named. A move lock holds a shape, and an align whose only shapes left to move are locked fails |
| `shape.array` | `{page, ids, created, selected, notes?}`: Array Shapes, one undo step. `ids` are the copies, and `selected` names the copies alone. Rows and columns both 1, a spacing of 0 between centres, a place past what a page may hold, more shapes than one paste may make, and a locked layer fail in words |
| `shape.autoalign` | `{page, shapes, moved, locked, inside_groups}`: lines up the shapes. One undo step, **Auto Align** |
| `shape.autoalign_space` | What `shape.autospace` answers, with no columns and no rows: lines up the shapes, and puts each one space from the shape before it. One undo step, **Auto Align & Space** |
| `shape.behavior` | `{page, shapes}`: the Behavior dialog's Placement and Behavior tabs for each shape named, once, in the order named. The Behavior tab's boxes and `fits` are. `obstacle` and `why_not` say whether a route goes round the shape |
| `shape.change` | `{page, master, name, changed, renumbered, unchanged, skipped, glue}`: the shapes are replaced by the master, each taking an `ID` of its own that what named the old one follows. They keep their place, pin, size, text, own format, data and glue. One undo step, none when nothing changed |
| `shape.convert_to_group` | `{page, converted, skipped, notes}`: each SVG, EMF and WMF picture named, and each object by such a picture, becomes a group of its shapes. With no such picture, each plain shape becomes a group with no members, in place. One undo step, **Convert to Group** |
| `shape.delete` | `{page, deleted, connectors_deleted, locked?, says?, selected?}`: the shapes go with the connectors glued to them, or leave those with a free end with `connectors: false`. The locks keep shapes as say, and a delete they leave nothing to remove fails |
| `shape.distribute` | `{page, moved, locked?, says?}`, and with `guides` also `guides`, `held` and `loose`. A move lock holds a shape. Fewer than three shapes that count fail in words, and shapes already in place are no undo step |
| `shape.drop` | `{id, master, name, page, width, height}`, and more for a stencil file, an org chart position, a drop scale, or a master a rule builds ([What a drop takes and answers](#what-a-drop-takes-and-answers)). The master is copied into the drawing when it is not there. With `into_group` the shape joins the group it was let go over |
| `shape.flip` | `{page, flipped, locked?, says?}`. A shape with `LockRotate`, or a line a lock holds, is left alone and listed, and a flip of only such shapes is refused |
| `shape.group` | `{page, id, members}`: a group whose frame is the box that holds the shapes, which keep drawing where they did. One shape alone makes a group that holds it. Instances get a copy of their master's geometry and formulas of the group. `LockGroup` refuses members |
| `shape.members` | `{page, id, members, count, unread?}`: the shapes directly inside the group, back to front, each `{id, group}` ([The shapes inside a group](#the-shapes-inside-a-group)) |
| `shape.move` | `{page, moved, locked?, says?}`: how many of the shapes named moved (MOVE-1D). A move that moves nothing counts none, and is no undo step. `keys` names the step Move Objects. A lock holds a shape on its axis, and a move the locks hold to nothing fails. `into_group` joins a group |
| `shape.move_by` | What `shape.move` answers, or with `duplicate` what `shape.duplicate` answers: Moving Selection, one undo step |
| `shape.order` | `{page, moved}`: how many shapes changed place, what a container took along among them |
| `shape.pin` | `{page, pinned}`: how many shapes changed. The shape stays where it is, and its `PinX` and `PinY` follow |
| `shape.place` | `{page, moved, unplaced, locked?, says?}`: each shape gets its pin at the place, as `shape.move` would move it there. A line moves only its ends that are not glued. A lock holds a shape on its axis, and a place the locks hold to nothing fails |
| `shape.placement` | `{page, units_per_inch, shapes}`: each shape's `{id, name, one_d, group, x, y, width, height, angle, pin, pin_at, flip_x, flip_y, begin?, end?, length?}`, what the Size & Position window shows |
| `shape.protect` | `{page, changed, guarded}`: how many shapes had a lock written, and the locks kept because their formulas are guarded. One undo step, `Protection`, and none when nothing is written |
| `shape.protection` | `{page, shapes}`: the 25 locks of the `Protection` section of each shape named, once, in the order named, each `true` when its value works out to anything but 0 |
| `shape.remove_from_group` | `{page, removed, ids, deleted?, locked?, says?}`: each member goes one level up, just above the group it left, and draws where it did. `deleted` lists the groups that lost their last members and went. One undo step, **Remove from Group** |
| `shape.rename` | `{id, page, name, was}`: the shape's `Name` and `NameU`, given by a person. Its `ID` and text stay, and a formula or link that read it by name reads it by `Sheet.<ID>`. One undo step, **Special Properties** ([Names](#names-and-the-drawing-explorer)) |
| `shape.resize` | `{page, id, locked?, says?}`, or with `ids` `{page, resized, locked?, says?, snap?}`. The size locks keep an axis or the proportions, or refuse the size, and a resize they refuse whole fails. A group is sized as a shape, and its members follow |
| `shape.restore_default_size` | `{page, id, effect: "restore_default_size", changed, notes?}`: the width and height back to the default size of the shape's stencil, about the pin. One undo step, none at the default size, and it opens nothing |
| `shape.rotate` | `{page, rotated, locked?}`: how many were turned (ROTATE-1D-1), and the shapes a lock left alone. An angle a shape has already, and a connector with both ends glued, are not counted. When none is, the command is no undo step |
| `shape.run_action` | `{page, id, row, effect}`, with `opens: "shape_data"` for the Shape Data item, or `result`, the answer of the command that ran. An item that sets cells answers `set_cells` with `changed` and `notes`. A master's own effect answers `changed`, or `opens`. An item that cannot be chosen is refused |
| `shape.screen_tip` | `{page, id, text, truncated}`: the effective `Comment` text, read through the master and the styles, at most 4,096 bytes, and cut at a character boundary ([ScreenTips](#screentips)) |
| `shape.set_behavior` | `{page, changed}`: how many shapes were written. Each box is a cell written locally, and only where the shape reads something else. One undo step, `Shape behavior`, and none when nothing is written. It routes nothing |
| `shape.set_end` | `{page, id, changed}`: an end of a line or connector put at a place. An end that is glued is refused, and so is an end its `LockBegin`, `LockEnd` or the line's `LockWidth` holds |
| `shape.set_length` | `{page, id, changed}`: the end that is not glued moves along the line. It is refused when its `LockBegin` or `LockEnd`, or the line's `LockWidth`, is set |
| `shape.set_screen_tip` | `{page, id, changed}`: writes or clears the `Comment` cell, as one undo step, when the text differs from what the shape shows. An empty text keeps an empty value of the shape's own over a tip of its master ([ScreenTips](#screentips)) |
| `shape.set_text` | `{page, id}`: the shape's text. An empty text takes it away, so a shape that shows its master's text then shows none. With `start` and `end` only those characters are replaced, counted in the text the shape shows, its master's when it holds none |
| `shape.size` | `{page, sized, locked?, says?}`: how many changed. Each shape keeps its pin, and a group is sized as one shape. The size locks keep an axis or the proportions, and a call that sizes nothing for the locks fails |
| `shape.ungroup` | `{page, ungrouped, ids}`: each shape named that holds members is taken apart, one level, and `ids` are the members. A group with no members is refused. A data graphic's members follow [the graphic rules](data.md). `LockGroup` passes a group over |
| `stencil.list` | `{stencils, available}`: the stencils open, with their masters, sizes and categories, and the shipped built-in stencils that are not open ([What the list holds](#what-the-list-holds)) |
| `style.rename` | `{id, name, was}`: the style sheet's name. A built-in style keeps its name, and a style takes no name another holds. One undo step, **Rename Style** ([Names](#names-and-the-drawing-explorer)) |

## Selecting by type and by region

Selection stays in the window. Three queries answer **which shapes a selection would hold**: they change nothing, are no undo step
and are not journaled, and the window selects what they answer. The reference application was never taken apart, so what its
pages leave open is DiaCraft's own.

### What a shape is

A shape's *type* is what the file says: `Type` Shape, Group (a shape with members is one) or Guide.

* For `Foreign`, the type is the `ForeignType` of its `ForeignData`: Bitmap, Metafile or EnhMetaFile, Object is OLE, and Ink.
  With none, the picture's content type decides: EMF and WMF are metafiles, the rest bitmaps.
* **A connector or a container is a Shape too**: a role is a different question.
* The roles are **Connector** and **Container**. A connector is a one-dimensional shape: its four end cells are there, as the
  pointer's own reading of a connector has it. A container is `User.msvStructureType` Container or List, as a list is a container.
* **The entries of one list are alternatives, and the three lists are put together by and.** An empty list asks nothing.
* A layer is named by its `Name` (then its `NameUniv`) or by its `IX`, and one the page does not have is refused in words.
* A shape deleted from its master is not there.

A shape on any locked layer is **never taken**, by type or by region. Lock "stops shapes on the layer from being
selected".

* The answer's `locked` counts the shapes the query would have taken but for it. The counts of `select.choices` are of what the
  page holds, locked shapes included.
* **A shape only on hidden layers is not taken either**, as a hidden shape cannot be selected. It is not counted in `locked`. This
  is the same rule as the window's pointer.
* The layer table, the names and the caps of a list of layers are the layers' own.

### A region

The region is a polygon, **the last point joining the first**. Repeated points, and a closing point equal to the
first, are dropped. Fewer than three different points are refused.

* By default a shape is taken only when it lies **wholly** inside the region, on its edge allowed. With `partial`, a shape the
  polygon **touches, crosses or lies inside** is taken too.
* A shape's place is **its box** carried through its turn (the four corners), **together with the paths it draws**. A section with
  `NoShow` 1 is not drawn.
* **A one-dimensional shape is its path alone**, or the straight line between its ends when it draws none. The box of one is that
  line, and a bend of its route is outside it.
* A net is a polygon of four points that is a rectangle, and is tried by one box test.
* The result is in the page's order, so a net lists the shapes in that order, and the primary is the backmost.
* A shape is first tried by its box, a connector aside. A box the polygon's own box does not touch is out of reach, and a path that
  sticks out of its shape's box is not looked at for it.
* For **wholly**, the box and the paths must all be inside. So a lasso that cuts a diamond's box corner off does not take the
  diamond: the frame drawn round a selected shape is its box.
* The page's scale is applied: the polygon is in paper inches.

### What a selection costs

counted.

* A selection by type reads at most 50,000 top-level shapes, and one by region 10,000. The answer's `unread` says how many were
  left.
* A polygon has at most 2,048 points, checked before any is read.
* The paths come from the snap's reader of outlines, under **one page budget**. A shape whose paths it cannot pay for is taken by
  its box, and counted in `coarse`.
* **A curve is paid for before it is cut.** The pieces it needs are bounded from its control points (Wang's bound), and charged to
  the shape's 4,096 pieces. So a curve with control points a million inches away is refused as a curve, and its shape taken by
  its box. `steps` counts the pieces made.
* **Every test of a point or a segment against the polygon's edges is counted** (`work`), and charged before it is made. More than
  40,000,000 is refused in words ("draw a simpler loop or a smaller one").
* **A layer list is read where it lies**. A shape's own `LayerMember` of more than 16 KiB is read as empty, and
  counted in `overlong`. A list that an instance would take from its master is not read, so a master's long list costs nothing.
* At most 1,024 pieces of a shorter list are read, every piece counted. The bytes read (`read`) are charged against 8 MiB for the
  whole selection, and past it the query is refused in words.
* `select.choices` finds a layer by one table built once (`lookups`). A page with more than 4,096 layers is refused in words.

**Saved and reopened.** The queries change no file. What they read is the model: types, `Foreign` data, `User` rows, `Layer` rows
and `LayerMember`, which every format keeps.

### Selecting in the window

| Control | Sends |
|---|---|
| Home, Editing, Select, Area Select | The window's `tool.area_select`: the next drag draws a net, **even from a press on a shape**. One drag uses the mode up and the Pointer Tool is back. A click that is no drag leaves it on, and Esc puts it down |
| Home, Editing, Select, Lasso Select, and Draw, Tools, Lasso Select | The window's `tool.lasso_select`: the next drag draws a loop. The pointer's places are at least 3 screen points apart, at most 2,048, simplified to 1.5 screen points on the release. One drag uses it up, as for Area Select |
| A net from bare page with the Pointer Tool, Area Select's net, a loop, released | One `select.by_region` (a net as a `polygon` of four points) with the option below. The shapes it answers are selected after those Shift or Ctrl kept. **Nothing is sent that changes the drawing.** A refusal is a notice, and leaves what was kept |
| Home, Editing, Select, Select by Type | The window's `window.selectByType`: the dialog with the seven types, the two roles and the page's layers (`select.choices`). OK is quiet until something is ticked, then sends one `edit.selectByType` with what is ticked. Cancel and Esc select nothing, and Enter is OK while nothing in the dialog has the keyboard |
| `edit.selectByType {types?, roles?, layers?}` | Runs `select.by_type` for the page on view and selects the answer, with no dialog |
| `edit.selectRegion {polygon? or rect?, partial?, add?}` | Runs `select.by_region` for the page on view, as a net or a loop does, `add` keeping what is selected |
| File, Options, Advanced, "Select shapes partially within area" (`window.selectPartially {on?}`) | The program-wide option: **off at first, as the reference application's page states**, the window's own and not saved. On, a net, Area Select and Lasso Select also select the shapes they touch. OK of the Options dialog sends one `window.selectPartially` when the box was changed |

* **The look.** The net of Area Select is the Pointer Tool's net: the veil, and the crosshair from the press.
* **The loop's trail** is a thin dotted line in the net's outline grey, not closed, with no veil and no box. Nothing is marked on
  the shapes before the release. The dots are still, and no repaint is asked for their sake.
* Every selection outline is solid, but the trail is the pointer's path, not an outline of the selection, so it is dotted and
  still. The mode shows the crosshair from the moment it is chosen.
* **State.** `window_state.selectPartially` is the option. `selectByType` is `null` or what is ticked (`types`, `roles`, `layers`),
  and `tool` is `area_select` or `lasso_select` while a mode is on.
* The dialog's elements are `select_type.type.<word>`, `select_type.role.<word>`, `select_type.layer.<ix>`, `select_type.ok` and
  `select_type.cancel`. The Options box is `options.partial`.
* A lasso on a page of more than 10,000 shapes reads the first 10,000, and says so.
* A shape on a locked layer is not selected by a click either: the window's pointer passes over it ([layers](page.md#layers)).

## Size and position

The Size & Position window's fields send the commands below. `shape.move`, `shape.rotate` and `connector.reconnect` stand for the
rest, and `shape.placement` is the query for what the fields show. The reference application was never taken apart, so every rule
below that no specification settles is DiaCraft's own.

| A field | Is sent as |
|---|---|
| X, Y of a 2-D shape | `shape.place {ids, x?, y?}`, the place typed, for any number of shapes at different places. The Size & Position pane sends one `shape.place` with the place typed |
| Width, Height | `shape.size`; several shapes selected are all sent, as `ids` |
| Angle | `shape.rotate {angle}`. A line takes it too (ROTATE-1D-1) |
| Pin Pos | `shape.pin` |
| Begin X, Begin Y, End X, End Y | `shape.set_end`, one field at a time |
| Length | `shape.set_length` |

### The pin

`shape.pin` puts the pin of each shape at `at`, **and the shape stays where it is on the page**. "The pin sets the
point X and Y refer to and the centre of rotation".

* `LocPinX` and `LocPinY` change. `PinX` and `PinY` follow by the change of the local pin, carried through the shape's turn and
  flips, so every point of the shape lands where it did.
* `at` is one of nine places: `top-left`, `top-center`, `top-right`, `middle-left`, `center`, `middle-right`, `bottom-left`,
  `bottom-center`, `bottom-right`. Any letter case, `_` or a space for the hyphen, and `centre` for `center` are taken. The names are
  DiaCraft's own.
* Or `at` is `{x, y}`, a point in inches from the corner at (0, 0) of the shape's own frame.
* **A place is written as a formula of the size** (`Width*0.5`, `Height*1`: the form the cell is made with). So the pin keeps its
  place on the box when the shape is sized, and a shape pinned at its top left keeps its top left corner under `shape.size`.
* **A point is written as a value**, which stays where it is.
* The places are those of the shape's **own frame, before its turn and its flips** (y up, so the top is at `Height`). A shape turned
  a quarter turn has its `top-left` where its own top left went, and the name that `shape.placement` reads back is the one sent.
* A pin that is at the place already (to a millionth of an inch) is left as it is, formula and all, and is not counted.
* A line or a connector is refused: its pin is where its ends put it.
* A group, and the member of a turned or flipped group, are not refused, because the shape does not move in its parent's frame and
  no frame is crossed.
* A member named with its group is pinned with it, not left to the group as leaves it. The group's pin and the
  member's are two cells, and neither moves the other. The group is its members' box again after the edit, so the
  frame follows the member.
* A `GUARD` on `LocPinX`, `LocPinY`, `PinX` or `PinY` is a `Failed` error, and nothing changes.
* The shape draws where it did, so **no route is made again and Auto Size is not asked**. The cells written and what reads them
  are worked out. One undo step, and none when no pin changes.

The pin is dragged in the window. No engine command is added for it.

* **When it shows.** The pointer, with no button down, comes onto the rotation handle of one or several shapes. A connector, a line
  and a shape with `LockRotate` set have no handle, so no pin.
* It stays while the pointer is on the handle, on the pin or inside the selection box, and for half a second after the pointer has
  left all three. The window asks for one more frame at the end of that half second and for no other, so a pin that is not shown
  costs nothing.
* **What takes it away.** Another selection, Escape, another tool, the Format Painter, a text being typed, a selected guide, and a
  drag of anything but the handle and the pin. A drag of the handle or of the pin keeps it.
* On a touch screen, a tap on the handle keeps it until the next tap elsewhere.
* **The mark.** A ring with a plus in it, 11 points across, with 1 point lines in the handles' colours, drawn over the shape, and
  filled when the pointer is on it. The Text Block tool's pin, and the pin a turn is about, are drawn the same way.
* **The drag.** With Snap on and Alt up, the pin lands on the nearest of the nine places of the shape's own box, turned with the
  shape, within the Points strength.
* Otherwise it lands as a place put down does: on guides, connection points, vertices and the grid, each by its own strength. Alt
  leaves it where the pointer is.
* Shift keeps it on the page's horizontal or vertical through its old place, whichever the pointer went further along. The status
  bar reads `Pin X` and `Y`. Escape puts it back.
* **One shape.** Letting go sends `shape.pin`. The place's name goes when the pin is on one of the nine, so the pin keeps its place
  on the box when the shape is sized, as Pin Pos has it. Otherwise `{x, y}` goes, in the shape's own frame.
* Only `LocPinX`, `LocPinY`, `PinX` and `PinY` change, and the shape stays where it is. The undo step is Pin Pos's, "Set pin
  position". A pin let go where it was sends nothing and makes no step.
* **Several shapes.** The pin shows in the middle of their joint box. Dragging it sets the centre of the next turns (`shape.rotate`
  with `about`) and nothing else: no cell holds it, and no undo step is made.
* It is in the middle again when the selection changes. Its nine places are those of the joint box, on the page's own axes.

### The size

`shape.size` writes `Width` and `Height` of each shape
named (whichever is given) and nothing else, so **each shape keeps its pin**.

* `PinX` and `PinY` stay. `LocPinX` and `LocPinY` follow when they are formulas of the size, and stay when they are values: the pin
  stays on the page and the box grows from it.
* So with `LocPinX` 2 and `PinX` 5, a width written from 2 to 4 moves the left edge from 4 to 3.
* The sizes are along the shape's own axes, as `shape.resize`'s are. The shape keeps its `Angle`, its flips and its pin,
  and there is no corner to give.
* **A member of a turned or flipped group is sized**, though `shape.resize` refuses it, as its corner is a point of the page.
  `Width` and `Height` are lengths, which a turn or a flip of a group does not change.
* A line and a connector are refused, in the words "it is sized by its ends". One of them among the shapes refuses the whole call,
  and nothing changes.
* **A group is sized as one shape, its members following**.
* `width` and `height` are more than 0. A shape that has the size already is not written or counted.
* Connectors glued to a shape sized follow it and are routed again, as for `shape.resize`. Auto Size is asked for the shapes named,
  in the one undo step.
* **Only the shapes a `Connect` row names are handed to the routing**, as a shape with no connector glued to it can move none. The
  shapes are found with one walk of the page, whatever their number.

`shape.size` takes a group: `Width` and `Height` of the
group are written, and **its members follow by the stretch of its frame**.

* It is the same stretch `shape.resize` gives a group, so each member stays at the same place of the group's box.
* The group keeps its pin: `LocPinX` and `LocPinY` follow when they are formulas of the size. The whole is one undo
  step.
* A member on a locked layer refuses it in words ("resized").
* A shape named together with a group it is in is refused too ("shape N is in group M, which is sized in the same command"), because
  the group's size would carry it a second time.
* The members one command carries are bounded at 20,000, as for a resize.
* The Size & Position pane's Width and Height are quiet only for a line, and size a group.

### The ends and the length of a line

`shape.set_end` puts the begin or the end of a one-dimensional shape at (`x`, `y`) on the page, either coordinate or
both, the other keeping its place. A place the end is at already is no change.

* It is `connector.reconnect` to a point, the same code. So the two cells of the end become plain places, and `Width` and `Angle`
  follow by their formulas. A cell of the frame that holds a number only is written (MOVE-1D).
* A route DiaCraft wrote is made again, the label is placed, and a hand-edited path is
  undone.
* The place is a point of the page, carried down through the groups the shape is in to the frame its cells are in.
* **An end that is glued is refused, in words**: "the begin of shape 7 is glued to a shape and follows it: move the shape, or take
  the glue off with `connector.reconnect` to a place first".
* A plain write replaces the end's glue formula and so breaks the glue, and a person who types into the field of a glued end has
  not asked for that.
* Auto Size is asked, in the one undo step.

`shape.set_length` sets the distance between the ends **keeping the direction**: the end that is not glued moves
along the line, and the other stays. The window shows Length for a line.

* With no end glued, the end moves and the begin stays. With the end glued and the begin free, the begin moves, as ROTATE-1D-1 turns
  the free end about the glued one.
* With both ends glued, the shapes they join set the length, and the command is refused.
* The direction is that of the ends in the parent's frame, as a group does not change a length. For a line whose ends are one
  place, it is the cell `Angle`.
* `length` is more than 0, and at most a million drawing units. The direction of a line of no length is not given by its ends.
* A length the line has already is no change.

### Placing shapes

`shape.place` puts the pin of each shape named at `x` and/or `y`, **inches on the page**: the place `shape.placement`
shows (`x`, `y`) and `shape.pin` chose. X and Y are where the pin is.

It is a move of each shape by the distance from where its pin is to the place. So **it does for each shape what `shape.move` does**,
and the shapes need not share a distance:

* A shape moves by its pin.
* A line or a connector moves the ends that are not glued by the same distance, and its pin follows by its formulas. A glued end
  stays where its target holds it (MOVE-1D), and a line with both ends glued has nothing of its own to move.
* The place of a member of a group is a point of the page, carried down through the groups it is in to its parent's frame.
  So `shape.placement` reads back the place asked for.
* **A member named with its group is placed too, and ends at the place as the group does.** The group goes first (document order),
  and the member goes what is left once the group has taken it along. So every pin named is at the place, and no member is moved
  twice: the shift of each group named is carried down to the shapes in it.
* Connectors glued to a shape that moved follow it, and are routed again once for the call. Auto Size is asked, in the one undo
  step.

What is written:

* **Snapping is off unless `snap` is given**, with the value `shape.move` takes (`true`, or `{zoom}`; at most 512 shapes). Then the
  box that holds the shapes where they would land is pulled, and the pull is added to the place of every shape, on the axes asked
  for.
* **At least one of `x` and `y`** is given. An axis not given does not move, and only the cell asked for is written: `x` alone writes
  `PinX`, and a `PinY` that is a formula stays one.
* The exception is a member of a turned group, where one axis of the page is both of the group's.
* **A shape at the top of the page gets the number asked for in the cell itself**, not the sum of its old pin and a distance. A pin
  of 1.0 placed at 0.3 is 0.3, not 0.30000000000000004. A member's cell is the sum, in its group's frame.
* Up to 5,000 `ids`, the other commands' bound, in one undo step.

Shapes that do not move:

* **A shape that would not move is skipped**: its pin is at the place already (to a billionth of a drawing unit), or it is a line
  with both ends glued.
* The answer's `moved` counts the shapes that moved, an `ID` named twice being one shape. When none did, the document is not touched
  and there is no undo step.
* **A shape with no place to move from or to is left, and `unplaced` counts it.** Its pin, carried through its groups, is not a
  finite number: a cell holds only finite numbers, but their sum through the groups can overflow.
* Or a write would put a cell past the page's reach: a line with an end a million units out, or a member of a group that far
  away. The other shapes are placed, so one such shape does not refuse the call.
* A shape that is not on the page is `BadParams`, and nothing changes.
* `x` and `y` are numbers within a million drawing units of the page's origin, as a distance of `shape.move` is. `null`, text and
  anything past it are `BadParams`, as JSON has no NaN.

What it reads:

* The shapes are found with one walk of the page, and no search from the top for any.
* The frame the groups above a shape give it is composed from the poses of the groups, **each group's pose read once** for all the
  shapes in it.
* The glued ends are found with one pass over the `Connect` rows.
* Only a shape a connector is glued to, a connector DiaCraft routes, or a group that holds either is handed to the routing, which
  looks each up from the top of the page. `shape.move` hands it every shape named.
* **Which groups hold a shape a connector is glued to is found by one more walk of the page.** It passes "a connected shape is below"
  up from each list of members to its group, and it is skipped when no connector is on the page or no group is named.
* Of a chain of such groups, **only the outermost is handed on**, because its subtree is theirs.

### What the fields show

`shape.placement` answers for each shape named, once, in the order named, in paper inches.

* `units_per_inch` is the inches of drawing to a paper inch, `DrawingScale` over `PageScale`. A window multiplies by it to get the
  length in the inches the cells hold, and shows that in the page's unit.
* That unit is the unit of `DrawingScale` that `page.setup` gives as `scale.drawing_unit`, and the ruler uses. A window turns what is
  typed back the same way into paper inches.
* `name` is the shape's `Name`, else `NameU`, else `Sheet.<id>`, as `NAME()` answers, at most 256 characters. It is the window's
  title.
* `x` and `y` are the **pin on the page**, a member's through its groups. `width` and `height` follow.
* `angle` is in **degrees from 0 up to 360**, counterclockwise: the cell `Angle`. For a line it is the way the line points from its
  begin to its end, and the cell when its ends are one place. `shape.rotate` takes any angle, and keeps -180 to 180.
* `pin` is the local pin `{x, y}`, and `pin_at` the name of the place the local pin is at (to a millionth of an inch) or `"custom"`.
  It is `null` for a line, which has no pin of its own.
* `flip_x`, `flip_y`, `one_d` and `group` (it holds members) follow.
* A line adds `begin` and `end`, each `{x, y, glued}`, with the end's place on the page, and `length`.
* `glued` is either `null` or `{id, point}`: the shape and its connection point counted from 0, `point` being `null` for glue to the
  whole of the shape.
* A window disables Width and Height for a line, Pin Pos for a line, and the fields of a glued end. A group is sized as one shape.
* Numbers are not rounded. The shapes and their glue are found with one walk of the page and one pass over its `Connect` rows.
* It is a query: nothing is changed or journaled.

**What the commands read.** Every command finds its shapes with one walk of the page, whatever the number named, and searches the top
of the page for none. Each is one commit of the calculation, which works out the cells written and what reads them.

### The Size & Position window

* The window reads `shape.placement` for the selection once for each revision of the drawing and each selection.
* One shape shows its fields. Several show a field only where the entries agree, and blank where they differ. The width and height
  agree to a millionth of an inch, and the angle as the degrees the answer gives.
* Width and Height typed with several selected are one `shape.size` with all the `ids`.
* Each field is one command, on Enter or on leaving the field, and **a value equal to the one shown is not sent**.
* Units and arithmetic (`21 in.`, `1 ft. 5 in.`, a comma refused) are the window's, which sends a number of paper inches.
* The title is `name` of the answer.
* X and Y send one `shape.place` with the place typed, and the answer's `unplaced` is told under the field.
* Pin Pos sends `shape.pin`, and sends nothing for the place the pin is at.
* The fields of a glued end, and the length of a line glued at both ends, are quiet. Width and Height are quiet when a line is among
  the shapes, and a group among them is sized as one shape.
* **A value typed goes to the shapes the field showed when it took the focus**: the ids and the page are kept with the field,
  whatever is selected when it lets go.
* Every shape selected is sent, up to the 5,000 one command takes, which is as many as the window reads of a page. With more, the fields are
  quiet.
* A place or a size more than a million drawing units out is refused in words, before a command is sent.

## Handles, selection and the pointer

The Home tab's Arrange group and the keys send `arrange.rotate`, `arrange.flip`, `arrange.reverseEnds`, `arrange.order` and
`arrange.align` through the window's own commands, one undo step each. They send `shape.rotate`, `shape.flip`,
`connector.reverse_ends`, `shape.order` and `shape.align`.

* They cannot run while nothing is selected, and `arrange.align` while fewer than two shapes are: the others move to the first.
* The word of the refusal is the tooltip of the control.
* The format commands of the window are on [the format page](format.md#formatting-from-the-window).

### Handles of one shape

A shape that is turned or flipped has its eight handles on its own box, where its turn and flips carry it: the
shape's four corners.

* A handle drag is worked out in **the shape's own frame**. The pointer is carried into the frame, and the box is resized as for an
  unturned shape.
* The command is sent with the page place of the corner at (0, 0) of the resized frame, and the width and height along its axes
  (`shape.resize`). The edge opposite the handle stays where it is.
* A group's handles work as a shape's do: it is sized by its own box, and its members follow.
* The handles round several shapes stretch them as one.
* The member of a turned or flipped group has none.

"Turns the shape about its pin, and the further the pointer from the shape, the finer the steps". One 2-D shape or
one group selected, not in a turned or flipped group and with `LockRotate` 0, has a rotation handle.

* The handle is 36 points above the middle of its top edge: the centre of the circular arrow, in the direction of its angle, so that
  a flip does not move it to the bottom.
* Dragging it turns the shape about its pin, **the pointer going round the pin from where it took hold**. The angle is the one the
  shape had, plus that turn.
* It is snapped to **15 degrees while the pointer is under 110 points from the pin, 5 under 190, 1 under 300, and a tenth of a
  degree past that**.
* The one command, `shape.rotate` with `angle`, goes when the button is let go. Escape drops the turn.
* **A shape or group with `LockRotate` set has no rotation handle**, and its eight sizing handles stay. The pointer where the handle
  would be is the plain arrow.
* A press there goes to the shape under that place, or to empty paper: a net, which clears the selection with no command.
* **The box round several shapes keeps its rotation handle while one of them can turn**: the engine leaves the locked ones and lists
  them. It has none when every one is locked. A line that `LockWidth`, `LockBegin` or `LockEnd` holds counts as
  locked.

### Handles of several shapes

**The handles of the box round several shapes work.** How the shapes come out is. Where nothing else is
said, the window does what one shape's handles do, scaled to the set.

* The box that is drawn is the joint box the engine stretches from, a connector counting by its two ends, grown by 1.3 handle widths.
  So what is drawn is what is resized.
* A press on one of its eight handles starts stretching the shapes. The handles of a box small on the screen are the four corners,
  as for one shape.
* **A corner stretches the shapes about the opposite corner, in proportion to the joint box, with no key. A side stretches in one
  axis, and in proportion with Shift**, as one shape's do.
* A joint box never gets smaller than 0.1 inch on a side. The engine snaps the joint box as it does a shape's, and Alt turns the snap
  off.
* While the drag goes, the window paints the outlines of the shapes stretched as the stretch would carry every place of them, a
  group by its members, and the box dashed.
* The release sends the one command, `shape.resize` with `ids` and the box, and `snap: {zoom, scaling, view, keep}` where it snaps.
  That is one undo step. Escape drops the drag.

Turning several shapes:

* **A press on the rotation handle turns the shapes as one about the middle of their joint box.** The angle is how far the pointer
  has gone round that point from where the handle was grabbed, in the steps.
* The steps are 15 degrees under 110 points from it, 5 under 190, 1 under 300, and a tenth of a degree past that. The angle is kept
  from just over -180 up to 180.
* The engine's snap of a turn is for the angle of one shape, so no `snap` is sent. The release is `shape.rotate` with `by` and
  `about` (the middle of the joint box the preview turned them about), one undo step.

The pointer and the limits:

* The pointer over a handle is the two-headed arrow along its direction, diagonal at a corner whatever the box's proportions. It is
  the grabbing hand over the rotation handle.
* While a drag is on, it is the arrow of that handle, and the hand while turning.
* **A group selected alone has the handles of one shape.** Its eight handles and its rotation handle work as a shape's,
  and the preview draws its members stretched or turned.
* A set with a member in a turned or flipped group, or whose joint box has no width or no height, has handles that start nothing. A
  press on one keeps the selection.
* The locks on the size and the turn are the engine's. A drag that every shape of the set is locked against is refused in
  words, in the status bar's notice at the release.
* With every shape locked against turning, the box has no rotation handle to drag.

### What a selection looks like

The figures are approximate, and each is a theme token. Sizes are in screen points, which do not change with the
zoom.

**The net** of a drag from bare page is a rectangle from the press to the pointer.

* It is filled with a translucent light grey (about #BEBEBE at 40 percent), and outlined by one solid pixel of grey (about #ADADAD).
* It is painted over the picture and over every mark, the same whichever way it is dragged.
* It shows from the first movement, and goes in the frame of the release. Nothing is marked on a shape under it, and the pointer is
  a crosshair from the press to the release.
* A net takes the shapes **wholly inside** it, connectors included, in the page's order. With the Advanced option "Select shapes
  partially within area" on, it takes the shapes it touches too ([Selecting by type and by region](#selecting-in-the-window)).

**One shape or one group selected** has a box of 1 point in a grey (about #A6A6A6) on its own box.

* It has eight handles: white circles 12 points across, with a 1 point ring of that grey. The middle ones of a side show only when
  the side can hold three.
* It has the rotation handle: a circular arrow 21 points across, with its centre 36 points above the box line, on a 1 point stem
  from the top middle handle.
* **A connector selected alone** has a green disc 9 points across, with a white halo, at each glued end. It has a square 6 points
  across at each free one: white with a grey ring at its begin, grey at its end.

**Several shapes selected** have a dark blue frame (about #0054A6, a lighter blue in the dark theme): 2 points on the box of each
shape, and 4 points on the primary.

* The primary is the first in the selection. A net lists back to front, so it is the backmost.
* Ctrl-click leaves the primary alone, and removing it hands the thick frame to the next.
* A connector among them is drawn again along its own path in that blue, 2 points wide, or 4 for the primary.
* A group is one shape, with one frame and no member frame.
* One box of 1 point goes round all of them, 1.3 handle widths (15.6 points) off the outermost boxes, with the same eight handles
  and the rotation handle.
* **The handles round several shapes, and a group's, work**. The box is the joint box the engine
  stretches from, a connector counting by its two ends, grown by the margin.
* While a drag is on, only the frames and the box show. The Text Block tool shows its own handles.
* Not drawn: the arrowhead of a connector in blue, the middle mark of a connector, a locked shape's grey handle bars, and the
  rotation pin of several shapes. These are open questions of the specification.

### Clicking into a group

"First click takes the group and second click the member, with Behavior able to set group only, group first or
members first". A click selects a group, and **a second click on the selected group selects the member under the pointer**: the
front-most one level down.

* **The press of that second click moves the group.** A drag that begins on a member of the selected group drags the group, whole.
  The selection goes to the member only when the button comes up without a drag.
* With a member selected, a press on a sibling selects the sibling at once, and a selected member is dragged alone.
* Shift or Ctrl held adds to the selection and does not go in. The second click of a double click does not go in either.
* **`SelectMode` is read for each group**, by inheritance. **A cell that is absent reads 1**, as the root style holds 1 in every
  file.
* **0, group only, offers no members, and neither do the groups inside it, whatever their own mode**: every ancestor counts.
* 1 is group first.
* **2, members first, makes the first click on the group select the member under the pointer**, going down through the groups in it
  that are 2 too.
* The members are read with the page, at most 5,000 of them and 8 levels down, at their places on the page carried through the
  poses of their groups. A member moves with `shape.move` in its group's frame.

No specification says what a right click on a group picks. **A right click picks what a left click there would
select**, and selects it.

* That is a sibling of the member selected, the member under the pointer in a group of members first, or else the top-level shape.
  A group of group first or group only is the group.
* **A shape selected under the pointer keeps the selection**, and the menu is the deepest such shape's.
* The member a second click selected stays selected, and the menu is its own. On the group selected a right click does not go in, so
  the menu is the group's. A position that is a group shows its own items ([the Org Chart tab](diagrams.md#the-org-chart-tab)).
* The menu's own items are the picked shape's `Actions`.

### Where a click meets a shape

No specification says where a click on a shape's text is met. **A click in a shape's text block meets the shape,
wherever the block lies.**

* That covers the name under a BPMN event, gateway or data object, under a network device or a computer, and a UML lifeline's or a
  use-case actor's.
* It covers a label that a person moved off a connector's path, and the text of an arrow or a right triangle that the outline does
  not cover.
* The block is the shape's own, by the engine's rule for where a block is, the one `text.block` answers by. It is read for each
  shape that shows text, its own or its master shape's.
* **A group is met at the text blocks of its members at every depth**, whether or not the members are offered to the pointer, at
  most 256 of them. A group set to group only is met at its labels.
* **Geometry first, then text blocks.** The topmost shape whose geometry is at the point is met, by geometry alone. Only where no
  shape's geometry is there is the topmost shape with a text block at the point met.
* So a text block, which for an ordinary shape is the shape's own box, never takes a click from the shape behind it. It meets the
  shape only where nothing is.
* The second click on a selected group goes to the member whose geometry is under it, else the member whose text block is.
* Every reader of the pointer's scene reads it the same way. The cursor over a shape's name is the move cursor, a press on the name
  drags the shape, a double click on it opens its text, and a right click on it opens the shape's menu.
* A connector end let go on the name glues.
* A net or a lasso is the engine's `select.by_region`, and takes a shape by its frame and outline. A name outside the frame is not
  part of what a net must enclose.
* Hidden geometry (`NoShow`) is passed over, unless the shape shows text.

Hidden geometry is absent to a hit test, and a picture is not geometry. **A shape that draws a picture is met inside
the box the picture is drawn in**, whatever its geometry says.

* The box is `ImgOffsetX`, `ImgOffsetY`, `ImgWidth` and `ImgHeight`, cut to the shape's frame, as the renderer clips it.
* An org chart position's picture member draws no frame of its own, and is reached by a second click where its picture shows. So is
  an inserted picture whose outline is hidden.
* A picture of no size (a hidden or deleted position picture, 0 by 0) is passed over, as is an empty picture member.

## Moving, sizing, turning and ordering

The rules below are DiaCraft's own where no specification settles them.

### Moving a connector

**MOVE-1D.** Moving a connector moves its ends that are not glued. A glued end stays with its target, because moving it would break
the glue.

* A connector with both ends glued has nothing to move: it is not counted in `moved`.
* A command that moves nothing at all leaves the document, its history and the drawing's unsaved state as they were.
* `shape.align` moves by the same rule, and ROTATE-1D-1 turns and flips a connector's ends by it.
* **The frame follows the ends.** A file may hold `PinX`, `PinY`, `Width` or `Angle` as a number with no formula. A command that
  moves an end writes each such cell from the ends. A formula, and a `GUARD`, stay.
* A `LocPinX` that holds a number only keeps its share of the line, whether `PinX` holds a number or a formula: a pin at the
  begin stays there, one at the middle stays at the middle.
* `Width` and `Angle` are written only where the frame's x axis runs along the line. A level or flipped frame of a stencil keeps its
  `Angle`.
* The rule covers move, align, distribute, place, rotate, flip, set end, set length, `connector.reconnect` (dragging a line's
  end), and the resize of a set or a group.

### Resizing one shape

`shape.resize` refuses a connector and a member of a turned or flipped group. It takes a group,
and a shape that is turned or flipped.

* `x` and `y` are the place on the page of **the corner of the box that is at (0, 0) of the shape's own frame**. `width` and
  `height` are along the shape's own axes.
* For a shape that is neither turned nor flipped, that is the lower-left corner and the width and height of the box.
* The shape keeps its `Angle`, `FlipX` and `FlipY`.
* The pin follows, so that the corner lands where it is asked. The local pin is worked out again for the size given: a pin at the
  middle stays at the middle.
* The pin is the corner plus the local pin, carried by the shape's turn and flips.
* Is in its place: `shape.resize` takes a turned or flipped shape in its own frame.

### Resizing several shapes

**`shape.resize` with `ids` (and no `id`) makes the joint box of the shapes the box `x`, `y`, `width`, `height`.**
Nothing says how each shape comes out of a stretch, so the set follows what one shape's handles do, scaled to the set.

* The joint box is the smallest box on the page that holds the boxes of the shapes: the four corners of each, carried through its
  turn, its flips and its groups'. For a connector it is its two ends and nothing else.
* `x` and `y` are the lower-left corner of the box given, in inches.
* **Every place is carried by the stretch that takes the old box to the one given**: a stretch along each page axis about the old
  box's lower-left corner, then the move to `x`, `y`. So the shapes keep their order, and their gaps in proportion.
* A shape's centre goes where the stretch puts it. Its `Width` and `Height` are scaled by the lengths the stretch gives its own two
  axes: `sx` and `sy` for a shape not turned, and `sy` and `sx` for one turned a quarter.
* For a shape turned by `a`, the lengths are the square roots of `(sx cos a)^2 + (sy sin a)^2` and `(sx sin a)^2 + (sy cos a)^2`.
  The same factor on both axes scales a shape by it at any angle.
* **A shape turned by an angle that is not a quarter keeps its angle**: a stretch that is not the same on both axes would shear it,
  which a box cannot say.
* Its flips are kept, and its pin follows from its centre as for one shape: the local pin is worked out again for the size.
* A connector carries its ends that are not glued by the stretch. A glued end stays with its shape: the connectors glued to a shape
  that moved or changed size are routed again, as for any edit.
* A shape named with a group it is in is left to the group, and a member of a turned or flipped group is refused.
* The joint box must have a length along each axis. A line along x has no height to stretch, and is refused in words.
* A resize to the box the shapes have is no resize, and no undo step. At most 5,000 `ids` are taken.

Snapping a set:

* **`snap`** snaps the edges of the joint box that the resize moves, as a shape's box is. The box of a selection is square to the
  page, whatever its shapes are.
* The shapes resized are never targets, and at most 512 shapes are snapped.
* `keep: "proportions"` keeps the proportions of the joint box. From a corner the opposite corner stays. From a side the opposite
  side stays, and the other axis grows about its middle.
* The shapes whose own edge is pulled to a guide are held to it, as a move holds them.
* Each kind of target pulls an edge of the joint box from within its own strength, as it pulls a shape's: the grid from 5 pixels at
  first.
* The result tells how many shapes changed, which were left alone, and the snap.

### Resizing a group

**A group is one shape.** `shape.resize` of a group, by `id` in its own frame or among `ids`,
writes its `Width`, `Height` and pin as it does a shape's.

* **Its members follow by their own formulas**: the ties writes (`Sheet.<group>!Width*<factor>`), which the
  recalculation after the edit works out.
* A member whose size or place is a number, and not a tie, is carried by the stretch of the group's own frame, in the same edit:
  the factors the group's size went by.
* That covers its `PinX`, `PinY`, `Width` and `Height` (by the lengths the stretch gives its own axes, as above), and a `LocPinX` or
  `LocPinY` that is a number.
* It covers the ends of a line, and a group among the members, by its own factors in its turn, once its size is known.
* **A cell that holds any formula is data, and is left as it is.**
* **A line among the members is routed again** with the rest of the edit: its route is rows of its own frame, which the stretch
  changes.
* The refit rule then makes the group the box of what its members came to, when it was that box before.
* At most 20,000 members are carried in one edit. More are refused in words, and nothing changes.
* Groups nest no deeper than 90 levels.
* A group's own constant `Geometry`, `Connection` and `Controls` rows are not scaled. A group `shape.group` makes holds none, and one
  of a file that does keeps its numbers.

### Turning

`shape.rotate` turns a shape by writing `Angle`, counterclockwise: positive is leftward, as the Size & Position window
has it. The cell is in radians and the command in degrees.

* `angle` sets the angle, each shape about its **own pin**.
* `by` adds to it. **One shape turns about its pin, and several turn as one about the middle of their joint box**: the box on the
  page that holds all their boxes. So their pins move, and their angles all grow by `by`. "Several shapes turn as if the page
  turned".
* **`about`, `{x, y}` in inches, with `by`, turns each pin about that point instead.** That is how the window turns a selection about
  the middle of the box it draws. It is refused beside `angle`.
* The pin and the size of a shape turned about its own pin are not written.
* The angle written is kept **from just over -180 up to 180 degrees**: -90 from 0 is written -90, and 270 is written -90 too. Files
  hold both signs, and negative `Angle` cells are far more common than ones larger than pi.
* A value within a billionth of a radian of a quarter turn is that quarter exactly. A turn of nothing on a shape whose angle it would
  have snapped writes nothing.
* The angle is written with thirteen places, as the files hold one (`1.5707963267949`), not the nine of a length.
* The cell keeps the unit it had (`DEG`, `RAD`). A formula in it (`30 deg`) is replaced by the number, as a drag replaces one.
* A `BOUND` or `SETATREF` formula is the exception: it passes the number on. A `GUARD`ed cell is an error, and nothing changes.
* A turn to the angle a shape has, or by a whole turn, writes nothing, and the command is no undo step.
* A cell that reads the angle (`TxtAngle` as `-Angle`) is worked out again with what reads it.
* Text turns with the shape, and is never mirrored.

### Flipping

No source gives what a flip writes. `shape.flip` is a **mirror of the page picture** across a line through the middle of
the joint box of the shapes named, which for one shape is its own box.

* `horizontal` mirrors across the vertical line (left becomes right), and `vertical` across the horizontal line.
* Each shape's pin is mirrored with it, `FlipX` (`FlipY`) is toggled, and `Angle` changes sign, because `M·R(θ)·F = R(-θ)·M·F` for
  the mirror `M`. The shape is then the mirror of the picture, however it was turned.
* The box of one shape stays where it is. A pin that is not at the middle moves with the mirror, and one that is does not move.
* Flipping twice gives the shape back, and several shapes flip as one, keeping their places in the picture.
* The cells that turn the text are not touched. Glyphs are never mirrored, and the net turn of the text is `Angle` minus `TxtAngle`
  under one flip. So the text of a flipped shape is where it was, and reads the same way.
* A flip toggles the cell: it writes 0 and 1, and does not take the cell away.

### Turning and flipping a line

**ROTATE-1D-1.** A one-dimensional shape (a connector) is turned or flipped by moving **its ends that are not glued**, after MOVE-1D.

* With no end glued, it turns about its pin (one shape, or `angle`), or about the joint box (several turned `by`). With `angle`,
  the way the line points, from the begin to the end, is set to the angle.
* **With one end glued, the free end turns about the glued end**, so the line turns by the angle, and `angle` is reached exactly.
  "A line takes the angle from its begin point".
* A set turned `by` turns its free ends about the joint box, glued or not.
* It is mirrored across the same line as any shape.
* It writes no pose cell that has a formula, but the `FlipY` that FLIP-1D-1 toggles on a plain line. `Angle`, `Width` and the pin
  follow the ends by their formulas, or are written where they hold a number only (MOVE-1D).
* A route DiaCraft made is made again, and its label placed.
* A glued end stays with its target. A connector with both ends glued has nothing to turn or flip, is not counted, and is no undo
  step.
* A flip of a file's connector whose route is more than a straight line, and which has no glued end, keeps the rows of its route,
  which are in its own frame.

**FLIP-1D-1.** A flip of a one-dimensional shape moves its ends (ROTATE-1D-1), and **a plain line also toggles its `FlipY`, on either
axis**.

* A plain line is a one-dimensional shape of its own, of no master, that is no connector: no routable `ObjType`, and no route of
  DiaCraft's.
* Its path is then the mirror image of what it was. Its text turns as the line points (upside down on a line pointing left), and is
  never mirrored.
* `FlipX` is not written, a line with both ends glued has nothing to flip, and a `FlipY` under `GUARD` stays.
* Dimensions, connectors and a master's one-dimensional shapes move their ends only.
* The box that a flip mirrors about takes a plain line by its frame. So a drawn arc or curve is mirrored about the middle of what it
  covers, not about its chord.
* A line, an arc, a curve or a one-segment stroke drawn with DiaCraft's Line, Arc, Pencil or Freeform tool is such a plain line:
    a flip keeps its bulge on the mirrored side.
* A drawn shape with a box flips as any shape does.

### The drawing order

`shape.order` reorders the list a shape is in: the page's part, or a group's own members. A shape named with others from
other lists moves in each list.

* **Bring to Front and Send to Back go to the end of the shape's band.** A shape is put just before the first shape after it with a
  higher `DisplayLevel`, or a lower one for the back.
* So it stays behind every higher band and in front of every lower one. With the same band throughout, that is the end or the start
  of the list.
* `forward` and `backward` move a shape one place, past the next shape that is not named and not of a higher band (a lower one, for
  backward).
* A block of shapes named moves as one, and one at the end stays.
* Shapes named together keep the order they have among themselves, whatever order they are named in.
* **A container goes to the front with what it holds.** For `front` and `forward`, the contents of a container, a list or a UML
  class count as named with it, and so do those of the containers in it. A free shape that lies over them ends behind them all.
  * Only the contents in the same list as the container go along: the page's part, or the members of the same group. A shape in
    another group stays where it is.
  * A content on a locked layer refuses the order in words.
  * **The reference application differs.** There both commands move the container alone, so that a filled container covers what it
    holds, and a UML class covers the picture of its rows.
* **`back` and `backward` move the shapes named alone.** A container sent back leaves its contents in sight in front of it. A member
  sent back alone goes behind its container.
* A shape in the reserved band -32768 has none to keep: it goes to the very front or back, and it stops no other shape.
* `DisplayLevel` is read by inheritance: it may come from a master or a style.
* **No command writes `DisplayLevel`.** The -32768 written for a command that carries a shape out of its band does not arise, and a
  guarded `DisplayLevel` is never reached.
* `moved` counts the shapes that changed place, the contents of a container among them. An order that changes nothing is no undo
  step.
* The writer keeps the order of the page part, and the saved file reads back in it.

### Aligning

"The others move to the primary shape without changing spacing". `shape.align` moves every shape named after the first,
by the distance on the page that puts an edge or a middle where the first shape's is.

* The edges are left, right, top and bottom. The middles are horizontal and vertical: `center` is the middle between left and right,
  and `middle` between top and bottom.
* The first shape named, not the lowest `ID`, is the primary one, and does not move.
* A shape's edges are those of **its box on the page**: the bounding box of its box carried through its turn, flips and groups. That
  is the box of [the outline rule](connectors.md), not the drawn curve. For a connector it is the box of its ends.
* The move is a move of `shape.move`'s kind (MOVE-1D), done once for all, so a member of a turned group aligns too.
* One shape named, or shapes that are aligned, is no undo step.

### Distributing

`shape.distribute {ids, how, guides?, label?, page?}` "spaces three or more selected shapes at equal intervals; the
order of selection does not matter". Its label is Distribute Shapes, or the `label` the call gives.

* `how` is one of eight words: across the page `space_across`, `left`, `center`, `right`, and down it `space_down`, `top`,
  `middle`, `bottom`.
* It needs three shapes or more that count. A group counts as one shape, and a shape named with its group is left to the group.
* A guide, and a connector or a line glued at both ends, are not counted and not moved.
* With fewer than three it fails in the words "Distribute needs three shapes or more", which say how many were left.
* A shape is measured by the box measures.
* The window's rows are greyed with the same count and the same words.

The two direct rows of Home › Arrange › Position are Distribute Horizontally (`DistributeCenter`) and Distribute
Vertically (`DistributeMiddle`). The ways and the names are the reference application's.

* They are the ways `space_across` and `space_down`: equal gaps.
* Their undo steps are **Distribute Horizontal Spacing** and **Distribute Vertical Spacing**. The window names them by the `label`
  of `shape.distribute`, and the dialog's step keeps **Distribute Shapes**.
* A connector in the selection is not counted. The way each row names is one line of the ribbon's table.

For an edge or a middle, the shapes are put in order by that coordinate. The first and the last stay, and the
others take equal steps between.

* For equal gaps, the order is by the middles, and the first and the last stay. The gap is what is left between them less the sizes
  of the others, shared out.
* It may come out below zero, and the shapes then overlap by equal amounts.
* Ties keep the page's drawing order. Only the one coordinate changes.
* **Down the page the measuring runs from the top**: the first shape is the highest, and equal gaps are held by the top edge as they
  are held by the left one across the page.

A shape that `LockMoveX` or `LockMoveY` holds on the axis keeps its place, and is named in `locked`, with the
lock's words in `says`. The others are placed as if it had moved.

* When the locks held all that was left to move, the call fails.
* A shape on a locked layer refuses the whole call, as `shape.align` does.
* One undo step, **Distribute Shapes**, unless the call names it. When nothing moves there is none.

The Distribute Shapes dialog has the group **Vertical distribution** above, with Space, Top, Center and Bottom, and
**Horizontal distribution** below, with Space, Left, Center and Right.

* The eight buttons share one choice: a press releases the button pressed, in either group, and a press on the one pressed leaves
  it pressed.
* The dialog opens with Horizontal Space pressed, and OK and the guides box are live.
* OK sends one `shape.distribute`, in one undo step, **Distribute Shapes**. The window sends it (`arrange.distribute`,
  `window.distributeShapes`).

`guides: true` adds, after the shapes are placed, one guide for each shape that took part: upright across the page,
and level down it.

* Each guide stands at the line the way spread: the left, middle or right of the box across the page, the top, middle or bottom down
  it, and for equal gaps the middle both ways.
* Each shape is held to its guide by the cells of [glue to a guide](page.md). A hold it had on that axis is let go of. A hold across the axis, made by
  an earlier distribution with guides, is kept.
* **The first and the last guide have numbers for their places. Each guide between them has a formula of those two**:
  `G + Wk + (H - G - W) * k / (n - 1)`, for the guide `k` of `n` counted from 0 in the order of the shapes.
* `Wk` is, for each pair of neighbours before the guide, half the size of the first and half the size of the second, added up. `W`
  is the same for all the pairs. Both are 0 along the edges and the middles.
* Down the page they are turned over, because the guides run from the top.
* Moving an outermost guide moves its shape and, by recalculation, every guide between and the shape held to it. The connectors glued
  to those shapes are routed again, as for a guide moved by hand.
* **An inner guide moved by hand** gets a number and leaves the set: its shape follows it alone, and the others follow the outer two.
* **An outer guide deleted** leaves the inner ones where they are, with numbers.
* A shape resized later keeps its middle (or edge) on its guide, so equal gaps are then not equal. Distributing again mends it.
* A shape that cannot be held stays where it is, is listed in `loose`, and has its guide. That is a turned or flipped shape, a line,
  a member of a group, a guarded pin, or one a move lock kept off its guide.
* The guides and the move are one undo step. The `ID`s of the guides are above every `ID` the session has given.

### Array Shapes

`shape.array {ids, rows, row_spacing, columns, column_spacing, between, match_rotation, page?}`: label **Array Shapes**,
one undo step **Arraying Selection**. The fields are the reference application's dialog's.

* `rows` and `columns` are whole numbers of 1 or more, not both 1.
* Spacings are paper inches, as `shape.move` takes distances. The window's dialog types them in the drawing's units.

A row runs across the page, and a column up and down it.

* The shapes named are the first place of the first row, and do not move.
* A positive spacing goes right and up, and a negative one left and down, with the size of the number as the distance.

Between centres the step is the spacing. Between edges it is the size along the axis of the upright box of everything
named, and then the spacing.

* The box takes turned shapes in, without line thickness or data graphics.
* A step of 0 along an axis with more than one place is refused, because the copies would lie on each other. Between centres that
  is a spacing of 0, and between edges only a box of no size.

With `match_rotation`, rows run along the primary shape's own x axis and columns along its y axis, and the box is
measured in those axes. The copies keep their `Angle` either way. The primary shape is the first named.

Each place holds a copy of all the shapes named, as `shape.duplicate` makes one: copied once, and pasted at every place
as one paste.

* So glue between them is kept inside each copy, names and layers follow Duplicate's rules, and a connector selected with both its
  shapes is copied with them.
* The copies stand in front of the originals, row by row. They are the shapes selected afterwards, the originals not.
* A page with Auto Size on grows once, in the same step.
* At most as many shapes as one paste may make, 50,000, are added.

### Move Shapes

`shape.move_by {ids, dx?, dy?, distance?, angle?, duplicate?, page?}`: label **Move Shapes**, either `dx` with `dy` or
`distance` with `angle`.

* Right and up are positive. The angle turns counter-clockwise from the right, and a negative distance goes the other way.
* One undo step, **Moving Selection**.

Without `duplicate` it moves as `shape.move` does, with its locks, locked layers, glued connectors and containers.
Nothing snaps.

* With `duplicate` it copies as `shape.duplicate` does, at that offset, and the answer names the copies. The window keeps the shapes
  named selected, and the copy is not.
* A move of 0 is no undo step, and a duplicate at 0 is refused, because it would hide the original.

The window. Move Shapes opens with 1 in across and 0.5 in up (25 mm and 12.5 mm on a metric page), and Duplicate
clear, each time.

* That is the same offset as 1.11803 in at 26.56505 deg. The dialog opens on the Direction last chosen.
* Apply runs `shape.move_by` with the dialog open. OK after an Apply with nothing changed only closes, and after a change runs it
  again. Cancel closes, and takes nothing back.
* Array Shapes opens between shape centers, with 2 rows 0.5 in apart and 3 columns 1 in apart (10 mm and 25 mm on a metric page),
  and the box clear. It keeps nothing for the next time.
* Its Apply and OK work as Move Shapes' do.
* The two commands, `arrange.array_shapes` and `arrange.move_shapes`, stand at the end of Home › Arrange › Position and under View ›
  Macros › Add-Ons › Extras. They are greyed with nothing selected.

### A shape and its group

A shape named together with a group it is in is left to the group, which moves, turns or flips it: a member would
be moved twice. That holds for `shape.rotate`, `shape.flip` and `shape.align`.

* `shape.rotate` and `shape.flip` refuse a member of a turned or flipped group. Its cells are in the group's frame, and a turn or a
  flip of the page is another in it, as for a resize and a group's frame.
* A group itself turns and flips as a shape, its members with it.
* A member of a group that is neither turned nor flipped turns, flips and aligns with the page.
* **The group commands keep this true.** A group made inside a turned or flipped group does not lift the rule for its members.
* Ungrouping carries the turn and the flips into the members' own cells, after which they turn and flip like any
  shape of the page.

## Auto Align, and Auto Align & Space

Home, Arrange, Align, **Auto Align** lines joined shapes up so that the connectors between them run straight. Home, Arrange,
Position, **Auto Align & Space** does that, and puts each shape one space from the shape before it, in one step.

* What the reference application's published post says is followed, and what was read of it.
* Where nothing was read, the limits are DiaCraft's own.

### Which shapes

Only shapes that a connector joins to another shape are aligned.

* With nothing selected, all of them on the page.
* With a selection, the joined shapes selected. A shape before one of them in the chain stays, and a shape after it goes along
  without being lined up.
* The shape a connector begins on is the parent, and the shape it ends on is moved.

### Almost aligned

The boxes of the two shapes are read where they stand before the command, each with its data graphic.

* Beside each other and overlapping up and down, the child moves up or down.
* Over each other and overlapping across, it moves left or right.
* Apart both ways, or lying on one another, it keeps its offset. Boxes that only touch are apart.

**A long link is not lined up with nothing selected.**

* A pair beside each other whose gap is more than four times `AvenueSizeX` is left as a slanted pair is: the child keeps its offset
  and goes along with its parent. So is a pair over each other whose gap is more than four times `AvenueSizeY`.
* A gap of exactly four spaces is near, as in Auto Space's [first test of which gaps close](diagrams.md#which-gaps-close).
* With a selection, no link is too long.
* With `shape.autoalign_space`, the spaces of the call stand for the page's.

### What is put in line

The middles of the two shapes are put in line, without their data graphics, whatever the connector is glued to.

* The two connection points are not looked at.
* No end is glued again.

### The order

A set of joined shapes is placed from the shapes no connector ends on.

* Pairs that can be lined up are followed first, the nearest to the start first, and then in the order drawn. A slanted pair is
  followed only when no other is left.
* Each shape is placed once, from the first link that reaches it.
* A loop that nothing outside it leads into starts at the shape its last-drawn connector begins on.

**A stack of children.** The children one parent leads on one side of it make a stack when their boxes overlap one another across the
links: a column beside the parent, or a row over or under it.

* A child on a slant counts for the side its middle is furthest along.
* The others take the middle line of the child of the stack on a straight link, even when that child is too far from the parent to
  be lined up itself.
* With none on a straight link, the child nearest the parent's middle line leads. Of equals, the first drawn leads.

### What stops a shape

A shape on a locked layer stays, and one whose `LockMoveX` or `LockMoveY` is on stays along that axis. The shapes after
it are lined up with it where it stands.

* A shape that would come to lie on another shape of the page, which it did not lie on before, keeps its offset. The shapes that go
  along with it do not count.
* With the page's `AvoidPageBreaks` on, a shape that would land across a page break goes off it, and the shapes after it follow.

### The step

A call that moves nothing is no undo step. The reference application makes one on every press, and DiaCraft keeps
none, as for Auto Space.

* Connectors are routed again.
* A group is one shape, and callouts and the members of a container go with the shape they follow.
* A call whose every shape is on a locked layer fails.

### The spacing

Along the walk, each shape goes one space from the shape it follows.

* Each joined set is done on its own, and its first shape stays.
* The spaces are the page's two or the call's: `AvenueSizeX` across, `AvenueSizeY` up and down. A gap is measured between boxes with
  their data graphics.
* A child on a straight link goes one space from its parent along the link, and keeps its line. A child on a slant goes one space
  from its parent along both axes.
* A stack of children is spaced outward from the leader, each child from the one between it and the leader, on the
  leader's line.
* With nothing selected, a gap of more than four spaces is kept, and the child goes as far as the shape before it did.
* With a selection, each shape selected goes one space from its parent however long the link, and the shapes after it keep their
  offsets.
* A shape on a locked layer stays, and so does a shape along an axis its move lock holds.
* A shape that would come to lie on another shape goes where Auto Align alone puts it, and then keeps its offset.
* Separate sets do not move against one another, and the answer's `columns` and `rows` are 0.

A selection that no connector joins is left by both commands, with no step, and the status bar says that the shapes
have no connectors between them. Auto Space does space one.

**The bounds.** The scope is Auto Space's: at most 20,000 shapes and 10,000 connectors. The look for a shape in the way reads at most a
million boxes near the shapes that move. Past that, a shape is lined up without the look.

**The window.** `window.autoAlign` and `window.autoAlignAndSpace` send the two commands for the shapes selected, or for the page when
none is. Both rows are live in any drawing that has a shape, so Align opens with nothing selected, and its other six rows are greyed
there.

## Groups

### Group and Ungroup

`shape.group` makes a shape of `Type` `Group` whose `Shapes` hold the shapes named. Its `ID` is above every `ID` of the
page.

* **Its frame is the box that holds the members in the frame they were in**: their four corners, carried through their poses.
* For a connector, the box takes its two ends and **nothing else**. A route that leaves the box of its ends is no part of the frame,
  as the `.odg` reader and writer have it.
* So the group frame rule holds. `PinX` and `PinY` are the middle of the box, and `Width` and `Height` the box's size.
* `LocPinX` and `LocPinY` are `Width*0.5` and `Height*0.5`, as formulas, as a file's are. The group holds no angle.
* It is linked to the root style, so it reads `DisplayMode` and the other group properties from it. It has no name: `NAME()` of a
  shape with no name is `Sheet.<id>`.
* It stands in the list in the place of the topmost of its members, and the members keep the order they had.

What it takes:

* The shapes named must be in one list: the page's, or one group's members.
* **A container or a list takes what it holds along**, at every depth, and Ungroup gives it back complete.
  So two classes grouped keep their rows, in sight and in their places. The checks below
  count those shapes too.
* A group made of a container's members takes their place in the container.
* A shape named with a group it is in is left to the group. One shape alone is.
* A group goes no deeper than 90 levels. The model allows 200, but the reader of a file takes XML 200 elements deep, and a level of
  group costs two. So a drawing nested past about 98 levels could be saved and not read again.
* Members are carried into the group's frame.
* Moving, turning, flipping and deleting a group carry its members, as they are cells of its frame.
* A glue to a member is by `ID` and survives. A connector inside the group glued to a shape outside it follows that shape: the
  formula carries its point into the group's frame.

**`shape.ungroup` takes apart each group named, at most 50,000 members in all.** The `ids` a command takes are capped at 5,000, but
one `ID` may name a group of any number of members. So the members are counted before any is handled, and more are refused in words.

* A shape with no members is left alone. A group named with a group it is in is not taken apart in the same call.
* The members go to the list the group was in, in its place and in their order. They are carried out through the group's pose,
  which may be turned and flipped.
* The group's own cells, and its text, go with it.
* **A connector glued to the group itself is left with that end a plain point where it was** (for the group's shape). No
  `Connect` row names a group that is gone.
* **A formula of a member, or of anything inside one, that names a group that is taken apart** (`Sheet.<group>!Width*0.25`) would be
  worked out against a shape that is not there, and saved naming nothing. Such a cell is made the constant of its cached value before
  the group goes. A name of a group that stays is kept.
* A shape outside the group that names it is another matter, as after a delete: it reads a shape that is not there.
* A group that is an instance of a master (`Master` on it), or part of one (`MasterShape` and no `Master`), is refused. Its members
  take their cells from the master through it, and the names in their inherited formulas are bound by the instance, so they would
  lose them on the page. Copy refuses the same loss.

**One shape alone makes a group that holds it**, as the reference application does, and its step is named Group there
too.

* `shape.group` with one `ID`, or one shape named twice, makes a group framed as frames it. The group holds that shape, in
  its place in the list, in one undo step named **Group**, the name of every group's step.
* The window's `arrange.group`, the Group row of the Home tab's and the right-click menu's Group menus, Ctrl+Shift+G and Ctrl+G are
  live for one shape selected. They are greyed for a whole group.
* **One shape alone is refused in words** when it is a group, or a guide. A group named with its own member is that group alone.
* A container named alone that holds shapes makes a group of the container and its contents, whatever its style. The check looks at
  the shapes named, and an empty container of a design is a group.
* A member of a group is taken out of it. A shape on a locked layer is refused, as for any group.

**Group on one member.** DiaCraft follows what the reference application does on a member of a group.

* `shape.group` with the `ID` of one member of a group takes it out as Remove from Group does (to 3, with the
  same refusals).
* It makes a group that holds it alone, one level up and in front of everything there, as Bring to Front puts it. That is one undo
  step named **Group**.
* The group it left keeps its other members, and one left with none goes in the same step. The window selects the group made.
* A group that is itself a member is refused, as a group alone is.
* The front was read for a group of the page. The front of the list for a group inside a group, and what happens to a group left
  with no member, are DiaCraft's own, and not checked against the reference application.

A member of a group has its pin in the group's frame, which is the page's only for a group that is not turned or
flipped.

* `shape.move` carries the distance it is given (a distance on the page) down through the groups the shape is in, the outermost
  first. Then it adds it to the member's pin, and to the ends of a connector in a group.
* `shape.resize` carries the box's corner, a point of the page, down the same way. It refuses a member of a turned or flipped group,
  whose box is not square to the page.
* A group's children are not scaled by the group's cells alone: **a group is sized by `shape.resize` as one shape, and its members
  follow it**.
* `shape.rotate` and `shape.flip` refuse the member of a turned or flipped group too.

A shape moved from one parent to another draws where it did. Its cells are carried by the map from the old
parent's frame to the frame of the parent it joins: a turn, perhaps a mirror, and a move.

* The pin goes through the map.
* `Angle` becomes the map's angle plus the shape's own, **minus** its own under a mirror, as a mirror turns the other way round.
* `FlipX` and `FlipY` are the shape's flips and the map's, each taken as one flip. A map that negates both is a half turn.
* Group is a move by minus the box's corner. Ungroup is the group's pose, and a member copied alone the poses of its groups.
* A one-dimensional shape has its ends that are not glued carried through the map. So is the cached value of a glued end, and the
  formula stays. So an end the calculation cannot work out is where the file had it, in the frame it goes to.
* **A line that lies along the axes of its parent keeps its `Angle` through a turn.** That is one whose `Width` or `Height` is the
  difference of its ends along one axis: a dynamic connector, a UML association, or a callout drawn from its ends. Its box follows
  the ends by its formulas.
* The rows of its path held as numbers, its connection points, its handles and its label are carried to that box, so its picture
  stays. A section whose points follow the size by formulas is left to them.
* A path with spline, Bezier or ellipse rows, or with more rows than a hand-drawn route may have, keeps its rows.
* A map that mirrors is refused for a connector. Its `Begin` and `End` are fixed by its frame, which a mirror would turn about.
* The cells written are written as a drag writes them. Text is not mirrored, and `TxtAngle` is not touched, but for the
  label of such a line, which stays as it lay.
* **A cell of a member whose formula names, by `Sheet.<id>!`, the group that is taken apart is made the constant of its cached
  value** before the group goes. Its error is cleared and its guard lost, and a cell with no cached value
  is left as it is.
* That reaches the shapes inside a member as well, and not the names of a group that stays.
* The picture of the page is the same after a group, an ungroup and a paste with no offset. The tests compare it by pixels.

### A group fits its members

**After an edit of a member, a group that was the box of its members is that box again, in the step of the edit.**

* That covers every group any of whose members the edit changed: a move, a resize, a turn or a flip, a text that sizes it, a member
  taken away or added. It holds at any depth, the groups inside first.
* `Width` and `Height` become the size of the box of its members, the pin the middle of the box, and `LocPinX` and `LocPinY` half
  the size. A pin given by `Width*0.5` keeps its formula.
* An instance may leave out a member of its master. The box is that of the members it shows, also when its frame was the box of
  all the members its master has. An edit that gives such an instance another size leaves it that size.
* The members stay where they are on the page. Their cells are carried into the frame by a move of minus the box's lower-left corner:
  the cached values of a glued end are carried and the formulas left, and a connector's route is not made again.
* A member's tie to the group's size is written again for the size, so that it keeps its own number. A factor no size can reach
  holds the number as a value.
* A turned or flipped group is refitted in its own frame: the pin is put where its pose carries the middle of the box.
* Undo and redo hold the group and its members in one step.
* **A group fits its members, as the reference application's own recalculation of a group's selection rectangle does.** A group
  whose `LockCalcWH` is set is left as it is, by the cell's documented meaning.
* A margin someone gave a group (a frame wider than its members) is lost once the members fill the frame by an edit, which is
  accepted.

**Left alone, with no error:**

* a group that was **not** the box of its members before the edit: a frame a file chose, or one a person set. A frame is kept up and
  never imposed;
* a group with `LockCalcWH` set;
* a group on a locked layer, by its own layer list: a group inside a locked group goes by its own, and a locked group around another is passed over too. A move, a
  resize or a delete of a member that is on no locked layer goes through, and the group keeps its pin and size. An edit that takes the last member out of it, so that the group
  would go, is refused in words that name the group and its layer. A delete or a cut of its last member leaves the group, empty, with its pin and size;
* a group none of whose members the edit changed, as its own cells were the edit: a move, a turn, a size;
* a group with a formula in `Width`, `Height`, `PinX` or `PinY`, or in `LocPinX` or `LocPinY` that is not half the size;
* a group with a member whose pin has a formula of its own that is no tie to the group, or a connector with an end that is not glued
  and has one. A formula is data;
* a group with no member left, and a box that is not a number or is past the largest coordinate.

A member counts as changed for its group only when a cell that gives its box differs: a pin, a size, a turn, a flip, the ends of a
line, or the rows of its geometry. A colour, or a text that leaves the size as it was, refits nothing.

**One box rule.** A one-dimensional member counts by its two ends and nothing else. That holds in `shape.group`, in the
test of "was the box" before the refit, in the refit itself, and in the `.odg` writer. So the refit never disagrees with a reopen
of the saved file. A group of two rectangles and the connector between them is the box of the two rectangles, whatever route the
connector goes.

**The group's own constant points stay where they are on the page.**

* The constant `X`, `Y` (and `A`, `B`, `C`, `D`) of its `Geometry` rows, its `TxtPinX` and `TxtPinY`, and the `X` and `Y` of its
  `Connection` and `Controls` rows are moved by the translation the members are.
* A cell with a formula (it follows `Width` and `Height`) and a cell the group inherits are left. This is not checked against the
  reference application.
* **One exception is a connection point on a side, with a 0 across it.** A `Connection` point with a formula along one side and the
  constant 0 across it stays on that side of the frame: a bottom point at `X` `Width*0.5`, `Y` 0, or a left point at `X` 0, `Y`
  `Height*0.5`.
* Its 0 is left 0 and its formula worked out on the frame. The formula may be the group's own or inherited.
* The `.odg` reader gives the standard points of a `draw:g` that way. So a save of a group another program made names no connection
  difference, and reads back with the same points, and a connector glued to such a point ends on the side the point is on.
* A point whose two coordinates are constants (the corner (0, 0) among them), a constant that is not 0, and the rows of `Geometry`
  and `Control` sections are carried as above.

**The connectors glued to a group whose frame moved are routed again.** They use what the commit left of the edit's evaluator
budget, and **at the most 500 tries for the whole edit**: a try that comes back with no route is a try. The others keep the route
they had, their ends follow the frame, and each is said.

**Left as they were, and said:** a group the rule asks to refit that cannot be.

* It has more members than what is left of the 10,000 an edit may read **in all**: the larger of the members a group had and has,
  counted for each group the edit changed. A file's group of 175,000 members is not rewritten for the edit of one of them, which
  would cost the memory of a whole write.
* Its own points are more than what is left of the 20,000 rows an edit may carry in all. A row weighs the points it holds, a group a
  `.odg` is read into has four, and they are counted before a row is read.
* Its refit failed, which is said and not swallowed.
* The one budget of the edit, shared by the pages, does not cover the commit of the page's refits. The page's groups are then kept
  whole or not at all.

The edit stands, the group keeps the frame it had, **and the answer of the command lists it**.

* `groups_left` holds each as `{page, id, kind, why}`. `kind` is `group`, or `connector` for a connector that was not routed again,
  by a refit or past an edit's tries.
* It lists the first 100, and `groups_left_unlisted` counts the others.
* **A group the session made and the file has never held is left and listed as any other is, and the edit is made.** The `.odg`
  writer writes a group whose frame is not the box as its members, and says so in a note.
* **There is no cap on the groups an edit changes.** Every allowance above is **one for the whole edit**, summed over its groups and
  its pages, and each group read costs at least one member of the 10,000.

**The history is held to the bytes it holds as well as to its steps.**

* Each step is charged what it keeps that the next version does not. The price counts a text part at what a part is.
* It counts the bytes of the pictures and of the package's parts, each buffer once. One that the next version still holds costs
  nothing.
* It counts the sheet of a page, the sheet of the document, the styles, the masters, the themes (their bytes), the colour and font
  tables, the title and the properties, when a step replaces them.
* The oldest steps are let go while the steps of a direction hold more than 192 MiB. The latest step is always kept.
* An undo past the steps that are left is **refused in words**, and `edit.undo` is disabled with them (likewise `edit.redo`):

```text
the older steps were let go to keep the history within 192 MiB, and nothing before them can be undone
```

* The figure is the 3 GB a drawing is held to, less the model, a save's second model and the render. Two times 192 MiB is 384 MiB of
  the 2.54 GiB the process holds in its worst case. That is 960 MiB of model, the 384 MiB of history, 960 MiB for a save's second
  model, and 300 MiB for the render and the snap reads.

**The work.**

* The shapes of the lists the edit changed are compared by the pointer each is behind. A group costs a pass over its members for the
  box it had, and another for the box it has.
* **The glued ends of the page are found once for the page**, in one pass over its `Connect` rows, whatever the number of groups.
* The cells that read what the refits wrote are worked out **in one commit for the page, within one budget for the whole edit**.

**The window** reads the frame. The selection box and the hit test of a group are the cells' `Width`, `Height`, pin and local pin.
So the box shown after a member's edit is the members'.

**Not changed:**

* A group made of a member turned by another angle than a quarter is refused by the `.odg` writer, with or without this rule. The
  file holds an angle to nine places and a cell thirteen, and the writer holds the box to a trillionth of an inch.
* `shape.place` of a group and of one of its members together puts both pins at the place. The group is then its members' box
  again, so its pin is the middle of that box.
* What the reference application does on a member's edit in a group is not checked: no specification says.

### Members made from a master

**A member that is an instance carries its master's `Geometry` itself, and holds its size and pin as formulas of
its group**. The two are separate, and both are written.

* An instance made by a drop holds only what differs (its pin), which is right on a page.
* **A reader that does not know the master draws an instance nested in a group from the geometry the instance holds, and with none it
  draws nothing.** LibreOffice shows none of a group of instances saved with no copy, and all of them with the copy. The same goes
  for the listed members of a dropped group master.
* DiaCraft keeps LibreOffice drawing grouped stencil shapes.
* So `shape.group` gives each shape it names that is an instance, or stands for a shape of a master by `MasterShape`, a local copy
  of its `Geometry` sections. It copies every section the shape has once its master is put together with it.
* The sections go by `IX`, the rows by `IX` with their `T`, and the cells of each.
* **The members of a dropped group master are given the same when they are listed**.
* **Equal copies are held once.** The instance a drop makes shares what equals its own in the last instance of the same master.
  The drop looks for that one among the 256 shapes before its own. An edit of an instance copies what it writes, so it changes no
  other instance, and a file says the same as if each instance held its own.
* Not written to: the instance of a master on the page, the group made, a shape that inherits no geometry (the group instance of a
  master of several shapes), and a group's members that were members already. An ungroup, a copy and a paste leave the cells as
  they are.

**Against the sample files.** Files hold a section of their own on nested instances whose `Width` or `Height` differs from the
master shape's in 14,336 of 14,506 cases. They hold one at the master shape's size in 11 of 114.

* Where a section is held it holds only `Inh` cells, in 13,918 of 14,347 instances. A resized shape's geometry formulas give other
  results, so their cells are written as `Inh` with the value, and a shape at its master's size has none to write.
* **So the copy writes sections that 103 of the 114 samples at the master's size lack.** It writes constants for the master's plain
  values, and `Inh` cells whose results equal the master's. Whether the reference application minds is not known.
* This is a choice for the readers that are not the reference application.
* **Resized** means that the instance's (or the member's) `Width` or `Height`, found by inheritance, differs from its master
  shape's. Two sizes are equal within a millionth of the larger, or within 1E-6 when both are under 1.
* **That 1E-6 is not the threshold of the cells an instance holds.** The calculation adds an `Inh` cell when a result differs from
  the master's by more than 1E-9 of the larger of 1 and the two.
* So an instance made 1E-7 wider than its master shape is "at its size", and holds the cells the calculation gave it. An instance at
  exactly its master's size holds none until it is grouped.

**A cell is held as the files hold one on an instance.**

* Where the master has a formula the cell is `F="Inh"`, with the result it has on this shape as its `V`. The formula is not copied,
  and what a formula names by `Sheet.<id>` is bound by the instance.
* Where the master holds a plain value, the cell is a local constant with that value and its unit. A cell with no value and no
  formula is not written.
* **Only what is missing is written.** A local row may hold fewer cells than the master's, and `Del` rows and sections hide the
  master's.
* A section, a row or a cell the shape holds already is left as it is. That covers an override, a row it hides, and a row of its
  own. It covers **the `Inh` cells its resize gave it**, and a copy a file or an earlier version made.
* A row or section it hides stays hidden, a row it lacks gets the master's `T`, and rows of a section the shape had stay in `IX`
  order.
* So the effective rows are unchanged, and a reader that does not know the master has all of them. **The drawing does not change.**
* That is tested by pixels. The tests take a group of instances of both built-in stencils, a group nested in a group, and a turned
  and flipped group grouped again. They take instances that hold geometry of their own, one that was resized, a resize afterwards, a
  connector glued to a member, undo, and a save that is read back.

**What a later edit of the master does.** The shape holds the rows and the plain values itself.

* So **a number the master changes in a cell with no formula does not reach it**, and a row the master drops stays.
* The formula of a cell it inherits still does: the cell finds it on the master and is worked out again on the shape.
* **A row the master gains does reach it**, as the shape's section is merged with the master's by `IX`.

**The work is bounded.** One command copies at most 1,000,000 sections, rows and cells in all, counted over the master's `Geometry`
and what the shapes hold before anything is written.

* The largest `Geometry` sections of real files, and a hundred shapes of 600 rows, are well within the bound.
* A `shape.group` that would copy more **is refused in words, and changes nothing**. A drop of a group master whose members would
  hold more lists them without the copy, and is not refused.
* Plans are made 50,000 units at a time.
* The copy is made in the group's own step, and a drop's. No `ID` is given or changed, and [the kept routes](clipboard.md) hold:
  no route is made and no end placed.
* Parts left untouched are saved byte for byte: only the shapes named are written to.

**A member that is an instance holds its `Width`, `Height`, `PinX` and `PinY` as formulas of its group.**

* In the sample files, an instance in a group (`Master`) holds them as local formulas that refer to the enclosing group's own sheet
  by its `ID`, in 14,765 (`Width`), 14,596 (`Height`), 14,777 (`PinX`) and 14,728 (`PinY`) of 16,020 shapes.
* A member of an instance (`MasterShape` alone) does so in 6,022 to 6,232 of 141,440. Their `LocPinX` and `LocPinY` are mostly `Inh`
  or absent.
* `shape.group` writes the four cells to each shape it makes a member that is an instance, or that stands for a master shape.

**The text of the formula is DiaCraft's own**, as the specifications give kinds and never text. The form is the one given for a
formula that scales with a shape: `Sheet.<id>!Width` or `Sheet.<id>!Height` times a constant.

* `Width` and `PinX` are `Sheet.<group>!Width*<factor>`, and `Height` and `PinY` are `Sheet.<group>!Height*<factor>`.
* The factor is the cell's number over the group's `Width` or `Height`, in the shortest decimal that gives the number back. It never
  has an exponent, and a pin at the box's edge is `*0`.
* The group's frame has the box's lower-left corner for its origin, so a pin's factor is its place in the box.
* The cell keeps the number it held as its `V`, so nothing that reads it has another result, and **the picture is the same** (tested
  by pixels). It keeps its unit, `IN` when it had none.
* **A group resized moves and sizes its members by the formulas.** The tests compare the cells of three members, their inherited
  local pins, and the pixels, with those of the same shapes resized one by one.
* A group instance made a member scales its own members, which inherit formulas of it from their master.
* A group is resized by `shape.resize` and `shape.size`, and by an edit of its cells: a write to its `Width` or
  `Height`, or a file's own.

**Where no form is given, the value is kept:**

* (a) A one-dimensional instance: its size and pin are formulas of its ends, and the sample counts are not split by kind.
* (b) `Width` and `Height` of a member turned by other than a half turn. Its width lies along the group's height, or between, and no
  count says which the files tie it to. Its `PinX` and `PinY` are tied.
* The samples point the other way for (b): they hold a plain value for `Width` on 1, and for `Height` on 53, of 16,020 instances in a
  group, while 997 of them hold an `Angle`. So a turned instance almost always holds a formula of its group for its size too. What is
  not known is which axis it follows, not whether it follows.
* (c) A cell that holds a formula of its own, which is data the file holds. **The exception is a formula of exactly the form written
  here that names the group the member has left.** A member grouped inside a group would go on following a group it has left. So
  it follows the group it is in.
* (d) A cell with no number anywhere, a group with no extent (under 1E-9 inch) along the cell's axis, and a factor outside 1E-9 to
  1,000,000. These are hostile numbers, and the formula stays short.
* (e) A guarded cell.

A shape with no master is not touched: **a plain group inside a group, and the shapes with no master, do not follow a resize of the
group**, as the counts are of instances. The group instance of a master of several shapes, which inherits from no one shape, is an
instance (`Master`), and is tied.

**Nothing else is written by this rule.** `LocPinX` and `LocPinY` are not: an inherited cell is left to the evaluation that changes its
result. The geometry is copied.

**The members of a dropped master**.

* The members of a master of one group shape inherit the formulas of their master shapes, and hold no size or pin. That is the
  inheritance rule, and the majority of the sample files: absent or `Inh` on 94% of the members of an instance.
* They hold the copy of their master shapes' geometry.
* The members of a master of several shapes, whose frame DiaCraft makes, hold the four cells as formulas of the group instance, as
  6,022 to 6,232 of the sampled members do. DiaCraft reads those as the members of masters of several shapes, whose pins cannot be
  the master shapes' own, though no count says so.
* A member that is a line keeps its end cells as numbers.

**Ungroup, copy and paste.**

* An ungroup makes the formulas that name the group the constants of their cached values.
* **When the group taken apart was a member of a group, the instances it leaves there are tied to that group**, as `shape.group`
  ties the members it makes, with the numbers they have. A group made of shapes with no master leaves no one tied.
* A copy of a group renames the formulas of its members to the copy.
* **A member copied, cut or duplicated alone** is a shape of the page when it is pasted. **A formula of it, or of anything in it,
  that names a group it leaves is made the constant of its cached value**, as an ungroup makes it.
* The groups above it are noted when it is copied. So taking the original group apart, or deleting it, leaves the copy with no
  `#REF!`, and no name of a shape that is not its group.
* The copy then holds numbers for the four cells and the geometry the member held, and is tied again when it is grouped.
* On another page every cell that names a shape not copied is its number.

**The work** is a fixed number of lookups for each member and each of its four cells, in one write batch, whatever the depth. The
recalculation of grouping more instances takes steps in the ratio of the instances, in the same number of commits.

### Convert to Group

Home, Arrange, Group, **Convert to Group** is also in Developer, Shape Design, Group, and the right-click menu's Group submenu. It
turns an SVG, EMF or WMF picture into a group of shapes that can be edited. It turns each plain shape drawn on the page into a group
with no members. The reference application was never taken apart, so the rules of a picture are DiaCraft's own.

**The command.** `shape.convert_to_group {ids, break_master?, page?}`, label "Convert to Group", ribbon place Home,
Arrange.

* `page` defaults to the first page holding all the shapes.
* The window's `arrange.convert_to_group` runs it on the selection, and selects the groups made.
* Its row is live for any selection but a group alone. What the engine does not convert, it refuses in words.

**What it makes.** Each SVG picture among `ids` is read by the reader a paste uses. That holds whatever made it:
Insert, a drop, File, Open, a paste, or a draw.io, `.odg` or VSDX file.

* It is replaced by one group holding the shapes the reader made, in the SVG's order, its groups kept as groups inside.
* The reader's viewport is laid on the picture's image box, stretched on each axis as the stand-in is, so every shape stands where
  the picture showed it.
* Line weights and text sizes are scaled by the smaller of the two scales.
* The group's frame (`Width`, `Height`, `PinX`, `PinY`, `LocPinX`, `LocPinY`, `Angle`, `FlipX`, `FlipY`) is the picture's.
* A cropped picture gives the whole of its SVG, and a note says that what the crop hid shows again.

**What the picture carried.**

* The group takes the picture's place in the stacking order, its layers, its Shape Data, User and Hyperlink rows, its `Comment`
  cell, its text and its protection cells.
* Glue to the picture moves to the group. A formula of the same page that named it names the group, and one of another page becomes
  the value it had.
* The ties of containers, lists and callouts, and the anchors of comments, move, by the steps.
* Its `ID` is above every `ID` of the page. The media is let go when no other shape shows it.

**One step and the answer.** One undo step, "Convert to Group".

* The answer lists `converted`, and `skipped`: each shape left as it was, with words.
* `notes` says what the reader drew differently, once for each kind, with a count.

**Refusals.** Refused whole, with nothing changed:

* no picture that converts among `ids`, in the words of the first shape;
* an SVG with content that has no editable form ("it stays a picture");
* a picture its reader refuses as broken or too large, or that draws nothing;
* over all the pictures of one call, more than **10,000 shapes** or **100,000 path segments** (the reader's caps for one read), more
  than 1,024 pictures, or more than 64 MiB of them.

Left as they are, and listed:

* a picture of another type;
* a shape that is no picture. With no picture that converts among `ids`, a plain shape is converted instead;
* a picture on a locked layer, one with `LockDelete` (with the words `shape.delete` gives), and one inside a group with `LockGroup`.

A call whose first shape left as it is was left for a Protection lock is refused whole, as every refusal by one is: it ends with how
a lock is cleared. One left for a locked layer, or for being no picture that converts, is refused as a bad call.

**A metafile.** A picture whose bytes are an EMF, an EMF+ or a WMF is converted from the display list the page draws
it from, so the group shows what the picture showed.

* Its frame takes the place of the SVG's viewport. The box, what the picture carried, the one step and the skips are the rules above.
* The shapes are, below.

**An object.** A shape that stands for another program's object is converted by the picture it shows, when that is
an SVG or a metafile.

* The object goes with the picture, a note says so, and one Undo gives it back.
* A VSDX save after it holds no part of the object, unless another shape still names that part. A save after the Undo holds the
  object again.
* An object that shows another type of picture is left as it is.

**Convert to Group on plain shapes.** A plain shape is one that is no picture, group or guide, is in no group, and is
no connector. A line drawn with a drawing tool is one, and stays one-dimensional, with its two ends.

* `shape.convert_to_group` with no picture that converts among its `ids` turns each plain shape named into a group with no members of
  its own, in place.
* It keeps the same `ID`, name, place in the stacking order, cells, geometry, text and style, all in one undo step named **Convert to
  Group**. One Undo gives the plain shapes back.
* A connector, a shape in a group and a group are left as they are, in words that name the case. They are listed in `skipped` beside
  a shape that is converted, and a call that converts nothing is refused in them. The words begin:

```text
Convert to Group takes plain shapes drawn on the page
```

* The reference application was not read for these cases.

**A shape made from a master.** The reference application asks first, as converting such a shape breaks its link to
its master, and so does DiaCraft.

* `shape.convert_to_group` converts it only with `break_master: true`. What the master gave it is written on it: its cells, geometry
  and other sections, its formulas, its text and its style links.
* The link goes, and it becomes a group with no members as a plain shape does, in the same one step. One Undo brings back the
  instance.
* Without `break_master` the shape is left, in words that name it.
* In the window, `arrange.convert_to_group` chosen by the person shows a question, "Break the link to the master?", with OK and
  Cancel. Cancel and Escape change nothing, and the words are DiaCraft's.
* A program on the control channel is not asked: it passes `break_master`, and is refused in words without it.

**A group with no members.**

* `shape.ungroup` of such a group alone is refused: "a group with no members: there is nothing to ungroup".
* `.diacraft` and `.vsdx` keep it a group.
* An `.odg` file holds no group without members. So the shape is written as the plain shape it draws, and the save says so in a
  warning.
* A data graphic put on it draws its items over it (`DisplayMode` 1), as on a shape that was no group. `shape.ungroup` of it then
  follows the data graphic's rule for an ungroup ([data.md](data.md#data-graphics-on-shapes)).

**Not built.** A bitmap, a connector and a shape in a group are not converted.

#### The shapes of a metafile

| Rule | What it says |
|---|---|
| | Each item is one shape, the back one first, with no groups inside. A fill and the line drawn round it at once, with the same path and clip, are one shape. |
| | A path is a shape with the box of the path and no turn, made by the maker the SVG reader uses. Four curves round an upright ellipse are one `Ellipse` row. Lines, dashes and letters take the smaller of the two scales of a stretched picture. |
| | A run of text is a text shape at the place, size, colour and turn the file gives. It keeps the family the file names, and its lines never break. A background is a rectangle behind it. |
| | A bitmap is a picture shape. A PNG, JPEG, BMP or GIF keeps its bytes, and raw pixels and a TIFF become a PNG. The part of the bitmap shown is held as a crop. |
| | A clip, or the edge of the frame, cuts a fill to the area both cover and hides what is wholly outside. Anything else it cuts stays whole and is counted. |
| | The answer's `notes` count what differs, once for each kind. The kinds are a clip dropped, letters moved, text with no letters, a picture that cannot be read, a fill rule, a line's gradient, a slanted picture, and what the reader of the file left out. |
| | A file with no picture to give, one that draws nothing and one past the budgets are refused. Beside the shapes and segments, one call takes 100,000 characters and 256 million pixels out of metafiles. |

An item reaches past a clip when it does so by more than one unit of the frame (a device pixel), or by half a hundredth of the
frame's larger side when that is less.

### Add to Group and Remove from Group

Home, Arrange: **Add to Group** and **Remove from Group** are in the Group menu, in Developer, Shape Design, Group, and in the
right-click menu's Group submenu. The specification says which shapes the two commands are given. The reference application was
never taken apart, so everything else below is DiaCraft's own, and may change when more is known.

**The command.** `shape.add_to_group {group, ids, page?}`, label "Add to Group".

* The shapes are in the same list as the group (the page's, or the members of the group that holds both), so a group is never put
  inside itself. A shape already in the group is refused.
* In the window, `arrange.add_to_group` takes the group selected and the shapes selected with it, and selects the group.
* **With exactly one group among the shapes selected, that group takes the rest.**
* **With several groups, the first group in the order of the selection takes every other shape selected**, the other groups among
  them, which become its members with theirs inside them. That holds even when a loose shape was selected before it. R, G1, G2 gives
  G1, and R, G2, G1 gives G2, as in the reference application.
* The row is grey for any other selection too, and when a shape selected is not beside the group in its list.

**What becomes of them.**

* They become the group's front members, after the ones it has, in their drawing order. The group keeps its place in its list.
* Each draws where it did, in a turned or flipped group too.
* An instance is given a local copy of its master's geometry, and holds its width, height and pin as formulas of the group.
* The group's frame is fitted to its members.
* No `ID` changes, so glue stays. What is held to a guide that goes into the group is released first.
* A container takes what it holds into the group, and a member of a container leaves it.
* A save into an `.odg` writes the change, as it does after Group and Ungroup.

**Refusals.** Refused whole:

* a group with `LockGroup`, and a group inside one;
* a group that is a container of a design;
* a member of a locked container that stays on the page, or of one on a locked layer (in
  [containers.md](containers.md));
* a shape or a member of the group on a locked layer;
* a connector or a line into a flipped group;
* nesting past the group depth limit.

**The Behavior tab** (`shape.behavior`, `shape.set_behavior`, `window.behavior`). Each box is one cell of the
shape's own. A box that no sheet on the way holds reads the root style's value, which the tab shows.

| Box | Cell | Reads and writes | Fits |
|---|---|---|---|
| Show shape handles, Show control handles, Show alignment box | `NoObjHandles`, `NoCtlHandles`, `NoAlignBox` | ticked is 0 | every shape |
| Resize behavior | `ResizeMode` | `group` 0, `reposition` 1, `scale` 2 | a two-dimensional shape |
| Connector can be split by shapes | `ShapeSplittable` | ticked is 1 | a connector or a line |
| Shape can split connectors | `ShapeSplit` | ticked is 1 | a two-dimensional shape |
| Non-printing shape, Add shape to groups on drop | `NonPrinting`, `IsDropSource` | ticked is 1 | every shape |
| Selection | `SelectMode` | `group_only` 0, `group_first` 1 (a cell nobody holds), `members_first` 2 | a group |
| Group data | `DisplayMode` | `hide` 0, `behind` 1, `front` 2 (a cell nobody holds) | a group |
| Edit text of group, Snap to member shapes | `IsTextEditTarget`, `IsSnapTarget` | ticked is 1, a cell nobody holds reads 1 | a group |
| Accept dropped shapes | `IsDropTarget` | ticked is 1, a cell nobody holds reads 0 | a group |

* Every shape but a guide is "every shape". A box asked of a shape it does not fit is refused in words.
* `shape.behavior` lists the boxes that fit each shape under `fits`.
* The dialog greys a box that fits none of the shapes selected. It sends each changed box to the shapes it fits that do not hold the
  value: one `shape.set_behavior`, or one `command.batch` of them when the boxes fit different shapes, named Shape behavior.
* The Interaction style boxes show what the shape is, and are always grey. The Double-Click tab is grey.

**A click** (`SelectMode`).

* Group only: a click selects the group, and no click reaches a member.
* Group first: the group, then a second click the member.
* Members first: the first click selects the member under the pointer, and a second click on that member selects its group. A click
  on the group's box or its own paths, where no member is, selects the group at once.

**Members that a drag does not move** (`DontMoveChildren`).

* A drag that starts on a selected member whose nearest group has the cell on moves nothing. The member stays selected, and the status
  bar says why once.
* The arrow keys, Size & Position, Align and every command move the member as ever. A drag that starts while the group is selected
  moves the group with its members.
* A group inside a held group is a member of it, and its own cell is for its own members.
* The dialog has no box for this cell.

**A drop that joins** (`IsDropTarget`, `IsDropSource`). A shape let go with the pointer inside the box of a group joins
it when the group's `IsDropTarget` and the shape's `IsDropSource` both read 1.

* Of the groups at the page's top level that hold the pointer, the front one that takes drops is meant. A plain group in front of it
  is passed over.
* The window names it as `into_group` on `shape.move`, on `shape.duplicate` (a Ctrl drag) and on `shape.drop` (a master dragged from
  a stencil). So the move and the joining are one undo step, named as the move is.
* With several shapes dragged, those with `IsDropSource` 1 join, in their drawing order.
* A connector, a line and a guide do not join.
* The group wears a mark while the drag is over it.

**What does not join.** A paste, a duplicate with no `into_group`, an arrow key, a typed position, Align and every command
of a program place a shape and never join it, whatever the cells say. A program that wants it uses `shape.add_to_group`.

**The way out.** A member dragged out of its group stays a member, and the group is fitted. Remove from Group takes it
out.

**A container and a group at one place.** The group takes the shape when it is in front of the container at that place,
and a container in front of the group takes it. A shape that joins a group leaves the containers to the group's own membership of
them.

**What a join is.** A shape joins as Add to Group adds it: it draws where it was let go, the group's
frame is fitted, and glue stays.

* What Add to Group refuses, `LockGroup` among it, is refused here too. The shape then only moves, and the answer's
  `notes` say why.
* The answer adds `group` and `joined` when shapes joined.
* A shape in a group, and a group named that is itself in a group, do not join.

**Members as snap targets** (`IsSnapTarget`). The members of a group are snap and glue targets when every group above
them reads 1, and a cell nobody holds reads 1.

* The dynamic grid, the snap targets and the glue to connection points see them.
* A group that reads 0 is one box: its own box, paths and points.
* The members are read once with the shape index, within its cap of shapes, the shapes at the top level first. Every member looked at
  counts, and a cut is said.
* A shape that moves leaves out its members and the groups it is a member of.
* An end glued to a member stays glued.

`DisplayMode` and [where a group's text goes](text.md) (`IsTextEditTarget`). The drawing and the typing read these cells as ever. The tab only
sets them.

**The command.** `shape.remove_from_group {ids, page?}`, label "Remove from Group".

* Each shape named is a member of a group, and goes one level up, just above the group it left. It draws where it did.
* The formulas that held its size and pin to that group become values, and formulas of the next group up when it is still in one.
* A container takes what it holds out of the group with it. A shape that comes out beside a group in a container joins that
  container.
* In the window, `arrange.remove_from_group` takes the members selected, and selects them. The row is grey when no shape selected is
  a member of a group.

**What stays, and the last member.**

* A group left with one member stays a group. The group's frame is fitted to the members left.
* **A group that loses every member it has is deleted in the same undo step, still named Remove from Group**, as in the reference
  application. The last member, or all the members named in one call, go one level up and stand in the place of the group, in their
  order.
* The group goes as Ungroup takes a group away: its own text, geometry and cells go with it.
* A formula that names it becomes the constant of its cached value. A connector glued to it keeps a plain point where
  its end was, and no `Connect` row names it.
* The answer lists the group deleted under `deleted`. One Undo gives the group back with its members in it.
* A member that goes out of a group that stays goes just above it.

**Refusals.** Refused whole:

* a shape in no group;
* a shape that stands for a shape of a master, as it takes its cells from it;
* a member of a container of a design;
* a group holding a shape on a locked layer;
* a connector or a line out of a flipped group.

A member of a group with `LockGroup` is passed over and listed under `locked`, with `says`. A call of only such members is refused.

### The shapes inside a group

`shape.members {id, page?}` lists the shapes directly inside a group. A program that opens a drawing it did not
make can then find them: `select.by_type` lists only a page's top-level shapes.

* The answer's `members` are in the group's order, back to front, each `{id, group}`. `group` says the member is a group itself,
  so a second call with its `id` lists what it holds. A member that is no group holds nothing.
* A group is a shape of `Type` Group, or one with members. A group with no members lists none.
* A shape that is not a group is refused in words, and so is a shape that is not on the page.
* One call reads at most 50,000 members, as many as `select.by_type` reads top-level shapes. `unread` says how many are left.
* It is a query: it changes nothing, is no undo step and is not journaled.

## Delete

A connector that stays when the shape it is glued to is deleted keeps that end as a plain point where it was, and its
`Connect` row goes.

* It is the rule of every delete of shapes, and so of a cut, and of an ungroup (the connector glued to
  the group itself).
* It covers the originals of a shape operation, and `shape.delete` with `connectors: false`.

**`shape.delete` takes along the connectors glued to the shapes it deletes**, the command as well as the window's Delete key.
The reference application's Delete "removes the selection along with connectors attached to it".

* A *connector* here is any shape outside the shapes named, and outside what they hold, that a `Connect` row glues to a shape that
  goes. It may be glued by its begin or its end, and to a shape inside one, a group's member among them.
* They are found in one walk of the page. A page with no such row costs none.
* It is deleted in the same step with its `Connect` rows, its callouts and its comments.
  The containers that held it are fitted again.
* `deleted` counts it, and `connectors_deleted` lists it. One that was named is not counted twice.

**Left alone:**

* a connector the pointer cannot pick, on a locked layer or on hidden layers only. The window leaves it,
  and it stays with that end a plain point;
* a connector with its own `LockDelete`, which stays the same way and is listed under `locked`. In the reference
  application, with the connector-deletion preference on, it stays when its begin shape goes by Delete or Cut. Its `BeginX` and
  `BeginY` become constants, and `EndX` and `EndY` keep their formulas;
* the end of a connector whose shape is not deleted.

**Refused, with nothing changed:**

* a connector that is a member of a locked container, as one named would be;
* **more than 4,096 connectors** glued to what goes, so that what one call takes out stays bounded. The words say to delete some
  first, or to give `connectors: false`.

**`connectors: false`** is the application's option (its Advanced check box) as a parameter of the call. Every connector stays with a
free end, and nothing is saved as a setting. The window has no check box for it.

**The window.** The Delete key sends the selection in `shape.delete`, whose takes the connectors glued to
it.

* A connector the pointer cannot pick (a locked layer, hidden layers only) stays.
* One undo step brings the shapes and their connectors back.
* **On a Mac, Backspace deletes the selection too.** The key a Mac keyboard marks delete sends Backspace, and Delete is Fn+Delete there
  (Forward Delete), which deletes as well.
* It acts only while no text is being edited. With a shape's text or any other text field open, Backspace deletes a character.
* Windows and Linux keep Delete alone, the key the shortcut list names. There Backspace does nothing to the shapes selected.

## Locks

### What a lock does

DiaCraft honours every Protection lock as the reference application does. The locks are read in one
place, as the move locks are.

* **A command a person or a program runs passes over a shape a lock bars, and acts on the rest.** Its answer lists the shapes passed
  over under `locked`, with the words that say why under `says`.
* One shape is named as in "Rectangle.1 is locked against deletion, so it was not deleted". For several, up to five are named with
  why, and a count of the rest.
* **When the locks refuse the whole command and nothing changes, it fails in those words, with no undo step** (How a refusal answers,
  below).
* A lock is on when its value is not 0: the value its formula works out to at that moment, on the shape or inherited from its master
  or the root style. An error reads 0.
* **Every route reads the locks, whoever runs it.** The window, the control channel, MCP and the command line reach one registry.
* **None bars the ShapeSheet**: `sheet.set_cell`, `sheet.set_cells`, `sheet.add_row` and their kin write whatever a lock says. Nor
  does a lock bar a layout, glue or a theme: each follows its own rules.
* The window holds no rule of its own. It sends the commands, and puts the engine's `says` in the status bar once the outermost
  command has ended. A window command such as `arrange.flip`, Delete or Cut ends with the words its engine command answered.

**How a refusal answers.** The rule is "Error only if nothing changed".

* **A command that a lock refuses whole, so that nothing changed** (no undo step, the document as it was), **fails**. The error says
  in words which shapes were passed over, and why.
* **A command that a lock refuses in part, the rest being done, answers Ok**, with `locked` and, where it names the shapes, `says`.
* A command that changes nothing for another reason, as the shapes are already where it puts them, is no refusal, and answers Ok.
* The locks are every lock a command reads: the Protection locks, a locked layer and Lock Container.

So these fail when the locks keep everything:

* `shape.move`, `shape.place` and `shape.align`, `shape.size`, `shape.resize` of several shapes, and `shape.delete`;
* `edit.replace` whose every match left is in a shape on a locked layer;
* `page.relayout`, `shape.autospace`, `shape.autoalign`, `shape.autoalign_space`, `shape.move_off_page_breaks`, `orgchart.layout`
  and `orgchart.relayout` whose every shape is on a locked layer. A layout setting the call asks for is still written, so that call
  is no refusal of the whole;
* `theme.apply`, `theme.color_set` and `theme.variant` when a locked layer or a theme lock refused everything, and nothing at all
  changed;
* a container command that changes nothing, and passes over a container on a locked layer.

A turn, a flip, a format, an ungroup, and the refusals of the layers and of Lock Container, answered so before these did.

**A Cut whose shapes are all kept by `LockDelete` answers Ok** (`cut` 0, `copied`, `locked`, `says`). It still copies, so the
clipboard changed.

* In the window the words are in the status bar (a dialog that is open shows them). The selection is kept, and no dialog opens.
* A `diacraft-cli run` stops at such a step with exit status 1. Through MCP and the control channel it is a failed call.

### The size locks

The cells' documented meanings are these: `LockWidth` "keeps width fixed during sizing", `LockHeight` the same for
height, and `LockAspect` "allows sizing only in proportion". No specification says what a set does with them, so the rest is
DiaCraft's own.

* In a `shape.resize` with `ids`, **a shape with `LockHeight` set keeps its own height, and is sized along its width. One with
  `LockWidth` is the reverse.**
* A shape 2 by 1 inches with `LockHeight`, whose joint box is dragged out to 3 by 4, comes to 3 by 1. With `LockWidth` it comes to 2
  by 4.
* The lock is of the shape's own axis. So a shape turned a quarter keeps the length the page's other axis would give it.
* The shape's middle goes where the stretch puts it, as every shape's does, and as a shape with `LockAspect` did before.
* The cell of the kept size is **not written**. A group whose `Height` is a formula (a class's, of its text) keeps the formula, and its
  pin and its members go by what the formula works out to once the width is written.

**One shape, by `id`** (`shape.resize` with `id`, and the window's handles on a single shape), **reads the locks.**

* A shape with `LockHeight` is sized along its width, and its `Height` is not written. A formula in it stays: a group made of
  compartments keeps the sum of theirs. `LockWidth` is the reverse.
* The pin is held where it is along a kept axis. A text that wraps differently in the width it takes moves nothing of the shape.

**A shape with both locks, or with one of them and `LockAspect`, is left alone.**

* It is neither sized nor moved, and its box still counts in the joint box the others are stretched from.
* It is listed in the result's `locked`, which lists only the shapes left alone.

**In the window the handles of the box round several shapes draw each shape as the release leaves it.**

* The middle goes where the stretch puts it, a kept axis by 1, and a shape locked in proportion by one factor. The angle is kept, and
  a shape left alone stays where it was.
* The dashed box is the box that holds them once they have gone.
* **When every shape is left alone, the handles take no press**, as the release would only be refused in words. A press there is what
  lies under it, as for a handle one shape's lock bars.

**A connector with `LockWidth` or `LockHeight` is left alone too.** It has no other axis to size, and a stretch that is not the same
on both axes would change its length or its direction. **So is a line or connector with `LockBegin` or `LockEnd`**: a
stretch would move the held end.

**A shape with `LockAspect` alone is stretched by the same factor on both axes**, the geometric mean of the two.

When every shape named is left alone, the resize is refused in words, and nothing changes:

```text
the shapes are locked against sizing (LockWidth with LockHeight, or either with LockAspect, or either on a connector): shape ...
```

Where a locked end of a line is one of the reasons, each shape is named with its lock, as for the ends below.

`shape.resize` with `id`, `shape.size` and the window's handles of one shape read the locks too. A locked shape's grey
handle bars are not drawn.

**The size locks.** `shape.resize` with `id` (the window's handles of one shape), `shape.size` (Size & Position's Width and
Height) and Restore Default Size honour `LockWidth`, `LockHeight` and `LockAspect`, as `shape.resize` with `ids` does.

* **A locked axis keeps its length and is not written, and the other takes the length asked for.** A shape 2 by 1 inches with
  `LockWidth`, dragged by a corner to 3 by 4, comes to 2 by 4. With `LockHeight` it comes to 3 by 1, and the pin is held along the
  kept axis.
* **`LockAspect` alone sizes both axes by one factor.** That is the factor of the axis that changes when only one does: a shape 2 by
  1, dragged by its right side to 3 wide, comes to 3 by 1.5. Else it is the geometric mean of the two.
* Along each of the shape's own axes, the edge the box asked to keep stays: the side or corner pulled moves. An axis the box does not
  change grows about its middle.
* **Both size locks, or either with `LockAspect`, refuse a size that differs**: "Rectangle.1 is locked against sizing (LockWidth and
  LockHeight), so it was not sized".
* **A lock that leaves nothing to change refuses it**: a side drag along a locked width.
* `shape.size` sizes the free shapes, and lists the ones a lock changed or passed over. It fails when the locks leave it nothing to
  size. With `LockAspect` it takes the factor of the length given, on both axes.
* Restore Default Size refuses against a size lock.
* A layout's resize (a container's fit, a list, a swimlane) reads a lock only for a size that is a formula.
* A value of 11 locks as 1 does.

**In the window, a sizing handle that a lock leaves nothing to change by takes no press.**

* With `LockHeight` that is the top and bottom handles, with `LockWidth` the left and right ones, and with both a corner as well. With
  `LockAspect` and either of them it is all eight.
* The press goes on to what lies there without the handle, a move of the shape, and the pointer shows no sizing arrow over it.
* The handles are still drawn, and the grey bars are not.
* Where the handles of a small shape overlap its middle, the sizing handle takes a press there before the shape does.

**The drag shows what the release leaves**, by the rule `shape.resize` with `id` writes.

* A kept axis keeps its place and length. So a corner of a shape locked in height widens it and keeps its height.
* A shape locked in proportion alone is shown sized by one factor: the side or corner pulled moves, and the other axis grows about
  its middle.
* The status bar gives that size.
* The box asked for is still what the release sends, so the engine's words ("sized as asked") still come.

### The move locks

DiaCraft honours `LockMoveX` and `LockMoveY` everywhere, as the reference application does. A drag, the arrow keys,
Size & Position and `shape.move` do not move a locked shape on its locked axis, and they say so in words. A locked member of a
container that moves is held too, and one inside a group still moves with its group.

* **A move a person asks for does not move a shape on an axis its `LockMoveX` (left and right) or `LockMoveY` (up and down) holds. The
  other axis moves as asked.**
* The moves are those of the shapes named by `shape.move` (a drag in the window, the arrow keys, a program), `shape.place` (Size &
  Position's X and Y), `shape.align`, `shape.distribute` and `container.attach_edge`. Each goes through the one rule.
* **`container.attach_edge` attaches a held shape that lies at the edge**, within 0.1 inch on paper on the held axis, and writes no
  place on that axis. One that lies farther off, or past the end of the edge, cannot be put there. It is refused in words that name
  the lock, and nothing changes ([Attach to Container Edge](containers.md)).
* In the reference application a shape 0.05 inch off was attached and one 0.75 inch off was not. The number between is DiaCraft's.
* A shape at (2, 3) with `LockMoveX` 1, moved by (3, 1), comes to (2, 4). With `LockMoveY` it comes to (5, 3), and with both it stays.
* The axes are those of the frame the shape's pin is in. That is the page's for a shape at the top of the page, and for a member of a
  group that is not turned or flipped. It is the group's for a member of one that is.
* **A cell an axis holds is not written**, so a formula in it stays.
* A lock is on when its value is not 0: the value its formula works out to at that moment, on the shape or inherited from its master
  or a style. `IF(Width>2.37 in,4,0)` holds a shape 3 inches wide, and frees one 2 inches wide.

**The answer** lists under `locked` the shapes a lock held on an axis the move asked for. An arrow up is not held by `LockMoveX`. It
says why under `says`:

* one shape by its name: "Sheet.4 is locked against moving left and right, so it moved up or down only", or "... in any direction,
  so it was left where it was";
* several by up to five names with their axes, and a count of the rest.

**A move that the locks hold to nothing changes nothing, and fails**: an error in the same words, and no undo step. A move that moves
nothing for another reason (a move by nothing, a shape already at the place) is no refusal. A move of several shapes moves those it
can.

**A member of a container that moves is held by its own locks.** This is what the reference application does with `LockMoveX`, and
DiaCraft does the same with `LockMoveY`.

* **The container carries a member only on the axes the member's own locks leave free.** A container moved by (1, 0.75) takes a member
  with `LockMoveX` along by (0, 0.75), and one with both locks stays.
* **The member stays a member**, wherever it then stands. The container keeps its size, and goes on carrying the member on the free
  axis.
* **It never goes farther than the container went.** A container that its own lock holds left and right holds its members so too.
* **A container in a container goes by its own locks**, and what it holds goes as far as it went, by its own locks again.
* A shape attached to an edge goes by the same rule. A callout goes as far as the shape it is tied to.
* The answer's `locked` and `says` name the shapes named only, not a member that was held.
* This holds for the moves above and for the commands of the Position menu: Auto Align, Auto Align & Space, Auto Space and Move off
  Page Breaks.

**What goes whole, whatever its locks:**

* the members of a group that moves, as a member's pin is in the group's frame and is not written;
* the items of a list that moves, such as the rows of a UML class, as the list lays them out;
* the lists, lanes and phases of a flowchart or a pool whose frame moves, so that it stays whole;
* what stands in a lane that is added, moved, turned or sized: the flowchart lays its lanes out, and moves what they hold with them.

**What is not a person's move reads no lock:**

* a connector's end that follows the shape it is glued to;
* a shape held to a guide that moves;
* the layouts: the org chart's layout and arrangement, Re-Layout Page, and a container's list and fit. Auto Space and Move off Page
  Breaks read none of the shapes they place, and those of the members they carry along;
* AutoConnect placing the shape it made, a drop and its snap, and a paste;
* a resize, a turn and a flip, and a write in the ShapeSheet, as a lock never bars the ShapeSheet.

Auto Align is the one layout that reads the locks of the shapes it places.

**A shape a move leaves where it is has not arrived anywhere.** In a move of several shapes it joins no container and no classifier
list, sits in no wall, and joins no duct, as a move of it alone changes nothing. It is still one of the shapes the move names, for
what the others are to it.

**The window holds no rule of its own.** A drag sends the move.

* **While the drag is on, the ghost of each shape goes only along the axes its locks leave free, and not at all when both hold.** The
  engine's rule is read once for the drag, so the ghost shows where the release puts the shape.
* The snap's marks along an axis that no ghost moves on are not drawn. A copy-drag takes no lock.
* **`ui.inspect`'s `drag.delta` is the distance the release sends**: the pointer's, snapped. `shape.move` holds each shape by its own
  locks, and says why.
* **`drag.locked` lists the shapes a lock holds in it**, each with the distance its ghost goes. A shape no lock holds goes `delta`.
* The arrow keys send `shape.move` with `snap.nudge`, and the status bar shows the answer's `says`. Size & Position shows them under
  the field.

A lock comes from a file, a master or a stencil, from the Protection dialog, or from `shape.protect`.

### Turns and flips

`LockRotate` "bars turning a flat shape by handle or quarter-turn command".

* **A shape with `LockRotate` set is left alone by `shape.rotate`.** It is neither turned nor moved by a turn of a set.
* Its box still counts in the joint box the others turn about: the middle of the box that is drawn.
* It is listed in the result's `locked`. When every shape named is locked the turn is refused in words, nothing changes, and it fails:

```text
the shape is locked against turning (LockRotate): shape ...
```

* A one-dimensional shape is held to it as any other. A turn and a flip pass it over for `LockWidth`, `LockBegin` and `LockEnd` too.

**`LockRotate` and flips.** The lock takes flips in.

* **`shape.flip` (Flip Horizontal and Flip Vertical) leaves a shape with `LockRotate` alone**, as `shape.rotate` does.
* Its box still counts in the joint box the others are flipped about, and it is listed with words.
* A flip of only such shapes is refused in words. It fails, as every command whose whole is refused does.
* `shape.rotate`'s answer says why too.
* A turn or a flip of a group carries a locked member, as a lock governs the shape that holds it.
* A line's `LockRotate` does not hold its ends: dragging its end turns it. Its `LockWidth` does.

Is, named here so that each lock has a rule. `shape.rotate` and `shape.flip` leave a line with
`LockWidth`, `LockBegin` or `LockEnd` alone as they leave one with `LockRotate`. Its box still counts in the joint box, and `locked`
names it by its own lock. A call with only such shapes is refused in words. Glue still moves its ends, and a group's turn carries
it.

### The ends of a line

**An end whose `LockBegin` or `LockEnd` is set is not moved by a person's command, and neither end of a line whose
`LockWidth` is set** moves: the line keeps its length and its direction.

* That refuses in words a drag of the end (`connector.reconnect`, to a place or onto a shape to glue it).
* It refuses Size & Position's Begin X, Begin Y, End X and End Y (`shape.set_end`), and its Length (`shape.set_length`, which moves the
  end that is not glued). The words are these:

```text
Dynamic connector.1 is locked against moving its begin point (LockBegin), so its begin point was left where it is
```

* A resize of several shapes passes such a line over, and a turn and a flip do.
* Dragging a vertex of a drawn line is refused where it would move a held end. An end that stays where it is, is not moved.
* A command that takes the ends away is refused in the same words: a second segment makes a drawn line two-dimensional
  (`shape.vertex_add`, `shape.draw` with `continue`, `shape.close`).
* **Glue still moves the ends.** A glued end follows the shape it is glued to, whatever its lock.
* A move of the whole line is a move, held by `LockMoveX` and `LockMoveY` only.

### The delete lock

**`LockDelete`.** **`shape.delete` (the Delete key) and `edit.cut` do not remove a shape with `LockDelete`**, and remove the
rest.

* **A whole group is removed with its members, even a member with `LockDelete`, in one undo step.**
* **A shape with `LockDelete` selected by itself, a member inside its group or a shape at the top of the page, is not removed, and
  makes no undo step.**
* In a mixed selection the free shapes are removed in one undo step. The locked ones stay: a group with its own `LockDelete` stays
  with its members.
* **A delete that the locks leave nothing to remove fails** in those words, with no undo step.
* **A cut that the locks leave nothing to remove answers Ok** (`cut` 0, `copied`, `locked`, `says`), and makes no undo step. It still
  copies, so the clipboard changed.
* **Either keeps the selection.** One that removes some shapes drops only those from it, as the reference application does for a
  locked member selected alone. That holds by the system clipboard too (Ctrl+X in a window with one).
* **A cut copies every shape named to the clipboard, with all it holds, locked or not.** `copied` counts them. It removes only what
  Delete would, as the reference application was seen to do: "Cut on a locked shape removes nothing, but still copies to the
  clipboard".
* The answer's `says` names the locked shapes that stayed. The window puts it in the status bar as a short note that blocks nothing,
  and no dialog. The reference application shows nothing.

**Containers and lists.**

* **A container or a list kept by its own `LockDelete` still gives up the free shapes it holds**, removed in the same undo step as the
  rest. The note names the container that stayed.
* As seen in the reference application, a list with its own `LockDelete` 1, deleted or cut alone, stays with its own members, and its
  items go. One undo step gives all back.
* What it gives up goes through the same locks as the shapes named. One with its own `LockDelete` stays, and is listed with it. One on
  a locked layer refuses the command, as a container's member would. A locked container (Lock
  Container) gives up none.
* A cut still copies the container with all it holds.

**A container goes with every member that has no `LockDelete`, at every depth, and its members with `LockDelete` stay**, as seen in
the reference application.

* That holds by `shape.delete`, the Delete key, `edit.cut`, Ctrl+X and Home › Cut alike, also when the locked member is the only one.
* It is one undo step, and nothing is selected after but a locked shape that was selected by itself.
* A locked member that stays is listed under `locked` though nobody named it, and the note names it and never the frame.
* Its cells stay but for the tie that named the frame, and it joins no other container.
* A frame inside with its own `LockDelete` stays, and gives up its free members, but not when Lock Container is on for it. A
  cross-functional frame's lock is apart.
* A group is not a container: it goes whole. Lock Container on a frame that goes changes nothing.
* The layer locks, the connectors, the callouts and the data graphics follow only the shapes that go.

**A list selected itself that has a locked item and a free one, such as the lanes of a Swimlane List, stays with its locked items, and
its free items go**, as seen in the reference application.

* It is one undo step, by the Delete key and Cut alike. The list stays selected.
* The answer lists the list ("holds ..., which is locked against deletion"), and then each locked item.
* A free item takes the free shapes it holds. A locked item keeps all it holds, and a shape in both stays.
* The lanes close the gap. So a locked lane on a locked layer after the one that goes refuses the
  whole step ("laid out").

**Every other list that holds a shape with `LockDelete`, selected itself, stays whole.** That covers the only item locked, all items
locked, and Lock Container on the list, as seen in the reference application.

**A flowchart's list of lanes selected itself, with no locked lane, and a locked shape standing in a lane while another lane holds none,
stays with no lane left.** Every lane goes with its free shapes, and the locked shape stays.

* As seen in the reference application, that holds by the Delete key and Cut, in one undo step, and the list stays selected.
* The locked shape's cells stay but for the ties that named what went. The note names the list, and then each locked shape.
* DiaCraft bounds it, as far as no reading says: the locked shape stands in a lane itself, holds no shape of its own, and is not a
  line.
* The list has no Lock Container, and neither it nor the frame is on a locked layer. No other shape of the flowchart is selected. It
  is no BPMN pool.
* Every other such case stays as it was. The frame selected is a flowchart asked as one, below.

**A container selected itself, such as a Cross-Functional Flowchart's frame, goes with a list that keeps a locked item, and with its
free items. The locked items stay on the page, in no list and no frame.**

* That was seen in the reference application for a flowchart's frame with one locked and one free lane, by the Delete key and Cut.
* DiaCraft makes it so when every list in it that holds a locked shape stands in the container itself, and is the case above. No
  locked item may hold a shape, and no list in the container may be selected with it.

**After a container that is no flowchart's frame and no pool's goes round a classifier list and its items, the one locked item that
stayed is selected**, as seen in the reference application by the Delete key and Cut.

* The container was selected alone, and holds a list typed `List` and each of its items.
* The list had exactly one locked item, which is the one shape that stays.
* Neither the container nor the list is under Lock Container, or on a locked layer.
* `shape.delete` and `edit.cut` answer it under `selected`. The window selects it, by the Delete key, Cut and Ctrl+X alike.
* In every other case nothing is selected after but what the person had selected and the locks kept. That was seen for a
  flowchart's frame, a pool's frame and a container round shapes.

**A Cross-Functional Flowchart asked as one loses everything but what is locked**, as seen in the reference application. That holds by
`shape.delete`, the Delete key, `edit.cut`, Ctrl+X and Home › Cut.

* It is asked by its frame selected with nothing else of the flowchart, or by Select All (the frame with every shape inside it).
* The frame, both its lists, the lanes and the phases go with every shape inside. A locked lane, a locked phase, and a locked shape
  standing in a lane stay.
* With the frame alone, a locked lane keeps all it holds: its free shapes, and free containers with their shapes. Nothing is selected
  after.
* With Select All, a locked lane keeps its locked shapes alone, and what stays stays selected.
* What is selected outside every flowchart goes by its own rules beside it, and each flowchart of the page is asked by itself.
* Lock Container on the frame changes nothing in what its delete takes.
* `locked` lists the shapes that stayed for their own lock, not the free shapes a locked lane keeps. `says` names them, and neither
  the frame nor a list.
* One Undo gives back all, and a Cut copies the frame with all it holds.

What no reading covers stays as built, by the Delete key and Cut alike:

* for the frame alone and for Select All: a list of lanes or of phases with its own `LockDelete`, Lock Container on the list of lanes,
  and the frame or the list on a locked layer;
* also a flowchart of one lane with a locked shape in it, and a locked shape deeper than a free lane, holding shapes, or a line;
* also a locked phase with a locked shape in a free lane, a line a locked lane holds, and a locked shape the frame holds in no lane;
* for the frame alone: a locked lane with a locked phase;
* for Select All: every lane locked, a container a locked lane holds, a free container or line in a free lane, and a free shape the
  frame holds in no lane.

A BPMN pool is not asked so. In those cases the rules of a frame that holds a list apply as built, a locked lane keeping the shapes
that stand in it, as seen in the reference application.

**A BPMN pool deleted or cut by its frame goes, whatever it holds**: no lock inside it keeps the pool. That was seen in the reference
application for a locked lane, empty or with a free rectangle in it.

* A lane with `LockDelete` stays where it is, with all it holds, in no list and no frame.
* The frame, its lists and every other lane go.
* A locked shape in a lane that goes stays alone where it stood, with only the ties that name shapes that went taken out, as seen in
  the reference application.
* So does a locked shape in a container that stands in that lane, where the container goes, and a locked shape that is in no lane.
* `locked` lists each locked lane that stayed (not its free shapes), and each locked shape that stayed.
* Nothing is selected after, it is one undo step, and a Cut copies the pool with all it holds.
* It holds when no other shape of the pool is selected, and neither the frame nor the list of lanes keeps what it holds (Lock
  Container, a locked layer). The list of lanes has no `LockDelete`. Otherwise the pool is asked as any container is.
* The frame with its own `LockDelete` stays, as any container does.

**In every other case a container stays whole**, naming the locked shape.

* That covers every item of a list locked, or the only one, but for a flowchart asked as one and a pool deleted by its frame.
* It covers a locked shape in a free lane that no rule above reads, and a list deeper than the container itself.
* It covers a container selected with a list in it, but for a flowchart asked as one. There the list's own rule takes the free lanes,
  and the frame, the list and the locked lanes stay.

**The frame and its list of lanes selected together, and nothing else, with one locked lane and every lane empty, are an exception:
everything goes but the locked lane, and nothing is selected after.**

* That was seen in the reference application for the Delete key and Cut.
* It holds when the frame, the list and the list of phases have no `LockDelete`, neither the frame nor the list of lanes keeps what
  it holds, and it is no BPMN pool. How many free lanes and phases there are is not asked.
* It stays as built when a lane holds a shape, two lanes are locked, a phase is locked, or more shapes are selected. It stays as built
  when the frame is selected with the list of phases.

A locked phase and a locked item of any other list follow the container's rule: the kind of list and container is not asked. A list
with its own `LockDelete` keeps its locked items while the container goes. A list with no locked shape goes with all it holds, and a
list kept by its own lock gives up its free items.

**A flowchart's list of lanes so kept, selected with no other shape of the flowchart, keeps its locked lanes with all that they hold**,
as seen in the reference application.

* A free shape in a locked lane stays, in one undo step with the free lanes that go.
* The answer lists the list and its locked lanes.
* With a locked layer on the frame it does what it did before, and so do a frame selected, a list selected with a lane, and an
  ordinary container with its own lock. The frame's Lock Container is inert.

**A flowchart's list of lanes with no locked shape, selected itself, takes the whole flowchart with it**, as seen in the reference
application.

* The frame, the list of phases and the phases go in the same undo step, by the Delete key and Cut alike. Nothing is selected after,
  and nothing is said.
* A Cut copies the frame with all it holds, so a paste makes the flowchart again.
* The frame stays when its own `LockDelete` is set, when it or a phase is on a locked layer, or when it stands in a container.
* It stays when it holds a shape of its own besides the two lists, or when a phase or the list of phases is locked.
* It stays when it is a BPMN pool's frame, told by DiaCraft's own row or by the category `Pool`.
* It stays when the list holds no lane.
* What the lanes hold and what else is selected are not asked, and a flowchart with no phases follows the same rule.
* Lock Container on the frame changes none of this.
* A lane selected alone follows the container's rule.

**What goes** is one exact set, worked out in one place: the containers are not asked again. A locked member of a group does not keep
the group: the group goes whole. Shape operations refuse a locked operand.

**A connector that would take along, and that has its own `LockDelete`, stays.** As seen in the reference application, with
the connector-deletion preference on, a connector with `LockDelete` 1 stays when its begin shape goes by Delete or Cut. Its `BeginX`
and `BeginY` become constants, and `EndX` and `EndY` keep their formulas.

* Its glue to the shape that goes is dropped with that shape, so its end is a plain point where it was.
* It is listed under `locked` with the shapes named that stayed.

**A command that deletes shapes to make them again refuses whole, in words, a shape it would delete whose `LockDelete` is on, with
nothing changed.**

* That covers `calendar.configure`, `gantt.chart`, `gantt.task` and `timeline.configure`, for the parts they draw again.
* It covers a data graphic drawn again over its old members, and `data_graphic.remove` of a design graphic.
* It covers `container.disband`, whose frame goes. It covers `container.style` and `container.heading` of a container that wears a
  design, for the parts they draw again ([containers.md](containers.md)).
* It covers Change Position Type and `orgchart.change_family`, for a position they make again.

### Selection, format, data and group locks

**`LockSelect`.** **While the drawing's Protect Document protects shapes** (its settings hold `ProtectShapes` 1, kept from
the file), **a shape whose `LockSelect` is set is not selected.**

* A click, a rubber band and Select All in the window pass over it.
* So do `select.by_type` and `select.by_region`, whose answer counts them under `protected`.
* With the box off the lock bars nothing. Most locked shapes in the files are in drawings that do not protect shapes.
* The engine answers which shapes may be selected, every shape at any depth, and walks nothing while shapes are not protected. The
  window reads that answer into its scene.
* A program's `edit.select` with `ids` selects what it names, as for a shape on a locked layer.
* DiaCraft has no Protect Document dialog: the box comes from a file.

**`LockFormat`.** These pass over a shape with `LockFormat`, a group with it included, whose members are not formatted
through it:

* `shape.format` (fill, line, corners, transparency) and `text.format`;
* `shape.shadow`, `shape.reflection`, `shape.glow`, `shape.soft_edges`, `shape.bevel` and `shape.rotation_3d`;
* `shape.sketch`, `shape.gradient` and `shape.quick_style`.

**`container.style`, `container.heading`, `swimlane.style` and `swimlane.rotate_label` are no formatting for this lock**, as in the
reference application. They go through for a container, a lane or a frame that holds it, and the shape keeps the lock.

The Format Painter's paint is a batch of these commands, refused whole for such a shape. A member reached through a group follows only
`LockFromGroupFormat`. A theme follows its own locks. A colour typed into `FillForegnd` in
the ShapeSheet is written.

**`LockCustProp`.**

* **Define Shape Data (`shapedata.define`) is refused for a shape with `LockCustProp`**: no field is added, taken away or redefined.
* **A value is still entered** (`shapedata.set`, the Shape Data window), as the lock "does not stop a field's value being changed".
* A row added to the `Property` section in the ShapeSheet is written.
* **Shape data sets follow the same lock**. `shapedata.set_apply` and `shapedata.set_delete` are refused
  whole when a shape they would change has `LockCustProp` on.

**`LockGroup`.**

* **A group with `LockGroup` is not taken apart.** `shape.ungroup` passes it over, and lists it. Nor is a group inside one taken
  apart, as that would change the locked group's members.
* **A member of it, at any depth, is not deleted or cut** (selected inside the group), **and no shape operation consumes it.**
* **Members of it are not grouped apart.** `shape.group` of them is refused whole, as a group is one act.
* **The group itself is deleted**: the lock does not bar deleting the group.
* **`LockDelete` does not bar taking a group apart**, as in the reference application. Ungroup and Remove from Group read
  `LockGroup` alone: a group with `LockDelete` is ungrouped, and goes away with the last member taken out of it, without a word.
* Add to Group and Remove from Group read the same lock.

**`LockFromGroupFormat`.** **A format given to a group passes over a member with `LockFromGroupFormat`, and what that
member holds**, in the walk of the members. The member named by itself is
formatted. A red fill given to a group of two leaves the locked member as it was, and a blue fill given to that member makes it blue.

**The other locks.**

* `LockTextEdit` is read where a text is opened.
* `LockVtxEdit` is read by Subtract, Fit Curve, the Edit Points commands, and `shape.draw` with `continue` and `shape.close`.
* `LockCrop` has no command to bar: DiaCraft has no crop command.
* `LockCalcWH`, `LockReplace` and the theme locks are read by [the local theme of a shape](themes.md) and the group and change rules.
  `LockCalcWH` also keeps the box of a path that is edited, gone on from or closed.

### Setting the locks

A person can set the Protection locks. **`shape.protect` sets and clears the 25 locks of the `Protection` section on
the shapes it names, and `shape.protection` reads them.**

* A lock is on when the value its formula works out to is not 0: its own, its master's or the root style's. An error reads 0.
* A lock is written on the shape itself as the value 1 or 0, so a 0 outranks a master's 1. It is written only where the shape reads
  otherwise.
* A call that changes nothing is no undo step, and one that changes something is one, `Protection`.
* A lock whose formula is guarded is kept and listed in `guarded`. The others are written.
* A shape not on the page refuses the whole call.
* The catalogue lists the 25 cells as plain numbers, so `sheet.set_cell` makes one on a shape that holds none, as the ShapeSheet
  window does.

**The Protection dialog** (Developer, Shape Design, Protection; `window.protection`) shows 19 boxes in two columns, each read top
to bottom:

* the left column: Width, Height, Aspect ratio, X position, Y position, Rotation, Begin point, End point and From replacement;
* the right column: Text, Format, From selection, From deletion, From group formatting, From theme colors, From theme effects,
  From theme connectors and From theme index.

When the dialog is narrower than 400 points, the boxes stand in one column, in the same order.

An older list has no From replacement, so its 18 boxes are 19 here.

* Each box is ticked, clear or mixed, as the shapes selected agree, with All and None.
* OK sends one `shape.protect` with the boxes changed.
* None leaves the six locks that have no box as they are: `LockCalcWH`, `LockCrop`, `LockCustProp`, `LockGroup`, `LockVariation` and
  `LockVtxEdit`.
* Setting a lock is not enforcing it. What each lock stops is the rules above: and.

**Not built.** The rest of the Protection and behaviour cells (`Change Shape Behavior`, `Events`, `LockNoSelect`) is not built.

## Change Shape

Home, Editing, **Change Shape**: the shapes selected are replaced by the master picked, and keep what they are. The reference
application was never taken apart, so the rules no specification or reading settles are DiaCraft's own.

* `shape.change` takes at most 512 `ids`, and `master` as `shape.drop` takes it.
* `changed` lists the `ID`s the shapes take, and `renumbered` each beside the `ID` it replaced. `glue` names the shapes
  by the `ID`s they take.
* For a master of a stencil opened from a file, the answer also has `stencil`, `master_added`, `copied` and `notes`, as `shape.drop`
  gives them. `master` is the `ID` the master has in the drawing.
* One undo step, and none when no shape changed. It is enabled while the document's `DocLockReplace` is off.
* The window's `arrange.changeShape {master, stencil?}` sends `shape.change` of the shapes selected, on the page they are on. The
  selection takes the result's `ID`s in its order, and a shape left as it was stays selected.
* What was left as it was is said in the status bar. The command is greyed out with nothing selected.

### Which shapes change

A two-dimensional shape is changed only to a two-dimensional master, and a
one-dimensional one only to a one-dimensional master. A connector holds all four of `BeginX`, `BeginY`, `EndX` and `EndY`, by
inheritance.

* **A shape that cannot be changed is skipped and listed with its reason in `skipped`, and the others are changed.** A mixed selection
  changes the shapes that fit, as picking a master does.
* Skipped are a guide, a picture, and a member that stands for a shape of its group's master (`MasterShape`): change the whole shape
  or ungroup it first.
* So is a group that holds shapes of the person's own, as a master would replace them: change the members or ungroup it first.
* So are a shape with its `LockReplace` on, a shape of the other dimension, a shape whose nesting would pass 90 levels with the
  master's members, and a shape with more than 1,024 data rows.
* **A selection with nothing to change is refused in words**, with the first reason.
* A shape that is an instance of the master already is `unchanged`.

`DocLockReplace` greys the command out and refuses it, and `PageLockReplace` refuses it for the page.

* A master whose own `LockReplace` is on cannot be changed to, and the rule holds for the master the shape has too ("as old or `new` shape").
* A shape's own `LockReplace` skips the shape.
* The page's lock alone is enough: a shape whose lock is 0 is refused too.

### The shape's `ID`

**The result is a shape with an `ID` of its own: the next one free on the page**, and the old `ID` is gone. The next free
`ID` is above every `ID` on the page and every one the session has given there, so an old `ID` is never given again.

* Several shapes changed at once take their `ID`s **in the order `ids` lists them**: the order of the selection.
* The window sends its selection in the order the person made it: a click, and then each Shift+click or Ctrl+click. A selection made
  at once goes in its own order.
* Each keeps its old shape's place in the drawing order. The answer's `unchanged` and `skipped` follow the same order.
* A group master's members take the `ID`s after their shape's.
* A shape skipped or unchanged keeps its `ID`.
* The answer's `renumbered` names each `ID` given beside the old one, and the window selects the result.
* One undo gives back the old shapes, with their `ID`s and everything below.
* The Org Chart family switch is no Home, Change Shape, and keeps the `ID`s.

**What reached the old shape by its `ID` reaches the result, in the same edit.** This was seen in the reference
application for glue, formulas, ties, comments, and the shape's own text, fill and data.

* The page's `Connect` rows follow: as the shape glued to, and as the connector for a changed connector.
* Every formula of the page that names the shape by `Sheet.<id>!` follows, found in one walk of the page. That covers the glue of
  connector ends (at a point, to the whole shape or along a line) and their triggers.
* It covers the `Relationships` ties of the containers, lists and callouts the shape was in or held, on both sides, each call in its
  order. It covers fields, data graphics and the members of its group.
* A formula of the page that names its own page by `Pages[...]` follows too.
* An end at a point goes to the point gives. An end glued to the whole of the shape stays glued to the whole of the
  result, a drawn shape of no master too.
* The anchors of its comments follow.

**A formula of the page that named the shape by name names it by the result's name**: `Rectangle!Width` becomes `Ellipse!Width`. That
holds where the name reached it.

* A name is looked for among the peers of the shape whose formula it is, by `NameU` or else `Name`, and the first peer of that name
  wins.
* A `<name>.<id>!` reference reaches the peer whose whole name is `<name>.<id>`, whatever its `ID`, as a second instance of a master
  is named. Else it reaches the peer of that name and `ID`.
* **A qualifier is read as the calculation reads it.** The names of all its segments, joined by points, are the name, so
  `'Big disc.v2'!`, `Big disc.v2!` and `A.B!` are told alike.
* The name before the last point, and the digits after it, are the name and the `ID`. `Big disc.v2.7!` is the shape named "Big
  disc.v2" of `ID` 7, and a name that keeps its quotes has the `ID` inside them: `'Big-disc.v2.12'!`.
* **An instance with no name of its own** is read by its master's stem and its `ID` (`Disc.7!`), when no shape is read by the whole
  name or by the name and `ID`. It **is named by `Sheet.<ID>!`** with the `ID` it takes, as the change may give it another master,
  and so another stem. A picture a group replaces is named the same way.
* A name written `Pages[<this page>]!<old name>!` follows too, looked for among the shapes of the page's top level.
* A `<name>.<id>!` reference that read the shape by its name and `ID` takes the `ID` given where the name stays. One that read it by
  its whole name keeps reading it while the name stays. Either names the result's name where the shape took one.
* **A name is written as it reads back**: bare where it is a word, or a word, a point and digits. The whole name is read first, so
  `Step.3!` reads the shape named so, whatever its `ID`. Else the name is written in single quotes.
* It is written as `Sheet.<ID>!` where what would be written reads another shape: another shape holds that name, or that name and
  the `ID` as its whole name, or the name is `ThePage`, `TheDoc`, `Styles` or `Sheet.<number>`.
* A `<name>.<id>!` reference that read another shape by that shape's whole name is not changed.

Formulas that are read before the change:

* **A formula of the shape's data, and one a `ReplaceCopyCells` list carries, is read before the change, and written after the `ID`s
  are given: it names them too**, by `ID` and by name.
* **A formula of another page that named the shape through `Pages[...]`, by `Sheet.<id>` or by name, is made the constant of the
  value it had.** No reference and no error is left.
* The page is named as the calculation finds it, by `NameU` or `Name`, and a number by `NameU`. That is the same as for a cell that
  names a shape that went. One with no value of its own keeps its formula.
* A reference by name, text in a string or a quoted name, and a `Sheet.<id>` of another page are kept.
* Not read, as no rule says what becomes of them: a formula of the document's sheet, a style or a master that names the shape
  through `Pages[...]`, and a ShapeSheet window open on the old shape (it shows nothing).
* The selection after an undo is emptied, as the `ID`s given are gone.

### What the shape keeps

The shape keeps its place in the drawing order: in front of the shapes that were below the old one, and behind
those that were above it.

* It keeps its layers, and its `Name` when the person gave it one. An automatic name, `Process` or `Process.5`, becomes `Decision`,
  or `Decision.<ID>` on a page where another shape holds `Decision`.
* It keeps its text and the text sections, its hyperlinks, actions and user cells, and **every cell it holds of its own**.
* A cell with `F="Inh"` is no cell of its own. So what the old master supplied does not follow the shape, and the master picked
  gives its own in its place.
* The `Geometry` and `Connection` sections of a two-dimensional shape are the master's: its outline and its connection points.
* A connector keeps its own route. A shape with no master gets one.

**An item of a classifier list that is changed keeps its place in the list**: the list's `DEPENDSON(2, ...)` names the
`ID` given where it named the old one. **It takes its master's size.**

* None of the old item's `Width` or `Height`, its own or its old master's, is written.
* **The list is laid out again in the same step**: the items below move, and the list grows or shrinks and keeps its top edge.
* A Separator changed to a Member in a UML Class is a 6.35 mm item, and the Class is 5.35 mm taller.

### Size, pin and angle

**The size comes from the masters, and the pin stays.** An item of a classifier list is.

* Each of `Width` and `Height` is judged alone. It is **the master's picked when the old shape's equals its old master's**, and **the
  old shape's otherwise**, written as a cell of the shape's own.
* Equal is within 1E-6 inch, as the values read. A drop writes both as cells of the shape's own, so whether a cell is local is no
  test.
* A Rectangle at its master's 40 × 30 mm becomes an Ellipse of the Ellipse master's 60 × 40 mm, and one set to 50 × 20 mm stays
  50 × 20 mm.
* A shape with one side at its master's and the other not was not measured: each side is judged alone by DiaCraft's own rule.
* A shape with no master keeps its size.
* A shape that a drop on a scaled page made larger is not at its master's size, and keeps it. One at its master's size takes the
  master's picked as the master holds it, not scaled: the trial instance follows no scale.
* **`PinX` and `PinY` stay as they were**, and `LocPinX` and `LocPinY` are the master's. A Triangle stands with its pin where the
  Rectangle's was.
* A group master's instance holds its local pin as a number at the middle of its box. It follows the size the shape keeps, whether
  or not the old shape held a local pin of its own.
* **`Angle` stays, and so do the flips.** A Rectangle at its master's size turned 30° becomes a 60 × 40 mm Ellipse at the same pin,
  turned 30°.
* Each is written as a cell of the shape's own, when the old master supplied it and the master picked would give another value.

The frame in other cases:

* The Org Chart family switch (which keeps the `ID`s), and a member of a group, keep the frame as it was.
* The old `Width` and `Height` are written where the master would give another. The middle of the box is put back where it was when
  the master's pin is elsewhere in the box, and a pin that is a formula is left as it is.
* A connector keeps its `BeginX`, `BeginY`, `EndX` and `EndY`. It gets the formulas that put its frame between them, for each of
  `PinX`, `PinY`, `Width`, `Height`, `LocPinX`, `LocPinY` and `Angle` it inherited, so that they do not depend on the master.
* The members of a group master's instance name the shape by its `ID`, so they scale with the size the shape takes.
* **A size the master picked keeps as a formula under its lock is the master's, and not the old shape's.** A built-in group of
  compartments is as tall as its text, `LockHeight` over a `Height` formula: the shape keeps its width, and the group is as tall
  as its compartments.

### Data, format and text

What a swap does to data is left open by the specifications. The shape data rows the shape had, local or
inherited, are given to it as rows of its own, **cell by cell, and only where the master picked would not give the same**.

* A row the master has and the shape lacks is the master's.
* With `ReplaceLockShapeData` on the master picked, a row it has too is the master's, and the shape's own values for it are not
  kept.


* With `ReplaceLockFormat` on the master picked, the shape's own line, fill and text cells, its gradients and its style links are not
  kept: the master's formatting beats them.
* With `ReplaceLockText`, and a text of its own on the master picked, the shape's own text is not kept.
* `ReplaceCopyCells` is read.

**The cells the master's `ReplaceCopyCells` names are carried over.**

* The cell is read on the master's one shape: an instance's own copy of it, and a group master's, change nothing.
* It holds a `DEPENDSON` call whose arguments each name a cell: `DEPENDSON(User.Rank,LineColor)`. `No Formula`, and a formula with no
  such call, name nothing.
* **Each cell named is carried from the old shape to the result, whatever section it is in, as a value or as a formula.** A formula
  that names other cells goes as it is. A cell the old shape holds only from its master or a style goes as the constant it has, as
  shape data does.
* This is done **after the merge and the shape data, so the list beats the three `ReplaceLock` cells**. A red line of the old shape
  stays under `ReplaceLockFormat`, and a value of `Prop.Cost` under `ReplaceLockShapeData`.
* **Where the master gives the result no such cell, only the value is copied**, with no formula, and the row is made. A `User.Rank`
  of `Width*3.4187` is the old value alone.
* An argument that is no cell reference (a number, a string, a function), a reference to a cell of another shape, and one to a cell
  the old shape lacks are skipped. No row is made for it, and the swap goes on.
* **At most 256 references are read**, in the order the call lists them: the 257th is not.
* A cell of `Geometry` or `Connection` is carried only into a row the master has.
* A list is located with the evaluator's own reading of a reference, within 100,000 steps for each shape. The writes are one undo
  step with the rest of the change.

### Glue

A connector end glued to a connection point of a two-dimensional shape is glued to **the master's point nearest
the place the old point had**. The place is a share of the shape's box, read in the shape's own frame, on its frame after the change.

* A Rectangle's point at the middle of its right side goes to a Triangle's bottom right corner. It does not go to the point with the
  old number, or to the point nearest the other end.
* The lower number wins a tie.
* The recalculation moves the end, and its glue formulas name the `ID` given. An end that goes to another point is said in the
  answer's `glue` (`glued: "point"` and `point`).
* An end glued to a member that is gone is glued to the nearest point of the shape. An end is **let go
  where it is** when the shape has no point at all (`glued: "free"`).
* An end glued to the whole of the shape stays.
* More than 4,096 such ends refuse the change.

### How it is made

* An instance of the master is dropped as `shape.drop` drops it, so that the members of a group master, the pin and the name come
  out as a drop's.
* **It follows no drawing scale**: the shape it stands for is on the page, and the trial instance
  is not a drop of a master on it.
* The instance is taken off the page again, and its `master`, members and `Type` are put on the old shape, which stays where it is in
  its list. A one-dimensional shape needs no instance.
* At most 512 shapes, and at most 50,000 members made in all.
* The merged sheet is bounded by the limits of a sheet before it is copied, and its sections are found by a set, one look for each.
* The recalculation is one commit for the cells the change wrote, and one for any pin it put back. Then the connectors are glued
  again, and routed once.
* A page at its cap of shapes refuses, in words, a change that needs an instance.
* The shapes named are found in one walk of the page, and each instance at the end of the page's list, where the drop put it. The
  next free `ID` of each drop is asked of the session's index of the page.
* A shape on a locked layer is refused, in words that name the layer, as every command that changes the drawing refuses one it
  names.

**Files.** The change is cells, the shape's `master` and its members. So it is saved and read back in `.diacraft`, in VSDX (the model
writer, and the splice into the file the drawing came from) and in `.odg` (the outline as the format draws it). An `.odg` has no
masters, so the shape's master is not named in it.

**Not built.** The gallery lists the masters of every open stencil that fit, and not "related shapes": the specification gives no rule
for what is related. A group master's members are the master's, so what was edited in the old members is gone. `ReplaceCopyCells`
is read only on a master of one shape: a group master names nothing, as it says nothing of the locks.

## The menu of a shape

### The items

`shape.actions` lists the rows of a shape's `Actions` section, its own and its master's, as a menu shows them.
At most 256 rows are read, and no formula is worked out to list them. Where the specifications are silent, the rules are DiaCraft's
own.

* **The order.** The rows go by `SortKey`: numbers first, compared as numbers, then text in any letter case. An empty key is 0, and
  equal keys keep row order. Items whose text starts with `%` come last on the menu, or in their submenu.
* **The submenus.** In that order, a row with `FlyoutChild` stands in the submenu of the nearest row above it that has none
  (`children`). One with no such row above it stays on the menu.
* There is one level of submenus. Invisible rows and rows with no text are left out after that, each with its submenu.
* **The marks of a text**, which the label lacks: `%` first puts the item at the bottom. `_` first, or after the `%`, puts a
  separator above it, as `BeginGroup` does.
* `&` before a letter or a digit makes that character the access key (`access_key`, with its place in `access_at`). `&&` shows one
  `&`, and an `&` before anything else shows as it is.
* **An item with a submenu** opens it and runs nothing itself, also when its row holds a formula. A `Disabled` or `ReadOnly` one does
  not open, and nothing in its submenu can be chosen.

Which items run, where no built-in master declares an effect:

* a formula that calls `SETF`;
* the one call `DOCMD(n)` with a whole number DiaCraft has a command for. Those are 1045 to 1048 (the order of the shapes, as
  `shape.order`), 1057 and 1058 (the flips, as `shape.flip`) and 1312 (the Shape Data window).

Which do not, each refused in words that name the kind of call and quote nothing of the file:

* a formula with a call of an add-on or a macro anywhere in it, also in a branch that would not be reached;
* one that calls `HYPERLINK`, `GOTOPAGE` or another function that acts and that DiaCraft does not run from a menu;
* another `DOCMD`, and a formula that sets nothing;
* a `Disabled` or `ReadOnly` row, and a row with no formula.

**The answers.** A flip or a change of order is one undo step. The Shape Data item changes nothing, and answers `opens: "shape_data"`,
which the window opens and a program does not.

**In the window**, the items of the shape under a right click come above its usual rows, with a divider. The items whose text starts
with `%` come below all the usual rows. The letter of an access key is underlined. Pressing it chooses the first item of the open
menu, or of the open submenu, that has it.

### An item that sets cells

Only `shape.run_action` runs a formula that sets cells. Opening, pasting, dropping, saving and recalculating do not,
and neither does listing the menu. It reaches nothing outside the drawing.

* **The run.** The formula is worked out once, on the sheet that holds the row. For an instance that is its own cells, also when the
  master gives the row. `IF` works out only the branch it takes.
* Each `SETF` reached keeps the text its value gives at that moment. The writes are made when the formula has ended, in the order the
  calls were reached.
* So `SETF(GETREF(Width),Width*2)+SETF(GETREF(Height),Width)` gives `Height` the old width. The order is DiaCraft's own rule.
* **What is written.** The rules of [a `SETF` write](sheet.md) hold: the text becomes the cell's own formula, a number in its unit.
  Neither `GUARD` nor the `Lock` cells of Protection stop it.
* The cell may be the shape's, another shape's, the page's, a style's or the document's. A cell the sheet can hold and does not is
  written, and a row or a section that is not there is not made.
* **After the writes**, the cells that read them are worked out, the `SETF` calls of ordinary cells among them write, and glued
  connectors are routed, as after `sheet.set_cells`. A `DOCMD` in the same formula runs then.
* **The step.** All of it is one undo step, **Shape Action**. An item that changes no cell makes none.
* **What fails.** A call in error, and a write to another shape on a locked layer, change nothing and are counted in `notes`. The
  other calls are made. When nothing can be done, the item is refused in the same words.
* An item of a shape on a locked layer is refused, as every command on it is.
* **The caps.** One choice makes at most 64 writes, and the writes it sets off are held to the caps of [a `SETF` write](sheet.md). The calls past
  them are counted in `setf_dropped`. Writes and commands together are at most 64.

### The effects of a built-in master

A built-in master may declare what a row of its menu does, in the metadata its family writes
([stencil families](stencils.md#stencil-families)).

* An effect restores the default size, chooses one value of a group, turns a value on or off, steps a whole number, opens a window
  dialog, or runs a handler of the program's own.
* Each stencil family declares its own. The masters of the Extras stencils declare theirs, and no other shipped master does.
* **Which shape.** The declaration is for an instance of that master: the shape's own `Master`, matched by the drawing master's
  `BaseID`, else its `UniqueID`. A member of a group master's instance has none.
* **Which row.** The effect runs while the row holds no `Action` formula (or 0), or the exact formula the declaration gives, white
  space and one leading `=` apart.
* Any other formula is the file's, and says whether it runs. No formula is worked out to run an effect. A `Disabled`,
  `ReadOnly` or invisible row is refused as any other.
* **What it writes.** The `Value` cells of the shape's own `User` and `Property` rows that the declaration names, with constants of
  the declaration.
* A missing cell refuses the effect, and `GUARD` is honoured. A shape on a locked layer, or a group with a member on one, is refused.
* All writes of one effect are one undo step, and an effect that changes nothing records none.
* **Choices and toggles.** The `Checked` cells that hold a constant follow, and a formula there stays. A choice whose row has no
  `Checked` cell shows ticked while the cell holds its value.
* **Steps.** The number stays whole, between the lower end and the upper end of the declaration, at most 1,024, and wraps where the
  declaration says so.
* **Handlers.** A handler of the program's edits a copy of the drawing, in one undo step, all or nothing.

**Set to Default Size** reads `User.DefaultWidth.Value` and `User.DefaultHeight.Value`.

* A number typed as a literal is a size on paper, and is multiplied by the shape's `DropOnPageScale`.
* A formula is taken as it works out, which is how the catalogue's own defaults follow the drop scale.
* It refuses a size that is not more than 0 or is past 1,000,000 inches, a connector, a size lock the change would break, and
  `GUARD`. The size locks are `LockWidth`, `LockHeight`, and `LockAspect` when the proportions differ.
* It resizes about the pin, and fits the page, the containers and the guide holds, as a resize does.
* DiaCraft has no rule that shows or greys the row when the size changes: when the reference application does so is not known.

**The direct command.** `shape.restore_default_size` asks for the same effect of a shape whose master declares it. A stored `Disabled`
or `ReadOnly` cell, or a formula of the file's own in that row, refuses it. A hidden row does not.

## The stencil list and drops

`stencil.list` and `shape.drop` are the commands of the Shapes window. The stencils themselves, their files, their catalogue and the
scale of their masters are on [the stencil page](stencils.md).

### What the list holds

`stencil.list {page?}` answers `{stencils, available}`.

* `page` is a page whose units size a master that has a US and a metric size. Left out, it is the drawing's first page that is not
  a background, and US with no drawing.
* Each stencil is `{id, name, builtin, category, category_path, also_paths?, masters}`. Each master is `{id, name, width, height,
  connection_points, one_d, ends, part, autoconnect, observed?, member_of?}`, with the sizes in inches.
* A master of a stencil the scale table holds is listed at the size a drop makes, in drawing units of its own scale ([The scale of a
  built-in master](stencils.md#the-scale-of-a-built-in-master)).
* A built-in stencil names its `category` and its `category_path`. `also_paths` holds the paths
  of the other folders it stands in.
* `observed` is a source's sizes that make no variant, and `member_of` the stencil a drop must name for a master whose membership
  there differs ([Stencil families](stencils.md#stencil-families)).
* `one_d` is on a connector or a one-dimensional figure. It has `ends: {begin, end, pattern}`, the
  line-end numbers and the line pattern its cells resolve to.
* `part: true` is on a master whose drop is put in a structure. `autoconnect: false` is on one that is no connector, and that the
  AutoConnect strip never offers.
* A built-in master with a US and a metric size, such as the Basic Flowchart's Decision, also says `units` (the size listed) and
  `variants` (both sizes) ([The catalogue of a master](stencils.md#the-catalogue-of-a-master)).
* A master that is a group a rule builds, such as the Planting Key, has `built`.

`stencils` lists the built-in stencils that are open, in the order the Shapes window lists them. They are Basic Shapes (`basic`), Basic
Flowchart (`flowchart`), Decorative Shapes (`decorative`), Arrow Shapes (`arrows`), Gane-Sarson (`gane-sarson`), the
Cross-Functional Flowchart Shapes (`cross-functional`) and the Organization Chart Shapes (`orgchart`).

* All seven are open, in that order, until a template changes the subset, or `stencil.open {id}` adds one.
* Then come the stencils opened from a file (`file-1`, ...), whose masters also say `hidden` and `icon` ([Stencil
  files](stencils.md#stencil-files)).
* `available` lists the shipped built-in stencils that are not open, each as `{id, name, builtin, category, category_path,
  also_paths?, masters_total}`. `masters_total` counts the masters a person sees.
* A stencil with no masters is in neither list.

### What a drop takes and answers

`shape.drop {master, stencil?, page, x, y, snap?, into_group?}` puts an instance of the master with its centre at `x`, `y`.

* `master` is an id such as `right_triangle` or `predefined_process`, or the name, in any case, from any built-in stencil. For a
  stencil opened from a file it is its `ID` or its name.
* `stencil` is `basic`, `flowchart`, `decorative`, `arrows`, `gane-sarson`, `cross-functional`, `orgchart`, or an opened file's id
  such as `file-1`. Left out, the built-in stencils are searched.
* `into_group` is the group the shape was let go over.

It answers `{id, master, name, page, width, height}`, and more:

* A position of the Organization Chart Shapes dropped inside another position also answers `reports_to` and `connector`,
  and a `notes` entry when it was left unlinked.
* A position master of the ten org chart families, dropped as the master of its kind in the page's chart family, also answers
  `family`.
* For a stencil opened from a file it also answers `stencil`, `master_added`, `copied: {styles, colours, faces}` and `notes`.
* Those `notes` name formulas that call `USE()`, and references to parts of the stencil's file that the master keeps beside its
  shapes. Those are left out, as the drawing does not have those parts.
* A master dropped beyond the range of eight of the page's drawing scale also answers `drop_on_page_scale`: the factor written as the
  shape's `DropOnPageScale`.
* A ratio of scales that could not be used gives a `notes` entry that says the master was dropped at its own size ([Dropping a master
  on a page of another drawing scale](stencils.md#dropping-a-master-on-a-page-of-another-drawing-scale)).
* A master that is a group a rule builds, such as the Planting Key, answers `master: null` and `built` in their place.

### Stencil categories

More Shapes "opens a menu of stencil categories similar to the template categories". `stencil.list` names the
`category` of each built-in stencil, open or in `available`, in the words of the template categories:

* Basic Shapes, Decorative Shapes and the Embellishments are `General`;
* Basic Flowchart, Arrow Shapes (also under Business > Business Process), the Cross-Functional Flowchart Shapes and BPMN Shapes are
  `Flowchart`;
* the Organization Chart Shapes are `Business`;
* Network Devices and Computers and Devices are `Network`;
* Gane-Sarson, the UML stencils, C4, Crow's Foot and Chen's are `Software and Database`.

A stencil opened from a file has none.

### The folders of More Shapes

The folders of More Shapes are written once, by stable ids, and each stencil's registration names the folder it
stands in. A stencil may stand in more folders.

* `stencil.list` answers `category_path`, the folders from the category down to that one, as `[{id, name}]`. It holds at most four,
  with `last: true` on a category listed after the others. `category` stays the name of the first.
* The ids are `business`, and in Business `business-process`, `brainstorming`, `charts-graphs`, `drill-down-diagram` and
  `org-chart`.
* They go on with `flowchart`, `general`, `engineering`, and in Engineering `electrical-engineering`, `mechanical-engineering` and
  `process-engineering`.
* Then come `icons`, `infographics`, `maps-floor-plans`, and in Maps and Floor Plans `building-plan` and `map`.
* Then come `network`, `schedule`, `software-database`, and in Software and Database `database`, `software`, `web-diagram` and
  `wireframe`.
* A category with no stencil is `drawing-aids` (**Drawing Aids**, DiaCraft's own name for the reference application's extras
  category), last in the menu.
* **A folder is listed only when a stencil under it is.** A stencil that is not shipped, or holds no master that can be seen, is in
  no `available` and makes no folder. A stencil file is in none.

**The window** draws the tree it makes of the stencils it holds.

* The categories are in alphabetical order, the ones marked last after the others. In each folder come the folders in alphabetical
  order, and then the stencils, the open ones first, with a check mark.
* A folder opens a submenu, to four deep, and a stencil is listed once in each of its folders.
* A folder and a row are told apart by their ids: a change of their names keeps the menu that is open, and the row with the
  keyboard.
* Choosing a stencil that is open shows it (`window.stencil`). Choosing one that is not runs `stencil.open {id}` and then
  `window.stencil`, so nothing is opened twice.
* So a drawing made from a template, which opens only the stencils its kind needs, can open the rest.
* A list that names no folder (a list the app was given) is plain, and one that names a `category` only has that one folder.
* **Not built**: My Shapes, `New Stencil`, the Document Stencil, a folder for an icon set, and any folder no shipped stencil stands
  in. The reference application's deeper folders, Charts and Graphs and Building Plan among them, come with their stencils.

### Masters in the drawing

**Masters.** `shape.drop` copies the master into the document's masters if the document does not hold it, by the master match rule:
its `UniqueID`, and its `BaseID` where that says it is the same master. For a master of an opened stencil,
see [Stencil files](stencils.md#stencil-files).

* Every master of the built-in stencils has a fixed GUID, numbered from 1 in stencil order, with a series for each
  library. These are the masters' `BaseID`s, and the `UniqueID` is a GUID of its own.
* `{D1AC0001-…}` is Basic Shapes, `{D1AC0002-…}` Basic Flowchart, and `{D1AC0004-…}` to `{D1AC0006-…}` Decorative Shapes, Arrow
  Shapes and Gane-Sarson.
* `{D1AC0007-…}` is the Cross-Functional Flowchart Shapes, and `{D1AC0008-…}` the Organization Chart Shapes.
* `{D1AC0003-…}` is the text 0.2.3 gave a master copied into a drawing when its own `UniqueID` was taken there.
* The drop then adds an instance that holds only `PinX` and `PinY`, and the rest is inherited.
* A master dropped beyond the range of eight of the page's drawing scale also gets `Width`, `Height` and `DropOnPageScale` on the
  instance ([dropping a master on a page of another drawing scale](stencils.md#dropping-a-master-on-a-page-of-another-drawing-scale)).
* A resize makes the instance hold `Width` and `Height`, and `Inh` cells with the results that differ from the master's.
* Masters stay in the document whether or not an instance is left.

## Drawing properties

`document.properties` reads the summary fields and the first 256 custom properties a person gave the drawing. Each has an index, and
`custom_total` counts them all. Index and count are of the person's properties only.

A program writes five names into a file for itself: `BuildNumberCreated`, `BuildNumberEdited`, `IsMetric`, `RecalcDocument` and
`TimeEdited`. They are not listed, and `document.set_properties` refuses a property of one of those names, in any letter case. The
help topic [Open a recent drawing](../../help/topics/files/reopen-drawings.md) says which types of file keep them.

* File > Info shows the summary fields from it, and edits each in place. Its Custom Properties button opens a draft of the custom
  list.
* `document.set_properties` takes changed summary text and a custom operation list.
* A row that is there is named by its original index, and a row to add has none. `remove: true` with an original index deletes a
  row.
* Types are `text`, `number`, `date` and `yes_no`. Dates use ISO text, and yes/no takes `true` or `false` as text.
* Each accepted edit is one undo step. An opaque property that the command cannot safely edit stays unchanged.

## Names and the Drawing Explorer

`shape.rename {id, name, page?}` gives a shape a `Name` and `NameU`, both marked as given by a person. Its `ID` and text stay. The
step is **Special Properties**. `style.rename {id, name}` renames a style sheet a person made, in one step named **Rename Style**.

* A name is trimmed, and holds 1 to 255 characters, with no control character.
* A shape takes no name another shape of its level holds, in any letter case, nor `Sheet.<number>` with a number that is not its
  `ID`.
* A built-in style keeps its name. A style takes no name another style holds.
* **A formula or link that read a shape by its name reads it by `Sheet.<ID>`**, so no value changes. That includes `Pages[..]!<name>!`
  and a link's sub-address.
* A formula that read a shape by its master's stem and `ID` (`Disc.7!`), or another shape by a name the renamed one takes
  (`Box.2!`), is written the same way.
* A formula that reads a shape's own name (`NAME()`) is worked out again, and a field with it shows the name given.
* A formula that reads a style by its universal name keeps reading it: that `NameU` stays.

The Drawing Explorer's window commands are in [the control protocol](../control-protocol.md).

## ScreenTips

With one shape selected, choose Insert, Text, ScreenTip to edit the shape's tip.

* OK changes the `Comment` cell, and Cancel changes nothing.
* A tip of many lines scrolls in its box. A tip that a file holds longer than the box edits is kept when the text is confirmed
  unchanged.
* A shape that has a tip shows it once the pointer has rested on the shape, through the window's one tip widget. Show other
  ScreenTips governs it, and the ScreenTip style does not.
* It is not painted into an exported image or a print.
* The cell is kept in `.diacraft`, VSDX and `.odg`. A tip given to a group that an `.odg` file holds with no name is data of that
  group, and the save into the file is refused in words until the group has a name.
* A tip whose lines a file ends with a carriage return shows them as lines. The dialog saves them with line feeds, as
  `shape.set_screen_tip` takes them.
* `shape.screen_tip` reads the effective `Comment` text, through the master and the styles, at most 4,096 bytes and cut at a
  character boundary.
* `shape.set_screen_tip` writes the text plain, at most 4,096 bytes, with no control character but a line feed and a tab. A locked
  layer or a guarded `Comment` refuses the write.
