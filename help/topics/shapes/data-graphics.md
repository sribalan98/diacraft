---
id: data-graphics
title: Show a shape's data as a graphic
summary: Give a Shape Data field a style (text callout, data bar, icon set, colour), or put a data graphic of your own or a DiaCraft design on shapes.
keywords: data graphic, data bar, gauge, thermometer, progress ring, dial, tag, shape data, indicator, status, chart, data graphic fields, position, configure, gallery, icon set, text callout, traffic light, color by value, rename, duplicate, delete, data set, column
site: no
---
A data graphic is a small drawing beside a shape that shows its data. You choose one from the Data Graphics gallery:

- a style for one field;
- a [data graphic of your own](#definitions) that has several items;
- one of DiaCraft's eleven designs, which go under the shape.

Each is made of ordinary shapes that you can recolour or reshape.

## Give a field a style {#gallery}

1. Open [Data Graphic Fields](ctl:DataOptionsPane) on the Data tab and press the name of a field to choose it.
2. Select the shapes that should show it, or select none to use every shape of the page that has the field.
3. Choose Data, then [Data Graphics](ctl:DataGraphicCalloutsGallery).
4. Under **Callout**, **Icon Set**, **Data Bar** or **Color by Value**, choose a style. The brackets in each heading say how many styles it holds. Hold the pointer over a style to read its name.

Each shape gets an item for the field in that style, in one undo step, "Apply Callout for Recordset field".

- If a shape already shows the field in an item of that kind, the item takes the new style and keeps its place.
- An item of another kind stays, so a field can show as a bar, an icon set and a text at the same time.
- Choosing the style a shape already has changes nothing. The style of the first shape selected is marked.

**This Document** comes first. It holds **No Data Graphic**, which takes the graphic off the shapes selected. Then come the styles the drawing's data graphics already use. **More styles** holds the styles DiaCraft draws that the other headings do not, such as Sail Tag and the traffic signals.

- A data bar needs a number field or a currency field, so its styles are greyed for a text field.
- An icon set starts with no rule that is true. No icon shows until you set its rules with [Configure](ctl:DataGraphicsConfigure).
- **Color by Value** has two tiles: one colour for each value, or one colour for each range of values. The first starts with a row for each value the shapes hold. The second starts with four ranges, 75 to 100 down to 0 to 25.

With no field chosen, the gallery has no styles to give. It still holds No Data Graphic, your own data graphics and DiaCraft's designs.

## DiaCraft designs and data graphics of your own {#designs}

1. Select one shape, or several.
2. Choose Data, then [Data Graphics](ctl:DataGraphicCalloutsGallery).
3. Under **Available Data Graphics** choose a data graphic of your own, or under **DiaCraft designs** choose a design.

A data graphic of your own goes on the shapes selected. With none selected, it goes on every shape of the page that has one of its fields.

A design needs a shape selected, and appears under it. A shape has one design: a new one takes the place of the old one. The shape and its data stay as they were. One undo step takes it back.

## Styles that follow data {#linked}

Five styles of the gallery are DiaCraft's own and read a field of the shape: four under **Data Bar** and Sail Tag under **Text**. They follow the value in the [Shape Data Window](ctl:ShapeDataWindowShowHide).

| Style | Shows |
|---|---|
| Estuary Gauge | a bar filled to the value, with a fixed notch at 80% of the bar |
| Ink Reservoir | a thermometer filled to the value |
| Tidal Orbit | a ring filled clockwise to the value |
| Harbor Dial | a needle that turns from the left to the right |
| Sail Tag | the text of the field on a tag |

The first four need a number field or a currency field. They are empty at the minimum and full at the maximum. The minimum is 0 and the maximum 100, or 0% and 100% for a percentage. A number field with no value counts as 0.

To change the ends, use [Data Graphics](cmd:data_graphic.apply) from a program with a minimum and a maximum. You can also edit `User.DataMin` and `User.DataMax` of the graphic in the ShapeSheet.

## Designs that show sample values {#samples}

The eleven designs under **DiaCraft designs** show fixed sample values and read no field. They are Reef Beads, Lantern States, Salt Horizon, Shingle Stack, Quill Tally, Sedge Flags, Pearl Steps, Kelp Spark, Cove Signal, Mica Meter and Current Split. Edit their shapes to change what they show.

## Move, copy and delete

A graphic moves, resizes, copies and deletes with its shape. A graphic that you move on its own stays where you put it.

A DiaCraft drawing, a VSDX file and an OpenDocument drawing keep all of this: linked styles still follow their field, and graphics their shape.

Another program that saves an OpenDocument drawing from DiaCraft drops DiaCraft's own data. The data graphics' definitions are gone, and the shapes stay as they were drawn.

## Take a graphic off {#remove}

Select the shape, open Data Graphics and choose **No Data Graphic**, the first tile of **This Document**. The shape and its data stay.

## The menu of a data graphic's tile {#tile-menu}

Press the right mouse button on a tile under **Available Data Graphics** to open its menu under the tiles.

- **Edit...** opens **Edit Data Graphic** on this data graphic. The dialog changes its items, its default position and its display options.
- **Rename...** opens the **Rename Data Graphic** dialog, with the name selected in its **Name** box. Type a new name and press **OK** or Enter, or press **Cancel** or Escape to leave it. **Help** opens this topic.
- The dialog refuses an empty name, or a name another master of the drawing has, in words under the box, and stays open. A rename is one undo step, and the shapes keep the data graphic.
- **Duplicate** makes a copy with no shape. Its name is the name, a dot and a number, such as Data Graphic.15.
- **Delete** asks first when shapes have the data graphic: press **Yes** to delete it, or **No** or Escape to keep everything. Yes takes the data graphic off every shape on every page and out of the drawing, in one undo step.
- After Delete, Undo brings the data graphic back. The shapes and their data stay. A shape on a locked layer stops the delete. A data graphic that no shape has is deleted at once, with no question.
- **Select Shapes that use this Graphic** selects the shapes of the page that have it.

There is no entry for the Quick Access Toolbar: the toolbar has a fixed list of buttons.

## Choose which fields show {#fields}

[Data Graphic Fields](ctl:DataOptionsPane) on the Data tab opens a pane that lists the fields you can show on your shapes.

- Each [data set](topic:data-sets) of the drawing has a heading with its name, and its columns under it. The data sets are in the order of the tabs of the [External Data window](topic:external-data-window). A column you hid is not listed.
- Under **Shape Data** are the other fields that the shapes on the page have.

To show a field:

- A tick shows a field on the shapes selected. With no shape selected, it shows the field on every shape that has it. A dash means that only some of them show it. Press the box again to hide it.
- Press a field's name to choose it. [Position](ctl:DataGraphicPosition) and [Configure](ctl:DataGraphicsConfigure) work on the chosen field and on the shapes selected.
- A column shows something on a shape once a row of its data set is linked to the shape. [Quick Import](ctl:QuickDataLinkDataToShapes) links rows to the shapes whose text is a value of the data.
- If no shape has the column and no shape is selected, a tick tells you so and changes nothing.
- A name in other capitals is the same field.
- Guides and pictures cannot show a field. A tick leaves them as they are.

Showing a field gives the shapes a data graphic with an item for it. A number field gets a progress bar, and any other field a text callout. You can change it to another style in the [gallery](#gallery).

Shapes that show the same things share one data graphic. Hiding a field takes its item away, and the shape and its data stay.

## Move a field's item {#position}

Choose a field, select the shapes, then [Position](ctl:DataGraphicPosition). Position is greyed while no shape is selected, and until you choose a field.

- The menu starts with six places that set both sides at once: **Above shape, left**, **Below shape, left**, **Top, far right**, **Bottom, far right**, **Top, left** and **Top, right**.
- **Horizontal** below them places the field's item from Far Left to Far Right, and **Vertical** from Above Shape to Below Shape.

Each choice gives the item a place of its own. Only the items of that field move, on the shapes selected. A choice is one step: Undo takes it back.

## Change a field's item {#configure}

Choose a field, select a shape, then [Configure](ctl:DataGraphicsConfigure). It opens **Edit Item** on the field's item of the first shape selected that shows the field. Shapes that share the data graphic all take the change.

Configure is greyed while no shape is selected, and until a shape selected shows the field. See [Edit an item of a data graphic](topic:edit-data-graphic-item).

## Data graphics of your own {#definitions}

A drawing can keep data graphics of your own, each with a name. A data graphic is a list of up to 32 items. Each item shows one field in one of these ways:

- as text;
- as a data bar;
- as an icon picked by five rules;
- as a fill colour picked by the value. These items stand after the others in the list.

You make and change them in a dialog: see [Edit or make a data graphic of your own](topic:edit-data-graphic). To change one item in a dialog, see [Edit an item of a data graphic](topic:edit-data-graphic-item).

A program uses [New Data Graphic](cmd:data_graphic.define), [Edit Data Graphic](cmd:data_graphic.edit), [Edit Item](cmd:data_graphic.item), [Delete Item](cmd:data_graphic.item_delete) and [Move Item](cmd:data_graphic.item_move). [List Data Graphics](cmd:data_graphic.list) answers what the drawing holds.

[Apply after Linking Data to Shapes](cmd:data_graphic.after_link) is a check mark of the Advanced Data Graphics menu. While it is on, a shape you link to a row of data gets a data graphic when it has none.

A DiaCraft drawing, a VSDX file and an OpenDocument drawing keep your data graphics. Whether another application reads them from a VSDX file as data graphics is not checked.

## Put your own data graphic on shapes {#apply}

A program applies a named one with [Data Graphics](cmd:data_graphic.apply). The shapes it names get it. With none named, every shape of the page that has one of its fields gets it.

- The shape becomes a group that holds one drawing for each item. It keeps its place, its text and its connectors.
- Items stand at the positions the data graphic gives them: far right and middle unless you choose another. Several at one position stack, one under another.
- An item outside the shape, far left, far right, above or below, keeps a gap of 0.0625 inch from it. The page holds the gap in the row `msvDGCalloutGap` of its page sheet.
- A **Text callout** whose Callout Width is 0 is as wide as its shape when both its places are inside the shape. Inside means Left, Center or Right across, and Bottom, Middle or Top up.
- Anywhere else, such a callout is also at least 1.25 inches wide, or 30 mm on a metric drawing. It follows the shape when you size it.
- A fill colour item colours the shape, and its text if you gave a text colour. The colour follows the value.
- Changing the data graphic changes every shape that uses it. [Edit Data Graphic](cmd:data_graphic.edit) can instead give the change to some shapes only: they get a copy of their own.
- [No Data Graphic](cmd:data_graphic.remove) takes it off and gives the shape its colours back. The shape stays a group.

[Ungroup](ctl:ObjectsUngroup) depends on what the group held:

- On a shape that held nothing else before its data graphic, Ungroup takes nothing apart. The shape and its graphic stay as they are, and Undo lists one step, "Ungroup".
- On a group that held shapes of its own, Ungroup takes the group apart in one step, "Ungroup". Its shapes and the drawings of its data graphic each become a shape of their own, where they were.
- The drawings keep showing what they showed, but they follow no data. The group's Shape Data and its data graphic go with the group. Undo gives all of it back.

## Text callouts, progress bars and icons {#items}

These three kinds of item follow the value of their field. A change in the [Shape Data Window](ctl:ShapeDataWindowShowHide) changes them in one undo step.

- A **text callout** writes the value, with the name of the field left of it. The name can go right of the value, above or below it, or be left out, and you can give it words of your own. The callout can have a line under it, a box round it, and a white fill.
- A **progress bar** is empty at the smallest value and full at the largest: 0 and 100 unless you say otherwise. A value outside them leaves the bar empty or full. The largest must be above the smallest.
- The name of the field stands over the bar and the value on it. Each can go to another side, onto the bar, or be left out.
- An **icon set** shows one of its two to five small icons, picked by its rules, such as "equals 0" or "between 1 and 99". The first rule that is true picks its icon. When none is true, no icon shows.
- A rule compares with a number, a word, a date, another field of the shape or a formula. A rule about size, such as "greater than", is never true of a word.

A text callout or a progress bar can stand a little to one side of its place. Set **Callout Offset** to Left or Right, and it moves that way by 1/8 inch, or by 3 mm on a metric drawing.

## Text styles {#text-styles}

A text item has 24 styles, and DiaCraft's own Sail Tag. Each writes the value its own way:

| Style | Shows |
|---|---|
| Text callout | the name of the field beside the value, over a line |
| Text callout 2 | the same, with a bar at its left |
| Text callout 3 | the same, in a tinted box |
| Value label | the value in a tinted pill |
| Bubble callout, Oval callout | the name and the value in a speech bubble or an oval |
| Circle callout, Triangle callout | the value alone, in a circle or a triangle. **Value Length** makes the shape up to ten times as wide |
| Heading 1, Heading 2, Heading 3 | the value as a title: on a solid band, over a thick line, or on a tinted band |
| Mobile, Phone, Email, Location, Date, Time, Currency, Dollar and Euro callout | the value beside a small picture, such as a telephone, an envelope, a map pin or a coin |
| Icon callout 1 to 4 | the value beside a dot, a square, a diamond or a star |

For the headings, **Horizontal Offset** and **Vertical Offset** move the title by 1/8 inch, or 3 mm on a metric drawing.

The styles with a picture, and Value label, leave the name of the field out until you set **Label Position**.

Eighteen icon sets are ready, such as trend arrows, flags, status icons, traffic signals, ratings and faces.

## Hide data graphics, or leave them off the printout {#hide}

Data graphics go on a layer of their own, named **Data Graphic**. A page gets this layer with its first data graphic. Your shapes stay on their own layers.

1. Open [Layers](ctl:LayersMenu) in Home, Editing, and choose [Layer Properties](ctl:LayerPropertiesDialog).
2. In the row **Data Graphic**, clear **Visible** to hide every data graphic of the page, or clear **Print** to leave them off the printout.
3. Choose **OK**.

Tick the box again to bring them back. See [Put shapes on layers](topic:layers).

## More about data graphics

For a legend of the data graphics on a page, see [Insert Legend](topic:the-data-tab#display-data). To put the rows of imported data into shapes, see [Link shapes to rows of data](topic:link-data). A program can list the styles with [Data Graphic Styles](cmd:data_graphic.designs).
