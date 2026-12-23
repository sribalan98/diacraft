# Container commands

<!-- generated: commands containers -->
| Id | Label | Menu | Shortcut | Parameters | Kind |
| --- | --- | --- | --- | --- | --- |
| `callout.attach` | Tie Callout to Shape | Insert > Diagram Parts |  | id: whole number, the callout; target: whole number, the shape it points at, of the page's top level. Its tie to the shape it pointed at is taken away, and the end of its leader is put at the edge of the target nearest the callout, where it follows the target; page: whole number, optional. The id of the page (default: the first page holding both) | edit |
| `callout.detach` | Untie Callout | Insert > Diagram Parts |  | id: whole number, the callout; x: number, optional. Inches from the page's left edge to where the end of its leader goes (default: where it is, with y); y: number, optional, inches from the page's bottom edge; page: whole number, optional. The id of the page (default: the first page with the shape). The callout is tied to no shape, so it is not moved, copied or deleted with one, and the end of its leader stays where it is put | edit |
| `callout.fields` | Configure Callout | Insert > Diagram Parts |  | id: whole number, a data callout (a Custom callout of the Callouts stencil) tied to a shape; page: whole number, optional. The id of the page (default: the first page with the shape); rows: array of texts, optional. The names of the tied shape's Shape Data rows the callout shows, in the order shown, at most 32 (left out, the choice stays); separator: text, optional. What stands between a label and its value, one line of at most 16 characters (left out, it stays, and an inserted callout puts a colon and a space); labels: true or false, optional. Whether the labels are shown (left out, it stays, and an inserted callout shows them). With none of rows, separator and labels it only answers what the callout shows and could show | edit |
| `callout.insert` | Callout | Insert > Diagram Parts |  | style: text, optional, the id of a tile of callout.styles (default: the first); ids: array of whole numbers, optional, the shapes to add a callout for. Each gets one callout, tied to it, up and to the right of it (below or to the left when the page has no room). Each is a shape of the page's top level, not one inside a group (give ids or x and y, not both); x: number, optional. Inches from the page's left edge to the middle of a callout tied to nothing (default: the middle of the page, with y); y: number, optional, inches from the page's bottom edge; text: text, optional. What the callout says (default: Text); page: whole number, optional, the id of the page (default: the first page holding all the shapes of ids, else the first page that is not a background). The callouts are shapes with no master on the active layers and in front, and are one undo step. A basic tile's callout takes the page's theme, and a decorative design keeps its own inks and, when it has more than one paint, is a group whose first shape is the callout. A callout tied to a shape moves, is copied and is deleted with it | edit |
| `callout.list` | List Callouts | Insert > Diagram Parts |  | id: whole number, a shape; page: whole number, optional, the id of the page (default: the first page with the shape) | query |
| `callout.styles` | Callout Gallery | Insert > Diagram Parts |  | none | query |
| `container.add` | Add Container | Insert > Diagram Parts > Container |  | style: text, optional, an id of a style or of a design in container.styles (default strip); heading: text, optional, the heading (default none); ids: array of whole numbers, optional, the shapes the container goes round and holds. It is the box that holds them with a margin and the heading, at the back of the page. They are shapes of the page's own list, none in a locked container, and a shape of another container leaves it. Left out, an empty container is dropped at x, y and holds nothing, even over shapes; x: number, optional. The middle of an empty container in inches from the page's left edge (default the page's middle); y: number, optional, in inches from the page's bottom edge; width: number, optional. An empty container's width in inches (default 75 mm, a design's 240/72); height: number, optional, its height in inches (default 50 mm, a design's 130/72); page: whole number, optional. The id of the page (default: the first page holding all the shapes, else the first page that is not a background) | edit |
| `container.add_member` | Add to Underlying Container | Container > Add to Underlying Container |  | ids: array of whole numbers, the shapes. Each joins the container beneath it (the smallest one whose box holds the middle of the shape's, never a locked one, and a shape of another container leaves it); container: whole number, optional. The container instead of the one beneath, wherever the shape is (a container with Automatic Resize then grows to hold it); page: whole number, optional, the id of the page (default: the first page holding all the shapes) | edit |
| `container.attach_edge` | Attach to Container Edge | Container > Attach to Container Edge |  | id: whole number, the shape; container: whole number, the container; edge: text, left, right, top or bottom. The shape becomes a member whose middle is on that edge, and stays there as the container is moved or resized. One that LockMoveX or LockMoveY keeps off the edge is refused; page: whole number, optional, the id of the page (default: the first page holding both shapes) | edit |
| `container.auto_resize` | Automatic Resize | Container Format > Size |  | ids: array of whole numbers, the containers; mode: text, none (the size stays), expand (it grows for a member that needs room and never shrinks) or fit (always the size that just holds its members); page: whole number, optional. The id of the page (default: the first page holding all the shapes) | edit |
| `container.disband` | Disband Container | Container Format > Membership |  | ids: array of whole numbers, the containers. Each frame is deleted and the shapes it held stay (members of the container that held the frame, when one did), and a locked container, one with LockDelete and one that a locked container holds are refused; page: whole number, optional. The id of the page (default: the first page holding all the shapes) | edit |
| `container.fit` | Fit to Contents | Container Format > Size |  | ids: array of whole numbers, the containers. Each is made the box that just holds its members with its margin and the heading's strip. A container with no member, a turned one and one that holds itself are left alone, and the answer says the last two; page: whole number, optional, the id of the page (default: the first page holding all the shapes) | edit |
| `container.heading` | Heading Style | Container Format > Container Styles |  | ids: array of whole numbers, the containers (made from the gallery, an instance of a master is refused in words, and so is a design with LockDelete on a part it draws again); side: text, optional, top, right, bottom or left, where the heading sits; rotate: true, optional, instead of side. It moves the heading one side on, clockwise (Rotate Heading); page: whole number, optional, the id of the page (default: the first page holding all the shapes) | edit |
| `container.info` | Container Properties | Container Format |  | ids: array of whole numbers, the shapes to describe (one that is no container is told in held_by when a container holds it); page: whole number, optional, the id of the page (default: the first page holding all the shapes) | query |
| `container.lock` | Lock Container | Container Format > Membership |  | ids: array of whole numbers, the containers. A cross-functional flowchart's frame among them refuses the call whole, as its Lock Container is fixed; locked: true or false, optional, left out it toggles from the first container's setting. A locked container takes and loses no member. A member moves inside it, cannot be moved out of it, deleted or cut, also with another container that holds it, and a shape dropped over it does not join; page: whole number, optional. The id of the page (default: the first page holding all the shapes) | edit |
| `container.margin` | Margins | Container Format > Size |  | ids: array of whole numbers, the containers. A cross-functional frame gives the length to every lane of its structure, in the frame's User.visMargins and each lane's User.msvSDContainerMargin; margin: a number (inches, 0 or more) or text. The text is one of none, narrow, medium or wide (the room kept round the members, 0, 0.1, 0.25 and 0.5 inches). A container that has it already is not written; page: whole number, optional, the id of the page (default: the first page holding all the shapes) | edit |
| `container.select_contents` | Select Contents | Container Format > Membership |  | ids: array of whole numbers, the containers; page: whole number, optional, the id of the page (default: the first page holding all the shapes) | query |
| `container.style` | Container Style | Container Format > Container Styles |  | ids: array of whole numbers, the containers; style: text, an id of a style or of a design in container.styles. Its frame and the heading's place and alignment replace what the container had, and its size, heading text, members and settings stay. An instance of a master with no style of the gallery keeps its master's look and is refused in words, and so is a design for a swimlane part. A design with LockDelete on a part it draws again is refused too, and LockFormat holds none of it; page: whole number, optional. The id of the page (default: the first page holding all the shapes) | edit |
| `container.styles` | Container Styles | Insert > Diagram Parts > Container |  | none | query |
| `list.info` | List Properties | Classifier List |  | id: whole number, the shape that is a list (typed List by its User.msvStructureType); page: whole number, optional, the id of the page (default: the first page with the shape). Answers {page, id, kind, direction, alignment, spacing, margin, header, items, laid}. Its kind is classifier, lanes, phases or other, and direction and alignment are the numbers of the list's own cells (direction 0 left to right, 1 right to left, 2 top to bottom, 3 bottom to top). The lengths are paper inches, header is User.HdrHgt (null where the list has none), items are the shapes the list holds in its order, and laid says whether DiaCraft lays the list out. A shape that is no list is refused in words | query |
| `list.insert` | Insert List Item | Classifier List |  | list: whole number, the classifier list; ids: array of whole numbers, the shapes of the page's own list to put in it, in the order they go; at: whole number, optional. The place of the first of them, counted from 1. Left out, or past the end, it is the end, and below 1 it is 1; page: whole number, optional, the id of the page (default: the first page with the list). A shape already in the list is passed over. A shape the list does not take is refused in words (its categories, DoNotContain, a list, a callout, a connector, a PinX or PinY held by BOUND, GUARD or SETATREF, an item of a locked list). So is a list under Lock Container or on a locked layer. The list is laid out in the same step. Answers {page, list, inserted, items} | edit |
| `list.reorder` | Reorder List Item | Classifier List |  | list: whole number, the list; ids: array of whole numbers, items of the list, which move together and keep the order they have; at: whole number, the place of the first of them, counted from 1. A place past either end is the nearest valid one; page: whole number, optional, the id of the page (default: the first page with the list). A shape that is no item of the list and a list under Lock Container are refused in words. A classifier list and a list of lanes or phases are laid out in the same step, any other list has its order changed and nothing moved. Answers {page, list, items} | edit |
| `swimlane.create` | Add Swimlanes | Cross-Functional Flowchart |  | orientation: text, optional, horizontal (lanes one under the next, the default) or vertical (side by side); lanes: whole number, optional, 1 to 256 (default 3); phases: whole number, optional, 0 to 256. Its default, 0, is no list of phases; x: number, optional. The left edge of the first lane in inches from the page's left edge (default 0.5); y: number, optional. The top edge of the first lane in inches from the page's bottom edge (default 0.5 inch below the page's top); length: number, optional. Every lane's length in inches (default the page's width less 1 inch for horizontal lanes, its height less 1 for vertical ones); thickness: number, optional. Each lane's thickness in inches (default 1.25); label: text, optional, the lane label (default Function); labels: array of texts, optional. Each lane's own title, the first lane first, at most as many as the lanes (the others take `label`, and with no `lanes` there are as many lanes as titles); thicknesses: array of numbers, optional. Each lane's own thickness in inches, at least 0.4, the first lane first, at most as many as the lanes. The others take `thickness`, and with no `lanes` and no `labels` there are as many lanes as thicknesses; phase_label: text, optional, the phase label (default Phase); style: text, optional. One of the Style gallery's eight looks (`swimlane.style`, default no-fill-1, Style No Fill 1); margin: number, optional. The margin round the frame's lists and round what each lane holds, in inches, for the frame and every lane made. By default it is the margin a structure is made with: 0.25 in a US-units drawing, 7.5 mm in a metric one; phase_band: number, optional. The thickness of the band of the phases' titles, in inches from 0.1 to 4 (default 0.35, and the structure keeps it); page: whole number, optional. The id of the page (default: the first page that is not a background). A frame that holds a list of lanes and, for phases, a list of phases is made at the back of the page, and it takes no shape that lies under it | edit |
| `swimlane.direction` | Swimlane Direction | Cross-Functional Flowchart > Arrange > Direction |  | direction: text, left_to_right or right_to_left; id: whole number, optional, any shape that is a part of the structure (default the page's first); page: whole number, optional, the id of the page. Right to Left is the structure seen in a mirror. The lanes' labels go to their right end, the phases swap their order and keep their widths, and what the lanes hold goes to the mirrored place. Standing lanes run from the right with their phase labels at the right. The frame keeps its box unless its title is down a side (a Side Title style's bar, a pool's name strip). That title goes to the other side and the box moves by its width (the page grows for it when its Auto Size is on). The page's routing flows the same way where its style takes a direction and the lanes lie across the page, and standing lanes leave it. A pool turns as any other structure. One undo step, and none for the direction it has already. A structure another program drew is refused | edit |
| `swimlane.info` | Swimlane Properties | Cross-Functional Flowchart |  | ids: array of whole numbers, optional, the shapes to tell the part of. Each that is the frame, a list, a lane or a phase of a structure is listed in `selected` with its role; page: whole number, optional. The id of the page (default: the first page holding all the shapes, else the first page that is not a background). Each structure tells its `style`, the id of the Style gallery's look its frame names, or null for one that names none (a pool, another program's). It tells its `margin`, the frame's margin in inches as the Margins menu marks it, and its `direction`, left_to_right or right_to_left | query |
| `swimlane.insert` | Insert Swimlane | Cross-Functional Flowchart > Insert > Swimlane |  | lane: whole number, optional, a lane (the lane added goes before or after it) or another part of the structure (it goes at the end). Left out, it is the page's first structure, at the end; where: text, optional, before or after (default after); label: text, optional, the label (default Function); page: whole number, optional. The id of the page (default: the page that has the shape named). The lane added is as thick as the lane next to it, and the lanes after it, with what they hold, make room | edit |
| `swimlane.insert_phase` | Insert Separator | Cross-Functional Flowchart > Insert > Separator |  | phase: whole number, optional, the phase to split (default the last of the structure that the shape named belongs to, or of the page's first); where: text, optional, before or after (default after). The phase added is the first or the second part; at: number, optional, where to split, in inches from the page's left edge (horizontal lanes) or bottom edge (vertical lanes) (default the middle of the phase); label: text, optional. The added phase's label (default Phase); page: whole number, optional, the id of the page. A structure with no phases is given a list of two. The length of the lanes is not changed | edit |
| `swimlane.move` | Move Swimlane | Cross-Functional Flowchart > Arrange |  | lane: whole number, a lane or a phase; to: whole number, its place in its list, from 0. It takes what it holds, and the others make room (dragging a lane by its header does the same); page: whole number, optional, the id of the page (default: the page that has the shape) | edit |
| `swimlane.orientation` | Swimlane Orientation | Cross-Functional Flowchart > Arrange |  | orientation: text, horizontal (lanes one under the next) or vertical (side by side); id: whole number, optional, any shape that is a part of the structure (default the page's first). The structure is turned over its diagonal about its top left corner, the k-th lane staying the k-th, and what a lane holds staying in it; page: whole number, optional, the id of the page | edit |
| `swimlane.resize` | Resize Swimlane | Cross-Functional Flowchart > Arrange |  | id: whole number, the shape: a lane, a phase, the list of lanes or the frame; size: number, optional, a lane's thickness or a phase's width in inches, at least 0.4. A phase made wider takes the room from the next one, and the length of the lanes does not change; length: number, optional. The lanes' length in inches, all of them, and the last phase takes the difference; page: whole number, optional, the id of the page (default: the page that has the shape) | edit |
| `swimlane.rotate_label` | Rotate Lane Label | Cross-Functional Flowchart > Design |  | ids: array of whole numbers, lanes (a frame or a list names all its lanes). The label's strip goes from the left of the lane to its top, or back, and the text turns with it and stays; page: whole number, optional, the id of the page (default: the first page holding all the shapes) | edit |
| `swimlane.style` | Apply Style | Cross-Functional Flowchart > Design > Style |  | style: text, one of the Style gallery's twelve tiles: no-fill-1, no-fill-2, no-fill-3, fill-1, fill-2, fill-3 (the title bar across the top), side-no-fill-1, side-no-fill-2, side-no-fill-3, side-fill-1, side-fill-2, side-fill-3 (down the left); id: whole number, optional. Any shape that is a part of the structure (default the page's first); page: whole number, optional, the id of the page. The frame fills its title bar and, but for an ordinary 2, an edge band beside it, and grows outside its lists for them. The lists take the inside's fill (none for No Fill, #7098AA for with Fill), and each lane fills its label strip. Every style draws a #0C445E line on every edge of the frame and the lanes, and a 3 is its 1 with lane title bands a fifth wider (12 mm). One undo step, and none for the style the structure has. A pool is refused | edit |
<!-- end generated -->

## Results

| Id | Answer |
| --- | --- |
| `callout.attach` | `{page, id, target, changed}`. A tie to another shape is taken away first, and a callout tied to that shape already is no step |
| `callout.detach` | `{page, id, changed}`. A callout tied to nothing and given no place is no step, nor is one whose leader is where the place says |
| `callout.fields` | `{page, id, target, rows: [{row, label, value, chosen}], chosen, separator, labels, changed}`. With none of `rows`, `separator` and `labels` it only answers; else the callout's words are made again from the rows in the order given, at most 32, in one step, none when nothing changes |
| `callout.insert` | `{page, id, ids, targets, style}` |
| `callout.list` | `{page, id, is_callout, callouts, target, style, tip, text_shape, nearest_style}`: the callouts tied to the shape and the shape this one points at. For a callout DiaCraft made, also its tile, where its leader ends on the page in inches and the shape that holds its words. `nearest_style` is the tile nearest to a gallery callout a drawing holds, else null |
| `callout.styles` | `{styles: [{id, name, collection, width, height, board?, row?, column?}], width, height}`: the fourteen tiles (`basic`) in gallery order, then the eighteen designs (`decorative`) with the board and place each was drawn from, each with its size in inches. The outer `width` and `height` are the default basic tile's, in the units of the drawing's own page |
| `container.add` | `{page, id, members, style, inside, fitted}` |
| `container.add_member` | `{page, joined, resized}`. A shape that is already a member is left out, and a call that changes none is no step |
| `container.attach_edge` | `{page, moved, locked?, says?}`: `moved` lists the shape when it moved; `locked` and `says` tell that a move lock kept it a little off the edge |
| `container.auto_resize` | `{page, mode, resized, skipped, moved}`, and `notes` for a container on a locked layer left as it was. `skipped` are the containers not resized (turned, flipped, a group or holding themselves), `moved` the shapes moved to stay on an edge |
| `container.disband` | `{page, disbanded}`, and `notes` when a container on a locked layer held a frame |
| `container.fit` | `{page, resized, skipped, moved}`. A turned container, a group other than a design's and one that holds itself are listed in `skipped`; a fit that changes nothing is no step |
| `container.heading` | `{page, resized, skipped, moved}`. The side a heading is on already changes nothing, and a call that changes no container is no step |
| `container.info` | `{page, containers, held_by}`: each container among `ids`, and for each other shape among them the containers that hold it ([the fields](#what-containerinfo-tells)) |
| `container.lock` | `{page, locked}` |
| `container.margin` | `{page, margin, resized, skipped, moved}`, and `notes` when a lane on a locked layer was passed over. One step, "Change Margin"; a container that has the length already is not written, so a choice that changes nothing is no step |
| `container.select_contents` | `{page, ids}`: the members, which the window selects |
| `container.style` | `{page, styled}`: the containers whose look changed. One that has the look already counts none, and the call is then no step |
| `container.styles` | `{styles, designs, margins, resize, headings, strip_inches}`: the 14 older styles (`id`, `name`, `frame`, `tint`, `strip`, `centred`) and the 15 designs (`id`, `name`, `board`, `row`, `column`, and `heading`, the side it starts on). Then come the margin presets, the three resizing words and the four sides |
| `list.info` | `{page, id, kind, direction, alignment, spacing, margin, header, items, laid}`. Its `kind` is `classifier`, `lanes`, `phases` or `other`, and lengths are paper inches. `header` is null where the list has none, `items` are in list order, tied both ways, and `laid` says whether DiaCraft lays the list out |
| `list.insert` | `{page, list, inserted, items}`. One step, none when nothing is put in |
| `list.reorder` | `{page, list, items}`. One step |
| `swimlane.create` | `{page, frame, lane_list, lanes, phase_list, phases, orientation}` |
| `swimlane.direction` | `{page, direction, changed}`. One step, "Change Direction"; the way it runs already is no step |
| `swimlane.info` | `{page, structures, selected}`: each structure as `{frame, lane_list, phase_list, orientation, direction, length, margin, rect, style, lanes: [{id, thickness, heading, text, rect}], phases: [{id, width, heading, text, rect}]}`, and `{id, role, lane_list}` for each part among `ids` ([the limits](#swimlanes)) |
| `swimlane.insert` | `{page, id, list, index}` |
| `swimlane.insert_phase` | `{page, id, list, index}`, with `phase_list` and `phases` when the structure had none |
| `swimlane.move` | `{page, id, index}` |
| `swimlane.orientation` | `{page, orientation, changed}`. The way it lies already is no step |
| `swimlane.resize` | `{page, id, changed, least}` |
| `swimlane.rotate_label` | `{page, rotated}` |
| `swimlane.style` | `{page, style, changed}`. One step, "Apply Style"; the style the structure has already is no step |

Every command of this page is one undo step, and one that is refused changes nothing. Lengths are paper inches.

## Callouts

Insert, Diagram Parts, **Callout** opens a gallery of fourteen basic tiles and eighteen decorative designs. It adds a callout tied
to the shape selected, which moves, is copied and is deleted with it. A callout is a **shape with no master**: its figure, its
leader and the end of its leader are formulas, and its tie is the `Relationships` cell of both shapes, as files hold it.

* `callout.insert` makes one callout for each shape of `ids`, tied to it, up and to the right of it; a shape named twice gets
  one. With no `ids` it makes **one tied to nothing**, at (`x`, `y`) in inches, else in the middle of the page.
* The first tile is taken when `style` is left out, and the word `Text` when `text` is. A basic tile goes on the layer
  `Callout`; a locked one takes none, and `notes` says so. A design goes on the active layers. The callout is in front, with
  the page's theme.
* `callout.detach` with `x` and `y` puts the end of the leader there, as the yellow handle dropped on bare page does. With
  neither, the end stays where it is.
* `callout.fields` refuses in words a shape that is no data callout, one tied to no shape, an unknown row and a separator of
  more than one line or 16 characters.

The fourteen basic tiles are drawn in code from standard figures. They are text with a line, underlined
text, a box with a line, a rounded box with a line, an oval with a line, and a left, a right and a double bracket. Then come a
speech box, a rounded speech box, a speech oval, a thought cloud, a box with a header line and a double box.

* A callout has no master, as a text box has none. It is linked to the root style, so its fill, line and
  text come from the page's theme.
* It holds `User.msvStructureType` `Callout`, `User.CalloutStyle` (the tile's id) and the text block of the whole box. A
  decorative design also has the four middles of its sides as connection points; a basic tile has none.
* The **figure** is one `Geometry` section for each path, every coordinate a formula of `Width`, `Height` and the end of the
  leader, so it follows the box and the end. `Scratch` row 2 holds what several rows share: the side a speech box's wedge
  leaves by, and the corner radius.

Each basic tile takes its **size** from the reference style it is nearest to, in the units of the page.

* The lines, boxes, brackets, underline, header and double box are 25 by 8 mm, 1 by 5/16 inch on a US page. The four balloons
  are 25 by 15 mm, 1 by 5/8 inch. `callout.styles` lists the sizes in the units of the drawing's own page.
* A callout has **no connection point**, so a connector glues to the whole of it.
* Its one handle, the end of the leader, starts under the box a quarter of the way along, or off its lower left, mirrored for
  the right bracket. That is 6 mm left and 9 mm under the box, 0.25 and 0.375 inch on a US page.
* Its text is 10 points with margins of 4 points. Underlined Text, Header Box and Double Box hold it to the left, and Speech
  Round Box keeps its proportions (`LockAspect`). It goes on the layer `Callout`.
* Five tiles are nearest to no reference style (the rounded box, the three brackets and the speech box) and take the values
  their kind shares. A tile nearest to several styles takes the first one's values. The figures and names stay DiaCraft's.
* Drawings made before keep their cells.

**The designs.** **Eighteen designs** of DiaCraft's own follow the basic tiles. They are Tern Whisper, Pebble
Reply, Reed Leader, Salt Bracket, Folded Husk, Lantern Pin, Quay Elbow, Shell Murmur, Tide Pennant, Ink Spur, Mooring Tag, Split Sprig, Bay
Aperture, Net Float, Pearl Slip, Crease Flag, Marsh Post and Cove Brace. Their ids are the names in lower case with
underscores. [The design notes](../design/decorative-sets/0.2.6/implementation.md#callouts) record every proportion the recipes
leave open.

* A design is made **160 by 90 pixels of 1/96 inch**, times the page's drawing units to an inch, in the six shared inks of its
  recipe. Contours are 2 pixels, leaders 1.5, thin guide rules 1, anchors 4 pixels in radius, and the text 8 pixels from its
  contour, where the recipe names no other.
* Its inks are cells of its own (`FillForegnd`, `LineColor`, `Character.Color`), so **it does not follow a theme**, applied
  before or after. It holds no shadow and no gradient.
* Every figure is **cells**: each coordinate a formula of the box, of the end of the leader (`Scratch` row 1) or of working in
  `Scratch` row 2, so a resize and a moved end draw it again. A length given in pixels is a number, so anchors, fixed corners
  and line widths keep their size when the box is sized.
* **One fill and one stroke make one shape**: Tern Whisper, Pebble Reply, Quay Elbow and Shell Murmur are drawn on the callout
  itself, which holds the words.
* A design of more paints is a **group**: the callout (`User` rows, tie, end and connection points), one member for each paint,
  and **a member on top that holds the words**. Each member's frame is tied to the group's size (`Sheet.<group>!Width*1`) and
  its end to the group's (`Sheet.<group>!Scratch.X1`), so copy, move, resize and tie reach every part.
* The words are on the top member. The callout sends typing to it (`IsTextEditTarget` 0), so a double click or F2 types in the
  callout. **`callout.list` names that member as `text_shape`**, which a program gives `shape.set_text`. A second click on a
  selected group selects a member.
* **Quay Elbow's leader has two segments**: across from the side of the square, then up or down to the open ring at the end, or
  up or down first when the end is within the square's width. It stops at the ring.
* **Where a leader goes.** A triangle tail or a spur (Tern Whisper, Ink Spur) leaves the side of its body that faces the end.
  Pebble Reply's hook, Mooring Tag's tether, Marsh Post's pin, Lantern Pin's stem, Cove Brace's and Reed Leader's leaders and Bay
  Aperture's ring follow the end. So do Split Sprig's two dots, above and below the end, about 0.42 of the height from it.
* **An end on the far side mirrors a pointer to it.** Pebble Reply's hook goes to the left or the top, Split Sprig's trunk and
  fork turn left, and Cove Brace's leader leaves the brace at its foot or head for an end on the words' side. So none crosses the
  words.
* Pebble Reply's hook curls only while the end stands outward and below its foot, no further than 1.15 of the recipe's distance,
  and runs straight otherwise, so its edges never cross.
* **Salt Bracket, Folded Husk, Pearl Slip and Crease Flag draw nothing at the end.** The end is the yellow handle's place, and a
  tie moves, copies and deletes them like any callout.

**The end of the leader.** `Scratch` row 1 holds the end in the callout's own frame: `X` and `Y`, and `A`, `B`
and `C` for the working.

* **Tied to nothing**, all five are numbers, and the end stays where it was put as the callout moves.
* **Tied to a shape**, they are formulas. `A` and `B` are the distance from the callout's pin to the target's
  (`CALLOUTTARGETREF()!PinX` and `PinY`), and `C` the share of it inside the target's box. `X` and `Y` carry the rest of the
  way into the callout's frame through its turn and flips.
* So **the leader ends at the edge of the target nearest the callout**. A callout inside the target's box ends at its own middle.
* A move of the target moves the end, and a move of the callout alone makes the leader longer or shorter. A recalculation does
  both, for the formula engine reads `CALLOUTTARGETREF` through the shape's `Relationships`.

**The tie.** It is held **on both sides**: the callout's `DEPENDSON(6, Sheet.<target>!SheetRef())` and the
target's `DEPENDSON(3, Sheet.<callout>!SheetRef(), ...)`.

* A call of any other code (1, 2, 4, 5, 7 to 11) is kept as it is. A target that cannot be read as `Sheet.<id>` is kept as its
  text.
* Tying, untying, a copy and a delete change both cells, and an emptied call stays as `DEPENDSON(3)`, as files hold such calls.
* A shape has at most **256** callouts.

A callout is tied to a shape of the page's **top level**, and is itself on it: the end is worked out from
the target's pin, which is in its parent's frame.

* So a shape inside a group is no target (tie the group: the words say so), and a callout inside a group cannot be tied.
* **A target that becomes a member of a group loses its callouts**, by Group or by Add to Group. The tie goes from both shapes, and
  the end of the leader stays where it stood on the page. So does the end of a callout that goes into a group without its target.
* A callout and its target that go into one group together keep their tie.
* A guide is no target, and a shape is no target of itself.
* A tie that would make a circle of callouts, each reading the pin of the other, is refused.

A callout for a shape goes up and to the right of it, 0.3 inch off its box.

* It goes to the left for the right bracket, whose leader leaves by its right side, and for a design whose recipe has the end in
  the right half. It goes below or to the other side when that would leave the page.
* The next callout for the same shape goes one callout's height higher.
* A basic callout tied to nothing has its end below it and off its left side, or off its right for the right bracket. A design
  has it where its recipe has it, and one with no pointer below it near the left.

A shape that moves takes the callouts tied to it, and theirs, along by the same distance, **in the same undo
step**. That holds for `shape.move` (a drag and a nudge), `shape.align`, `shape.place` (the pin set in the Size & Position window)
and the AutoConnect copy.

* The callouts are not counted among the shapes moved. A callout named with its target moves once. A shape inside a moved shape
  that is moved itself is carried by both, and its callouts go by the sum.
* The shapes moved are looked at once each, whatever the nesting, and the callouts are found with one walk of the page for all
  of them.
* A shape that names more than 256 callouts, or a move that would take more than **20,000**, is refused in words. So is a
  `Relationships` formula that names more than **20,000** shapes, which is read that far and never rewritten.

A copy of a shape (`edit.copy`, `edit.cut`, `shape.duplicate`) takes the callouts tied to it on the page's
top level, and theirs. A paste ties each copy to the copy of its target, and the original keeps its own.

* **A callout copied alone is a callout tied to nothing**, and holds its end where it was in its own frame.
* A shape copied whose callout is not copied is tied to nothing.

Deleting a shape (`shape.delete`, `edit.cut`, the shapes of a layer) deletes the callouts tied to it, and
theirs.

* **A callout with its own `LockDelete` stays.** It loses its tie to the shape that goes and keeps the callouts tied to it, and
  the answer's `locked` and `says` name it. A callout on a locked layer refuses the whole delete.
* Deleting a callout takes its name out of its target's `Relationships` in one pass, so no cell names a shape that is gone. A
  later drawing may give the `ID` again.
* **A shape operation is no delete of this kind**: Union, Combine, Fragment, Intersect and Subtract leave the callouts of their
  originals, tied to nothing.

A tile's picture is the callout the command makes, **drawn by the renderer** on white paper from a
drawing of its own. A basic tile comes from a page of 2.4 by 1.4 inches, 120 by 70 pixels at 50 to the inch. A design comes from
a page of 1.8 by 1.08 inches, drawn at the pixels its tile takes on the screen. So a tile cannot show a figure the command does
not make. Pointing at a tile names it and shows no preview on the page, which would be an edit.

**In the window**, the Callout control opens the gallery: fourteen tiles in rows of four, four, four and two, then under the
heading **Decorative** the eighteen designs three to a row. A list longer than the window scrolls and follows the keyboard.

* The pointer's tile has an accent ring inside it, and the keyboard's tile a dashed ring round it (arrow keys, Enter chooses).
  The tile of the callout selected has a heavier ring, a corner mark and the screen reader's pressed state.
* Choosing a tile adds a callout and changes none. A press sends `window.callout {style?}`, which sends `callout.insert` with
  the shapes selected on the page on view as `ids`, else the middle of the drawing area as `x` and `y`, and selects the callouts
  made.
* **A callout that is the one shape selected shows a yellow handle at the end of its leader** (the theme token
  `callout_handle`). A drag of it onto a shape, a connection point or a shape within reach, is `callout.attach`; the callout
  itself never counts. A drag onto bare page is `callout.detach` with the place.
* Each is one undo step. Escape drops the drag, and a press with no drag sends nothing. The drag is drawn as the line from the
  callout to the pointer, green over a shape it would tie to.

**Files.** A callout is cells.

* `.diacraft` holds it as the model. **VSDX** writes its sections and both `Relationships` cells, and a VSDX file's own callouts
  are read by the same reader and tied or moved by the commands. A file's callout has no `User.CalloutStyle`, so
  `callout.attach` ties it and leaves its figure to its own formulas.
* **`.odg`** carries the shape and its formulas as DiaCraft's own data on it. A callout's tie, the end of its leader, its
  figure's formulas and its text come back from each format, and a target moved after the reopen takes the callout along.
* **A design** is the same cells in each format: its inks, markers, legs, words and tie come back, and a shape moved after the
  reopen takes the whole figure along. Its text colour is held as a value.
* A callout tied to a shape an opened `.odg` held saves over the file: the shape the callout's formula names is given its `ID`,
  and the callout follows it after a reopen.

**Not built.**

* Callout shapes of stencils other than the data callouts: they connect, and are not tied.
* A callout tied to a shape inside a group: tie the group.
* A leader that ends at the target's outline rather than its box, or follows a target turned past its box.
* Typing opened at once in a callout made, and a colour control of the callout's own.

## Containers

Insert, Diagram Parts, **Container**; the Container Format tab (Size, Container Styles, Membership); and right-click,
**Container**, Add to Underlying Container. A container is a frame that holds shapes, with a heading.

**The model is the ShapeSheet and nothing else.** A container is a shape typed `User.msvStructureType` `Container`. Who it holds
is its `Relationships` cell, `SUM(DEPENDSON(1, Sheet.<id>!SheetRef(), ...))`, and each member names it back under 4.

* A shape on a container's edge holds 7 to 10 instead of 4 (left, right, top, bottom), and the container holds it under 1.
* A list's or a callout's call in the same cell (2, 3, 5, 6, 11) is kept as it is, in its place.
* `CONTAINERMEMBERCOUNT`, `CONTAINERCOUNT` and `CONTAINERSHEETREF` read the same cells.

The galleries have two sets of looks: **14 older styles**, where a container is one shape, and **15 designs** of DiaCraft's own,
where it is a group. The designs are drawn in code from the boards of [the design
notes](../design/decorative-sets/0.2.6/implementation.md#containers). They are Marsh Header, Folio Tab, Quarry Lane, Reed Sleeve, Lacuna
Rim, Sail Canopy, Pier Posts, Dune Pocket, Sounding Bay, Elm Ledger, Harbor Hinge, Tern Nest, Coil Frame, Silt Terrace and Polder
Rail.

### What the commands do

* **`container.add`** with `ids` makes the box that holds them with a margin and the heading, **at the back of the page**, and
  holds them. A shape that was in another container leaves it, and one in a locked container refuses the command.
* Without `ids`, an empty container is dropped at `x`, `y`, else the page's middle, and **holds nothing, even over shapes**. An
  empty container of an older style is 75 by 50 mm, or 3 by 2 inches on a US page; a design is 240 by 130 units, 10/3 by 1.8
  inches.
* **`container.style`** puts the frame, tint, strip and heading alignment of an older style, or the members of a design, in
  place of the container's look. Its size, heading text, members and settings stay, and so does a heading side the person chose.
* It refuses in words an instance of a master with no style of the gallery, which keeps its master's look. It also refuses a
  design on a swimlane part, on a group with shapes of its own, and on a heading with a field that reads the container's own
  cells.
* A change from a design to an older style is refused the same way where a field of the title reads the title's own cells. A
  formula a person put on a title's colour or margins stays through a change of design.
* **`LockFormat` does not hold a container's style, its heading or the turn of its lane labels**. The
  commands go through, and the container keeps the lock.
* **A design whose drawn part has `LockDelete` on is not drawn again**: another style, and a heading on another side, are refused
  whole in words that name the part.
* **`container.heading`** sets the heading's side (`top`, `right`, `bottom`, `left`), or turns it one side on clockwise (Rotate
  Heading). The container makes room by its resizing setting, and a design is drawn again turned to that side.
* For an older style it writes only what lies on that side: the outline with its strip and divider, the text block and the row that
  names the side. The line, the fill and the text's format stay, a person's and a flowchart style's among them.
* It refuses in words a container a file holds, which has no heading of DiaCraft's until a style is chosen. It also refuses an
  instance of a master with no style of the gallery, whose look is its master's.
* **`container.margin`** sets the room kept round the members, in inches or a preset word: `none` 0, `narrow` 0.1, `medium` 0.25
  and `wide` 0.5 inch. The container is brought to it by its setting.
* A cross-functional frame gives the length to every lane of its structure, in the reference's cells.
  Any other container holds it in `User.DiaCraftContainerMargin`. A lane of the frame on a locked layer is not written, and `notes` says so.
* **`container.fit`**, Fit to Contents, makes each container the box that just holds its members. One with no member, a turned
  one, a group other than a design's and one that holds itself are left alone.
* **`container.auto_resize`**: `none` keeps the size, `expand` (Expand as Needed) grows it to hold a member and never shrinks it,
  and `fit` (Always Fit to Contents) keeps it the size that just holds the members.
* **`container.lock`** toggles from the first container when `locked` is left out, and writes both lock cells.
  A call that names a cross-functional flowchart's frame, not a BPMN pool's, is refused whole in words
  that say its Lock Container is fixed.
* **`container.disband`** deletes each frame, and its members stay, as members of the container that held the frame. A holding
  container on a locked layer is passed over, and `notes` says so.
* It refuses a locked container, a cross-functional frame aside, whose lock holds none of the lists it releases. It refuses a
  container that a locked one holds too, as that one loses no member.
* It refuses a container with `LockDelete` on, for the frame is deleted, and one that holds a shape on a
  locked layer.
* **`container.add_member`**, Add to Underlying Container: each shape joins the container beneath it, or the one named, wherever
  the shape is.
* A list the call names takes the shape at its end. A list whose members are then all containers, which would
  read as a list of lanes, is given `User.DiaCraftSwimlane` = `other`, and stays a plain list that takes the next.
* **`container.attach_edge`** makes the shape a member whose middle is on that edge. It stays there as the container is moved or
  resized. It moves the shape named and no other.
* **A shape that `LockMoveX` or `LockMoveY` holds is attached when it lies at the edge**, within 0.1 inch on paper, and keeps its
  place on that axis. The answer then has `locked` and `says`, as a move's.
* One that lies farther from the edge, or past its end, on an axis such a lock holds is refused in words that name the lock, with
  nothing changed.
* The text commands that name one shape (`shape.set_text`, `text.insert`, `text.insert_field`, `text.field_sample`, and
  `text.format` of a range) write the **title member** of a design container. So a program writes a design's heading as it
  writes any container's. `shape.ungroup` refuses a design container in words: Disband Container is the way out.
* The window's commands are `window.containerAdd {style?}` and `window.containerDo {op, value?}`. The ops are `style`, `heading`,
  `margin`, `fit`, `auto_resize`, `lock`, `disband`, `select_contents` and `add_member`. They add what only the window knows (the
  shapes selected, the page on view, the middle of the view) and call the commands above.
* A container command that names a shape or a `container` on a **locked layer** is refused in words with nothing changed.
  A container on a locked layer that a command does not name is left as it is, and `notes` says
  so.

### What `container.info` tells

Each container among `ids` is `{id, style, heading, resize, margin, locked, members, inside, title, text_shape, takes_designs,
nearest_style, format_tab, window_acts, lock_fixed}`.

* `title` is the heading's words, up to 1,024 characters. `text_shape` is the shape that holds them: a design's title member,
  else the container.
* `takes_designs` says whether a design can be put on it. `nearest_style` is DiaCraft's style nearest to the gallery style of a
  container a drawing holds, else null.
* `format_tab` says whether selecting it brings the Container Format tab. It is false for a container that holds
  `User.msvSDContainerNoRibbon` TRUE and for a UML classifier. `window_acts` says whether the
  window's container commands act on it. `lock_fixed` says whether its Lock Container is fixed, as a cross-functional
  flowchart's frame's is.

### The looks

A container is a **shape with no master** with its own cells, so a drawing needs no stencil to have one.

* It has one `Geometry` section whose rows are in the forms of the basic shapes (`0`, `Width`, `Width*k`, `Height`,
  `Height*k`), with no flag set (`NoFill`, `NoLine`, `NoShow` 0). Those are what an `.odg` saved in place can hold.
* The frame is a ring, the strip's divider a two-point path, and a corner bracket goes out and back along its arms; none encloses
  an area.
* The heading is the shape's text, in a text block that is a strip along one side, turned a quarter on the left and the right.
  Where the style has a divider or a heading bar, the block reads its place from that edge, so it stays in the strip through a
  resize. It is bold, and `Paragraph` `HorzAlign` aligns it left or centred, as the style says.
* The 14 styles combine four frames (plain, heavy, dashed, corner brackets) or none, a tint or none, a strip with a divider or
  none, and the heading's alignment. The look is drawn in code, and the gallery tiles are drawn from the same table in the
  theme's colours.
* A command that changes the container's size makes its outline again, for the divider is a share worked out for a size. A drag
  of its box by hand leaves the divider where its share puts it.
* **A container master** is a master whose dress has the container role, with `User.msvStructureType` `Container`, a heading
  side, a margin and resizing, and no style row. **It is a container like any other and keeps its own outline**. A shape dropped inside joins it, a move takes its members, and `container.fit`, `container.margin` and
  `container.auto_resize` change its box.
* No container command makes its outline again: only a container with a `DiaCraftContainerStyle` row is redrawn. One with a
  master and none draws its master's outline, whose size formulas follow the box.
* **`container.style` and `container.heading` on it are refused in words**, for they would put the gallery's look in place of
  the master's.

Each older style is nearest to one style of the reference gallery, and a container made in it takes
from that style, in the units of the page:

* the size of an empty one, 75 by 50 mm or 3 by 2 inches;
* **twelve connection points**, three a side, in the reference's order;
* the margin round the members, 3, 4, 6 or 9 mm, or 0.125, 0.15, 0.25 or 0.375 inch;
* the text's size, 10 or 12 points, and margins, and a lock of the width and height rules (`LockCalcWH`) on a metric page only;
* the layer `Container`, before the active layers. A locked one takes none, and `notes` says so.

A change of style leaves the size, the points, the margin and the text's size as they were. The reference's container is a
group of a frame and a heading, and DiaCraft's stays one shape, so the heading's strip and alignment are DiaCraft's. Designs, and
containers of drawings made before, keep their cells.

A shape has one fill and one line, and a design has two or three inks, so **a design container is a
group** with no geometry of its own.

* The group holds the role, the settings, the four connection points and the ties. Each member is one fill and one line, and its
  `User.DiaCraftContainerPart` row names the part.
* Every drawn member is the group's box, placed by `GUARD`ed formulas of the group, so a resize draws the design again and
  nobody drags a part away.
* The group is `SelectMode` 1, so a click picks it first, and `IsTextEditTarget` 0. The **title member**, last, holds the
  heading's words, so typing on the selected container goes to it. The words are in the heading's region, bold, in the ink that
  reads on it, turned a quarter for a heading down a side.
* A design container fits and grows like any container, though other groups are left as they are.

A design is drawn on a container of 240 by 130 units, the heading along the top. **One unit is 1/72 inch
on paper**, and the recipe's strokes are paper widths.

* A share is a share of the box. A number of units, such as a radius, a post or a bevel, is that long in a box whose shorter
  side is 130 units or more, and shrinks with a smaller one.
* The inks are paper `#EFE9DC`, ink `#0B0B0C`, teal `#007A8C`, mist `#C3DCD6` and rust `#AE6549`. They are literal colours: **a
  theme does not recolour a design**.
* Every member also sets what a theme would otherwise answer and that would show: rounding, shadow, gradient, line cap,
  arrowheads and see-through. The title's words take the theme's font, for a design names none.

A design starts with 10 units of room round its members. The heading is a share of the box's depth:
Marsh Header 18%, Reed Sleeve and Harbor Hinge 12%, Sounding Bay 25%, the others 20%, and Polder Rail 9 units more. So a fit
makes the box deep enough that the share holds it clear of the members. The whole design turns with its heading. Quarry Lane,
Reed Sleeve and Harbor Hinge start with the heading on the left.

**The words move with the look.** A change between an older style and a design moves the heading's text, its
fields, its `Character`, `Paragraph` and `Tabs` rows and the text cells a person set, between the container and the title member.

* The design's ink goes on the rows with no colour of their own, and goes when the design is taken off, so a colour a person
  chose stays. The heading's alignment is the look's.
* A heading with a field that reads the container's own cells is refused a design in words.

A change to a design, or between designs, and a turn of the heading draw the members again.

* What a person changed on a drawn member, its fill or its line, is replaced, as a style replaces a container's own look.
  Words typed on a drawn member, after a second click picked it, are its own.
* Members keep their `ID`s where the look has a part for them, and the title always does. A member that goes is unglued.
* A group that holds shapes of its own is not made an older style, which would take them with it. A change that draws the
  members again is refused in words while a drawn member holds words of its own.
* Members drawn again follow the page's theme as any shape does, their inks being their own.

A heading side the person chose stays through a change of look. A side that is the old look's own (top
for every older style and twelve designs, left for three) gives way to the look's own.

**CONTAINER-DESIGN-FILES.** A `.diacraft` and a VSDX drawing keep every member, its formulas of the group and the title, and save
every change in place.

* An `.odg` holds a design as a `<draw:g>` of custom shapes, and **Save As keeps the look**. Read again, each member holds its
  place and size formulas and the group its own. So a resize stretches the members with the group,
  and a change of look or a turn draws them again.
* Each part's outline is written for other programs too, for every path formula is one share of a side (`Width*k`) or a
  function. A formula that adds shares of one side would be written as a plain rectangle. A group that nothing names is numbered
  afresh. What another program shows for a design is not checked.
* **In a drawing read from an `.odg`**, a resize, a move, a margin, a lock, a design put on, a delete and Disband save in place.
  A change of a design's look, a turn of its heading and an older container made a design are refused in words with nothing
  written. A member added is refused as for any container. A change of a title may be refused too, for a design and for an older
  container alike.
* Save As a `.diacraft` drawing keeps every one of these. No Save As writes a flat `.fodg`.

### Settings, locks and the tab

A container's settings are `User` rows of DiaCraft's own:

* `DiaCraftContainerStyle`, the style id;
* `DiaCraftContainerHeading`, 0 top, 1 right, 2 bottom, 3 left;
* `DiaCraftContainerMargin`, a length;
* `DiaCraftContainerResize`, 0 none, 1 expand, 2 fit;
* `DiaCraftContainerLock`, 0 or 1, beside the reference's own cell.

A container with none of them, as a file holds it, is **Expand as Needed with a quarter inch of margin, unlocked unless the
reference's cell locks it, with no strip of DiaCraft's**. The strip is 0.3 inch. A container DiaCraft makes is Expand as Needed.

**Lock Container is the reference's `User.msvSDContainerLocked`.**

* A container whose cell holds TRUE, its own or inherited, is locked, and one whose cell holds FALSE is not. Where it holds no
  such cell, DiaCraft's `User.DiaCraftContainerLock` says. Where the two differ, the reference's wins.
* Opening writes nothing: a file whose two cells differ keeps them as read until Lock Container is next written. Every write of
  Lock Container writes both, the reference's as a truth value.
* **A cross-functional flowchart's frame holds TRUE in both**, as the reference's dropped frame does. That is the frame
  `swimlane.create`, a Swimlane dropped on a blank page and the templates make, and the hidden frame a program drops by its id. A
  BPMN pool's frame does not.
* **Its lock is inert for the flowchart's own shapes**: the lists of lanes and phases, the lanes, the phases and what a lane holds
  at any depth. A Delete, a Cut, a move, a Disband and a lane or phase inserted do with them what they do with the frame unlocked.
* **It holds every other shape, as any locked container does.** A shape dropped over the frame outside its lanes joins nothing,
  `container.add_member` to the frame is refused, and a shape the frame holds of its own is not deleted, cut or moved out of it
  unless the frame goes too.
* A list, a lane or a phase still joins a flowchart's frame. A frame whose lists have gone is still a flowchart's frame.

**The Container Format tab.** **A container that asks for none brings no tab.**

* A container that holds `User.msvSDContainerNoRibbon` TRUE, a number other than 0 once worked out, its own or inherited, brings
  no tab. Neither does a UML classifier, whatever its row says. A container with no such row, or with it FALSE, brings it.
* DiaCraft's masters for the parts of a cross-functional flowchart, of a BPMN pool and its lane, of a UML Activity's containers
  and of a data graphic legend write the row TRUE. They are `xfunc.*`, `swimlane.create`, `bpmn.pool`, `bpmn.lane`,
  `uml-activity.cff-container`, `swimlane`, `swimlane-vertical`, `separator`, `separator-vertical`, `swimlane-list`,
  `phase-list`, and the legend's `outer-list`, `inner-list` and `field-container`. The parts of a file the reference wrote hold
  it too.
* **The commands act all the same.** `window_acts` is false for a list that holds the row and for a classifier, which the window
  leaves out of `window.containerDo`. It is true for every other container, the frame, the lanes, the phases and the pool among
  them.
* So `window.containerDo`, the right-click row Add to Underlying Container, the keys and the `container.*` commands act on a part
  that brings no tab as on any container. `container.lock` still refuses a cross-functional flowchart's frame.
* With such a part selected beside a container that brings the tab, the tab shows and acts on both.

### Membership and what follows

A shape is **inside** a container when the middle of its box is in the container's box.

* It joins the **innermost** container it is inside, the smallest box, is a direct member of one, and leaves it when its middle
  is outside the box. A shape moved into an inner container leaves the outer one, which holds the inner container.
* **A container joins another only when its whole box is inside.** A copy a paste step off its original may have its middle in
  the original, and is not nested in it. Once in, it stays while its middle is.
* A shape never joins a container it holds, itself or through its members. A list takes no member by a drop, a classifier list
  aside.
* **A locked container takes no member**: a drop over it does not join, and `container.add_member` and
  `container.attach_edge` are refused. A cross-functional frame's lock holds none of its flowchart's own shapes.
* A member of a locked container stays in it, and **cannot be moved out of it**: the move is refused in words. A locked container
  loses no member.
* It **cannot be deleted or cut** either, as a Cut takes off the page what a Delete takes. That holds
  also with another container that holds it and is deleted or cut. A file may tie a shape to two containers: the whole command
  is refused, with or without a connector glued to what goes.
* **It loses none by the other commands that take shapes away**, which are refused in the same words before they write anything.
  They are Group, Add to Group, the shape operations that delete their shapes, Ungroup of a group that is its member, and Disband
  of a container it holds.
* A container on a locked layer loses none by Group, Add to Group and Ungroup either.
* A locked container cannot be disbanded. Deleting it still deletes what it holds, but for the members with `LockDelete`, which
  stay.

Moving a container moves what it holds by the same distance, nested containers too; a member named as
well moves once. A member with `LockMoveX` or `LockMoveY` stays on the axis it is locked on, and is a member still.

* **One walk finds what goes with a shape, shared with the callouts**. A shape that moves takes its callouts,
  its members when it is a container, and what is tied to those, such as a callout of a member or a container inside a
  container. Each shape is looked at once. A thousand levels of nesting cost two
  walks of the page.
* `shape.move`'s `moved` counts the shapes named, not the members or callouts that go with them.
* All that follow one edit are at most 20,000, and a drawing that has more is refused in words with nothing moved. A shape on a
  locked layer among them refuses the move.
* **The `Relationships` cell has one reader and one writer**, used by the callouts, the containers and the window.
* Copying (`edit.copy`, `edit.cut`, `shape.duplicate`) copies what a container holds, and the copies' ties are renumbered to the
  copies. A tie to a shape that was not copied is taken out, and a copy of a member alone joins the container it is put inside.
* Deleting a container deletes what it holds, but for the members with `LockDelete`, which stay on the page.
* Bring to Front and Bring Forward take what a container holds along, and Send to Back does not.
* A shape dropped, moved, resized, pasted, cut or deleted brings the containers it touches to their setting.
* **A layout command moves shapes as a move does.** Re-Layout Page, the organization chart layouts, Auto Space, Auto Align and
  Move off Page Breaks join, leave and fit containers for the shapes they move by name, in their own undo step. A member of a
  locked container that would leave it refuses the call, and a container on a locked layer is passed over and noted.

**`shape.move` of a container moves it and every member that can move, and leaves a member whose move a
`GUARD` refuses where it was.**

* A follower, a member or a callout tied to a shape moved, is moved by writing its pin, or the ends of a one-dimensional shape
  that are not glued ([MOVE-1D](shapes.md)). One of those cells under `GUARD`, its own or its master's, leaves the whole
  follower where it is, still a member, with what follows only it.
* The answer names it under `left` and in `notes`. An example is "shape 3 was left where it was: a GUARD protects its cell
  `BeginX`, which the move would write (it follows the shapes moved, as a member of a container or a callout)".
* Five are named, with a count past them, and the status bar shows it.
* The move is one undo step. A shape named whose own cell is guarded still refuses the move in words, and so does a follower on
  a locked layer.
* The other commands that carry followers (`shape.align`, `shape.place`, the fit of a container, Re-Layout Page) still refuse such
  a move in words.

**The box a container needs** holds its members' boxes, grown by its margin on every side and by the
heading's strip on the heading's side. A member never lies under the strip.

* Fit to Contents makes the container exactly that, and Always Fit does it after every change. Expand as Needed makes it the box
  that holds what it is and what it needs.
* A member on an edge is on the border and asks for no room, or a fit would grow the box to hold it and move it out.
* **A fit is planned in memory in one pass and written in one.** The containers it reaches, those named and every one above them,
  are ordered each after the ones it holds, and each is sized in one write. The page is recalculated once.
* **A command fits at most 4,096 containers**, and a plan that reaches more is refused in words before anything is written.

**No tie names a shape that is gone.** Every command that takes shapes off a page takes their names out of
the ties of the shapes that stay, inside groups too. So a shape given such an `ID` after a save and a reopening is not taken for a
member.

* That covers `shape.delete`, `edit.cut`, `layer.delete` with its shapes, `container.disband`, the shape operations, Ungroup, and
  Remove from Group when its group goes.
* A shape operation that makes one shape puts it in the containers and lists of the first shape named. The other shapes leave
  theirs.
* A member with `LockDelete` that outlives its frame keeps its other ties and joins no other container.

**Only a shape of a page's own list is a member; a shape in a group is not.** A group is one shape, and joins
a container as one.

* **A group made of a container's members takes their place in it**, tied on both sides. The container names the group and not the
  shapes in it, and its other members stay.
* So the group goes with the container when it is moved, copied, cut or deleted, and Select Contents selects the group.
* **Ungroup makes its shapes members** of the containers the group was in, in the group's place and in their order. That holds for
  a group that was dropped into the container too.
* Remove from Group makes the shape taken out a member of the containers its group is in, after the group. It passes over a locked
  container and one on a locked layer.
* A shape that Add to Group puts into a group leaves its container.
* Shapes that no one container names together make a group in the innermost container that holds each of them, and in none when
  there is no such container.
* The commands say nothing of it. Undo gives back every tie.
* A container that loses its shapes this way is brought to its setting.

**A container goes into a group with everything it holds, and Ungroup gives it back complete.** This is
DiaCraft's rule and differs from the reference application on purpose.

* `shape.group` and `shape.add_to_group` take, with a container or a list, what it holds at every depth. That is the rows of a class,
  a container in a container and the lanes of a flowchart with their shapes. A shape named by itself as well counts once.
* The shapes keep the drawing order they had on the page. A container that holds shapes may be named alone.
* What a lock holds refuses the whole command, as for the shapes named: a member on a locked layer, or in a locked container that
  stays on the page.
* **The ties between two shapes of one group stay**, on both sides, in the group and in a saved file. A copy of the group has ties
  between its copies.
* **They rest while the shapes are in the group.** A container moved alone inside its group, by its `ID`, does not carry its members.
  It takes no member by a drop and is not brought to its setting. After Ungroup a move of the container carries them.
* `shape.remove_from_group` of a container takes what it holds out of the group with it. Of one member alone it takes that member,
  which leaves the container.
* A tie to a shape outside the group goes, on both sides. The group takes the container's place in a container that held it.
* **The reference application** takes only the shapes selected. What a container holds stays on the page, does not go along with the
  group, and is no member any more, also not after Ungroup.
* That was read by hand for a plain container. For the rows of classes the move could not be read.

A `Relationships` formula that is not a `SUM` of `DEPENDSON` calls is never rewritten.

* An automatic step, a move's membership or a fit, leaves that shape and its containers as they are and says nothing. A command
  that names it is refused in words (`... is not a list of ties`).
* A formula that names more than 20,000 shapes is read that far and not rewritten, and a container that would name more is
  refused in words, with nothing written.

**Membership is a tree.** A container is never its own member, directly or through the shapes it holds, by its
members (code 1) or by the containers its shapes name (code 4 and the edges).

* Every tie a command makes is checked first. So `container.add` round a container, a move or a drop of containers,
  `container.add_member`, `container.attach_edge`, a paste, a duplicate, an undo and a redo leave no loop.
* The container a shape goes into is looked for with the ties the command has made so far counted. A tie that would close a loop
  is refused in words (`... a container is not put inside what it holds`).
* **A loop a file holds is broken when the file is read**, `.diacraft`, VSDX or `.odg`. The page's shapes are walked depth first
  in drawing order, and the tie that leads back to a shape the walk is still inside is taken out on both sides.
* So of two containers that hold each other, the one drawn first keeps the other. A loop of any length loses one tie, and a tie
  of a shape to itself goes. Every other call stays in its place.
* The open says so among its warnings (class `container_loop`) and is no step of the history. A VSDX file's open says it first.
  An `.odg` file's open says it after the note of what the drawing does not hold, and lists the loops within the report's cap,
  with one line that counts the pages whose loops did not fit.
* A loop among the copies of a paste is broken the same way, and `notes` says so.
* A file of a loop of ten thousand containers opens as a chain. A page past the work budget is left as it was, and the note says
  it was not looked at.
* The walks that follow a move and the fit visit each shape once and leave a container in a loop alone.
* A VSDX file saved in place after such an open, with no edit, gets the repaired ties. The drawing stays
  clean, and the next open finds no loop.

**A command's reads of containers are one budget**, the edit's 8,000,000 steps, so a move's followers, its
membership step and its fit add up.

* A shape visited, a tie read, a box measured and a container looked at are steps, charged before the work is done. A container
  looked at costs one step for every eight shapes it is tried against. **A budget
  that is spent is an error in words wherever it is met, never "no box" or "no container".**
* Every listing that holds each shape once asks a set and not a search of its list. The ties keep an index, and taking out N
  shapes is N steps and one pass.
* Containers nested a thousand deep fit to the outermost, and ten thousand containers that hold the same shapes are refused in
  words. A container of 20,000 members is read in one pass, and 4,000 members moved among 2,000 containers keep their places.

### Lists

A **list** is a container typed `List` by `User.msvStructureType`, whose members lie in a sequence. It holds them under code 2 in
the order its formula names them, and each member names the list under 5. DiaCraft lays out a classifier list, a list of lanes
and a list of phases.

* `list.info` refuses in words a shape that is no list.
* `list.insert` puts top-level shapes into a classifier list at the place `at` among the items tied both ways. 1 is the first,
  none or past the end is the end, and below 1 is 1. It passes over a shape already in the list, and lays the list out.
* It refuses in words a shape that never joins and a locked list.
* `list.reorder` moves items of the list, tied both ways, to the place `at`, the nearest when out of range, keeping their order.
  It refuses in words a shape that is no item and a locked list.
* A classifier and a list of lanes or phases are laid out. Any other list has its order changed and nothing moved.
* **A list's members keep their order in a VSDX file**: code 2 is written in list order, never sorted, with the code 5 of each
  member beside it, for a classifier list as for a list of lanes.

### Files

A container is cells. A VSDX file holds it in the `User` section and the `Relationships` cell of its shape and its members, and
`.diacraft` holds the model.

* An `.odg` holds it in DiaCraft's markup beside the shapes, for OpenDocument has no container. The `.odg` save note says the ties
  are cross-shape formulas a LibreOffice save would drop.
* **In a drawing read from an `.odg`, a shape that joins a container is saved in place**: the container's number is written where
  the reader takes it, so the shape's formula names the container after a reopen.
* A design container is a group of shapes in each format: a `<draw:g>` of custom shapes in an `.odg`, whose own cells DiaCraft's
  data holds.

**Not built.**

* A container inside a group follows nothing until the group is taken apart: the rows of a class in a group are
  not laid out again.
* The Size & Position panel writes a pin directly, so a container it moves does not take its members. Align moves members with
  their container, but does not settle membership afterwards.
* A connector is a member when its middle is inside, and no rule asks for both its ends. The specifications count a connector
  with an end outside as not held.
* A list takes no member by a drop, a classifier list aside: the swimlanes' lists are built by their commands. A list a file
  holds is laid out when it is a list of lanes or phases or a classifier list, and left as it is
  otherwise.
* A UML Activity starter route, and a data graphic legend made as a structure.
* Wireframe containers that fill from their items need the wireframe stencils.

A shape snaps to the lines of a container's room. The Heading Style's alignment commands are the
ordinary paragraph ones.

## Swimlanes

The File view's `New` page, **Cross-Functional Flowchart**. The Cross-Functional Flowchart tab: Insert (Swimlane, Separator),
Arrange (Orientation, Direction, Margins, Move Earlier, Move Later) and Design (Rotate Lane Label, Style). The Cross-Functional
Flowchart Shapes stencil (Swimlane, Separator), and right-click on a lane or a phase.

A cross-functional flowchart is a **frame that holds a list of lanes and a list of phases**. The lanes are containers laid out in
a sequence, and the phases are bands across them. A shape dropped in a lane is its member and moves with it.

**The model is the ShapeSheet and nothing else.**

* The frame holds the two lists under code 1, and each list names it under 4.
* **A list holds its members under code 2, in the order the formula names them**, and a writer does not sort it. Each member
  names the list under 5.
* A lane holds the shapes dropped in it under 1, and each names the lane under 4.
* `LISTMEMBERCOUNT`, `LISTORDER` and `CONTAINERMEMBERCOUNT` read the same cells.

The lanes build on [the containers](#containers), with no second container engine. A lane is a container of the gallery's
`strip-centre` look, and membership, the followers' walk, the fit, the locks and the loop rules are the
containers'.

### What the commands do

* **`swimlane.info`** tells at most 512 lanes and phases, and of each label its first 256 characters. A label is read from at most
  1,024 parts of its text, a step of the command's budget for each part walked.
* Its `margin` is in inches: the frame's `User.visMargins`, as the Margins menu marks it, and 0 for a structure with no frame. Its
  `style` is null for a frame that names none. Each part among `ids` has a `role`: `frame`, `lanes`, `phases`, `lane` or
  `phase`.
* **`swimlane.create`** makes the frame, the list of lanes and the lanes, and, for `phases`, the list of phases and the phases, at
  the back of the page. It holds no shape that lies under it.
  * `lanes` is 1 to 256, by default 3, or as many as `labels` or `thicknesses` hold. `phases` is 0 to 256, by default 0. `x` and
    `y` are the first lane's top left corner.
  * `labels` gives each lane its own title, the first lane first, and `thicknesses` each lane's own thickness in inches, at least
    0.4. The lanes they do not reach take `label` and `thickness`.
  * A list longer than the lanes, or than 256, or that holds anything but texts or numbers, is refused in words.
  * `margin` is the room round the frame's lists and round what each lane holds, in inches, for the frame and every lane it
    makes. `phase_band` is how thick the band of the phases' titles is, 0.1 to 4 inches, by default 0.35.
  * `style` is one of the twelve, by default `no-fill-1`.
* **`swimlane.insert`** puts a lane as thick as its neighbour before or after `lane`. It goes **at the end** when `lane` names
  another part of the structure, or nothing (then the page's first structure). The lanes after it, with what they hold, make
  room.
* In a styled structure the lane takes the style's lane look, and no other part is restyled.
* **`swimlane.insert_phase`** inserts a **separator**. The phase, the last by default, is split in two at `at`, a coordinate of
  the page along the lanes, or in the middle. `where` says whether the phase made is the second part or the first.
* **The length of the lanes is not changed.** A structure with no phases is given a list of two.
* **`swimlane.move`** puts a lane or a phase at the place `to` of its list, from 0, taking what it holds; the others make room.
* **`swimlane.resize`**: `size` is a lane's thickness or a phase's width, at least 0.4 inch. **A phase made wider takes the room
  from the next one**, and the last from the one before it. So the length of the lanes does not change. `length` is how long
  every lane is, and the last phase takes the difference.
* **`swimlane.orientation`** turns the structure over its diagonal.
* **`swimlane.direction`**, Change Direction, makes the structure `id` is a part of (else the page's first) run from the left, or,
  as its mirror image, from the right. A word that is neither, and a structure another program drew, are
  refused in words.
* **`swimlane.rotate_label`**, Rotate Lane Label, moves the label's strip of each lane named from its left to its top, or back.
  A frame or a list names all its lanes. The text stays, and a list of more than 512 lanes is refused in
  words.
* **`swimlane.style`**, Apply Style, puts one of the Style gallery's **twelve tiles** on the structure `id` is a part of (else the
  page's first). They are `no-fill-1` to `no-fill-3` and `fill-1` to `fill-3`, with the title bar across the top, and
  `side-no-fill-1` to `side-no-fill-3` and `side-fill-1` to `side-fill-3`, down the left.
* A word that is none of them is refused in words that list the twelve. A pool, which has BPMN's look, and a structure another
  program drew are refused in words.
* **A structure whose frame, list of lanes, lane or phase is on a locked layer is refused whole**,
  with `id` or without it, in words that name the shape and the layer.

### The tab's Page

The tab's Page sends one `command.batch`, one undo step named `New Page`. Then the page it made is on view.

1. `page.add` makes a page like the page on view.
2. `page.size` makes it **the printer paper's size, as the paper is held**: `page.setup`'s `paper.width` and `paper.height`, so
   portrait paper gives a portrait page.
3. When the page on view has a structure, the one holding the selection or else the first, `swimlane.create` makes one on the
   page. It copies the orientation, **each lane's title and thickness, the lanes' length (so the frame's size), the style and the
   margin**, from `swimlane.info`'s `lanes[].text`, `lanes[].thickness`, `length`, `style` and `margin`.

**The copied frame is no wider than the smallest of the old frame, the page on view and the printer paper as it is held, the
two less twice the structure's margin.**

* On an A4 page with a quarter-inch margin that is 8.268 − 0.5 = 7.768 inches lying across, and 5.827 − 0.5 = 5.327 inches
  standing; on Letter paper, 8.5 − 0.5 = 8 inches. The lanes' `length` shrinks to fit.
* The frame and every lane take that margin, in the cells names, and the frame's Margins menu marks it.
* None of the person's shapes is copied, nor the phases: the page's structure always gets one phase with the default title.
* A title longer than the 256 characters `swimlane.info` tells is cut there, and a title's formatting and fields are not copied.

### In the window

The window's command is `window.swimlaneDo {op, value?}`. It adds what only the window knows, the lane, the phase or the
structure selected, and calls the commands above. The lane or phase made is selected.

* The ops are `insert` with `before` or `after`, `separator`, `orientation` with `horizontal` or `vertical`, `direction` with
  `left_to_right` or `right_to_left`, `rotate_label`, `earlier`, `later`, and `style` with a style's id.
* The tab shows while the page on view has a structure, after Help and before Container Format. The window asks
  `swimlane.info` once for each revision, page and selection.
* A command that names a lane or a phase (`lane`, `phase`, `id`) on a **locked layer** is refused in words with nothing changed.
  **So is a layout that would move or resize a shape on a locked layer**, in the words of
  [the rule for what follows a shape](page.md): "laid out".

### Styles

A structure's style is the `User.DiaCraftSwimlaneStyle` row of its frame, one of the twelve ids. The Style
gallery, in the tab's Design group, shows twelve tiles in four rows of three, each with its name, and marks it.

* **A structure DiaCraft makes is Style No Fill 1**: by `swimlane.create`, by a Swimlane dropped on a page with no lanes, and in
  the template.
* **A frame with no such row**, such as a pool's or another program's, **has no style and keeps the look it was drawn with**.
  Opening and saving it changes nothing, and `swimlane.info` tells `style` null, until a person applies one.
* A lane inserted in a styled structure takes its look, with the strip of the lane it is put beside. The first list of phases
  takes the inside's fill. **The frame and the parts already there keep the colours, fills and strips they have**, and a phase
  inserted takes nothing.
* A structure made by a drop on a page of another drawing scale has its lane strips at the master's own measure ([Dropping a
  master on a page of another drawing scale](stencils.md#dropping-a-master-on-a-page-of-another-drawing-scale)).
* **A style keeps the measure the lanes have**: a lane's strip becomes the strip it had, scaled by the style's band over the old
  one's. So a style applied later does not draw it at the page's measure.

A shape has one fill, and a style has two inks on a part: the bars `#115472`, and the inside white or
`#7098AA`.

* **The frame fills its bars and nothing else**, in `#115472`. Its **title bar** is its heading strip, as thick as the frame's
  `User.visHeadingHeight`, across the top for the ordinary styles and down the left for the Side Title ones.
* A style with one also has an **edge band** a third as thick, 0.1 inch, on the other of the two sides: the left of an ordinary
  style, the top of a Side Title one. The frame's outline takes no fill (`NoFill` 1).
* **The inside is the lists' fill**: none for a No Fill style, where the page shows white, and `#7098AA` for a with Fill one, on
  the list of lanes and the list of phases.
* **The list of lanes lies behind the list of phases and the phases.** A style puts it there, and `swimlane.create` and a
  structure's first separator make them so, so that a separator's dashed line across the lanes stays seen.
* **Each lane fills its label strip** `#115472`, with the look `cff-lane`. Its outline takes no fill, so that a click inside still
  selects it. Its label is white, and so is the frame's title.
* **Every tile draws a line of `#0C445E` on every edge of the frame and of each lane**, as thin as DiaCraft's outline is.
* The ordinary "2"s have no edge band: the frame's near-left area takes the inside colour.
* **A "3" is its "1" with lane title bands a fifth wider**, 12 mm against 10. Each lane's band is the style's, in its strip, its
  text block and its `DiaCraftContainerBand` row, kept through a resize and a turned label.
* The edge band's thickness is DiaCraft's own. The colours are literal, not theme colours.

**Words typed on a part whose look fills its bar**, a cross-functional frame's title bar or a lane's label
strip, **are white, `#FFFFFF`**, as a style makes the words a part shows when it is put on.

* A style puts no colour on a part with no words, and a structure wears Style No Fill 1 from the start, when its frame has none.
* So a text set on such a part (`shape.set_text`, typing in the window, `text.insert`) whose first `Character` row holds no
  colour of its own takes the white in the same edit, one undo step.
* A colour the person gave the words stays, and a part with no bar, a phase or a frame with no style, is not touched.
* The colour is a cell of a row the characters use: `.diacraft`, VSDX and `.odg` keep it, and an `.odg` read from a file saves it
  in place.

**A cross-functional frame's title bar is as thick as its `User.visHeadingHeight`**: 0.5 inch on a frame made in
a US-units drawing, 10 mm in a metric one, and a file's own value on an opened frame. Its edge band is a third of it.

* The layout grows the frame outside its lists by the bar, so the lanes and phases lie clear of it where
  they were made. That holds for a structure made, a page the tab's Page makes and a structure a style is put on. A style puts
  the bar on at that thickness.
* A pool and every other container keep their strip, `User.DiaCraftContainerBand`, else 0.3 inch.
* **A frame with no style** has no bar, for it is the box of its lists, until a style is put on, which draws the 10 mm its cell
  holds.

**A cross-functional frame's margin is its `User.visMargins`**, the length the Margins menu marks, and **each
lane's is its `User.msvSDContainerMargin`**. The frame's own `User.msvSDContainerMargin` is 0.

* `container.margin` on a frame writes the length to the frame's `visMargins` and to every lane's `msvSDContainerMargin`, in one
  undo step, "Change Margin".
* A part that has the length already, within a millionth of an inch, the menu's mark, is not written, so the length marked is no
  step. The boxes do not move: the lists lay the structure out.
* A lane named alone takes the length in its own cell, and the frame and the other lanes keep theirs.
* A structure made writes its starting margin into the same cells, and a lane `swimlane.insert` adds takes a
  lane's starting margin.
* **What is read:** a part's reference cell alone. A part that holds none has the default margin, a quarter inch.
  `User.DiaCraftContainerMargin` on a frame or a lane is neither read nor written.
* **A pool DiaCraft made** keeps DiaCraft's own row, for its own rows and BPMN's cells hold different lengths. **Every other
  container** writes and reads DiaCraft's own row.

The frame of a styled structure **grows outside its lists for its bars**, as a pool's frame does for its
name strip, so that no lane or phase moves.

* A structure made at (1, 8) whose lists' box is (1, 5) to (7, 8.35) has a frame from (0.9, 5) to (7, 8.65) in Style No Fill 1.
* The frame's margin, 0.25 inch or 7.5 mm in a metric drawing, and each lane's margin are the room a Fit to Contents keeps round
  members, which the list layout does not use. **The bars do not add to them, nor they to the bars.**
* A frame resized by hand gives its lanes its size less the bars across them.

### The parts

A lane is a container of the gallery's `strip-centre` look, with its label on the left of a horizontal lane
or the top of a vertical one.

* A phase is a container of a look that is not in the gallery, `phase`: a dashed line at its beginning and a divider under its
  label.
* The frame is a plain outline with no heading. A list is typed `List` by `User.msvStructureType` and drawn with nothing.
* **A structure with a style** draws more: the frame its bars, the lists the inside's fill and each lane its
  label strip.
* Each is a **shape with no master** with its own cells, in the forms an `.odg` saved in place can hold.
* **Their `ObjType`**: the lane, the phase and both lists hold **4**, neither placeable nor routable, and the frame holds **1**,
  placeable. Each is the shape's own cell, written when DiaCraft makes the shape.
* **Their `Rounding`**: each part, the pool's and a BPMN lane included, holds a `Rounding` of 0 of its own. So a theme with
  rounded corners does not round each of the lanes that stand one under the next and leave a notch in every join.
* **What a shape is in the structure is a `User` row of DiaCraft's own**, `DiaCraftSwimlane` (`frame`, `lanes`, `phases`, `lane`
  or `phase`). A list says it is one DiaCraft lays out by `DiaCraftListDirection`: 0, the members lie one under the next, and 1,
  side by side.
* **A list another program wrote, which has none of these rows, is read from its own cells**.

**A cross-functional flowchart another program wrote is laid out as DiaCraft's own**, read from the file's own
cells, and **no row of DiaCraft's is written into its shapes**.

* A shape with no `DiaCraftSwimlane` row is a **list of lanes or of phases** when it is typed `List` by `User.msvStructureType`,
  its own or its master's, and holds 1 to 512 members under code 2, each typed `Container`. A list of anything else, such as a
  legend's, is not one, and is left as it is.
* **Which it is** is the name of its master (`Swimlane List`, `Phase List`), else the names of its members' masters (`Swimlane`,
  `Separator` and their `(vertical)` forms).
* **The frame** is the first container typed `Container` the list names under code 4. Of the lists it holds, the one named for
  lanes is the lanes and the one named for phases the phases; one no name tells is what the frame still lacks.
* **A frame whose lists the names do not tell apart is left as it is**: two that no name tells, two of one kind, or more than two.
  Which is the lanes would be a guess.
* A list in no frame is a list of lanes unless its name says phases. A lane or a phase is a container in such a list.
* The lanes lie one under the next when they share their left and right edges and not their top and
  bottom ones, and side by side the other way round. Otherwise, as for a lane dragged out of line or a list of one, it goes by
  what most of them are, wider than tall or taller than wide. A thousandth of an inch is one edge, and a list of phases runs
  across its lanes.
* **The layout is **, with two differences for the file's own shapes:
  * **A phase of a file keeps how far it stands out before the lanes and how far it reaches across them**, against the box the
    lanes' list had, where DiaCraft's phases take the 0.35 inch band.
  * **A frame of a file keeps the room it had round its lists**, a title or a margin, on each side, where DiaCraft's frame is
    their box. Resized by hand, it is fitted as a container is, and the lanes keep their length.
* **A lane deleted or cut from such a structure leaves its frame that room too.** The lanes close the gap and the frame keeps the
  room it had round the lists on each side. So a frame that stood flush with its lists at the right and below them still does,
  and is not grown by the 0.25 inch a container with no margin of its own has.
* Expand as Needed adds no margin to a frame of a file that holds no `User.visMargins`. A frame that holds one keeps it, and Fit
  to Contents and a frame set to Always Fit to Contents keep the margin the Margins menu marks.
* **A lane or a phase added to a file's structure is DiaCraft's own**: its look, its rows, and its label on the side DiaCraft
  puts a lane's. The file's shapes beside it keep their cells.
* **Orientation of a structure that holds a part another program drew is refused in words**, for its label and sides are drawn by
  its own cells, which a turn would leave across it. So is Rotate Lane Label of such a lane, whose heading is part of its own
  drawing.
* **Costs.** What each shape is, and which way a list runs, is found once for a page read and kept for it, each read charged to
  the edit's one budget. A frame's lists are read to the third and no further.
* **A container's list is followed only to a shape typed `List`, by a lookup that asks no other container's role.** So a chain of
  100,000 containers each naming the next as its list, two that name each other and a list that names itself are read in a few
  steps each and never walked down.

A list of lanes is laid out **in one pass, in memory**.

* The lanes lie one after the other in the order of the list, the first at the list's top left corner. **Each is as thick as it
  is**, never less than 0.4 inch, and **all are as long as the longest**, or as the command says.
* A lane that moves to another place takes what it holds with it, by the containers' walk. The list is the box of its lanes, and
  the frame is the box of its lists.
* The phases lie in a band 0.35 inch thick along the first side of the lanes, above horizontal lanes and to the left of vertical
  ones. Each is as wide as it is, **the last taking what the lanes' length leaves**, and each is as high as the band and the lanes
  together.
* A phase has no member: a shape in a lane is not also in a phase. Where a shape is in phases is where it lies,
  and a shape dropped over a phase goes to the lane under it.
* **What runs the layout** is the steps that keep containers in order:
  * A lane or a phase **moved** is put in its place by where its middle lies, so a drag of its header reorders it at the place it
    is let go. The sort is stable, and a lane let go on its own place, or sideways, is put back.
  * A lane **resized**, by the Size & Position window, a drag of its edge or Fit to Contents, makes the lanes after it make room.
    **The frame or the list of lanes resized sets the length of every lane**, and a phase resized takes from the next one.
  * A lane or a phase **deleted or cut** closes the gap.
* The layout begins at the list's own top left corner. When a lane was resized it begins at the box the lanes make after the
  resize, so a lane dragged out at its top grows up.
* **Cost:** a list of more than 512 members is refused in words and not laid out. One pass reads each lane's box once and writes
  only the boxes that differ, each charged to the edit's one budget.

### Making and changing a structure

**A lane's right-click menu holds Insert 'Swimlane' Before and Insert 'Swimlane' After after the clipboard
rows** (Cut, Copy, Copy as draw.io Diagram, Paste, Duplicate), in a group of their own between two dividers.

* They are rows of their own, `CanvasSwimlaneBefore` and `CanvasSwimlaneAfter`: `window.swimlaneDo {op: insert, value:
  before|after}`.
* **A phase's menu has no Insert row.**
* **Both keep a Swimlane submenu with Insert Separator and Rotate Lane Label**, an addition of DiaCraft's own.
* The frame, the Swimlane List and the Phase List have the ordinary menu. A selection with a lane in it takes the lane's menu.
  With the Developer tab on, Show ShapeSheet stays the first row, as in every shape's menu.

A structure is made with its first lane's top left corner where it is asked, by default half an inch in from
the page's top left corner.

* It has lanes of one thickness, 1.25 inches by default, the length the page leaves (the page's width less an inch), and a phase
  band above the lanes.
* Each part has a placeholder label, `Function` for a lane and `Phase` for a phase, that a person types over. A double click or
  typing on the lane edits its text as for any shape.
* **The frame's margin round its lists, and a lane's starting margin, are 0.25 inch of paper in a US-units drawing and 7.5 mm in
  a metric one.** A lane and a frame already on a page do not change. The frame holds it in `User.visMargins` and each lane in
  `User.msvSDContainerMargin`.
* **`swimlane.create` takes a `margin` in inches for the frame and every lane it makes**, so that the tab's Page can give them the
  margin of the structure on view. Without one they take that starting margin.
* **The frame's heading height, its `User.visHeadingHeight`, is 0.5 inch in a US-units drawing and 10 mm in a metric one.** A
  pool's is BPMN's 12.7 mm.
* It holds no shape that lies under it: a shape joins a lane when it is dropped or moved inside one.
* A command makes at most 256 lanes and 256 phases, and is refused in words past that.

The band of the phases' titles is 0.35 inch thick.

* A structure made with a `phase_band` of its own keeps it in a row on its list of phases, `User.DiaCraftPhaseBand`, in drawing
  units, and every layout reads it. A row that holds no length from 0.1 to 4 inches of paper counts as none.
* A list of phases made later, by a first separator on a structure with none, takes the usual band.
* A separator's title strip is no deeper than the band. With a band of the structure's own, each separator keeps the depth of its
  strip (`User.DiaCraftContainerBand`), so a layout that draws its outline again keeps it, and a separator inserted beside it
  takes the same.

`file.new {template: "cross_functional_flowchart", variant}` takes `cross_functional`, the template's own
drawing, unchanged, or `horizontal`, `shared_process` or `vertical`.

* The last three are drawn by commands on the template's empty page, with Auto Size on, as a drawing with nothing to undo.
* Each has one structure with one separator, in Style No Fill 2, which is No Fill 1 without the edge band, which would lie outside
  the lanes. Its band is 0.25 inch, or 5 mm in metric units, and a sample flowchart is glued by its connectors.

| Variant | Lanes (US) | Lanes (metric) | Sample |
|---|---|---|---|
| Horizontal | 3 of 10.5 × 1.25 in, frame 10.5 × 4.5 in at (5.5, 6) in | 3 of 277 × 30 mm, frame 277 × 105 mm at (148.5, 147.5) mm | 2 start/end, 3 process, 1 decision, 6 connectors |
| Shared Process | as Horizontal | as Horizontal | 2 start/end, 4 process (one shared by two lanes), 1 decision, 1 document, 8 connectors |
| Vertical | 4 of 1.5 × 7.5 in, frame 6.25 × 8 in at (3.375, 4.245) in | 4 of 40 × 180 mm, frame 165 × 190 mm | 2 start/end, 7 process, 2 decision, 12 connectors |

A lane is added before or after one from the header's menu, the tab's Swimlane button and its menu, the
right-click row, or the stencil's Swimlane, and at the end when none is selected.

* The lane is as thick as the lane next to it, the one before it for a first lane. It carries the label of its own kind and the
  heading side its neighbour has, and the lanes after it make room.
* **Its margin is the structure's present one, the frame's `User.visMargins`, which the Margins menu marks.** Where the frame holds
  none it is a lane's starting margin, 0.25 inch in a US-units drawing and 7.5 mm in a metric one.
* **A BPMN pool's lanes are not changed.**
* A Separator splits a phase in two, each part at least 0.4 inch wide.

The whole structure is turned over its diagonal about its top left corner.

* **The lane that was the k-th is the k-th**, a row becomes a column, and the phase band goes from the top to the left.
* Each label's strip goes with it: left and top change places, and so do right and bottom.
* **What a lane holds keeps its place in it**: each shape's middle is carried over the same diagonal, and it is not resized.
  Turned back, everything is where it was.
* **What a container, a list or a class in a lane holds goes the distance its holder goes**, at every depth, so it lies in its
  holder as it did.
* The line, the fill and the text's format of the flowchart's parts stay. A turn and a turn back leave the drawing as it was.
* A structure that runs from right to left runs so after the turn too.

The tab's Arrange group holds **Direction** after Orientation: **Left to Right** and **Right to Left**. It
marks the way the structure of the selection, else the page's first, runs.

* **Right to Left is the structure seen in a mirror that stands on the middle of its lists.** The lanes' titles go to their right
  end, and **the phases swap their order and keep their widths**.
* The lanes and the frame, with its title across the top, do not move or change size. **What the lanes hold goes to the mirrored
  place** and keeps its size, and a connector glued whole at both ends follows its shapes.
* **Lanes that stand side by side** are mirrored by the same rule. The first lane is at the right, the lane titles stay at the
  top, and the phase titles go from the left edge to the right edge.
* **A title down a side of the frame goes to the other side**, with the same width. **The frame's box moves by that width**, its
  size, height and place along the page unchanged, so that the lanes stay where they are. Left to Right moves it back.
* **The page grows for it when its Auto Size is on**, as for Orientation, in the same undo step.
* The frame's title across the top stays there, **and so does the edge band the ordinary styles have**.
* **The cells.** The list that runs across the page, the phases of horizontal lanes or the lanes that stand, holds
  `User.msvSDListDirection` 1, where 0 is from the left. Horizontal lanes with no list of phases say it in the frame's
  `User.DiaCraftSwimlaneRightToLeft`.
* **The frame's title says which side it is on in the row it has already, `User.DiaCraftContainerHeading`**, and the layout reads
  it. So a later edit and a saved and reopened drawing keep it. A flowchart another program wrote with a 1 there is laid out from
  the right too.
* **Every later edit keeps the way it runs.**
  * A lane's title is at the right, and a lane added to standing lanes goes at their left.
  * A phase resized keeps its right edge, and a separator splits a phase with its first part at the right.
  * A lane or a phase dragged is put in its place counting from the right, and lanes made longer grow to the left.
  * Rotate Lane Label goes between the right and the top, and a Side Title style put on such a flowchart has its title at the
    right.
* **The page's routing** turns with it where the lanes lie across the page. Where `RouteStyle` takes a direction (organization
  chart, flowchart, tree, simple), it becomes right to left or left to right, and the connectors that follow the page are routed
  again. A style that takes none stays.
* **Standing lanes leave the page's routing as it is.**
* **A pool** turns as any other structure, by the rule for lanes that lie across the page for the routing. It stays a pool, and
  its lanes keep their order, places and sizes, their titles going to the right end with the strip.
* **One undo step, "Change Direction"**, and none for the way it runs already. A structure another program drew, whose titles are
  drawn by its own cells, is refused in words, as is a shape on a locked layer that the mirror would move.

The label runs up a horizontal lane's left side and along a vertical lane's top. Rotating **moves the strip to
the other of the two**, so the text turns a quarter, and the text a person typed stays. In a structure that runs from right to left
the side is the right. The strip is 0.3 inch either way: a label that does not fit it wraps, and shows in the lane as a container
heading does. The lane's line, fill and text format stay, and `LockFormat` does not hold the turn.

**The Cross-Functional Flowchart Shapes stencil** (`cross-functional`) shows a Swimlane and a Separator each
way, horizontal and vertical. It holds the three hidden parts too: CFF Container, Swimlane List and Phase List.

* On a page that has a structure, `shape.drop` of a Swimlane or a Separator **inserts** it, and no master is added to the drawing.
  * A Swimlane goes before the lane it is dropped on when the point is in the lane's first half, and after it in its second. It
    goes at the end when no lane is under it.
  * A Separator goes across the phase it is dropped on, split at the point.
* **On a page with no lanes a Swimlane makes the structure** in one undo step. That is the frame, the list of lanes holding one
  lane of the master's size, centred on the point, and the list of phases with one phase.
* The lane is 197.3 by 30 mm lying across the page, or 45 by 274.3 mm standing. The answer is the lane's id, with `master` null.
* **A Separator on a page with no lanes is refused in words**, and nothing changes.
* A hidden part dropped by its id is a shape of its own, with its master's cells.

### Pools, the template and the page

A **pool** is the frame of a structure of one list of lanes and no phases, whose own `User.DiaCraftSwimlane` row
says `pool`. Every part of the layout reads it as a frame.

* It has the container look **Strip, centred heading** on its **left** side. Its name is its text, in a strip 0.3 inch wide, and a
  line closes the strip.
* **The frame is the box of its list of lanes and the strip.** Laying the structure out again, for a lane added, resized, moved or
  deleted, puts the frame's left edge one strip left of the lanes'. A frame resized by hand makes the lanes as long as the rest of
  its width.
* **Its lanes have no line beside their labels**: they have the look Frame, centred heading, a box and a strip for the text. A
  pool's lane is called `Lane` where a cross-functional flowchart's is `Function`.
* **Turning the structure** (`swimlane.orientation`) turns the strip with it, left and top changing places, as the lanes' strips
  do.
* `shape.drop` of BPMN's Pool makes one: a frame, a list of lanes and one lane, centred on the point. The frame
  is 7.2677 by 1.25 drawing units, by the master, and the lane one strip narrower.
* `shape.drop` of BPMN's Lane puts a lane into the pool under the point, and is the master's shape elsewhere. `swimlane.insert`
  into a pool makes a lane of that look.
* The pool's frame holds `ObjType` 1, and its list and lanes 4.

**The third template** is `cross_functional_flowchart`: Letter, landscape, no theme, opening
`cross-functional`, `flowchart` and `basic` in that order.

* **Its page holds a structure of three horizontal lanes and three phases**, made by the lanes' commands before the template is
  written. It is half an inch in from the corner, 10 inches long, and 2 inches thick.
* A drawing started from it is read from the template's bytes like any other.

**The template's page has Auto Size on** (`DrawingResizeType` 1). So a lane added past the last sheet of
the page makes the page grow by whole sheets of its printer paper.

* The fourth lane makes the page 11 by 16.5 inches: a sheet of 8.5, less the template's two quarter-inch margins, more.
  [A growth moves the origin](page.md), and the structure goes with it.
* A drawing's page has Auto Size off. The template is DiaCraft's own, so its page's Auto Size is
  DiaCraft's choice.
* **A page with Auto Size off is the person's to size**: a lane put past its edge stays there, and the page is as it was.
  `page.auto_size {on: false}` is that choice, and a structure made on a blank page has it.

**Auto Size is asked for the whole structure, not only the lane that was made** ([the growth rule](page.md)
looks at the shapes a command named or made).

* A lane inserted before another, a lane made thicker (`swimlane.resize`), a separator that makes the first list of phases, whose
  band is above the lanes, and a structure turned over its diagonal (`swimlane.orientation`) put lanes where there were none. The
  lane pushed past the edge is not the one made.
* The frame and the lists are the boxes of what they hold. So asking Auto Size to take in the structure's frame and its lists
  takes in the lane that lies furthest.
* The most lanes a list takes, 256 by one command and 512 laid out, all stay on the page, in whole sheets. The page stops growing
  at the cap of 10,000 inches, past which the command goes on without the growth.

### Lists, costs and files

**What a list holds is walked like what a container holds.**

* A frame that moves takes its lists, and a list takes its lanes. The walk reads code 2 as well as code 1, each shape once, at most
  20,000 followers.
* A copy and a delete of a frame take everything below it, and the fit goes up from a lane to the list that holds it.
* A tie that would put a list inside what it holds is refused in words. **A loop a file holds through a list is broken at the
  open**, as one through containers is: code 2 is read as holding and code 5 as held.
* A lane is not made a member of the frame that holds its list by being moved: it is in its list.

A layout reads the page once, a step for each shape, and each lane or phase once, a few steps for its box. It
writes **only the boxes that differ**, each charged `16 + shapes / 64` steps.

* All of it is the edit's one budget of 8,000,000 steps, and a spent budget is an error in words.
* A list of 10,000 lanes moves with its frame, and is refused in words when a lane is moved in it or one is added. A list of 10,000
  phases is refused in words when a separator is added.
* Lanes nested a thousand deep move with the outermost, each once. A list that holds a lane that holds the list is moved each
  shape once.
* The labels of a list of 600 lanes are not turned at once. A label of a million field parts is read for a step each part, to
  1,024 parts.
* The most a command makes, 255 lanes and 255 phases, is made and laid out again within the budget.

**Files.** A structure is cells. A VSDX file holds it in the `User` section and the `Relationships` cell of its shapes, and
`.diacraft` holds the model.

* An `.odg` holds it in DiaCraft's markup beside the shapes, for OpenDocument has no list. The `.odg` save note says the ties are
  cross-shape formulas a LibreOffice save would drop.
* **In a drawing read from an `.odg`, a lane or a phase added is saved in place**: the shapes the lane's formulas name are given
  their numbers, as for a shape that joins a container.

**Not built.**

* The corner arrow of a lane's header, and the mark between the lanes where a lane dragged by its header will land. The lane goes
  to its place when it is let go.
* A lane does not grow to hold a member dropped near its edge. Its resizing is None, for the layout sizes it; Fit to Contents does,
  and the layout follows.
* A shape is not a member of a phase.
* A list from a file is laid out only where tells its parts apart, and it is not turned.
* The Subprocess page that keeps the lanes, and the lanes of the Create Diagram from Data wizard.

The tab's Arrange group is DiaCraft's own arrangement.
