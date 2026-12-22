---
id: theme-effects
title: Change a theme's effects, connectors and embellishment
summary: Give a themed page the effects or connectors of another scheme, set its embellishment, and choose whether new shapes take the page's theme.
keywords: theme, effects, connectors, scheme, shadow, glow, bevel, reflection, soft edges, embellishment, level, automatic, low, medium, high, new shapes, apply theme, variant, variants, design, uml
site: no
---
A theme is made of parts that a page can change one by one. This topic covers three of them: the effects, the connectors and the embellishment. It also covers whether a new shape takes the page's theme.

## Effects and connectors {#effects}

The **effects** are how a theme paints shapes: their fills, line styles and shadows. The **connectors** are how it paints connectors. A themed page can take the effects or the connectors of another scheme, and keep the rest of its own theme.

1. Open the menu of the [Variants](ctl:ThemeVariantsGallery) gallery with the arrow at its end.
2. Choose [Effects](ctl:ThemeEffectsGallery) or [Connectors](ctl:ThemeConnectorsGallery).
3. Click a tile. Point at a tile first to see it on the page.

Each tile is a small drawing in the page's own colours. The tile of the page's own scheme is marked, and a page whose scheme is not in the list marks none. Both entries are greyed while the page has no theme.

The commands [Theme Effects](cmd:theme.effects) and [Theme Connectors](cmd:theme.connectors) take a `scheme`. The schemes are those of the five built-in themes (`tidepool`, `fernwood`, `cinderglow`, `inkstone` and `plumline`), and twelve more that are not themes:

`moonhalo`, `barkprint`, `mistpane`, `thistledown`, `fenlight`, `brookpebble`, `riverglass`, `fogmeadow`, `switchback`, `honeydusk`, `pewtermark` and `dewbead`.

DiaCraft draws the glow of Fenlight, the reflection of Riverglass and the soft edges of Fogmeadow on the page, in PNG, SVG and PDF files and in print. An EMF picture leaves them out. The bevels of Brookpebble, Pewtermark and Dewbead are drawn with the light and the material the theme gives them.

The page keeps its theme, its colours, its fonts and its variant. These stay as they were:

- a fill, a line or a shadow that you set on a shape;
- a shape that does not follow the theme, and a shape on a locked layer;
- a number that a theme effects lock or a theme connectors lock keeps.

A saved DiaCraft or VSDX drawing keeps the choice, as a copy of the page's theme with the chosen effects or connectors. Choose the theme again in the [Themes](ctl:ThemesGallery) gallery to go back to its own.

## Embellishment {#embellishment}

A themed page has an **embellishment level**: how much detail the theme asks of a shape. The levels are **Automatic**, **Low**, **Medium** and **High**. Automatic takes the level of the page's style variant, and every page starts there.

1. Open the menu of the [Variants](ctl:ThemeVariantsGallery) gallery with the arrow at its end.
2. Choose [Embellishment](ctl:EmbellishmentGallery).
3. Click a level. The page's level is marked.

The entry is greyed while the page has no theme. The command [Embellishment](cmd:theme.embellishment) takes a `level`: `automatic`, `low`, `medium` or `high`.

Only a shape whose own formulas read the level looks different. Among DiaCraft's stencils, these are the classifier shapes of UML Class, such as Class, Interface and Enumeration:

- **Low** paints the body and the template parameter box white, dashes the box's outline and draws a heavier separator.
- **High** darkens the header band and draws a thinner separator.

A shape that holds a level of its own keeps it. A saved DiaCraft or VSDX drawing keeps the page's level. This is not the **Embellishments** stencil of ornaments in the [Shapes window](topic:shapes-window#embellishments).

## The commands {#commands}

- The `scope` of the effects, connectors and embellishment commands is the page, or `all` for every page that has a theme.
- The page must have a theme: apply one from the [Themes](ctl:ThemesGallery) gallery first.
- Each change is one step, and [Undo](cmd:edit.undo) takes it back. A page that already has the choice is not changed.

## New shapes and the theme {#new-shapes}

On a themed page, a new shape takes the theme. **Apply Theme to New Shapes** turns that off: a new shape then keeps the look of its master, or of the tool that drew it.

Open the menu of the [Themes](ctl:ThemesGallery) gallery with the arrow at its end. [Apply Theme to New Shapes](ctl:ThemeApplyToNewShapes) is a check box under the themes. Click it to turn the setting off or on. The command [Apply Theme to New Shapes](cmd:theme.apply_to_new_shapes) takes `on`, `true` or `false`, and without `on` only says what the setting is.

The setting is yours and not the drawing's. It is on at first, DiaCraft keeps it for the next start, and it is not an undo step.

It covers a shape that you drop or draw, a text box, a connector, an AutoConnect shape, a callout, a container and a swimlane. It also covers a picture, text or link that you paste from another program. Shapes already on the page do not change.

- With the setting off, an AutoConnect copy keeps the look of the shape it copies.
- A shape that you copy and paste inside DiaCraft, or duplicate, keeps what the first shape had.
- Some commands that build shapes for you, such as an organization chart import, can still give their shapes the theme.

Apply a theme to the page, and every shape that you made with the setting off takes it. A variant or a colour set also themes such a shape when it came from a master. A shape that you drew keeps its look until you apply a theme.
