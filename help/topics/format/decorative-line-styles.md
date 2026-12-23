---
id: decorative-line-styles
title: Decorative line ends and dashes
summary: DiaCraft's 30 line ends and 20 dash styles for connectors and lines, and how they save.
keywords: arrow, arrowhead, line end, marker, dash, dashed line, dotted, connector style, decorative, teal
site: no
---
DiaCraft has 30 line ends and 20 dash styles of its own for connectors and other lines. They sit beside the numbered line ends and patterns, which stay as they were.

## Put a decorative end on a line {#ends}

1. Select the connector or line.
2. On the Home tab, open [Line](ctl:LineColorGallery) and choose **Arrows**.
3. Choose [Decorative Begin](ctl:DecorativeBeginMenu) for the start of the line, or [Decorative End](ctl:DecorativeEndMenu) for its finish.
4. Choose a design from the list. Each row shows its picture and name.

A design always points out of the line: the one at the start is turned half a turn. The size follows the line's weight, and the line's size setting for that end scales it as it does for a numbered end.

A design's black parts follow your line colour. Its teal and rust parts keep their colour. Line transparency fades the whole design.

## Choose a dash style {#dashes}

1. Select the line.
2. Open [Line](ctl:LineColorGallery) and choose [Decorative Dashes](ctl:DecorativeDashMenu).
3. Choose a style.

The marks and gaps are measured in line weights, so a heavy line dashes longer. A style runs on around corners without starting over. It sets the line's cap too; you can change the cap afterwards and each mark keeps its seen length.

To go back, choose one of the built-in [Dashes](ctl:LinePatternGallery) or No Line. A new line colour keeps the style.

## Save and reopen {#save}

A drawing keeps its designs in DiaCraft's own format and in VSDX and OpenDocument drawing files, and shows them again when DiaCraft opens it.

- Another program draws a dash style as a close built-in pattern.
- A design on a line end is a small hidden shape in the file. A program that follows the format's rules for custom ends draws it in the line's colour. The OpenDocument file includes a plain filled triangle as the fallback marker.

## From a script {#script}

The command [shape.line_styles](cmd:shape.line_styles) lists every design with its id. `shape.format` takes `begin_marker`, `end_marker` and `dash_style` with an id from that list.
