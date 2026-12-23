---
id: raised-bed-gardens
title: Raised bed gardens
summary: Plan a raised bed garden: set the bed size, drop crops, set spacing and dates, repeat plants, and keep a planting key that follows them.
keywords: raised bed, garden, vegetable, flower, fruit, kitchen garden, field and fibre crops, crop, plant, spacing, sowing, germination, variety, planting key, repeat plants, openfarm
site: no
---
A raised bed garden is a scaled plan of beds and the crops in them. Each crop keeps its own spacing, sowing date and germination days, and a planting key lists the varieties and their expected dates.

## Start

1. Open the File view, choose **New**, choose **Raised Bed Garden**, then choose **Create**.
2. Or, in the Shapes window, choose **More Shapes**, then **Maps and Floor Plans**, then **Garden Planning**, and drag a shape to the page.

The template opens **Garden Planning**, **Vegetables** and **Flowers**. Its page is scaled at 1 inch to 1 foot in US units, or 1 to 10 in metric units.

## The bed

1. Drag **Raised Bed** from **Garden Planning** to the page.
2. Type the length and the width in the card. Type a unit with each number, such as `8 ft` or `2.4 m`; a number with no unit takes the unit the card shows.
3. Choose **OK**. Closing the card keeps the starting size: 6 ft by 3 ft, or 1.8 m by 0.9 m.

Shape Data changes the bed later; a handle does not resize it. A length of zero or less keeps the starting size. The bed shows its length and width below it.

- A bed is an ordinary shape in the order you drop it. Drop a bed before its plants, or send it to the back.
- No connector joins a bed. It shows no AutoConnect arrows, and a drag from another shape's arrow does not join it.
- A Raised Bed that you let go on such an arrow is dropped there and joined to nothing.

## Plants

1. Choose a crop stencil in the Shapes window. The template has **Vegetables** and **Flowers** open. Open the others, such as **Kitchen Garden**, **Fruit** and **Field and Fibre Crops**, from **More Shapes**, **Maps and Floor Plans**.
2. Drag a crop to the page.
3. In the card, type the variety, the spacing, the sowing date and the germination days from your seed packet. The spacing shows in centimetres in a metric drawing and in inches in a US drawing. A number with no unit takes the unit shown, or type a unit, such as `6 in` or `15 cm`.

The crops have no spacing of their own. A new plant is the whole illustration, with no ring and no dates, until you type a spacing.

A plant with a spacing is as wide and as tall as the spacing at the page's scale, with a dashed ring in its variety's colour. A handle does not resize it: type a spacing in Shape Data instead.

## Varieties

Plants of one page with the same **Variety** name are one variety, letter case and spaces round the name aside. They share the spacing, the sowing date, the germination days and one colour.

- Change the value on one plant, and the other plants of the variety take it.
- A new or renamed plant takes the values of the variety it joins.
- A plant with no name is on its own. Give each variety a different name to keep them apart.
- Only the first 64 varieties of a page share these values.

## Repeat Plants

1. Right-click a plant and choose **Repeat Plants...**.
2. Type the number of rows and columns. The card starts with 1 row of 5. Each may be at most 50, and the block may hold at most 400 plants.
3. Choose **OK**. The plant is the first of the block; the others stand one spacing apart to its right and below it. One Undo takes back the whole block.

Repeat Plants needs a spacing. Set **Spacing** in the plant's Shape Data first.

## The block

A change of the variety's spacing moves the plants of a repeated block to the new spacing.

- A plant you move by hand, rename or copy on its own leaves its block. Later spacing changes leave it where it is.
- Moving the whole block keeps it. A deleted plant leaves a gap. A copy of a block is a block of its own.

If the block would no longer fit the Raised Bed that holds it at the new spacing, nothing moves. A notice in the status bar says that the block does not fit the bed. The spacing and the plant sizes still change.

## The dates

The expected window runs from the sowing date plus the first germination day to the sowing date plus the last. It stands under each plant and in the planting key, in the form "May 8–11". Under a plant, a window that spans two months takes two lines.

Type a sowing date as `2027-05-01` or `5/1/2027`. The second form always reads the month first, and a month that does not exist, such as in `13/5/2027`, is refused.

A plant narrower than 36 pt on paper, which is less than 6 inches at 1 inch to 1 foot, has no words under it. The key still shows its dates. A wider spacing or a larger scale brings the words back.

## The planting key

Drag **Planting Key** from **Garden Planning** to the page. The key lists each variety with a picture, its spacing, its germination range, its sowing date and its expected window.

- The key follows the plants: change a plant or its variety, and the key is built again.
- It lists at most 64 varieties, then says how many more there are.
- A variety whose plants have no art shows a ring with its first letter.
- You cannot rotate the key or type over its words.

A value that is not set says so, in words such as "spacing not set", "sowing date not set" and "germination days not set". Germination days that make no range say "check the germination days".

The months are in English. The **Language** row of the key's Shape Data can name Deutsch, Español, Français, Italiano, Nederlands or Português instead. Those write the day first, and the words under the plants of the page follow.

## Saving as .odg

An .odg file keeps the picture, the names, the Shape Data, the block rows and the link to the master. The dates under the plants and the planting key are kept as text. The guarded size of a plant or a bed is saved as a number.

After you reopen the file, the size follows its data again with your next change of a spacing, or of a bed's length or width.

The save warns that the bed's text is a field, so it is written as plain characters. In a very large drawing of crop art, the later outlines are written as rectangles for other programs, and the save says how many.

If the save has no memory left to record where the parts of the plants stand, it says so. The drawing is saved whole. If you then move one part of a plant in another program, inside the plant's own box, DiaCraft may put that part back.

An .odg file holds only so much. A garden opened from an .odg file cannot be saved as .odg again above about 134 plants of Curly Endive, a crop with a detailed picture. The first save as .odg takes about 250 of them. When a save is refused, choose [Save As](cmd:file.save_as) and save the garden as a .diacraft file.

For another program, the file holds the outlines of the art and the words as they were saved. The garden rules do not run there.
