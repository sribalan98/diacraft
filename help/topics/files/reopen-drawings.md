---
id: reopen-drawings
title: Open a recent drawing
summary: Reopen a drawing from Home or the Open page, keep favourites, manage the recent list, edit a drawing's properties and recover work after a crash.
keywords: recent, open, reopen, drawings, list, home, favorites, favourites, remove, clear, delete, bin, copy, path, number, keyboard, moved, missing, privacy, properties, info, recover, autorecover, crash, recovery copy
site: no
---
DiaCraft remembers the drawings you open and save in its window, newest first, so that one click opens one again.

## Open a drawing from Home {#home}

1. Open the File view. It starts on Home.
2. Under **Open**, the **Recent** tab lists your last ten drawings, or fewer when Options says so.
3. Choose a drawing. If the drawing you have open has unsaved changes, DiaCraft asks about them first.

Each row shows the file's name, its folder and when you last opened or saved it: the time for today, Yesterday, or the date, in your computer's local time.

The **Favorites** tab lists the drawings you keep there, by name. Opening a drawing again brings its row to the top of both lists. **More drawings** shows the whole list on the Open page.

Choosing the row of the drawing you have open only closes the File view.

## The Open page {#open-page}

[Open](cmd:window.openView) opens the File view on its Open page. Its places are:

- **Recent**: the **Drawings** tab, with your favourites by name at the top and then the recent drawings, newest first.
- **This PC**: open a drawing from a folder on this computer.
- **Browse**: the Open dialog, to choose any file.

[Ctrl+F12](key:Cmd+F12) shows the Open dialog at once, without the Open page. Some desktops keep Ctrl+F12 for themselves, and DiaCraft does not get it there: press [Ctrl+O](key:Cmd+O), then choose **Browse**.

From the keyboard, [Ctrl+O](key:Cmd+O) puts the focus on the newest drawing. [Down](key:Down) and [Up](key:Up) move from row to row, [Home](key:Home) and [End](key:End) go to the first and the last, and [Enter](key:Enter) opens the drawing. [Escape](key:Escape) leaves the File view.

## The row's menu {#menu}

Right-click a row on Home or on the Open page, or press [Shift+F10](key:Shift+F10) or the Menu key on the row that has the focus.

- **Open** opens the drawing, as a click on the row does.
- **Open a copy** opens the drawing as a new drawing with no file, named "Copy of" and the file's name. The file itself is only read. Save asks where to keep it. While this window has that file open with unsaved changes, DiaCraft says so and opens nothing: save or undo the changes first.
- **Copy path to clipboard** puts the file's full path on the clipboard as text.
- **Add to Favorites** keeps the drawing under Favorites. On a favourite the row reads **Remove from Favorites**.
- **Remove from list** takes the drawing off Recent and Favorites. The file is not touched.
- **Clear non-favorite items** takes every drawing that is not a favourite off the list.
- **Delete file** moves the file to the bin. See [Move a file to the bin](#delete).

A row that cannot be used now is greyed, and its tip says why. What a row did is said at the bottom of the File view.

## Favorites {#favorites}

A favourite is listed under **Favorites** until you remove it there. On the Open page, favourites come first. A newer drawing never pushes a favourite off. DiaCraft keeps at most 100 favourites, and says so when you add the 101st.

## Clear the list {#clear}

**Clear non-favorite items** asks first. Choose **Clear** to take every drawing that is not a favourite off the list. Your favourites stay, and no file is deleted. This cannot be undone. **Cancel** and [Escape](key:Escape) keep the list as it is.

## Move a file to the bin {#delete}

**Delete file** asks first, and names the file and its folder. Choose **Move to Trash**, or **Move to Recycle Bin** on Windows. The row then goes from Recent and from Favorites. Where the bin cannot take the file, DiaCraft asks again before it deletes it permanently. See [Delete a drawing file](topic:delete-a-drawing-file).

## How many drawings show {#number}

On the Advanced page of [Options](cmd:window.options), under Display, [Show this number of Recent Documents](cmd:window.recentNumber) sets how many recent drawings show. It takes a whole number from 0 to 50, and starts at 50. Use **Less** and **More** to step it.

A number typed above 50 keeps its first digits, as far as they go up to 50: 999 gives 9.

Home shows ten drawings at most. The Open page shows as many as the number says. At 0 no recent drawing shows, and Home says the list is turned off in Options. The list still keeps every drawing, so a larger number shows them again. Favourites show whatever the number.

## A drawing that was moved or deleted {#moved}

The list does not follow a file, and a row stays as it was even when its file is gone. Open such a row, and DiaCraft says that the file is not in its folder and offers **Remove from list**. The file is never touched. Open the drawing from its new place to put that place on the list.

## What goes on the list {#what}

A drawing goes to the top of the list when you open it in the window, from the Open dialog, the Open page or the command line. It goes there too when you save it, under its name or another. These do not go on the list:

- a new drawing that was never saved, an export, a print and a stencil;
- a drawing that a program opens or saves through DiaCraft's control channel or its MCP server.

## Where the list is kept {#where}

The list is yours, and stays on this computer. DiaCraft sends it nowhere and writes no path from it into a drawing, an export or its log. It is kept in a file of its own, `recent.toml`, apart from your settings:

| System | Folder |
|---|---|
| Linux | `~/.local/state/diacraft`, or `$XDG_STATE_HOME/diacraft` |
| Windows | `diacraft` in `%LOCALAPPDATA%` |
| macOS | `~/Library/Application Support/diacraft` |

A portable copy of DiaCraft keeps it beside its settings, and so does a run with `DIACRAFT_CONFIG_DIR`. With `DIACRAFT_NO_PREFS` set, DiaCraft keeps no list at all. Delete `recent.toml` to clear the list.

DiaCraft writes to no list of the operating system. A system file dialog may remember the files it chose on its own.

> The browser version keeps no list of recent drawings, and Home says so. Open there is the browser's own file chooser, and there is no row menu and no bin.

## Edit the drawing's properties {#properties}

In the File view, choose **Info**. The page shows the drawing's title, subject, author, manager, company, category, keywords and comments, and you edit each one in place. Leaving a box applies what you typed as one undo step. [Escape](key:Escape) in a box puts back what the drawing has.

**Custom Properties...** opens a dialog for the custom list, which takes text, numbers, dates and yes or no values. A custom property of another kind is shown read-only. **OK** applies the edits in one undo step, and **Cancel** leaves the drawing as it was.

Programs write a few properties into a file for themselves, such as the build number and the unit system. They are BuildNumberCreated, BuildNumberEdited, IsMetric, RecalcDocument and TimeEdited. DiaCraft does not list them, and refuses a custom property of one of those names.

DiaCraft copies none of them from another type of file into an `.odg`, `.drawio` or `.pptx` file. A `.vsdx` or `.diacraft` file keeps the ones it held.

Saving a drawing keeps its properties. A program reads them with [document.properties](cmd:document.properties), changes them with [document.set_properties](cmd:document.set_properties) and opens the dialog with [window.customProperties](cmd:window.customProperties).

## Recover work after an unexpected close {#recovery}

The desktop app writes local recovery copies of drawings with unsaved changes, ten minutes apart at first. A recovery copy never changes your drawing file. In File, Options, Save, [Save AutoRecover information every n minutes](cmd:window.recoveryInterval) sets the minutes, from 1 to 120. Clear its check box to turn the copies off.

After an unexpected close, a list shows each copy with its drawing's name, its file and when the copy was written.

- **Open** recovers a copy as an unsaved drawing. Use Save As to give it a file of its own.
- **Discard** removes a copy.
- **Later** keeps the list for File, [Recover Drawings](cmd:window.recover).

Saving a drawing, or closing it on purpose, retires its recovery copy. The browser version writes no recovery copies.
