---
id: electrical-panels
title: Plan a residential electrical panel
summary: Lay out an enclosure of 8, 12 or 24 spaces with breakers and filler plates, name the circuits, read the Panel Directory and let a schematic name the spaces.
keywords: electrical panel, panel, enclosure, breaker, filler plate, double-pole breaker, circuit, space, spare, panel directory, schematic, residential, load, panel.inspect
site: no
---
An electrical panel is an enclosure with breakers and filler plates in numbered spaces. DiaCraft keeps each part in its space, updates the schematic symbols and rewrites the Panel Directory after every edit.

## Start a panel

1. Choose **File** > **New** > **Residential Electrical Panel**.
2. Or, in the Shapes window, choose **More Shapes** > **Engineering** > **Electrical Engineering** > **Residential Equipment**, and drop an enclosure on any drawing.

An enclosure has 8, 12 or 24 numbered spaces in two columns. Odd spaces are in the left column and even spaces in the right, counted from the top. A turned or flipped enclosure has no spaces.

## Breakers, fillers and spaces

Drop a breaker or a filler plate near a space. It sits in that space, centred. Near means within half the pitch of the space in each direction. A double-pole breaker takes two spaces of one column, one above the other. A part you turn is in no space.

A part put on a taken space goes to the nearest free place. Of two places equally near, the one with the lower space number wins. A double-pole breaker needs two free spaces of one column, one above the other.

- A notice in the status bar says which space was taken, what holds it, and where the part went, or that it stayed where it was.
- If no free place fits, the part stays where you put it, its line turns red, and a notice says that no other space is free. Move it onto a free space and it goes in.

A drop, a move, a paste and a duplicate follow the same rule. One Undo takes back the edit and the move that DiaCraft made with it.

Moving an enclosure carries the parts that are in its spaces. Deleting an enclosure leaves its parts where they are.

## Circuits and symbols

Type the circuit name in the breaker's **Circuit** row of **Shape Data**. The drop asks for it. A breaker shows the name as its own text.

A schematic symbol whose **Circuit** is the same name, letter case aside, shows the spaces and the name. An example is **Spaces 5 and 7 · Studio equipment**. The symbol can be on another page of the drawing.

- When two breakers have one name, the label names the spaces of both, for example **Spaces 3 and 9 · Kitchen (2 breakers)**.
- A symbol with a name that no breaker has says **no breaker with this name**.

A breaker's **Rating** and **Load** are also rows of its Shape Data. To show what a circuit feeds, drop **Load** and draw a connector from the symbol to it.

Renaming a breaker's circuit renames its symbols when no other breaker still has the old name. When another breaker keeps the name, the symbols stay with it and a notice says so.

A symbol with no **Circuit** keeps any words you type on it. When you give it a **Circuit**, the label replaces your words, a notice quotes them, and **Undo** brings them back.

Words that you type over the label of a symbol that has a **Circuit** do not stay, and the notice quotes them. When you clear **Circuit**, DiaCraft takes off the label that it wrote.

## The Panel Directory

Drop **Panel Directory** on a page. It lists every space of the enclosures on its page, or of the drawing when its page has none. With no enclosure it says **No enclosure in the drawing**. Its text is locked against typing.

A line is the space number and the circuit's name, **Spare** for a free space, **Filler** or **Unnamed breaker**. The second space of a double-pole breaker says **tied to 5**.

## Ask a program

A program can ask `panel.inspect` on the command line or through MCP. It reads the enclosures, the spaces that their parts hold, the symbols and any part that found no space.

> The drawing is a plan and a record. It is not an electrical design, and it does not check any code or rating.
