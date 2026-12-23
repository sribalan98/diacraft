# Data commands

<!-- generated: commands data -->
| Id | Label | Menu | Shortcut | Parameters | Kind |
| --- | --- | --- | --- | --- | --- |
| `data.autolink` | Link Data | Data > Advanced Data Linking |  | set: whole number, the id of a data set as data.sets lists it; rules: array of 1 to 8 objects {column, to, label}, all of which a shape must match. In each, column is the identity of a column of the set, to is text (the shape's text), name (the shape's name) or field (a Shape Data field of the shape), and label names that field by its label. A shape matches a row when the value of the column, as it is shown, equals what the shape holds, taking no account of letter case or of blanks at the end. A shape that matches two rows takes the one with the lowest id; shapes: array of 1 to 5000 whole numbers, optional. The shapes to look at (default: every top-level shape of the page, without guides, data graphics and shapes on locked layers); replace: true or false, optional. Whether a shape linked to another row of the set takes the one it matches (default: false when the set's link replace rule is never, else true); page: whole number, optional. The id of the page (default: the first page holding all the shapes, else the first page that is not a background). The rules are kept with the data set, the linked shapes take their fields as data.link gives them, and a linked shape with no data graphic gets one while the drawing's Apply after Linking Data is on. One undo step called Automatically Link. Answers {changed, page, linked, kept, unmatched, graphics, sets}, where linked lists {shape, row} and kept the shapes that match a row but keep their link, with locked and notes when there are some | edit |
| `data.columns` | Column Settings | Data > External Data |  | set: whole number, the id of a data set as data.sets lists it; column: text, the identity of a column of the set as data.sets lists it; display_name: text, optional. The heading the window and the linked fields show, which no other column of the set shows, ignoring case; reset_name: true, optional, gives the column its identity back as its heading; visible: true or false, optional. Whether the window shows the column; order: whole number, optional. The column's place in the window counted from 0; width: whole number, optional, the column's width in pixels, 16 to 2000; type: text, optional, string, fixed_list, number, boolean, variable_list, date, duration or currency; unit: text or null, optional. For a number column the code of a length or an angle (IN_F, IN, F_I, FT, YD, MI_F, MI, MM, CM, M, KM, PT, P, C, D, DEG or RAD) or null for a plain number. For a duration column it is EW, ED, EH, EM or ES; currency: text, optional, for a currency column a currency code such as EUR; calendar: whole number, optional. For a date column 0 to 13 as shapedata.types lists them; lang_id: text or null, optional. For a string, fixed_list, variable_list or date column a language tag such as en-US, or null for none; hyperlink: true or false, optional, for a string column. Give at least one of them but set and column, and not both display_name and reset_name. unit, currency, calendar, lang_id and hyperlink are checked against the type the call leaves the column with. The changes of a call are one undo step called Column Settings. Answers {changed, sets} | edit |
| `data.configure_refresh` | Configure Refresh | Data > External Data |  | set: whole number, the id of a data set as data.sets lists it; interval: whole number, optional, refresh every this many minutes, 1 to 1440, or 0 for never; overwrite: true or false, optional. Whether a refresh also writes the fields a person typed over (Overwrite user changes to shape data); key: text or array of texts, optional, row_order, or the identities of the columns that together tell the rows apart; source: object, optional. Another file for the same data set (Change Data Source), {kind, path or bytes, selection, named_range, headers, delimiter, encoding} as data.import takes them. The columns are matched by their identity and the file is not applied until the next data.refresh. Give set and at least one other. One undo step called Configure Data Refresh, none when nothing changes. Answers {changed, sets} | edit |
| `data.conflicts` | Refresh Conflicts | Data > External Data |  | set: whole number, optional, the id of a data set (default: every data set). Changes nothing. Answers {conflicts} of {set, set_name, page, page_name, shape, shape_name, row, kind, rows}: the names are those the Refresh Conflicts list shows (a shape with no name is Sheet.&lt;id>). Its kind is deleted_row for a shape whose row is gone and repeated_row for one whose row has the key of another row, and rows are the ids of the rows it could be linked to. Lists at most 4096 conflicts and 256 rows for each: conflict_count is how many there are, left_out how many are not listed, and a conflict with more rows has rows_left_out, how many more | query |
| `data.create_shapes` | Create Shapes from Data | Data > External Data |  | set: whole number, the id of a data set as data.sets lists it; rows: array of 1 to 5000 whole numbers, the ids of the rows, one shape each, a row named twice once; master: text, optional. The id or the name of the master to make the shapes from, as shape.drop takes it (default: the Rectangle of the basic stencil); stencil: text, optional. The stencil of the master, as shape.drop takes it; at: object {x, y}, optional. The centre of the first shape in inches from the page's left and bottom edges (default: the middle of the page); page: whole number, optional. The id of the page (default: the first page that is not a background). Each shape is linked to its row and takes its fields, with no text. While the drawing's Apply after Linking Data is on it gets the data graphic of a shape of the page linked to the same row, else one named after the data set. That one has a flag for the value of the last shown text column and a progress bar of the last shown number or currency column. The first is centred at at, and each of the next is 3 % of the longer side of the page on paper to the right of the one before and as far below it. One undo step, called Drop On Page for one row and Drop Many Linked Shapes for more. Answers {changed, page, ids, linked, graphics, sets}, where graphics lists the shapes given a data graphic, and notes when there are some | edit |
| `data.import` | Import Data | Data > External Data |  | kind: text, csv for a text file (.csv, .tsv or .txt) or xlsx for a workbook (.xlsx or .xlsm); path: text, optional. The file to read, at most 16 MiB, or with `bytes` the file's name; bytes: text, optional, the file's bytes in base64, read instead of a file; selection: text, optional. A workbook's worksheet, named range or range such as Sheet1!A1:D20 (default the first worksheet); named_range: true or false, optional. Whether the selection is a named range, which a worksheet of the same name does not stand for (default false, needs a selection); headers: true or false, optional, whether the first row holds the headings (default true); delimiter: text, optional. A text file's, one character or comma, semicolon or tab (default told from the file); encoding: text, optional, a text file's, utf-8, utf-16 or windows-1252 (default told from the file); columns: array of texts, optional. The headings of the columns to keep (default all); filter: array of whole numbers, optional, the data rows to keep, counted from 1 (default all); key: text or array of texts, optional. It is row_order, or the headings of the columns that together tell the rows apart (default the first column whose values are all there and all different, else row order); name: text, optional. The data set's name (default the file's name without its extension, and the sheet or range when it is not the first worksheet), numbered when another data set has it; quick_link: true or false, optional. Whether to link rows to the shapes of the page whose text is a value of the data, the way Quick Import does, and give the shapes their data graphic (default false). The rows are linked by the first column from the left in which a value is the text of a shape; page: whole number, optional. The id of the page quick_link looks at (default: the first page that is not a background), only with quick_link. Give `path` or `bytes`. One undo step called Link Data to Shapes, and the tab of the data set made comes to the front. With quick_link and a shape linked the step is called Quick Link and holds the import, the links, the fields and the graphics. Answers {changed, set, sets, blank_formulas, notes}. Its set is the id of the data set made, and with quick_link quick is {page, column, linked, graphics}. There column is the heading of the column the rows were linked by (null for none), and refused says why a link that was refused left the import as it was | edit |
| `data.link` | Link Row to Shape | Data > External Data |  | set: whole number, the id of a data set as data.sets lists it; row: whole number, the id of a row as data.rows lists it; shapes: array of 1 to 5000 whole numbers. The shapes to link to the row, members of groups too, none of them a guide; replace: true or false, optional, whether a shape linked to another row of the set takes this one. Left out, a set whose link replace rule is always replaces the link, and a set whose rule is prompt refuses (the window asks and sends true). A set whose rule is never refuses whatever replace says; page: whole number, optional, the id of the page (default: the first page holding all the shapes). Each linked shape takes a Shape Data field for each shown column, or its own field of the column's name or heading takes the value, with DataLinked 1. A shape with no data graphic gets one while the drawing's Apply after Linking Data is on. One undo step called Link Row to Shape. Answers {changed, page, linked, graphics, sets}, and notes when there are some | edit |
| `data.preview` | Preview Data Import | Data > External Data |  | kind: text, csv for a text file or xlsx for a workbook; path: text, optional. The file to read, at most 16 MiB, or with `bytes` the file's name; bytes: text, optional. The file's bytes in base64, read instead of a file; selection: text, optional, a workbook's worksheet, named range or range (default the first worksheet); named_range: true or false, optional. Whether the selection is a named range, which a worksheet of the same name does not stand for (default false, needs a selection); headers: true or false, optional. Whether the first row holds the headings (default true); delimiter: text, optional, a text file's, one character or comma, semicolon or tab (default told from the file); encoding: text, optional. A text file's, utf-8, utf-16 or windows-1252 (default told from the file); columns: array of texts, optional, the headings of the columns an import would keep; filter: array of whole numbers, optional. The data rows an import would keep, counted from 1; key: text or array of texts, optional, the key an import would take; name: text, optional, the name an import would give; count: whole number, optional. The number of the first data rows to answer (default 20, at most 16384, and fewer when their values are long). Changes nothing. Answers {kind, path, name, choices, selection, named_range, headers, delimiter, encoding, encoding_label, columns, rows, row_count, column_count, key, blank_formulas, notes, refusal}. Its choices are the file's tables as {kind, name, sheet, scope}, columns are every column as {heading, field_name, type, kept}, rows are the first data rows, and key is the key an import would take. A file the reader refuses answers {kind, path, choices, refusal} with the reader's words | query |
| `data.refresh` | Refresh Data | Data > External Data |  | sets: array of 1 to 64 whole numbers, optional. The ids of the data sets to refresh, in this order (default: every data set Refresh Data lists, in the order of their tabs); trust: true or array of whole numbers, optional. The person said to read the files: true for every data set of the call or the ids of those they said yes to; bytes: text, optional. The file's bytes in base64, read instead of the file, with exactly one id in sets; autolink: true or false, optional. Also link the rows the refresh adds to shapes that have no row of the set, by the pairs of its last Link Data run (Autolink After Refresh); page: whole number, optional. With autolink, the id of the page whose shapes it looks at (default: the first page that is not a background). A file the person did not pick in this session is read only with trust. A row is matched by the set's key: a field with DataLinked 1 takes the refreshed value, one a person typed over only when the set overwrites, and a field GUARD holds never. A shape on a locked layer is written like any other. One undo step called Refresh Data, none when no data set is read. Answers {changed, results, sets}: results lists {set, name, status} for each, where status is completed (with rows, added, removed, shapes, conflicts, and linked, needs_rules and notes when they apply), needs_trust (with path), needs_file, failed or skipped (with reason) | edit |
| `data.refresh_status` | Data Refresh Status | Data > External Data |  | none | query |
| `data.resolve` | Resolve Conflict | Data > External Data |  | set: whole number, the id of a data set as data.sets lists it; action: text. For a shape whose row is gone it is delete (delete the shape) or keep (keep it with its values and no link). For the other it is row (link it to the row given) or ignore_all (unlink every shape in conflict of two rows with one key); shape: whole number, optional, the shape in conflict. Left out, for delete and keep with no shapes, it means every shape of the set whose row is gone; page: whole number, optional. The id of the page of the shape (default: the page where the set has a conflict of that shape); shapes: array of at most 4096 {page, shape} objects, optional, with action delete or keep and no shape or page. They are the only shapes to act on, as data.conflicts lists them. A listed shape with no such conflict is passed over, and an empty array or none means every shape of the set whose row is gone; row: whole number, optional. With action row, the id of the row to link the shape to, one of those data.conflicts lists. One undo step, called Delete Conflict for keep and Resolve Conflict for the others. Answers {changed, resolved, conflicts, sets}, where resolved lists {page, shape} and conflicts counts those left in the set | edit |
| `data.rows` | Data Set Rows | Data > External Data |  | set: whole number, the id of a data set as data.sets lists it; from: whole number, optional. The number of rows to pass over before the first one answered (default 0); count: whole number, optional, the most rows to answer (default 1000, at most 16384). Answers {set, from, total, columns, rows, more}. Its columns are the identities as the window orders them, and each row is {id, values, shapes} with a value or null for each column and the shapes linked to the row as {page, shape} | query |
| `data.set` | Data Set Settings | Data > External Data |  | set: whole number, the id of a data set as data.sets lists it; rename: text, optional, the name the data set takes, which no other data set has, ignoring case. One undo step called Rename Data Set; remove: true, optional, takes the data set out with its rows, columns, links and conflicts. The linked shapes stay, with their fields and values and DataLinked 0. One undo step called Remove Data Set; replace_links: never, always or prompt, optional, what linking a row to a shape that is linked to another row of the set does. One undo step called Data Properties. Give one of rename, remove and replace_links. Answers {changed, sets}, and removed with the id after a remove | edit |
| `data.sets` | Data Sets | Data > External Data |  | none | query |
| `data.unlink` | Unlink | Data > External Data |  | shapes: array of 1 to 5000 whole numbers, optional, the shapes to unlink (give shapes or rows, not both); rows: array of 1 to 5000 whole numbers, optional. The rows to unlink from every shape they are linked to, with set; set: whole number, optional with shapes (default: every data set), needed with rows. The id of a data set as data.sets lists it; page: whole number, optional with shapes, the id of the page (default: the first page holding all the shapes). The shapes keep their fields and values, with DataLinked 0, so a refresh does not change them. Unlinking nothing is no undo step, else one called Unlink Row from Shape. Answers {changed, unlinked, sets}, where unlinked lists {set, page, shape, row} | edit |
| `data.view` | External Data View | Data > External Data |  | order: array of whole numbers, optional, ids of data sets in the order of the window's tabs, the others follow them; active: whole number or null, optional. The id of the data set whose tab is in front, or null for none; sort: object, optional. {set, column, ascending}, where column is a column's identity, or null for the original order, and ascending is true when left out; refresh_on_open: true or false, optional, whether Refresh Data shows when the drawing opens. The window's state of the drawing, saved with it: no undo step. Answers {changed, order, active, sorts, refresh_on_open} | edit |
| `data_graphic.after_link` | Apply after Linking Data to Shapes | Data > Advanced Data Linking |  | on: true or false, optional, true to give each newly linked shape that has no data graphic one (data.link, data.autolink) and false to give it none, and without it the setting is switched. The drawing keeps it in the document sheet's DataGraphicAfterLink cell, and a drawing with no such cell has it on. It answers on, the setting after the call, and changed. A call that changes nothing is no undo step | edit |
| `data_graphic.apply` | Data Graphics | Data > Data Graphics |  | design: text, optional, the id of a style in data_graphic.designs (give design or graphic, not both); graphic: text, optional. The name of a data graphic of the drawing (data_graphic.define); ids: array of 1 to 256 whole numbers, the shapes to give the graphic (a graphic or a part of one among them stands for the shape it shows). Each gets it in place of any it had. Needed with design, and optional with graphic. Without it, every shape of the page that holds one of the data graphic's Shape Data fields gets it; field: text, optional, with design. The name of the Shape Data row a style that follows a field follows (needed for estuary-gauge, ink-reservoir, tidal-orbit, harbor-dial and sail-tag). The other styles refuse it, as they show their sample values; min: number, optional, with design. The value a style that draws a number draws empty, in the field's unit, so 20 is 20% for a percentage (default 0); max: number, optional, with design, the value it draws full (default 100); page: whole number, optional. The id of the page (default: the first page holding all the shapes of ids, or the first page that is not a background). One undo step. A design draws a group of editable shapes below each shape, and the shapes and their data are not changed. A data graphic of the drawing turns each shape into a group that holds one member for each item it draws, with the shape's own ID, geometry, text and connections, and its Color by Value items colour the shape. The graphics and the members are on the page's Data Graphic layer, which Layer Properties shows and prints. It answers page, changed, and for a design design, linked, field and graphics, and for a data graphic graphic and shapes | edit |
| `data_graphic.define` | New Data Graphic | Data > Data Graphics |  | items: array of 0 to 32 objects, the items of the data graphic in the order they are drawn, each as data_graphic.item takes one; name: text, optional, 1 to 255 characters, the name of the data graphic. A name the drawing has already, in any letter case, replaces that definition (default: Data Graphic, then Data Graphic.&lt;n>, n the number of the master it makes); default_position: object, optional. Where the items go that use the default position, {horizontal, vertical}. Its horizontal is a number from 0 to 6 or far_left, left_edge, left, center, right, right_edge or far_right. Its vertical is a number from 0 to 6 or below, bottom_edge, bottom, middle, top, top_edge or above (default far_right and middle); show_border: boolean, optional. Show a border round the items at the default position (default false); hides_text: boolean, optional, hide the shape's text when the data graphic is applied (default false); hidden: boolean, optional, hide the data graphic from the gallery (default false). The drawing keeps the definition, and every shape that has one of that name is drawn again | edit |
| `data_graphic.delete` | Delete Data Graphic | Data > Data Graphics |  | name: text, the data graphic to delete. It takes the graphic off every shape that has it, on every page, as data_graphic.remove does: the shapes and their data stay, and a shape coloured by its value gets its own colours back. Then it takes the data graphic out of the drawing, in one undo step. The masters of its styles stay. A shape on a locked layer that has it refuses the delete. It answers name and shapes, how many shapes had it | edit |
| `data_graphic.designs` | Data Graphic Styles | Data > Data Graphics |  | none | query |
| `data_graphic.duplicate` | Duplicate Data Graphic | Data > Data Graphics |  | name: text, the data graphic to copy; to: text, optional, the copy's name (default: the name, a space and the lowest number from 2 that no master of the drawing has). The copy has the items and settings of the data graphic and no shape. It answers from and name, the copy's | edit |
| `data_graphic.edit` | Edit Data Graphic | Data > Data Graphics |  | name: text, the data graphic to change; items: array, optional, the whole list of items, each as data_graphic.item takes one; default_position: object, optional. {horizontal, vertical} as data_graphic.define takes it, a part left out staying as it is; show_border: boolean, optional; hides_text: boolean, optional; scope: text, optional. With all (the default) every shape that has the data graphic is drawn again. With selected the change goes to the shapes of ids alone. They get a copy of the data graphic under the next free Data Graphic name, and the others keep it as it was; ids: array of 1 to 256 whole numbers, optional. The shapes for scope selected; page: whole number, optional, with ids, the id of their page (default: the first page holding them). It answers name, the data graphic that was changed, changed and items. A call that changes nothing is no undo step | edit |
| `data_graphic.field` | Data Graphic Field | Data > Show/Hide |  | field: text, the name of a field, in any letter case, with or without braces around it. It is the heading a data set's column shows or the label of a Shape Data field; on: boolean, true shows the field and false hides it; type: text, optional, with on true. It is text, data_bar, icon_set or color_by_value, the type of item to give (default: the type of the drawing's last item of the field); style: text, optional, with on true. It is a style of the type as data_graphic.item names them, such as Text callout, Progress bar or Traffic signal 1. A style alone names its type, and a type alone takes its default style; coloring_method: text, optional, with type color_by_value. It is unique or range, how the colours are picked (default: ranges for a field of numbers, else unique values); ids: array of 1 to 256 whole numbers, optional. The shapes (default: the shapes of the page that hold the field, or when hiding the shapes that show it); page: whole number, optional. The id of the page (default: the first page holding all the shapes of ids, else the first page that is not a background). Showing a field gives each shape an item of it, and shapes that share a data graphic with shapes not named get one of their own. With type or style a shape that has an item of that type on the field gets the style in its place, and the others get an item of their own (the Data Graphics gallery's tiles). Showing a field a shape shows already, giving a shape the style it has, or hiding a field it does not show, is no undo step | edit |
| `data_graphic.fields` | Data Graphic Fields | Data > Show/Hide |  | page: whole number, optional. The id of the page (default: the first page holding all the shapes of ids, else the first page that is not a background); ids: array of 1 to 256 whole numbers, optional. The shapes the ticks are about (default: for each field, the shapes of the page that hold it). It answers nodes, what the Data Graphic Fields pane lists. There is a node of kind data_set for each data set of the drawing, with its id set, its name as title and its columns that show, in the order of the External Data window's tabs. Then comes a node of kind shape_data, titled Shape Data, with the fields of the shapes that no column names. Each field says whether it holds a number, how many shapes hold it, whether none, some or all of the shapes asked about show it, and the item Configure opens | query |
| `data_graphic.item` | Edit Item | Data > Data Graphics |  | name: text, the data graphic; item: object, the item: type is text, data_bar, icon_set or color_by_value, and field is a Shape Data label in braces like {Cost} or a ShapeSheet expression like Sheet.5!Width. For the first three types, style is the name of a style of the type (default Text callout, Progress bar and Boxes), and details an object of the style's settings by name (a setting left out keeps its default). The item's use_default_position is true or false, and horizontal and vertical are its own position as in data_graphic.define (an item at the default position uses the default). An icon_set item takes rules, exactly 5 objects {operator, operands}. The operator is not_used, equals, does_not_equal, greater_than, greater_than_or_equal_to, less_than, less_than_or_equal_to, between, not_between, contains or does_not_contain. The operands hold one value, or two for between and not_between, each a text, a number or {kind, value} with kind value, date, expression or field. A color_by_value item takes coloring_method, unique (the default) or range, and assignments, up to 256 objects {value, fill, text_color} for unique or {from, to, fill, text_color} for range. In them fill is a colour like #3C78D8 or theme:accent2 and text_color a colour or default. A range row may leave fill out, and any row may give it as null (no colour: a range row shows the drawing theme's fill mixed with white by its place, a unique-value row colours nothing). It also takes other_assignments, the rows of the method the item does not use, in the same form, kept with the item. Every type takes tag, a text the application does not use; index: whole number, optional, the item to replace, counting from 1 (default: an item is added at the end) | edit |
| `data_graphic.item_delete` | Delete Item | Data > Data Graphics |  | name: text, the data graphic; index: whole number, the item to take out, counting from 1 | edit |
| `data_graphic.item_move` | Move Item | Data > Data Graphics |  | name: text, the data graphic; index: whole number, the item to move, counting from 1; to: whole number, the place it goes to, counting from 1. The color_by_value items stand first, and a move of one, or past one, changes nothing | edit |
| `data_graphic.legend` | Insert Legend | Data > Display Data |  | direction: text, horizontal or vertical, how the field containers of the legend lie: side by side or one under the next; page: whole number, optional, the id of the page (default: the first page that is not a background). One undo step, Insert Legend. It puts one legend on the page for the data graphics the page shows. It is an outer list that holds one field container for each field an item of a data graphic shows, in the order the fields first appear, each with the field's name and an inner list of its entries. A Color by Value item gives a swatch for each of its assignments, an Icon Set item an icon for each rule that is not [Not Used], a Text item a text entry and a Data Bar none. The legend stands to the right of everything on the page and is static: it does not follow later changes, and a legend inserted again shows them. A second call makes a second legend and leaves the first as it is. A page that shows no data graphic is refused in words. It answers page, direction, legend (the id of the outer list) and fields, each with its heading, container, list and entries | edit |
| `data_graphic.list` | List Data Graphics | Data > Data Graphics |  | id: whole number, optional, a shape: only its graphic (or the graphic it is) and what it has; page: whole number, optional. The id of the page (default: the first page with the shape, else the first page that is not a background). It answers graphics, the data graphics drawn on the page, and definitions, every data graphic definition of the drawing with its settings and items. Its shapes are the shapes of the page that have a definition, with its name and the type and field of each item (null and no item for a shape that names a data graphic the drawing has not) | query |
| `data_graphic.position` | Data Graphic Position | Data > Data Graphics |  | field: text, the name of a field, in any letter case, with or without braces around it. It is the heading a data set's column shows or the label of a Shape Data field; horizontal: optional. A number from 0 to 6 or far_left, left_edge, left, center, right, right_edge or far_right; vertical: optional. A number from 0 to 6 or below, bottom_edge, bottom, middle, top, top_edge or above; ids: array of 1 to 256 whole numbers, optional. The shapes (default: the shapes of the page that show the field); page: whole number, optional. The id of the page (default: the first page holding all the shapes of ids, else the first page that is not a background). It needs horizontal, vertical or both, and moves only the items of that field | edit |
| `data_graphic.remove` | No Data Graphic | Data > Data Graphics |  | ids: array of 1 to 256 whole numbers, shapes whose graphics to take off, or graphics or parts of them; page: whole number, optional, the id of the page (default: the first page holding all the shapes of ids). The shapes and their data stay, and a shape coloured by its value gets its own colours and its hidden text back. A shape a data graphic made a group stays one, and the page's Data Graphic layer stays. It answers page, changed, removed, the graphics and members taken away, and shapes, the shapes whose data graphic of the drawing went. Taking off nothing is no undo step | edit |
| `data_graphic.rename` | Rename Data Graphic | Data > Data Graphics |  | name: text, the data graphic to rename; to: text, the name it takes, 1 to 255 characters. The shapes that have the data graphic keep it, and its items stay. A name another master of the drawing has is refused, in any letter case, and the name it has already is no undo step. It answers from, name and changed | edit |
| `shapedata.define` | Define Shape Data | Data > Show/Hide |  | id: whole number, the shape; fields: array of objects, the shape's whole list of fields, each a row of its Property section. A field that gives row keeps that row (the cells it gives change and the others stay). A field with no row is added as a row after the others, and a row the list leaves out is taken away, hidden or not. A field gives label (text, the caption the window shows) and name (text, only for a field added: the row's name, letters, digits and underscores, not starting with a digit). The name's default is the label made into one, else Property1, Property2 and so on, and a row is never renamed. Its type is a text: string, fixed_list, number, boolean, variable_list, date, duration or currency, default string. A value is read again as the type given when it can be, else kept as it was, and a Type cell of an unknown type is kept as written unless a type is given. It also gives format (text, the picture the value is shown through, or for a list its items apart at semicolons), value (read as shapedata.set reads it) and prompt (text, shown as a tip on the field). Then come sort_key (text, the fields are listed by it ignoring case and the unkeyed last) and invisible (true or false, a hidden field keeps its value and leaves the window). Then comes ask (true or false, Ask on drop, the Verify cell). The field's lang_id is a text, a language tag such as en-US: letters and digits apart at hyphens, the first part 2 to 8 letters, and a field added has none unless one is given. Last comes calendar (whole number from 0 to 13, the calendars shapedata.types lists, which only a date reads, default 0 for a field added). At most 512 fields and 4096 characters of each text but a value and a format, which take 32768. One undo step. A list that changes nothing is no undo step. Answers {page, id, changed, fields, notes}: every field, hidden ones too, in the order listed, and notes are what a change of type left as it was. A shape whose LockCustProp is set keeps its fields: the call is refused in words (its values are still entered by shapedata.set); page: whole number, optional, the id of the page (default: the first page with the shape) | edit |
| `shapedata.list` | Shape Data | Data > Show/Hide |  | id: whole number, the shape, whose Shape Data section (its own rows, and those it takes from its master) is listed in the order the Shape Data window shows. That is by SortKey ignoring case, then row order, the fields with no key last. Each field's value is given as typed (value, with unit and formula when it has them) and as shown through its Format (shown). The list is at most 512 fields and the answer says how many are hidden (hidden, left out unless asked for). Answers {page, id, name, fields, hidden}, each field {row, label, type, type_code, format, value, unit, formula, shown, prompt, sort_key, invisible, ask, lang_id, calendar, calendar_name, items}. Its type is unknown for a Type cell that holds no number from 0 to 7 (type_code is the whole number it holds, null for a fraction or a text, and the value is a string's). Its ask is the Verify cell, and lang_id the LangID cell's text (a tag such as en-US, or a number a file holds, kept as it is). Its calendar_name is the name of the calendar number, and a date never set (a plain 0 with no unit) shows nothing. Its items is a list's items; hidden: true or false, optional (default false). True lists the fields whose Invisible cell is on too; page: whole number, optional, the id of the page (default: the first page with the shape) | query |
| `shapedata.set` | Enter Shape Data | Data > Show/Hide |  | id: whole number, the shape; row: text, the name of one of the shape's rows (the name formulas read, Prop.&lt;row>), with value; value: text, or a number, or true or false, read as its field's type. A string and a list item are read as they are, a number with a unit or without, and true or false. A date is read such as 2026-03-04 or 3/4/2026, with a time after it if wanted, a duration such as 36 hours and a currency such as $1,234.50. An empty text clears the field, a fixed list takes only its items, and a variable list adds a value it lacks to its Format. The value replaces any formula the Value cell has, even one under GUARD, and what reads Prop.&lt;row> is worked out again. A text that is no value of the type is refused in words; values: array of objects {row, value}, optional, instead of row and value. At most 512 values, all set in one undo step; page: whole number, optional, the id of the page (default: the first page with the shape). Answers {page, id, changed, values, fields}: the fields as shapedata.define gives them. A value that is the one a field has is no undo step | edit |
| `shapedata.set_add` | Add Shape Data Set | Data > Show/Hide |  | name: text, the name of the set made, at most 128 characters with no semicolon, that no other set of the drawing has in any case; source: text, optional, what the set is made from. It is `new` (the default, one String field Property1) or shape (a copy of the definitions of the fields of the shape named by shape, values included). It may also be set (a copy of the fields of the set from); shape: whole number, the shape copied, only with source shape. It is only read and may be on a locked layer; from: text, the name of the set copied, only with source set; page: whole number, optional, only with source shape. The id of the page (default: the first page with the shape). Answers {name, fields}, each field as shapedata.sets gives it. One undo step | edit |
| `shapedata.set_apply` | Apply Shape Data Set | Data > Show/Hide |  | sets: array of text, the names of the sets, whose fields are added to every shape named. When two of them have a field of one row name and one label the set the drawing lists first gives it, and with two labels each gives its own; ids: array of whole numbers, optional. The shapes of one page, at least one of ids and masters; masters: array of whole numbers, optional. They are ids of masters of the drawing, whose first shape is given the fields; remove_existing: true or false, optional (default false). True takes away from each shape the fields of the sets applied to it before, and not the shape's own; page: whole number, optional, the id of the page of the shapes (default: the first page with them). A field the set gave the shape before, or one with the same row name and label, is written over by the set's and keeps the shape's value when it had one. A field of another label that has the row name stays as it is, and the set's gets another row, named with _2, _3 and so on after its own name. A call that names a shape whose LockCustProp is set, or a master whose first shape has it, is refused whole in words: no shape changes and there is no undo step. Answers {changed, shapes, notes}: notes say which values of a set were left out because their field's type does not take them. One undo step | edit |
| `shapedata.set_define` | Define Shape Data Set | Data > Show/Hide |  | name: text, the set; fields: array of objects, the set's whole list of fields, as shapedata.define takes a shape's. A field that gives row keeps that field, one with no row is added, and a field the list leaves out is taken out of the set. The shapes and masters the set was applied to follow it in the same step. Each cell the change made to a field goes to theirs, but its value, a field the set gained is added to them, and a field it lost stays as their own. One of them whose LockCustProp is set refuses the whole change in words, with nothing changed and no undo step. Answers {name, changed, fields, notes}. One undo step, and a list that changes nothing is none | edit |
| `shapedata.set_delete` | Delete Shape Data Set | Data > Show/Hide |  | name: text, the set. Every shape and master it was applied to loses the fields it put there, and no other field. A shape or master it was applied to whose LockCustProp is set refuses the whole delete in words: nothing changes and there is no undo step. Answers {name, shapes}, how many shapes lost fields or their record of the set. One undo step | edit |
| `shapedata.set_rename` | Rename Shape Data Set | Data > Show/Hide |  | name: text, the set, as shapedata.sets names it; to: text, the name it takes, at most 128 characters with no semicolon, that no other set has in any case. The shapes the set was applied to record the name it takes. Answers {name, changed}. One undo step, and a name that is the set's own is none | edit |
| `shapedata.sets` | Shape Data Sets | Data > Show/Hide |  | none | query |
| `shapedata.types` | Shape Data Types | Data > Show/Hide |  | page: whole number, optional. The id of the page whose drawing unit the examples of a number are in (default: the first page that is not a background); calendar: whole number, optional. The calendar a date field holds, which date_calendars lists after Gregorian when it is one of 1 to 13. Answers {types, calendars, date_calendars}: the eight types as {code, id, label, list, formats, live}, the fourteen calendars as {code, name} and date_calendars, the calendars a date field's Calendar box offers. A type's formats is the menu of the List formats button as {picture, label}: the picture a pick writes into Format and the words the menu shows, a date's an example, none for a list and a truth value. Its live is {language, calendar, list_formats}, which of those three controls apply to the type | query |
<!-- end generated -->

## Results

| Id | Answer |
| --- | --- |
| `data.autolink` | `{changed, page, linked: [{shape, row}], kept, unmatched, graphics, sets}`, with `locked` and `notes` when they apply; one step `Automatically Link` |
| `data.columns` | `{changed, sets}`, with `notes` for a guarded value left; the changes of a call are one step, `Column Settings` |
| `data.configure_refresh` | `{changed, sets}`; one step, `Configure Data Refresh`, none when nothing changes |
| `data.conflicts` | `{conflicts: [{set, set_name, page, page_name, shape, shape_name, row, kind, rows}], conflict_count, left_out}`; `kind` is `deleted_row` or `repeated_row` |
| `data.create_shapes` | `{changed, page, ids, linked, graphics, sets}`, with `notes`; one step, `Drop On Page` for one row and `Drop Many Linked Shapes` for more |
| `data.import` | `{changed, set, sets, blank_formulas, notes}`, and `quick` with `quick_link`; one step, `Link Data to Shapes`, or `Quick Link` when a shape was linked |
| `data.link` | `{changed, page, linked, graphics, sets}`, with `notes`; one step, `Link Row to Shape` |
| `data.preview` | `{kind, path, name, choices, selection, named_range, headers, delimiter, encoding, encoding_label, columns, rows, row_count, column_count, key, blank_formulas, notes, refusal}`; a file the reader refuses answers `{kind, path, choices, refusal}` |
| `data.refresh` | `{changed, results, sets}`; each result is `{set, name, status}`, and the call is one step, `Refresh Data`, none when no set was read |
| `data.refresh_status` | `{sets, due, refresh_on_open}`; each set is `{set, name, path, interval, listed, refreshes, read_only, needs_file, trusted, due, time_refreshed}` |
| `data.resolve` | `{changed, resolved: [{page, shape}], conflicts, sets}`; one step, `Delete Conflict` for `keep` and `Resolve Conflict` for the others |
| `data.rows` | `{set, from, total, columns, rows: [{id, values, shapes: [{page, shape}]}], more}`; `values` holds null for a blank cell |
| `data.set` | `{changed, sets}`, and `removed` after a remove |
| `data.sets` | `{sets, order, active}`; each set is `{id, name, source, columns, key, rows, linked_rows, conflicts, time_refreshed, settings, shown, sort}` |
| `data.unlink` | `{changed, unlinked: [{set, page, shape, row}], sets}`; one step, `Unlink Row from Shape` |
| `data.view` | `{changed, order, active, sorts, refresh_on_open}`; no undo step |
| `data_graphic.after_link` | `{on, changed}` |
| `data_graphic.apply` | with `design`, `{page, design, changed, linked, field, graphics: [{shape, graphic}]}`; with `graphic`, `{page, graphic, changed, shapes}` |
| `data_graphic.define` | `{name, replaced, items}`, `items` being the number of items |
| `data_graphic.delete` | `{name, shapes}`; one step, `Delete Data Graphic` |
| `data_graphic.designs` | `{designs}`, each `{id, name, board, row, column, width, height, follows, linked, inks}` in board order |
| `data_graphic.duplicate` | `{from, name}`; one step, `Duplicate Data Graphic` |
| `data_graphic.edit` | `{name, changed, items}`; with `scope: "selected"`, `name` is the copy's |
| `data_graphic.field` | `{page, field, on, changed, shapes}`, and `type` and `style` when given |
| `data_graphic.fields` | `{page, nodes: [{kind, set?, title, fields: [{field, number, shapes, on, item}]}], left_out}` |
| `data_graphic.item` | `{name, changed, index, items}` |
| `data_graphic.item_delete` | `{name, changed, items}` |
| `data_graphic.item_move` | `{name, changed, items}` |
| `data_graphic.legend` | `{page, direction, legend, fields: [{heading, container, list, entries}]}`; one step, `Insert Legend` |
| `data_graphic.list` | `{page, graphics: [{graphic, shape, design, name, linked, field, min, max, share}], definitions, shapes}` |
| `data_graphic.position` | `{page, field, changed, shapes}` |
| `data_graphic.remove` | `{page, changed, removed, shapes}`; one step, `Remove Data Graphic` |
| `data_graphic.rename` | `{from, name, changed}`; one step, `Rename Data Graphic` |
| `shapedata.define` | `{page, id, changed, values, fields, notes}` |
| `shapedata.list` | `{page, id, name, fields, hidden}`; `hidden` counts the hidden fields left out |
| `shapedata.set` | `{page, id, changed, values, fields, notes}` |
| `shapedata.set_add` | `{name, fields}`; one step, `Define Shape Data` |
| `shapedata.set_apply` | `{changed, shapes, notes}`; one step, `Apply set` |
| `shapedata.set_define` | `{name, changed, fields, notes}`; one step, `Define Shape Data` |
| `shapedata.set_delete` | `{name, shapes}`; one step, `Data Set Delete` |
| `shapedata.set_rename` | `{name, changed}`; one step, `Rename Shape Data Set` |
| `shapedata.sets` | `{sets}`, each `{name, fields}`, each field as `shapedata.list` gives a shape's |
| `shapedata.types` | `{types, calendars, date_calendars}`: the eight types, the fourteen calendars, and the calendars a date field's box offers |

A field of `shapedata.list` is `{row, label, type, type_code, format, value, unit, formula, shown, prompt, sort_key, invisible,
ask, lang_id, calendar, calendar_name, items}`, with `items` for a list. A type of `shapedata.types` is `{code, id, label, list,
formats, live}`. Its `formats` is the type's format menu as `{picture, label}`, and `live` says which of the Language box, the
Calendar box and List formats apply.

## Shape Data

Shape Data is opened by `Data > Show/Hide > Shape Data Window`, `View > Task Panes > Shape Data`, and a shape's right-click menu
(`Data > Shape Data...` and `Define Shape Data...`). A field is a row of the shape's `Property` section, named by its author.
Formulas read it as `Prop.<name>`. Its cells are `Label`, `Prompt`, `Type`, `Format`, `Value`, `SortKey`, `Invisible`,
`Verify`, `LangID` and `Calendar`, and a shape takes the rows of its master.

A value is a cell write, so a formula that reads `Prop.<name>` is worked out again and a text field that shows it follows. Every
command is one undo step, and one that is refused changes nothing.

* The `Type` numbers are 0 string, 1 fixed list, 2 number, 3 boolean, 4 variable list, 5 date, 6 duration and 7
  currency. No cell, or an empty one, is 0. A row whose `Type` holds another whole number, a fraction or a text is of an unknown
  type.
  - Its value is read as a string's, and `shapedata.list` gives `type` `unknown` and the number as `type_code`, or null for a
    fraction or a text.
  - The dialog's Type box says `Unknown (8)`. The cell is kept until a type is given, and `unknown` cannot be given.
* An entered value is read as its field's type and stored with that type's unit:
  - a string or a list item as text (`STR`); a truth value as `1` or `0` (`BOOL`; `true`, `false`, `yes`, `no`, `on`, `off`);
  - a date as `YYYY-MM-DDThh:mm:ss` (`DATE`; typed `2026-03-04`, `3/4/2026`, or with a time such as `2:30 pm`);
  - a currency as its amount at four places and its code (`CY`; `$1,234.50`, `12.50 EUR`);
  - a duration in days with the unit it was typed in (`ED` for a number alone; `36 hours`, `30 min`, `2 d`, `1 week`);
  - a number with its own unit (`3 in`, `1/8 in`); a number typed with none takes the cell's unit.

  A text that is no value of the type is refused in words that give the forms, and an empty text clears the field. A date
  never set is a plain 0 with no unit, so a cleared date field is written so. An entered value replaces any formula in the
  Value cell, even one under `GUARD`. A `GUARD` on another cell of the row is a refusal. A `.vsdx` save writes a constant date
  with `F="DATETIME(<days from 1899-12-30>)"` beside its value.
* A list's items are its `Format`, split at the semicolons, at most 1,024. A fixed list takes only its items and
  the empty value. On a variable list, a value it lacks joins the `Format` at its end, in the same undo step.
* A field shows its value through its `Format` picture. A string and a list item show as they are, a truth
  value as `TRUE` or `FALSE`, and a date as `M/d/yyyy`, with `h:mm am/pm` when it has a time. A currency shows as `$1,234.50`,
  in US form whatever the system's setting. A duration shows its unit's short word (`36 h`), and a number shows plain digits
  with its unit. A date never set shows nothing, and the serial 0 with `DATE` shows 12/30/1899.
* Each type's format menu gives the picture a pick writes into `Format`:
  - **String:** `@` Normal, `@+` UPPERCASE, `@-` lowercase.
  - **Number:** `#.####` General, `#.#### u` General units, `0` Whole number, `0 u` Whole number w/ units, `0.00` Floating pt,
    `0.00 u` Floating pt w/ units, `# ##/##` Fraction and `# ##/## u` Fraction w/ units. The examples are 2.75 in the page's
    drawing unit.
  - **Date:** the field picture codes 200 to 216, spelled out between double braces (`{{yyyy-MM-dd}}`), each shown through
    Sunday 3 October 1993, 5:00:00 PM. Four differ from the picture table: 201 `{{dddd, MMMM d, yyyy}}`, 208 `{{d MMMM yyyy}}`,
    213 `{{h:mm am/pm}}` and 214 `{{h:mm:ss am/pm}}`.
  - **Duration:** Weeks `[w] 'ew.'`, Days `[d] 'ed.'`, Hours `[h] 'eh.'`, Minutes `[m] 'em.'`, Seconds `[s] 'es.'`, Hours and
    minutes `[h]:[mm]` and Minutes and seconds `[m]:[ss]`. So 36 hours shows as `36 eh.` and 83 minutes as `1:23`.
  - **Currency:** `0` and `0.00`.
  - The lists and a truth value have no menu.
  - Language is live for a string, a date and both lists. Calendar is live for a date, and List formats for every type but
    the lists and Boolean. A date's calendars are Gregorian (0) and the calendar the field holds.
* Fields are listed by `SortKey`, then row order, the unkeyed last. Keys are compared as text ignoring case,
  and equal keys keep row order, a master's rows first. Rows themselves never move.
* A field's row name is `name`: letters, digits and underscores, not starting with a digit, at most 128
  characters, and no other field's name in any case. Without it, the label is used, each run of other characters made one `_`,
  with `_2`, `_3` added until it is free. A field with neither is `Property<n>`, and its label is its name. A row is never
  renamed: a `name` that differs from the `row` given is refused. A row of the master that was taken off the shape keeps its
  name, so no added field and no link takes it; linking a data set brings the row of its column's field back.
* `shapedata.define` is the shape's whole list. A field that names a `row` is kept and the cells it gives
  change. A field with none is an added row, and a row the list leaves out goes, hidden or not.
  - A cell is written only when it differs. An added row has `Value`, `Label`, `Prompt`, `Type`, `Format`, `SortKey`,
    `Invisible` and `Verify`, `LangID` when given, and `Calendar` for a date, 0 unless given.
  - A change of type reads the value again as the type given. A value that does not read is kept as it was, with a note.
  - A master's row the list leaves out is marked deleted on the shape.
  - Caps: 512 fields, 4,096 characters of a label, name, prompt or sort key, and 32,768 of a value or a format.
  - A shape with `LockCustProp` is refused in words; `shapedata.set` still enters its values.
* The Ask on drop cell is `Verify`, in a file and in a formula. A cell a file spells `Ask` is no cell of the
  section and is kept. After a drop, the window lists the shape's fields; when one has the box ticked, it opens a card of
  those fields.
* **Hidden fields.** `Invisible` is read as the cell's value, so a formula that gives 1 hides the field. `shapedata.list`
  lists a hidden field with `hidden: true`, and the dialog lists it.
* `LangID` is a language tag such as `en-US`: letters and digits split by hyphens, the first part 2 to 8
  letters and each other at most 8, at most 64 characters. Anything else is refused in words. A number a file holds, such as
  1033, is listed as text and kept as written. A field is given no language unless one is given.
  - `Calendar` is a number from 0 to 13. 0 to 6 are Western, Arabic Hijri, Hebrew Lunar, Chinese National, Japanese Emperor, Thai Buddhist and Korean Danki. 7 to 13 are Japanese Saka Era, Transliterated English, Transliterated French, Gregorian US English, Gregorian Middle East French, Gregorian Arabic and Um-al-Qura.
  - An added field holds 0. Only a date reads it, and every date shows in the Western calendar. A number past the table is kept
    and has no name.
* A shape that holds more than 4,096 rows of the section, over its master and styles, is refused before any is
  merged. A shape of more than 512 fields is refused whole. The text a call reads is charged to 8 MiB, and each text is cut at
  its cap as it is read. A call reads the section once.
* **The Shape Data pane.** It is `window.pane {pane: shape_data}`, titled `Shape Data - <the shape's name>`, `Shape Data -
  ThePage` with none selected and `Shape Data` with several.
  - It lists the fields as a label and an editor of the type. String, number, date, duration and currency fields get a text
    box, sent on Enter or on leaving it, one `shapedata.set` each.
  - Boolean (TRUE, FALSE), fixed lists (items and `(blank)`) and variable lists (items, `(blank)` and `New value...`) get a
    drop-down.
  - A refusal is said under the field and in the status bar. The prompt is the editor's tip.
  - Its right-click menu holds `Define Shape Data...` and `Shape Data Sets...`.
* **The Define Shape Data dialog.** It is `window.defineShapeData`, with one shape selected. It lists every field, hidden ones
  too, with Label, Type, Language, Format with List formats beside it, Calendar, Value, Prompt, Hidden and Ask on drop, and the buttons `New`, Delete and Help.
  - **Run in developer mode** adds the Name box (read-only for an existing field), the Sort key box, the list's Name and Sort
    Key columns, and Move Up and Move Down. Without it, a field is named from its label.
  - The dialog asks `shapedata.types` each time it opens and greys what `live` says does not apply.
  - Language lists every language by its English name. A text the list lacks, such as 1033, has an entry of its own and is
    kept. A field made in the dialog writes the drawing's language.
  - OK sends one `shapedata.define` with only the boxes that changed, so an unknown type and a number language are kept.
  - Move Up and Move Down swap two fields and write every sort key as its place: `0001`, `0002`.
* **The card a drop asks.** `window.askShapeData {id}` lists the fields with Ask on drop. OK sends one `shapedata.set` of the
  values changed, its own undo step after the drop's, and Cancel sends nothing.
* **Files.** `.diacraft` holds a field as the model, and VSDX writes the `Property` section as it is. An `.odg` holds it in
  DiaCraft's data on the shape. A save in place of an `.odg` with fields says so in its note (`N shapes with data rows`), and
  the check after the save counts a missing `Property` section as user cells.

## Shape data sets

A shape data set is a named list of field definitions that a drawing keeps and a person gives to many shapes. The drawing keeps
it as data of its own, in the form of the `Custom_Property_Sets` element of a VSDX file. Each field has a row name and a text
for each of `Label`, `Prompt`, `Type`, `Format`, `Value`, `SortKey`, `Invisible`, `Ask`, `LangID` and `Calendar`. A set's
`LangID` is an LCID number, its Ask cell is `Ask`, and an empty `Type` is a string.

* **The commands.**
  - `shapedata.set_add` makes a set (`source` `new`, one String field `Property1`), copies the fields of `shape` with their
    values (`source` `shape`), or copies the set `from` (`source` `set`). A name is trimmed, at most 128 characters, holds no
    semicolon and is no other set's in any case.
  - `shapedata.set_rename` renames the set and its name in the record of every shape it was applied to.
  - `shapedata.set_define` takes the set's whole list, read as `shapedata.define` reads a shape's. A cell the list does not give
    stays as the set holds it.
  - `shapedata.set_delete` takes the set away, and each shape and master it was applied to loses its rows and records of it.
  - `shapedata.set_apply` adds the fields of `sets` to each shape of `ids` and to the first shape of each of `masters`, through
    the writer of `shapedata.define`. `remove_existing` is.
* A shape a set was applied to holds `User.CPMSetList`. Its value is the names of its sets, split by
  semicolons in the order applied. Its prompt is `[CPM11]` and the labels of those sets' fields, split by commas with no space.
  A marker that is one set's name whole is that set, so a name with a semicolon still counts. Delete leaves the row with an empty
  value and prompt, and a marker with no name is no set.
* A set's field goes to the shape's row that is the set's: the row the set put it in before, else the row of
  its row name that has its label, both compared in any case. The set's cells are written over that row, and the shape's value
  is kept.
  - A row of that name that holds a field of another label is not the set's. It stays as it is, and the set's field gets an
    added row: Owner name in `Row_1` and a set's Room in `Row_1` give `Row_1` and `Row_1_2`.
  - The added row's name is the field's row name with the first free `_2`, `_3`, a field. The same shape
    and sets always give the same name.
  - Two sets applied together with a row of one name give one field when the labels are the same, with the cells of the set
    listed first, and a field each when they differ.
  - A value the field's type does not take is left out and said in `notes`.
* A shape records which of its rows each field of its sets is in, in `User.DiaCraftSetRows`: a JSON object such
  as `{"RoomSet":{"Row_1":"Row_1_2"}}`. So a set whose labels changed still finds its fields, and Delete takes those fields and
  no others. A shape with no record is read by row name and label, and `shapedata.set_define` writes the record before it
  changes a label. A record past 256 KiB is not written.
* `remove_existing` takes away the rows of the sets the shape records, but those of the sets the call applies, which are written over. The shape's own rows stay, and a row name that comes free is free for the sets applied.
* Defining a set changes the set and, in the same undo step, every shape and master whose marker names it. A
  shape that takes its marker from a master follows the master.
  - For a field the set had and has, each cell the change made, every cell but the value, is written to the shape's field. A
    label the person changed on the shape stays unless the set changed it too.
  - The shape's value stays, but a field with no value takes the set's. A changed type reads the value again, and a value that
    does not read stays and is said in `notes`.
  - A field the set gained is added as Apply adds it. A field the set lost stays on the shape as its own. A field taken off the shape is not put back.
  - A list the set has already is no step.
* Delete takes from each shape the rows of the set's fields and what the marker and record say of it. The
  shape's other rows stay, a row that is also another set's field included. The drawing keeps an empty list of sets.
* A shape whose `LockCustProp` is on, or a master whose first shape has it on, refuses the action as a whole.
  Delete and define are refused when any shape or master the set was applied to has it. Apply is refused when any shape or
  master named has it. Rename writes into protected shapes' records too. The message of a refusal is `Shape Data definitions
  are protected. One or more of the shapes have LockCustProp on, so nothing was changed. Set LockCustProp to 0 in the
  ShapeSheet of each of them, then try again.`
* **Caps.** 1,024 sets, 512 fields in a set, 128 characters of a name, and 8 MiB of text in all.
* A VSDX file holds the sets as a solution part: a `Solution` named `CustomPropertySets` whose part is a
  `SolutionXML` with the element `Custom_Property_Sets`. A drawing that gains its first set gets the part.
  - A save that changes no set keeps the part byte for byte. One that changes a set rewrites that set only.
  - Deleting the last set leaves the part with an empty list.
  - A part DiaCraft cannot read is kept as it is, the open says so, and a save never writes over it.
  - A name in the sets may have a prefix that nothing declares. The part a save writes has such an element without the prefix
    and leaves such an attribute out, and the save says how many such names there are.
* An `.odg` keeps the sets in DiaCraft's data, every element and attribute, so a VSDX file saved as `.odg` and
  back has the same part. A flat `.fodg` keeps none. `.diacraft` keeps the sets whole.
* **The Shape Data Sets pane.** `Shape Data Sets...` in the Shape Data pane's menu opens it (`window.pane {pane:
  shape_data_sets}`).
  - It lists `Shape data sets in document`, each with a check box, and holds `Add...`, Delete, Rename and `Define...`, which act
    on the set clicked.
  - Under `Apply to` are `Shapes selected in drawing` and `Shapes selected in stencil`, which stays greyed. Then come `Remove
    existing data sets` and Apply.
  - The options and Apply are greyed until a set is ticked, and Apply also with no shape selected. Ticking a first set also
    ticks `Remove existing data sets`, unless the person cleared it.
  - Apply sends one `shapedata.set_apply` of every set ticked and every shape selected.
  - `Add...` opens `Add Shape Data Set`: Name and three choices, a blank set, a set from the selected shape and a set from an
    existing set. A blank or taken name is refused in the dialog.
  - Delete asks Yes or No. When a shape has `LockCustProp` on, it shows `Shape Data definitions are protected` with only OK,
    and sends nothing. Apply shows the same message when refused.
  - Rename edits the name in its row; Enter or leaving sends `shapedata.set_rename`, and Escape keeps the name.
  - `Define...` opens Define Shape Data on the set's fields, and OK sends `shapedata.set_define`.

## Data graphic designs

`Data > Data Graphics` holds 16 data graphic designs of DiaCraft's own. They are Estuary Gauge, Reef Beads, Ink Reservoir, Lantern States,
Salt Horizon, Shingle Stack, Tidal Orbit, Quill Tally, Harbor Dial, Sedge Flags, Pearl Steps, Kelp Spark, Sail Tag, Cove Signal,
Mica Meter and Current Split. Each is drawn as ordinary shapes, so a person edits it and a save holds it. They are original
designs, from the specimens in [the build notes](../design/decorative-sets/0.2.6/implementation.md#data-graphics). A design
stands below its shape; a data graphic of the drawing's own is drawn on the shape ([on shapes](#data-graphics-on-shapes)).

* Five designs follow data. Estuary Gauge, Ink Reservoir, Tidal Orbit and Harbor Dial draw a field's number
  between a minimum and a maximum. Sail Tag draws a field's text in its format. The other eleven draw the values of their boards
  and keep them, and refuse `field`, `min` and `max` in words.
* **`data_graphic.apply` with `design`.** Each of the 1 to 256 shapes of `ids` gets the graphic, in place of any it had, in one
  undo step. A graphic among `ids` stands for its shape. A design that follows a field needs `field`, a Shape Data row with or
  without `Prop.`. Only the four number designs take `min` and `max`.
* A graphic is one group on the page's top level. `User.DiaCraftDataGraphic` names the design, and each
  member's `User.DiaCraftPart` names its part. Each member's place and size are shares of the group's size, so the group
  resizes as one. Strokes are paper lengths; inks are literal colours, so a theme changes none. A field of 120 × 32 units is
  1.25 by 0.333 inch. The first member, `field`, is an empty rectangle that holds the group's box.
* A graphic stands below its shape, 4 units under the middle of the foot of its box, by formulas of that
  shape. `User.DiaCraftDataHost` names the shape.
  - It follows a move, a size and a turn of the shape, and a group that holds it. A graphic moved on its own stays where it was
    put.
  - A turned shape keeps the graphic upright under the middle of its own foot.
  - A layout leaves a graphic out of its scope, and Auto Space measures the shape with it.
* A value at the minimum is empty and at the maximum full, and is held between them. `User.DataMin` and
  `User.DataMax` hold the ends and `User.DataFraction` the share, worked out from the field's row.
  - A number with no value reads as 0.
  - The ends are 0 and 100 of the field's unit unless given; for a percentage field 0% and 100%.
  - A field must be a number with no unit or in percent, or a currency. Other types are refused in words.
  - The maximum must be above the minimum, with a finite difference.
* A shape has one graphic, and a design applied again takes the place of the one it had. `No Data Graphic`
  takes it off and leaves the shape and its data. A graphic goes with its shape on a delete or cut, and is copied with it. A
  graphic copied alone keeps showing its shape; pasted on another page without it, it keeps its picture and follows nothing.
* The shape a design shows is never written.
* A design graphic, with every shape in it, is on the page's layer `Data Graphic`. So Layer Properties
  hides every data graphic of a page, or keeps them off the print, with one switch.
* **Files.** A design is shapes and cells. `.diacraft`, VSDX and `.odg` keep its formulas, so after a reopen the five linked
  designs follow their field and every graphic follows its shape.
* **Cost.** A call takes at most 256 shapes. A call that cannot be done for every shape changes nothing.

## Data graphic definitions

A drawing keeps named data graphic definitions. A definition has a name, an ordered list of items, a default position and the
settings hidden from the gallery, show border and hides text. An item has a type (Text, Data Bar, Icon Set or Color by Value), a
data field, a style and its details, five rules for an icon set, colour assignments for Color by Value, a position and a tag.

Every change of a definition draws its shapes again in the same undo step. An item's number counts from 1, in drawing order.

* **The commands.**
  - `data_graphic.define` makes a definition, or replaces the one of that name, in any case, whole. Without a name it is `Data
    Graphic`, or `Data Graphic.<n>` where a master has that name, `n` being the number the added master takes.
  - `data_graphic.edit` changes what is given and draws every shape with the definition again. With `scope: "selected"` and
    `ids`, those shapes get a copy under the next free name, and the others keep the definition. A call that changes nothing
    is no step.
  - `data_graphic.item` adds an item at the end, or replaces item `index`. `data_graphic.item_delete` removes one; a definition
    may hold no item. `data_graphic.item_move` moves one in the drawing order.
  - `data_graphic.rename` renames in place. `data_graphic.duplicate` copies, and
    `data_graphic.delete` deletes.
  - `data_graphic.after_link` writes the document's `DataGraphicAfterLink` cell, 1 or 0, and switches it without `on`. A
    drawing with no cell has it on.
  - `data_graphic.list` gives `definitions`, each as `data_graphic.define` takes it, and `shapes`, each `{shape, definition,
    items: [{type, field}]}`. Where the drawing lacks a definition a shape names, `definition` is null.
* **An item's keys.**
  - `type`: `text`, `data_bar`, `icon_set` or `color_by_value`.
  - `field`: a Shape Data label in braces (`{Cost}`) or a ShapeSheet expression (`Sheet.5!Width`), at most 1,024 characters.
  - `style`, not for Color by Value: Text has the 24 reference styles and Sail Tag; Data Bar has 13 styles and the four number
    designs; Icon Set has 18. The defaults are `Text callout`, `Progress bar` and `Boxes`.
  - `details`, not for Color by Value: settings by name, a truth written `Yes` or `No`. A style starts with its own settings,
    and any other name is kept. `Field 2` to `Field 5` of a data bar take a field or `[Not used]`. `Minimum Value` and `Maximum
    Value` must be numbers, the maximum above the minimum.
  - `use_default_position`, `horizontal`, `vertical`: positions 0 to 6 or words. `horizontal` is `far_left`, `left_edge`,
    `left`, `center`, `right`, `right_edge` or `far_right`; `vertical` is `below`, `bottom_edge`, `bottom`, `middle`, `top`,
    `top_edge` or `above`. The default is Far Right and Middle.
  - `rules`, for Icon Set: exactly 5 `{operator, operands}`. Operators are `not_used`, `equals`, `does_not_equal`,
    `greater_than`, `greater_than_or_equal_to`, `less_than`, `less_than_or_equal_to`, `between` and `not_between` (two
    operands), `contains` and `does_not_contain`. An operand is a text, a number, a truth or `{kind, value}`, with kind `value`,
    `date`, `expression` or `field`.
  - `coloring_method`, `assignments`, `other_assignments`, for Color by Value: `unique` rows `{value, fill?, text_color?}` or
    `range` rows `{from, to, fill?, text_color?}`, at most 256. A colour is `#rrggbb`, a theme colour (`theme:accent2:40`) or
    the saved form `Theme(RGB(191, 64, 64))`. A null fill is no colour. `other_assignments` are the rows of the method not in
    use, kept with the item.
  - `tag`: text the application does not use.
* A definition is held as the reference application saves a data graphic, in every format: a hidden master of
  `MasterType` 2, named as the definition.
  - Its page sheet has a layer `Data Graphic` and the `User` rows `visUSEType`, `visDGVisible`, `visDGShowBorder`,
    `visDGHideText`, `visDGNextItemID` and `msvDGCalloutGap`.
  - Its one top shape is a group whose `User.visDGDefaultPos` is the default position, `PNT(horizontal, vertical)`.
  - Each item that draws is a member of that group, saved in reverse list order: a copy of its style master's group. Where two
    share a style, the one added last has the plain name and each other its shape ID after a dot.
  - A member holds `visDGItemID`, `visDGDefaultPos`, a `visDGField`*n* row, `visDGCalloutField`, `visDGUseMaster` and its
    settings as hidden `msvCalloutProp…` rows.
  - With Show border on, a border member comes first.
  - A master is a definition when its page sheet has `visDGNextItemID` and its one top shape is a group.
* A name is 1 to 255 characters and no other master's. A replaced definition keeps its master, `UniqueID`,
  `BaseID`, its name's spelling, the rows DiaCraft does not read, and the members of unchanged items.
* A shape with a definition names its master by `USE` in the `User` row `visDGDisplayFormat`.
* An item's number is fixed when it is made. An added item takes `visDGNextItemID`, which then goes up, and an
  edited item keeps its number. A move reorders the list and the members and changes no number. Color by Value items, which
  draw no member, come first by number, then the drawing items in the reverse of their members' order.
* A Color by Value item is one row of the top group, `visDGColorItem` and a suffix. The suffix is the item's
  number, its field in single quotes, the field's kind (`A` text, `0` number), then the tables `D0` (unique values) and `R0`
  (ranges), the one in use first.
  - A unique row is `('value',fill,text)` and a range row `('lo','hi',fill,text)`. A colour is `u` (none), `'Theme(RGB(r, g,
    b))'` or `'RGB(r,g,b)'`.
  - The row is written whole again whenever the item changes.
  - Any other item setting is a `User` row of the top group named `DiaCraft`, the item's number and the setting, such as
    `DiaCraft3Field`.
  - An item's own position is its member's place against the top group. Each pin refers only to the cells its place needs:
    Left Edge none, Left its own `Width`, Far Left its `Width` and the gap, Center the group's `Width`, and so on.
  - An icon set's rules are written as the reference's: a `visDGField` row for each operand in ascending order, then the field's
    row, and `visDGCalloutIconNumber`, a chain of IFs giving the rule's number less one, ending in -1.
* A file's definition is read whatever it holds of DiaCraft's rows. An item not read whole keeps its rows until it
  is edited. A member with no item number, a repeated number, or no type or field is no item. The first 32 items are read.
* An own position is read from the cells each pin refers to. A pin of another form is read from the member's edges
  against the group, within 0.001 inch.
* Each style a definition names has one style master, shared by all: a hidden master of `MasterType` 34, named as
  the style, holding the style's settings and DiaCraft's own drawing of it at a sample value. An icon set's style master needs
  the Icon Sets stencil's file.
* Where another master has the style's name, the style master takes the lowest free number from 2 after it.
* The shapes inside a master a data graphic makes are numbered from 5, as a stencil's are.
* **Limits.** 32 items, 256 colour assignments, exactly 5 rules, 64 details and 1,000 definitions. A call over a limit is refused
  in words.

### Edit Item

`window.dataGraphicItem {name, index?}` opens Edit Item, or `New Item` without `index`. It holds Display (Data field, Displayed as,
and the type's style and details, rules or colours), Position, Help, OK and Cancel. OK sends one `data_graphic.item`; Cancel and
Escape send nothing.

* **The dialog.** Changing Displayed as keeps one draft for each type. The Data field is greyed when an item is edited. The
  styles offered are those that draw, plus the item's own. A style chosen starts with its own settings, and a value changed
  from the previous style's default carries over to a setting of the same name. A label that takes its field's name shows
  `[Default]`.
* A unique-values row takes the next colour of a generator round the colour wheel, at full saturation and a value of 253. The hues of rows 1 to 8 step 45 degrees from 0, rows 9 to 16 take the half steps, and rows 17 to 32 the quarter steps.
  - The file holds each as the THEME of an RGB colour: the same hue at 50% saturation and lightness, `Theme(RGB(191, 64, 64))`
    for the first.
  - A colour picked in the palette is held as its RGB value.
  - A ranges row has no fill: its swatch is the theme's fill mixed with white by none, a third, two thirds and all of it for the
    first, second, third and later rows. A row Insert adds to ranges is 0 to 0 with no fill.
* The Data field list holds the page's visible Shape Data fields by label, from at most 2,000 shapes, 256 fields
  listed. A number or currency field offers both colouring methods. `More Fields...` ends the list. An item that reads a
  ShapeSheet formula shows it.
* Show Value, Label Position, Value Position, Border Type, Fill Type, Callout Offset, Horizontal Offset and
  Vertical Offset are lists of the saved choices. Field 2 to Field 5 of a data bar list the page's fields and `[Not used]`. Every
  other detail is an edit box.
* A rule's Value list holds the operand's value, Enter a value, `Enter a date...` (written `YYYY-MM-DD`), Enter an
  expression and `More Fields...`.
* A Color by Value item starts with one row for each distinct value the page's shapes hold in its field, in
  ascending order, each with the next generator colour. Choosing ranges fills four equal parts of the span up to the field's
  largest value. The span starts at 0, or at the smallest value when that is below 0.
  - Each end is rounded away from 0 to its first significant digit, worked out in decimal digits. The values 21, 42 and 63 give 0
    to 70, so 52.5 to 70, 35 to 52.5, 17.5 to 35 and 0 to 17.5.
  - More examples: 5, 12 and 250 give 0 to 300; -30, 10 and 40 give -30 to 40; 5, 7 and 1234 give 0 to 2000; 7, 7 and 7 give 0
    to 7. A field that holds no number but 0 gives 0 to 100 in quarters.
  - Each bound is the shortest decimal of the exact quarter.
  - On a number field the dialog makes both tables at once, the method not chosen becoming `other_assignments`. Changing the
    method swaps the tables.
  - Insert puts a row after the one last used, and Delete takes the active row out.
* Escape closes an open edit box or calendar before the dialog.
* An added item on a number field starts as a Data Bar, on any other as Text.
* **No rule defined.** OK on an Icon Set item with no defined rule says `At least one rule must be defined.` and stays
  open. A rule is defined when its operator is not Not Used and it has a value. `data_graphic.item` does not refuse it.
* **More Fields.** `More Fields...` opens the Field dialog without Object Info, the sample and the Data Format list.
  Its categories are Shape Data, Date/Time, Document Info, Page Info, Geometry, User-defined Cells and Custom Formula. OK
  gives the item a Shape Data field as `{Progress}`, another field as its formula (`Width`, `NOW()`), or a typed formula.
* Shape Data and User-defined Cells list the selected shape's rows, hidden rows included. With no shape selected,
  Shape Data lists the page's fields and User-defined Cells nothing.

### Edit Data Graphic and `New Data Graphic`

`window.editDataGraphic` opens Edit Data Graphic on the data graphic of the first selected shape that has one, and
`window.newDataGraphic` opens `New Data Graphic`. They are reached by `Data > Advanced Data Linking > Advanced Data Graphics`, and
by `Data > Edit Data Graphic...` of a shape's menu.

* **The dialog.** It has an item toolbar (`New Item...`, `Edit Item...`, Delete, Move Up and Move Down), the table of items,
  Default position, the two Display options, Apply changes to, Help, Apply, OK and Cancel.
  - It holds a draft; Edit Item over it puts an item in the draft and sends nothing.
  - OK and Apply send one command: Edit sends `data_graphic.edit`, with `scope: "selected"` for Only selected shapes. `New Data Graphic` sends
    `data_graphic.define`, and on Yes also `data_graphic.apply {graphic}`, in one `command.batch`, `New Data Graphic`.
  - OK closes, and Apply keeps the dialog open as Edit Data Graphic of what it made.
* `New Data Graphic`'s OK with shapes selected first asks `Apply this data graphic to the selected shapes?` with Yes
  and No. Yes makes the data graphic and gives it to the shapes; No only makes it; Escape goes back. With nothing selected
  nothing is asked. The name is `Data Graphic` or the lowest free `Data Graphic N`.
* `New Data Graphic` has no Apply changes to, and its OK and Apply wait for an item. Only selected shapes is greyed
  when no shape was selected at the opening.
* Edit Data Graphic is refused in words (`select a shape that has a data graphic`) when no selected shape has one.
* After Apply, the dialog is Edit Data Graphic of the data graphic as the drawing holds it, with All shapes chosen.
* The arrows move an item among the items that draw; a Color by Value item stands after them and does not move.
  Changing a Color by Value row's field makes its rows again from the field's values.
* Escape and Enter belong to the dialog on top.
* Apply is greyed until something changed after the opening or the last Apply. Move Up is greyed on the first row
  and Move Down on the last. A Color by Value row has a blank Position cell.
* **Apply after Linking Data to Shapes.** A check item under the same menu sends `data_graphic.after_link`, and its mark follows
  the drawing.

## Data graphics on shapes

`data_graphic.apply {graphic}` draws a data graphic of the drawing's on shapes. With `ids`, the 1 to 256 shapes named get it.
Without, every shape of the page that holds one of its fields does, at most 256, passing over shapes on locked layers. It takes
the place of any data graphic the shape had. `field`, `min` and `max` are refused.

* A shape with a data graphic holds a member for each item the graphic draws on it, after its own members: the
  border first, then the items, the last first.
  - A shape that draws one becomes a group, keeping its `ID`, frame, geometry, text and connections. Its `LockCalcWH` is 1, and
    its `DisplayMode` 1 where it has no members of its own.
  - A data graphic that draws nothing on a shape leaves it as it was but for its rows. Taking the graphic off leaves the shape a
    group. A format given to the shape goes to the shape, not its items.
  - Ungroup of a shape whose only members are the graphic's takes nothing apart and is one step, `Ungroup`.
  - A group with shapes of its own is taken apart in one step, `Ungroup`. The graphic's members stay shapes of the page, on the
    `Data Graphic` layer, showing what they showed as constants, and belong to no shape's graphic.
* An item reads a field by its label (`{Cost}`) or an expression, in the shape's own sheet. An item whose field a
  shape lacks draws nothing there, and the shape keeps the graphic.
* Drawn: the 24 Text styles and Sail Tag; the 13 Data Bar styles and the four number designs; the 18 icon sets;
  and Color by Value. An item of any other style is kept and draws nothing.
* When a definition or the data changes, each shape keeps the member of each item that stays, with its `ID`. A
  member whose style or master changed gives way to one with another `ID`. Members the definition does not ask for go.
* The shape names its definition in `User.visDGDisplayFormat` by a `USE` of the master's `UniqueID` in braces, in
  any case. A name in quotes is read too. A shape that names no definition of the drawing has no data graphic.
* A shape's members are its direct members that hold `visDGCalloutItem`. Members are tied to items by their order.
* Every member, and every shape in it, is on the page's layer `Data Graphic` alone. The layer is made when the
  first member is drawn on a page without it. A locked `Data Graphic` layer does not stop a graphic from being applied, drawn
  again or taken off. A member on another locked layer does: the call is refused. A design graphic is a shape of its own, not a
  member. While it is on a locked layer, `data_graphic.remove`, `data_graphic.apply` over it and a delete of its shape are
  refused.
* A member is an instance of its style's master: each shape in it stands for the master's shape that draws the
  same part, and a part the item does not draw is marked deleted. A member is named by its style, or its style, a dot and its
  `ID` when the name is taken.
* Over its master's rows, a member holds `User.visDGCalloutItem` 0, its default position where it uses it, each
  detail that differs, and `Prop.msvCalloutField`, the value it shows.
* **Places.** Each member's pins are formulas of the shape's size, so it follows a move, a size and a turn. An item at its own
  position refers only to the cells its place needs.
  - At an outside place (Far Left, Far Right, Below, Above), a member stands the page's `User.msvDGCalloutGap`
    (0.0625 in) from its shape. The first member drawn on a page without that row writes it.
  - Items at one place stand one under another, and the stack takes the place as one box.
  - A member moved by hand keeps its place when the graphic is drawn again, until an edit changes its item's
    position or style.
* Show border draws a thin rectangle round the items at the default position: a member, an instance of the hidden
  master `Border rectangle`, one for the drawing. Where the name is taken it is `Border rectangle 2` or the next free number.
  Hides text writes `HideText` on the shape.
* **Color by Value.**
  - A unique value matches the same number or text. A range holds both its ends, and the first row in table
    order wins. A reversed range or a text matches nothing.
  - The shape holds `User.visDGCBVFill`, a formula over the field's row that gives the fill of the row its
    value meets, and `User.visDGOldColors`, 0. Its `FillForegnd` refers to it and its `FillBkgnd` is a lighter tint, so a change
    of the data recolours the shape in the same step. A value that meets nothing keeps the shape's fill.
  - A range row with no fill gives `BLEND` of `THEMEVAL("FillColor")` and white by its place, so a theme
    change recolours the shape. A unique row with no fill colours nothing.
  - A text colour sets every `Character` row's `Color` to an IF over the rows, else the colour the row had.
    The old colour is kept in `DiaCraftDgOld` and put back when the graphic goes.
  - One formula holds the IFs of 64 rows, because the formula parser limits how deeply brackets nest. Past 64 it goes on in the
    `User` rows `DiaCraftDgMoreFill2`, `DiaCraftDgMoreFill3` and so on, and in `DiaCraftDgMoreText<row>Part2` and so on for a text
    colour. They go when the graphic goes.
  - A theme colour is written as the theme's formula. A fill of the form `Theme(RGB(191, 64, 64))` is written as the colour the
    reference showed for it: 253, 0, 0 for that one, and for any other its hue at full saturation.
  - What each cell held is kept in `User.DiaCraftDgOld...` rows and comes back when the graphic is taken off.
    The rows a reference file coloured stay until the field's value changes.
  - An expression that reads something other than Shape Data is worked out in a `User.DiaCraftDgValue...` row.
* A copy carries the definitions its shapes name. Pasted into another drawing, the drawing's definition of that
  name is used when it is the same, else the definition comes under its name or the next free `Data Graphic` name.
* **Files.** The shapes, masters and layer are in the reference's saved form, and `.diacraft` and VSDX keep them.

## Item styles

### Text callout, Progress bar and icon sets

* **Text callout**, the default Text style. Its details are `Show Value` (`Yes` or `No`), `Value Format` (a picture; empty is the field's own), `Label` (`Default` is the field's name) and `Label Position`. Then come `Label Font Size` and `Value Font Size` (`8 pt`), `Border Type` (`Bottom`), `Fill Type` (`None`), `Callout Offset` (`None`) and `Callout Width` (`0`).
  - Label Position is `Left of Value`, `Right of Value`, `Above Value`, `Below Value` or `Not Shown`.
  - Left of Value gives the label the left half and the value the right half; Right of Value the other way.
    Above and Below give each a line. Filled fills the callout white.
  - A Text callout with Callout Width 0 is as wide as its shape where both its places are inside the shape. Else
    it is the larger of that width and a least width, 1.25 in, or 30 mm on a metric drawing. Its member's `Width` is a formula
    of the shape's `Width`. Any other width is taken as given, and every other style keeps 1.25 in.
* **Progress bar**, the default Data Bar style. Its details are `Minimum Value` and `Maximum Value` (`0` and `100`), `Value
  Position` (`Interior`), `Value Format`, `Value Font Size`, `Label Position` (`Top`), `Label`, `Label Font Size`, `Callout
  Offset` and `Callout Width`.
  - The positions are `Top`, `Bottom`, `Left`, `Right`, `Interior` or `Not Shown`; a label and a value both Interior share the
    bar.
  - The bar is one inch long, white with a teal outline, filled with a light teal. A value outside is held at
    the end.
* **The ends of a data bar** must be numbers, the maximum above the minimum. `data_graphic.define`, `data_graphic.edit` and
  `data_graphic.item` refuse anything else in words.
* A `Callout Offset` of `Left` moves the item left of its place, and `Right` right, on either side of the
  shape. The amount is 1/8 in on a drawing in US units and 3 mm on a metric drawing, the same for every style. It is a term of
  the item's pin formulas.
* **Icon sets.** The 14 sets of the Icon Sets stencil are Trend arrows 1 and 2, Directions, Flags, Status icons, Colored shapes,
  Lights, Traffic signal 1 to 3, Ratings, Faces, Filled circles and Boxes. Each is a copy of the set's master inside the member.
  The Display Icon row follows `msvCalloutIconNumber` plus one, with no icon for -1 or past five. Icon set 1 to 4 are drawn by
  the program in the same way.
* The Icon Sets stencil does not hold Icon set 1 to 4, so DiaCraft draws them. Each is a group 6 mm square that
  holds the set's icons one over another. It shows the icon its Display Icon row names, and none at 0. The marks are DiaCraft's
  own, first to last:
  - Icon set 1: a red circle, a green triangle up and a yellow rectangle.
  - Icon set 2: a blue triangle up and a red triangle down.
  - Icon set 3: a circle, a triangle up, a diamond, a square and a star, all green.
  - Icon set 4: a red cross and a green tick.
* Rule N shows icon N. The first rule that holds wins, and where none holds no icon shows. A rule with an
  operator and no operand meets nothing and is saved as `[Not Used]`.
* **An added item's rules.** Every rule the set uses starts as `equals` with no value, so no icon shows until a value is typed.
  Icon set 1 uses three rules, Icon set 2 and Icon set 4 two, Lights four and every other set five.
* The colours, first to last: Flags red, orange, yellow, green, blue. Colored shapes are a green, a yellow and a
  red circle, a yellow triangle up and a red diamond. Directions are blue triangles and a square. Boxes and Filled circles have
  four blue icons first. Lights are green, yellow and red squares. Faces are orange and Ratings blue. Icon set 3 is all green,
  and Icon set 4 red and green. A traffic signal's icons are its lamps. Marks and shades not listed are
  DiaCraft's own.
* Two numbers compare as numbers. Otherwise `equals`, `does_not_equal`, `contains` and `does_not_contain`
  compare text, and the ordering operators do not hold. `between` holds both its ends. A date operand compares the day.
* A page's member holds its own `visDGField` row and the `msvCalloutIconNumber` formula, so a change of Shape
  Data picks the icon again. An operand that is a field or an expression is worked out in `User.DiaCraftDgValue...` rows.
  Every shape with a data graphic holds `User.msvLayoutIncludeSubshapes` 1.

### Text styles

A Text item draws each of the 24 styles of the reference. The details are `Show Value`, `Value Format`, `Value Font Size`, `Label
Position`, `Label`, `Label Font Size`, `Border Type`, `Fill Type`, `Callout Offset` and `Callout Width`, and `Value Length`,
`Horizontal Offset` and `Vertical Offset`. The looks are DiaCraft's own.

| Style | Details, in order (starting value where it is not Text callout's) | Drawing |
| --- | --- | --- |
| Text callout | the ten above | |
| Text callout 2 | Show Value, Value Format, Value Font Size, Label, Label Font Size, Callout Offset, Callout Width, Label Position | a bar at the left |
| Text callout 3 | as Text callout, with Border Type `None` and Fill Type `Filled` | a tinted box |
| Mobile, Email, Phone, Location, Dollar, Euro, Date and Currency callout, Icon callout 1 to 4 | Show Value, Value Format, Value Font Size, Label, Label Font Size `6 pt`, Border Type, Fill Type, Callout Offset, Callout Width, Label Position `Not Shown` | a picture left of the words |
| Time callout | as Mobile callout, with Value Font Size `6` | a clock left of the words |
| Value label | Show Value, Value Format, Value Font Size, Label, Label Font Size, Callout Offset, Callout Width, Label Position `Not Shown` | a tinted pill |
| Bubble callout | Show Value, Value Format, Value Font Size, Label, Label Font Size, Callout Offset, Callout Width, Label Position, Border Type `None`, Fill Type `Filled` | a speech bubble |
| Oval callout | Value Format, Value Font Size, Callout Offset, Border Type `None`, Fill Type `Filled`, Show Value, Label Position, Label, Label Font Size, Callout Width | an oval |
| Circle callout, Triangle callout | Value Format, Value Font Size, Callout Offset, Border Type `None`, Fill Type `Filled`, Value Length `1` | the value alone in the shape |
| Heading 1 | Value Format, Value Font Size, Horizontal Offset `Left`, Border Type `None`, Fill Type `Filled`, Callout Width, Vertical Offset `Up` | a solid band with pale letters |
| Heading 2 | Value Format, Value Font Size, Horizontal Offset `None`, Border Type `Bottom`, Fill Type `None`, Callout Width, Vertical Offset `None` | the value over a thick line |
| Heading 3 | Value Format, Value Font Size, Horizontal Offset `None`, Border Type `None`, Fill Type `Filled`, Callout Width, Vertical Offset `None` | a tinted band with a mark |

* A setting does what its name says on every style that lists it. `Border Type` `Bottom` is a line under the
  item and `Outline` a line round it, round the shape itself on a bubble, an oval, a circle and a triangle. `Fill Type` `Filled`
  fills the item white, or the style's colour where white would not show. `Callout Width` `0` draws 1.25 in.
* `Value Length` (1 to 10) widens the circle or the triangle that many times. `Horizontal Offset` and `Vertical
  Offset` move a Heading by the Callout Offset amount.
* **Saved rows.** A Heading is saved with the type word `Heading`. The three settings Text callout lacks are saved as
  `msvCalloutPropValueLength`, `msvCalloutPropHorizontalOffset` and `msvCalloutPropVerticalOffset`.

### Data bar styles

A Data Bar item takes one of 13 styles. Each starts with its own details, and each is drawn DiaCraft's own way in the item's box.
The details are hidden `msvCalloutProp…` rows of the member and of the style master. The rows other styles add are
`msvCalloutPropHeight`, `msvCalloutPropLabel1` to `msvCalloutPropLabel5` and `msvCalloutPropField2` to `msvCalloutPropField5`.

| Style | Details, in order (default) | DiaCraft's drawing |
| --- | --- | --- |
| Data bar 1 | Minimum Value (0), Maximum Value (100), Value Format, Value Font Size (8 pt), Label, Label Font Size (8 pt), Callout Offset (None), Callout Width (0), Value Position (Interior), Label Position (Top) | an ochre bar on a pale track |
| Speedometer | as Data bar 1 | a half dial with a needle |
| Star rating | as Data bar 1, with Value Position (Not Shown) | five stars, filled by the share |
| Data bar 2 | Minimum Value, Maximum Value, Value Format, Value Font Size (14 pt), Label, Label Font Size (6 pt), Value Position (Left), Label Position (Left), Callout Offset, Callout Width | a slim bar with a big number |
| Data bar 3 | Minimum Value, Maximum Value, Value Format, Value Font Size (6 pt), Label, Label Font Size (6 pt), Callout Offset, Callout Width, Value Position (Interior), Label Position (Left) | ten blocks |
| Data bar 4 | Minimum Value, Maximum Value, Value Format, Value Font Size (8 pt), Label, Label Font Size (8 pt), Callout Offset, Callout Width, Label Position (Top), Value Position (Not Shown) | a line with a marker |
| Progress circle | Minimum Value, Maximum Value, Value Format, Value Font Size (8 pt), Label, Label Font Size (8 pt), Label Position (Bottom), Value Position (Right), Callout Offset, Callout Height (0) | a ring filled clockwise from the top |
| People rating | Value Format, Value Font Size (8 pt), Label Font Size (8 pt), Callout Offset, Label 1. Then Field 2 ([Not used]) and Label 2, and so on to Field 5 and Label 5. Then Value Position (Interior), Label Position (Not Shown), Callout Width (0) | five figures for each value |
| Stacked bar 1 | as People rating | one lying bar of all the values |
| Multi-bar graph | Minimum Value, Maximum Value, Value Format, Value Font Size (8 pt), Label Font Size (8 pt), Callout Height (0), Value Position (Interior), Label Position (Not Shown), Callout Offset, Label 1. Then Field 2 and Label 2, and so on to Field 5 and Label 5 | a column for each value |
| Thermometer | Value Format, Value Font Size, Label Font Size, Label 1, Field 2, Label 2, Field 3, Label 3, Field 4, Label 4, Field 5, Label 5, Value Position, Label Position, Callout Offset, Callout Height (0) | a thermometer for each value |
| Stacked bar 2 | as Thermometer | one standing bar of all the values |

* People rating, Thermometer, Multi-bar graph and the stacked bars draw up to five values: the item's `field`, then
  `Field 2` to `Field 5`, each with its label. A `[Not used]` field, or one a shape lacks, draws nothing. Multi-bar graph runs
  between its ends; the other four run from 0 to 100.
* **Stacked bars.** Each value has an equal part of the bar, so the bar is full when every value is at 100. An Interior word
  stands on its value's part.
* A `Callout Width` other than `0` is the item's width, from 0.25 to 20 inches, in inches or `pt`. On the Progress
  circle, the Thermometer, Multi-bar graph and Stacked bar 2, `Callout Height` is its height. Lying bars grow sideways, the
  standing ones upward, and the dials, ratings and thermometers keep their proportions.
* **Five filled.** Star rating and People rating fill the nearest whole of five, and Data bar 3 the nearest of ten.
* **Cost.** An item draws at most five values, about 60 shapes. A value that is not a number, a setting that is no length and an
  unknown position take their defaults.

## Data Graphic Fields and the gallery

`Data > Show/Hide > Data Graphic Fields` opens a pane that lists a node for each data set of the drawing with its columns, then
the other data fields of the page's shapes under Shape Data, each with a check box. The Data tab's Position and Configure act on
the field highlighted there and on the shapes selected. A tick or a move changes the definitions and draws the shapes again in
the same undo step.

* **`data_graphic.fields`.** The answer has a node of `kind` `data_set` for each data set, with `set` and its name as `title`. Then comes one of `kind` `shape_data`. A field's `on` is `none`, `some` or `all`: how many of the shapes in `ids`, or of the shapes that hold the field, show it. Its `item` is `{shape, name, index}`, the first item of the field, or null.
* **`data_graphic.field`.** It is the pane's tick, and with `type` or `style` a gallery tile. `field` is a column's display name
  or a Shape Data label, in any case, with or without braces.
  - Without `ids`, showing reaches every shape that holds the field, and hiding every shape that shows it.
  - A tile is one step, `Apply Callout for Recordset field`. Showing what is shown, or hiding what is not, is no step.
  - `type` is `text`, `data_bar`, `icon_set` or `color_by_value`, and `style` a style name; a style alone names its type, and a
    type alone takes its default style. `coloring_method` goes with `color_by_value`. At most 256 shapes.
* **`data_graphic.position`.** It moves the items of the field only, on `ids` or every shape that shows it. A side not given
  stays.
* First a node for each data set, in tab order, with its visible columns by display name in display order. A
  data set the file keeps out of its window has no node. Then Shape Data: the labels of the page's fields that no listed column
  names, hidden fields left out, in the order first met. A name with a brace is not listed. At most 512 are listed, and
  `left_out` counts the rest.
* Showing a field adds an item at the end. Its type is that of the drawing's last item of the field, else a Data
  Bar when every shape holds the field as a number or money, else Text. Hiding takes every item of the field away, and a shape
  with no item left has no data graphic. A tick that names no shapes and finds none holding the field is refused.
* A change meant for some shapes that share a definition leaves the others: those shapes get a matching
  definition or a fresh `Data Graphic.<n>`. When every shape is meant, the definition changes in place.
* Position writes the item's own position and clears Use default position, or ticks it again when the position
  is the default. A Color by Value item has no position. A preset of the Position menu gives both sides in one step.
* A change that names no shapes passes over those on a locked layer. A call that names one is refused.
* A guide and a picture can have no data graphic. Their fields are not listed, and a call passes over them.
* A field is one name in any case: two spellings on a page are one field, listed as first met.
* A data graphic is renamed in place: its master keeps its place and `UniqueID`, which the shapes name. A name
  another master has is refused, and the same name in another case is a rename.
* A copy has the items and settings and no shape, and the name `<name>.<n>`, `n` being the number the master
  takes: the copy of `Data Graphic` is `Data Graphic.15`. A data graphic's own name uses the same rule, and the first of a
  drawing has no number.
* Delete takes the graphic off every shape that uses it, then takes it out of the drawing, in one step; the
  style masters stay. When shapes use it, the gallery asks Yes or No first. One no shape uses is deleted at once.
* A gallery tile gives the highlighted field an item of its type and style on the shapes selected, or on the
  page's shapes that hold the field. A shape with an item of that type on the field gets the style in its place, keeping its
  number and position. An item of another type stays, so a field may show as a bar, an icon set and a text at once.
* A Color by Value tile starts as Edit Item does. Ranges are 75 to 100, 50 to 75, 25 to 50 and 0 to 25 with no fill
  of their own. Unique values give one row for each of the first 12 values in ascending order. Without a method, numbers get
  ranges and other fields unique values.
* **The empty pane.** A drawing with no data set and a page with no field show `This page has no data. Import external data
  (Data > Quick Import or Custom Import) or add Shape Data to a shape, and its fields are listed here.`
* **The gallery.** It is greyed while the page has no shape. With a field highlighted it holds, in order:
  - `This Document (n)`: No Data Graphic and the styles the drawing uses;
  - `Callout (n)`, `Icon Set (n)`, `Data Bar (n)` and `Color by Value (2)`, the tiles of each type;
  - `More styles (n)`: every other style DiaCraft draws;
  - `Available Data Graphics (n)`: each visible data graphic of the drawing (`data_graphic.apply {graphic}`);
  - `DiaCraft designs (11)`: the eleven decorative designs (`data_graphic.apply {design}`);
  - `Create New Data Graphic...` and the control's `More Data Graphics` row, which both open `New Data Graphic`.

  A tile shows only when the engine draws its style. A Data Bar tile waits for a number or currency field. The style of the
  field's item on the first selected shape is marked. With no field highlighted, the type headings are left out.
* A right click on a data graphic's tile opens `Edit...` (`window.editDataGraphic {name}`), `Rename...`
  (`window.renameDataGraphic`), Duplicate (`data_graphic.duplicate`), Delete (`window.deleteDataGraphic`) and `Select Shapes that
  use this Graphic` (`window.dataGraphicSelect`).
* **Position and Configure.** `window.dataGraphicPosition` sends `data_graphic.position` for the highlighted field and the shapes
  selected, a preset giving both sides in one step, `Position data graphic`. `window.dataGraphicConfigure` opens Edit Item on the
  field's item of the first selected shape. Both are greyed with no field or no shape.

## Data graphic legend

`data_graphic.legend {direction}` builds a legend of the data graphics a page shows, from the parts of the hidden `data-legend`
stencil. It is Insert Legend, Horizontal or Vertical, under `Data > Display Data`. A page that shows no data graphic is refused in
words.

* One outer list titled **Legend** holds one field container for each field an item of a definition in use
  on the page shows. The fields of Color by Value items come first, then the others in list order.
  - A container's heading is the field's name, and it holds an inner list of entries. A field only a Data Bar shows has a sample.
  - The parts are tied by their `Relationships` cells as any list and container, so each may be selected, moved and edited.
  - The outer list is marked as no list of lanes, and no part brings the Container Format tab.
* A Color by Value item gives an entry for each assignment, labelled by its value. An Icon Set item gives an
  entry for each rule that is not Not Used, labelled by its operator and operands (`equals 21`). A Data Bar gives a sample entry
  that reads `75`. A range is labelled `<bottom> to <top>`, and a two-operand rule `between 10 and 50`. A Text item gives a text
  entry labelled by its style. The 16 designs are not in a legend.
* The title is a 0.295 in band. The containers lie under it side by side (Horizontal) or one under the next
  (Vertical), touching, all as large as the biggest. A container keeps the stencil's 0.1875 in margin and 0.295 in heading.
  Entries lie 1.5 mm apart, as wide as the list. The layout is made once, at insertion: the legend is static.
* The legend stands 0.5 in to the right of everything on the page, as high as that, and the page grows with
  Auto Size on. A second call puts a second legend to the right of the first.
* At most 64 field containers and 512 entries. A label or heading is cut to 255 characters, with control
  characters made spaces.

## Data sets

Link Data keeps each imported table in the drawing as a data set: its columns, rows, key, links to shapes, settings, refresh
conflicts and the External Data window's view. `data.import` makes one from a CSV or text file or an `.xlsx` workbook, and a
drawing may bring its own from its file.

* **Files.** `.diacraft`, VSDX and `.odg` keep the data sets with their rows, links and settings. Opening a file never connects to,
  queries or reads what it names.
  - `.diacraft` keeps them whole, and an `.odg` carries them as DiaCraft's data.
  - VSDX reads and writes the file's own data parts: the connections, the data sets and one part of rows for each. A save that
    changes no data set keeps them byte for byte.
  - `ReplaceLinks` is 0 for never, 1 for always and no attribute for ask; another value reads as ask and is written back.
  - A text file's connection has the folder as its data source and the file as its table. A connection file (`.odc`) is never
    read as the text file.
  - What a connection cannot say goes in DiaCraft's own part. A link rule that compares a shape's name has no VSDX form, and the
    save says so.
* **Read-only data sets.** A data set DiaCraft cannot read in full is read only: a connection of another kind, a command that
  does not select a whole table, an unknown column type, rows that do not read, or no part of rows. It takes no link, and a save
  writes its rows as they were. A list DiaCraft cannot hold stays in the file as it is, with a warning. Links to missing shapes
  or rows, and repeated row numbers, are left out with a warning.
* **The file.** `kind: "csv"` reads `.csv`, `.tsv` and `.txt`, and `kind: "xlsx"` reads `.xlsx` and `.xlsm`. `.xls`, `.xlsb` and
  `.xlw` are refused in words. A file over 16 MiB is refused by its size. With `bytes` (base64), no file is read and `path` is
  only the name. The automation roots keep `path` to the folders granted.
* **The selection.** A workbook's selection is a worksheet, a named range (`Sheet!Name`) or a range (`Sheet1!A1:D20`, or `A1:D20`
  of the first sheet). None is the first worksheet. A named or typed range may lie on a worksheet that is past the caps below. A
  whole worksheet is the rectangle of cells that hold a value or a formula. A formula with no saved result reads as blank and is
  counted in `blank_formulas`.
* **A text file.** The delimiter is told from the file: a tab for `.tsv`, else a comma, unless the first line has none and has a
  semicolon or a tab. The encoding is UTF-8, UTF-16 with a byte order mark, else Windows-1252. `delimiter` is one character or
  `comma`, `semicolon`, `tab`, and `encoding` is `utf-8`, `utf-16` or `windows-1252`.
* **Columns.** A column's identity is its heading. An empty heading is `F<n>`, and a repeat gets `1`, `2` after it.
  - Its field name is `_VisDM_` and the identity with every character outside ASCII letters, digits and `_` made `_`. With headings
    off it is `_VisDM_Column<n>`. A taken name gets `_2`, `_3`.
  - Its type is number, date, boolean or string, worked out from all its rows; a code such as `007` stays a string.
  - Its display name is the heading shown.
* **`columns` and `filter`.** They keep those columns (by heading) and those rows (from 1), and the data set records what was left
  out, for a refresh.
* **The key.** `key` is `"row_order"` or the headings of the columns that together tell rows apart. Left out, it is the first
  column whose values are all there and all different, else row order. Keys compare as text with case, and as numbers in a
  number column.
* **The name.** It is `name`, else the worksheet's name, else the file's name without extension with a named or typed range after
  it. A taken name, compared ignoring case, gets ` (2)`, ` (3)`. The import time is kept in UTC.
* **Ids.** A data set's id and a row's id are never given again.
* **Tabs.** Removing the data set in front brings the tab to its right to the front, or the one to its left when it was last.
* **Links.** A row links to any number of shapes, and a shape to at most one row of each data set.
* **Remove keeps the shapes' data.** Each linked shape keeps its fields, and a field of the data set gets `DataLinked` 0 unless
  another data set still links it. One Undo brings the data set, its links and `DataLinked` back.
* **`data.set`.** `rename` gives a name no other has (`Rename Data Set`). `remove: true` takes the set out (`Remove Data Set`).
  `replace_links` is `never`, `always` or `prompt` (`Data Properties`).
* **`data.columns`.** `display_name` must be no other column's, ignoring case, and `reset_name: true` gives the identity back.
  `order` is the place from 0, and `width` 16 to 2,000 pixels. `type` is one of the eight Shape Data types. A change reaches
  the linked shapes in the same undo step.
* Each key of Types and Units is checked against the type the call leaves the column with. A key the type does
  not read is refused, naming the types that read it.
  - `unit`, for number columns: `IN_F`, `IN`, `F_I`, `FT`, `YD`, `MI_F`, `MI`, `MM`, `CM`, `M`, `KM`, `PT`, `P`, `C`, `D`, `DEG`
    or `RAD`, in any case. For durations: `EW`, `ED`, `EH`, `EM` or `ES`. Null is a plain number.
  - The codes of Deg-Min-Sec, Min-Sec and an angle's seconds are unknown and refused.
  - `currency`: one of the 192 codes `CY` takes. `calendar`: 0 to 13. `lang_id`: a language tag or null, for string, list and
    date columns. `hyperlink`: true or false, kept and not acted on.
* **`data.view`.** It sets the External Data window's tab order, tab in front and sort, and whether Refresh Data shows when the
  drawing opens. It is no undo step: the drawing is marked changed.
* **`data.rows`.** At most `count` rows (1,000 by default, at most 16,384) and 8 MiB of values are answered, and `more` says that
  rows follow.
* **`data.preview`.** `choices` are the file's tables. `columns` are `{heading, field_name, type, kept}`. `rows` are the first 20
  data rows, or `count` up to 16,384, with values cut at 1,024 characters. `row_count` and `column_count` are before `columns` and
  `filter`.
* **Caps.** 64 data sets in a drawing, 256 columns and 16,384 rows in a data set, and 4,096 shapes linked to one row.

### Quick Import and the Data Selector

The Data tab's Quick Import (`window.quickImport`) and Custom Import (`window.dataSelector`) open two dialogs. Both read the file
only through `data.preview` and `data.import`, and end in one `data.import`.

**The file is read while the window goes on.** The dialog says `Reading <file>...`, and what needs the file waits: Next, Finish and
OK of a box are greyed. Cancel lets go of the read, and nothing changes. The drawing changes when the file has been read, in one
undo step. When another drawing has taken its place by then, nothing is imported and the window says so. A program that sends
`data.preview` or `data.import` itself gets its answer when the file has been read, as from any command.

* **The Data Selector.** Page 1 lists Excel workbook, Text file (CSV) and five other sources, greyed with the tip `Not available
  in DiaCraft`.
  - The file page takes a path, one of the last 10 files imported (kept with the person's settings), or Browse. Finish there
    imports the first worksheet with the engine's key.
  - The next page lists a workbook's worksheets and named ranges with `Select Custom Range...`: a range field over a grid of rows
    1 to 1,000 and columns A to AZ. For a text file it has the delimiter, the encoding and the first rows. Both have `First row of
    data contains column headings`.
  - Then come `Select Columns...` and `Select Rows...`, and the key page, with the engine's choice marked `(Recommended)` or row
    order.
  - Finish sends one `data.import` and shows the External Data window.
  - A later choice takes the place of a read under way: the answer to the earlier one is never shown. What the file said is kept
    for each choice, so going back to one reads nothing while the file has the same length and date.
* **Quick Import.** The box takes a file of the five types. Done opens `Quick Import Data`, with four phases:
  - Identify source data: the file is read, once for the whole import, and the phase says how many columns and rows it holds;
  - Import rows: `data.import` with `quick_link`;
  - Link data to diagram shapes: the first column from the left in which a value is a shape's text on the page, compared as Link
    Data compares; skipped when nothing matches;
  - Apply data graphics.

  The whole is one step, `Quick Link`, when a shape was linked. Cancel stops it until the rows are imported, and is greyed then. A file that cannot be read is named with the
  reason, and Custom Import opens the Data Selector on it.
* **The files.** The system's file dialog chooses them, or in the browser the page's chooser, which holds the file in memory. The
  data set keeps its name only.

### The External Data window

`window.externalData` (`Data > Show/Hide > External Data Window`) lists the rows of the drawing's data sets. Its window state and
elements are on [the window page](window.md#the-external-data-window).

* **Docks.** At the bottom (the default) it spans the drawing area under the page tabs, opening eight lines high, and its top edge
  drags. At the right it is the pane `external_data`. The header menu holds Dock at Bottom, Dock at Right and Close. Where it
  docks is a setting of the person; whether it is open and its height are not kept.
* **Tabs.** There is one tab for each data set its file does not mark as not shown, in the drawing's stored order. A click brings
  one to the front through `data.view`.
* **An import opens it.** When the drawing gets a data set it did not have, by any route, the window shows and that tab comes to
  the front. Opening a drawing, or Undo restoring a data set, does not.
* **With no data set** it shows one button, `Quick Link Data to Shapes...`, which sends `window.quickImport`.
* **The grid.** A line for each row under the visible columns' headings, each column its stored width. A value is written as a
  linked field shows it: `12 cm`, `TRUE`, `3/4/2026`, `12.50 EUR`. The grid is read only: typing, F2, Delete and the clipboard
  keys leave the drawing alone. A long value is cut with an ellipsis and whole in its tooltip.
* **The link icon.** A narrow first column marks each row linked to a shape, with the tip `Linked to 2 shapes`.
* **Selecting rows.** A click selects one row and makes it the focus row. Ctrl+click adds or takes out a row, Shift+click selects a
  run from the focus row, and Ctrl+Shift+click adds a run. Each tab has its own selection.
* **Dragging rows.** A drag carries every selected row, or the row it starts on. The cursor and a note show what letting go does.
  - Over a shape: the first row is linked to it by `window.linkRow`, `Link Row to Shape`. That command asks the replace question
    under the data set's rule. Under Never the shape keeps its row and the status bar says so.
  - Over blank page space: `data.create_shapes` with the rows, the first master selected in the Shapes window (the Rectangle with
    none), at the page point under the pointer.
  - Anywhere else nothing happens, and Escape cancels. A modal dialog, a data set that goes, or another drawing ends the drag.
* **Arrange by.** `window.externalDataArrange {column}` sorts the rows through `data.view`. The same column again turns the order.
  Numbers, dates and amounts compare as numbers, false before true, and texts ignoring case. Blank cells come last both ways. A
  left click on a heading sends it.
* **Show Linked Row.** `window.showLinkedRow` shows the window, brings the row's tab to the front, selects the row and scrolls to
  it. For a shape linked to rows of several data sets, the menu lists them.
* **Column Settings.** `window.columnSettings` lists every column with its box, Move Up and Move Down, Rename, Reset Name, `Data
  Type...`, Width in pixels, OK, Cancel and Help. OK sends one `data.columns` per changed column as one step. An empty or taken
  name, or a width that is no whole number from 16 to 2,000, is refused.
* **Types and Units.** `Data Type...` opens it: Type (the column's own first, then the others alphabetically), Measurement units (21
  entries, three greyed), Duration units (5), Currency (190 codes), Calendar, Language and Hyperlink. String has Language and
  Hyperlink; Number has units; Currency has Currency; Date has Calendar and Language; Duration has its units; Boolean none.
* **The row menu.** A right click on a row, on blank grid space or on a heading opens it. Its entries are Select All, Data Graphic
  Fields, Link to Selected Shapes, Unlink, Linked Shapes, `Link Data...`, `Refresh Data...`, `Configure Refresh...`, `Column
  Settings...`, Arrange by, Data Source and Help.
  - Link to Selected Shapes needs a focus row and a selected shape. Unlink needs a linked selected row and sends `data.unlink`,
    one step `Unlink`. Linked Shapes needs a linked focus row.
  - `Link Data...` needs a shape on the page on view.
  - Linked Shapes lists the row's shapes as `Sheet.1 (Page-1)`, at most 64, then `More...`, which selects them all on the page.
  - Data Source holds `Add...` (Custom Import), Rename, Remove (`data.set {remove: true}`, with no question) and `Properties...`.
  - Its elements are `externaldata.rowmenu.<entry>`, `externaldata.rowmenu.linked.<n>`, `externaldata.rowmenu.arrange.<n>` and
    `externaldata.rowmenu.source.<entry>`.
* **Rename.** `window.renameDataSet` opens an editor in the tab itself. Enter sends `data.set {rename}`, and Escape puts the old
  name back. An empty or taken name is refused over the tab.
* **Source Properties.** `window.sourceProperties` shows Type, Location, Refreshed (local time, or `Never`), Total Rows, Linked
  Rows, Source display name, and the three link choices. OK sends `data.set {rename}` and `data.set {replace_links}` for what
  changed, both as one step, `Data Properties`.
* **A heading's right edge** drags the column's width, 16 to 2,000 pixels, and letting go sends `data.columns`.

### Linking rows to shapes

* **`data.link`.** It links the row to each of 1 to 5,000 shapes and writes its fields. A shape linked to that row is left, and a
  call that links nothing is no step. A shape linked to another row of the set follows the rule: `always` replaces, unless
  `replace` is false; `prompt` refuses unless `replace` is true; `never` refuses. Guides are refused, and group members link by
  their own ids.
* **`data.unlink`.** It takes the links of `shapes`, in one set or all, or of every shape of `rows`. The shapes keep their fields
  with `DataLinked` 0.
* **`data.autolink`.** `rules` are 1 to 8 of `{column, to, label?}`, and every rule must match. `to` is `text` (the shown text),
  `name` or `field` (the visible field labelled `label`).
  - A value as it is shown must equal the shape's, ignoring case and trailing blanks; leading blanks count. An empty value matches
    nothing.
  - A shape that matches two rows takes the lowest row id.
  - Without `shapes`, every top-level shape of the page but guides and data graphics is tried; locked ones are counted in
    `locked`.
  - `replace` defaults to false under `never`, else true. A shape that keeps its link is in `kept`. The rules are kept with the
    data set.
* **`data.create_shapes`.** It makes one shape per row of the master (the basic Rectangle by default), linked to its row. A master
  that places no shape of its own is refused.
  - The first is centred at `at`, or the middle of the page. Each next one is 3% of the page's longer side on paper to the right
    of and below the one before: 8.91 mm on A4, 0.33 in on Letter.
  - A page whose size says nothing usable steps 0.25 in.
  - The places are those on the page as it was before the command. A page with Auto Size on grows once, after the last shape,
    so each shape stays one step from the one before.
  - A row whose shape would be placed further than 1,000,000 from the page's origin refuses the command.
  - The shapes have no text, and get the data graphic below. Undo takes the shapes and links.
* **The fields linking writes.** For each visible column a linked shape takes the value in its row named by the field name, else
  in a row labelled exactly as the heading (only `Value` and `DataLinked` are written), else in an added row. An added row holds
  `Value`, `Label`, `Type`, `DataLinked` 1 and the drawing's `LangID`. A value that does not read as the column's type is kept as
  text. A guarded value is left, and a `SETATREF` formula writes the cell it names, on this shape or another; one that names no
  cell keeps its formula and takes nothing. Refresh Data and a value typed in Shape Data do the same.
* **A guarded value.** A field, or the cell its `SETATREF` names, whose formula holds `GUARD` keeps what it holds, as does a
  heading or a type so held. The rest of the call is written, and `notes` says how many were left (`data.link`,
  `data.autolink`, `data.create_shapes`, `data.import` with `quick_link`, `data.refresh` and `data.columns`).
* **Two data sets on one shape.** A shape takes one row of each. A field name another data set holds gets `_2`, `_3`. The
  column takes that name everywhere: the rows of the shapes linked before are renamed too, and every formula that names them
  follows. The number is free on all the shapes of the set.
* **A typed value.** Entering a value in a field with `DataLinked` 1 sets it to 0 in the same step, so a refresh keeps it.
* **What a link follows.** A deleted or cut shape, or a deleted page's shapes, lose their links in the same step. A pasted or
  duplicated copy is linked to the same rows, unless the set's option 16 says not; a paste into another drawing carries none.
  Change Shape keeps the link, and an ungrouped group's members keep theirs.
* **A data graphic after linking.** While the document's `DataGraphicAfterLink` is not 0, each shape linked anew with no data
  graphic gets one in the same step:
  - the graphic another shape linked to the same row shows, the first in page order;
  - else the design last used on the page, when the shape has its field;
  - else the data graphic of its data set, as below.

  A shape whose value the design cannot show gets none, with a note.
* **A data graphic for a data set.** The shapes of a data set share one data graphic, `Data - <data set>`, of two items. The
  first is the icon set Flags on the last visible text column, at Right and Top, with `equals` for the column's first five
  values: red, orange, yellow, green and blue. The second is a Progress bar of the last number or currency column, from 0 to its
  greatest value rounded up. A data set with neither column gives none. One a person changed is left, and the next drop makes
  `Data - <data set> 2`.
* **Column settings.** A display name relabels every linked field. Hiding a column takes away the fields linking made, and
  showing it adds them again. A type writes `Type` and, where `DataLinked` is 1, the value read as the type.
* **Locked layers.** A shape on a locked layer is neither linked nor unlinked.
* **A read-only data set** takes no link: `data.link`, `data.autolink` and `data.create_shapes` refuse it by name, and `data.unlink`
  works.

### Refreshing data

A refresh reads a data set's file again and brings the linked shapes up to date. Nothing in the engine runs by itself.

* **`data.refresh`.** `sets` are ids in order, by default every set Refresh Data lists, in tab order. Each result's `status` is
  `completed` (with `rows`, `added`, `removed`, `shapes`, `conflicts`, and `linked`, `needs_rules` or `notes`), `needs_trust`
  (with `path`), `needs_file`, `failed` or `skipped` (with `reason`).
* **Which file is read.** A file the person picked in this session is read. Any other is read only when the call says the person
  said yes (`trust`), which holds for the session; else the set answers `needs_trust`. A set with no absolute path answers
  `needs_file`: send the file with `bytes`.
  - The person's yes, or pick, is kept as it is given, also when the file cannot be read. It stays when the window opens another
    drawing.
  - **A program's yes, or pick, is kept only for a file that its folders let it read, and that was read.** It goes on holding only
    inside [those folders](../control-protocol.md#keeping-files-to-folders), whoever refreshes later. Once the path leads outside
    them, `trusted` is false, the person is asked, and the clock does not read the file.
* **Rows are matched by the key.** With key columns, a row whose key equals an old row's keeps its id. An added row gets the next
  id, and an old row with no match is deleted. With row order, the n-th row of the file is row n.
  - Columns match the file's headings by identity. A column gone from the file reads blank, with a note; an added one is not
    taken.
  - The rows Custom Import left out stay out. When a key column is gone, the set's refresh fails and nothing changes.
* **Which fields change.** A linked field of a visible column takes the value when its `DataLinked` is 1, and every one when the
  set overwrites. A `GUARD` field is never written. A refresh adds no field, and writes linked shapes on locked layers too.
* **Conflicts.** A shape whose row is gone loses its link and is listed `deleted_row`. A shape whose row shares its key with
  another keeps its link and is listed `repeated_row`.
  - `delete` deletes the shape, and `keep` leaves its values with `DataLinked` 0. Without `shape` they act on every such shape,
    or on `shapes`.
  - `row` links the shape to a row from `rows`, and `ignore_all` unlinks every shape of a repeated key.
  - Linking or unlinking by hand ends a conflict. Undoing a refresh takes its conflicts away, and a save keeps them.
  - `data.conflicts` lists at most 4,096 conflicts and 256 rows each.
* **`data.configure_refresh`.** `interval` is 0 (never) or 1 to 1,440 minutes. `source` records another file, with the key
  columns in it, and trusts it; links stay where the key matches. A change of `key` needs the file.
* **Automatic refresh.** `data.refresh_status` lists the sets due: an interval set, a readable file, and the minutes passed. The
  window's timer sends `data.refresh` with them. A due set whose file is not trusted waits.
* **Autolink After Refresh.** With `autolink: true`, the rows a refresh added are matched by the set's last Link Data pairs
  against the page's shapes that have no row of the set. A set with no pairs answers `needs_rules`.

### Link Data and refresh in the window

* **`window.linkData`.** It opens the Automatic Link wizard, `Automatic Link - <data set>`, greyed until the drawing has a data
  set. Finish sends one `data.autolink` and says in the status bar how many shapes were linked, kept and passed over.
* **`window.linkRow`.** It links the row as `data.link` does. Where the rule is prompt and a shape holds another row, it asks
  first and answers `{asked: true}`.
* **`window.unlinkFromRow`.** `Data > Unlink from Row` of a shape's menu sends one `data.unlink` of the shapes selected, in every
  data set.
* The wizard has two pages. The first asks which shapes: All shapes on this page, or Selected shapes. The second is
  `Automatically link row to shape if:` with the pairs, `and`, Delete and Replace existing links. Enter is Next, then Finish.
* A pair is a Data Column and a Shape Field: Shape text, Shape name or a visible Shape Data field by label, at most
  256. `and` adds a pair, up to eight. The wizard starts with the set's last pairs, else its first column against the text.
* Replace existing links starts ticked unless the set's rule is never.
* The question reads `This shape is already linked to a row of <set>.` and `Replace the link?`, with Yes and No.
  For several shapes it says how many.
* **`window.refreshAll`.** One `data.refresh` for every listed data set, greyed until the drawing has one.
* **`window.autolinkAfterRefresh`.** The check item Autolink After Refresh, no undo step. While ticked, every refresh the window
  makes passes `autolink: true`.
* **`window.selectMatchingRow`.** It opens Select Matching Row for a shape whose key repeats. OK sends one `data.resolve` with
  `action: row`.
* Before `data.refresh`, the window asks for each untrusted file: `Refresh reads <path>. Read it?`, with Read and
  Cancel. A path past 600 characters is cut in the middle. Read sends `trust` for that set. A file the person picked asks
  nothing, and the clock never asks.
* Refresh Data lists the data sets with their last refresh, in UTC, and their progress: Reading, Completed, `Unable to
  connect`, Canceled, Skipped or Needs the file. Refresh and `Configure...` need a selected row. `Show this dialog box on file
  open` sends `data.view {refresh_on_open}`.
  - The files are read while the window goes on. Meanwhile Refresh and Refresh All are greyed, and Stop lets go of the files: the
    list says Canceled and nothing changes. Close leaves the refresh to go on.
  - The rows come in one `data.refresh` when every file has been read, and wait while a text is edited or another dialog is open. A
    data set that was removed meanwhile, or whose file, key or rows changed, is `skipped` with the reason. A drawing that took the
    place of this one takes no rows, and the window says so.
  - `window.refreshAll`, sent by a program, reads the files before it answers and takes the place of a refresh that is reading.
* After a refresh the person made, each `failed` data set gets a box with its reason and `Skip Refresh`. Nothing of it
  changes.
* Configure Refresh shows the data set's name, path, range and filter. `Refresh every` takes 1 to 1,440 minutes, 60
  when first ticked. Its other boxes are Match by selected column values or by row order, and Overwrite user changes. OK sends
  one `data.configure_refresh`. `Change Data Source...` warns first, then opens the Data Selector's file page. When OK needs a file
  (another source, or another key for a set with rows left out), the box says `Reading <file>...` and waits. Cancel lets go of it.
* The Refresh Conflicts pane lists each shape as `Data: Rectangle.3` under its page. Delete Shape and Keep Shape act on
  a selected gone row; the All buttons send one `data.resolve` per data set. `Automatically Link...`, `Select Matching Row...`
  and Ignore All Conflicts are for their rows. It lists at most 4,096 shapes, and says how many of how many.
* Every 15 seconds, while a data set has an interval, no box is open and no text is edited, the window sends one
  `data.refresh` for each due, trusted set: its own undo step, no question. The files are read one after another while the window
  goes on, and a refresh the person makes comes first. The clock is the person's, whatever a program does at that moment. A file
  that only a program said yes to is read only inside that program's roots.
* In the browser, Refresh opens the file chooser for each data set and sends `data.refresh {sets: [id], bytes}`. Refresh
  every and Show this dialog box on file open are greyed.
