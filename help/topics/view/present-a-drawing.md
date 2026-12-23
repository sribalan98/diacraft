---
id: present-a-drawing
title: Present a drawing full screen
summary: Show the drawing's pages one at a time, full screen, move between them with the keys, a click or a menu, and come back to the window as it was.
keywords: presentation, presentation mode, present, slide show, full screen, fullscreen, F5, show pages, next page, previous page, go to page, page dialog, background page, audience, meeting
site: no
---
Presentation Mode shows your drawing to an audience: one page at a time, filling the screen, with nothing but the page. The ribbon, the Shapes window, the page tabs, the rulers, the grid and the status bar are hidden.

Nothing in the drawing changes while you present, so presenting never marks it as changed and adds nothing to the undo list.

## Start presenting {#start}

Do one of these:

- Press [F5](key:F5).
- On the View tab, choose [Presentation Mode](ctl:ViewFullScreenView).
- Choose the Presentation Mode button at the right of the status bar, beside the zoom slider.

The mode starts on the page you are looking at, whether that is a page or a background page. Presentation Mode needs an open drawing, and it does not start from the File view or while a dialog is open. If you are typing a shape's text, F5 keeps what you typed and then starts the mode.

The page is fitted whole to the screen and centred on a dark surround. It is drawn as it prints: the shapes of its background page are shown beneath its own shapes.

Started on a page, the mode moves through the drawing's pages and never shows a background page alone. Started on a background page, it moves through the drawing's background pages instead.

## Move between pages {#move}

| To go to | Press or do |
|---|---|
| The next page | Page Down, Right arrow, Down arrow, or click a part of the page that has no link |
| The previous page | Page Up, Left arrow or Up arrow |

At the last page, going on does nothing; at the first page, going back does nothing. Space, Backspace, Enter, Home, End and the mouse wheel leave the page as it is. The pages come in the order of their tabs.

Right-click the page, or press Shift+F10 or the Menu key, to open a menu with Previous Page, Next Page, Go To and Close. Previous Page and Next Page are quiet on the first and the last page. Go To shows any page you choose: see [Go to a page](#goto).

Zooming does not work while you present, and nothing on the page can be selected, moved or edited.

## Go to a page {#goto}

In the right-click menu, Go To lists the pages and then the background pages, each numbered from 1, with a tick beside the one shown. Choose one to show it. Foreground and Background at the top are only labels.

**Page...** opens the Page dialog: every page in one column, marked as a page or a background page, with a dot beside the page shown. The first page is selected, every time the dialog opens.

1. Click a page, or use [Up](key:Up), [Down](key:Down), [Home](key:Home) and [End](key:End) to select one. [End](key:End) selects the last page in the list. [Tab](key:Tab) goes through the dialog and takes the list as one stop.
2. Choose OK or press [Enter](key:Enter) to show it. A double-click on a page shows it at once. With the keyboard on one of the buttons, [Enter](key:Enter) presses that button: on Cancel it closes the dialog.

OK is quiet while the page selected is the one shown. Cancel and Esc close the dialog, and you keep presenting; press Esc again to stop. Its Help button opens this topic, and the dialog stays open.

After you show a background page, the mode moves through the background pages. The page shown last is the page on view when you stop.

## Follow a link {#links}

Click a shape that has a link to follow it: you do not need to hold Ctrl as you do in the drawing window. The pointer turns into a hand over such a shape.

A link to a page of this drawing shows that page and you keep presenting. A web or mail address opens in your web browser, and you keep presenting. Any other link ends Presentation Mode first and is then followed as it is in the drawing window.

To give a shape a link, select it and choose [Link](ctl:HyperlinkInsert) on the Insert tab.

## Stop presenting {#stop}

Press Esc or F5, or choose Close in the right-click menu. The window comes back exactly as it was: maximised, or at its size and place, or full screen if it was full screen before. The ribbon, the panes, the rulers and each page's zoom are as you left them. The page you were showing becomes the page on view.

Closing the window while you present ends Presentation Mode first, then asks about unsaved changes as usual.

## In the browser {#browser}

In DiaCraft in a browser, Presentation Mode works the same way and asks the browser for full screen as it starts. F5 starts Presentation Mode there too, and does not reload the page. When the browser leaves full screen by itself, for example when you hold Esc, Presentation Mode ends with it.

Presentation Mode is not the View tab's Full Screen box. That box only puts the whole window in full screen, and Presentation Mode never turns it on or off.
