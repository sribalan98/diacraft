---
id: options
title: Set DiaCraft's options
summary: The Options dialog: ScreenTips, spelling, recovery copies, the display language, the Developer tab, and settings for selecting, points and the start.
keywords: options, settings, preferences, language, display language, regional format, translation, save, autorecover, recovery copies, customize ribbon, developer tab, developer mode, advanced, select shapes partially, minimum distance, connection points, screentips, tooltips, recent documents, new screen on launch, keytips, mac, screentip style, show other screentips, shortcut keys, collapse search box, general, proofing, spelling options, custom dictionaries
description: The Options dialog of DiaCraft: choose the display language, what ScreenTips show, how often recovery copies are saved, and set selecting and the start.
---
The Options dialog holds the settings that are yours rather than a drawing's. Most are kept with your settings for the next time you start DiaCraft; the few that are not say so below.

## Open the dialog {#open}

Choose **File**, then **Options** at the foot of the File view's rail. The File view closes behind the dialog. You can also right-click the ribbon and choose [Customize the Ribbon...](ctl:RibbonCustomize), which opens the dialog on Customize Ribbon.

The list at the left names ten pages: General, Proofing, Save, Language, Accessibility, Advanced, Customize Ribbon, Quick Access Toolbar, Add-ins and Trust Center. General, Proofing, Save, Language, Customize Ribbon and Advanced work; the others are greyed. The browser version has no Save page, so there the list has one more greyed page.

In a translated window, the dialog's title, the names of the pages, OK and Cancel are in the display language. This topic gives the English names.

## General {#general}

Under **User Interface options**:

- **ScreenTip style** chooses what the tips of the ribbon, the Quick Access Toolbar, menus and the File view show. See [ScreenTips](topic:screentips).
  - **Show feature descriptions in ScreenTips** is the start: the name, the key, what the control does and **Learn more**.
  - **Don't show feature descriptions in ScreenTips** shows the name, the key and why a greyed control cannot be used.
  - **Don't show ScreenTips** shows no tips.
- **Collapse the Search box by default**: on, the title bar shows a magnifier in place of the search box.

## Proofing {#proofing}

These settings are what the spelling check skips and flags. **OK** sends [Proofing Options](cmd:proofing.options), and they are kept with your settings.

Under **When correcting spelling**:

- **Ignore words in UPPERCASE**, **Ignore words that contain numbers** and **Ignore Internet and file addresses** leave those words alone. They are on at first.
- **Flag repeated words**: on at first, a word written twice in a row is flagged.
- **Suggest from main dictionary only**: off at first. When on, your own dictionaries are not used.
- **Custom Dictionaries...** opens your word lists. See [Your words](topic:check-spelling#words).

Under **When checking as you type**:

- **Check spelling as you type**: on at first, a red wavy line marks a wrong word while you edit a text.
- **Hide spelling errors**: off at first. It works only while the check as you type is on.
- **Check grammar (DiaCraft)** and **AutoCorrect Options...** are greyed.

## Save {#save}

The desktop app writes **recovery copies** of a drawing that has unsaved changes, so that work is not lost when the program ends without saving. Under **Recovery copies**:

- **Save AutoRecover information every n minutes**: ticked at first, with ten minutes. Type a whole number from 1 to 120 in the box, or clear the check box to write no copies. The box is greyed while the check box is clear.

A number outside 1 to 120 is refused in words, and the dialog stays open on this page. OK sends [AutoRecover Interval](cmd:window.recoveryInterval), and the choice is kept with your settings.

A copy is a file of its own in a folder of the program's, never your drawing's file, and a drawing you have not changed gets none. After an unexpected close the next start lists the copies, and File, [Recover Drawings](cmd:window.recover) lists them again: see [Reopen drawings](topic:reopen-drawings#recovery). The browser version writes no copies.

## Language {#language}

Under **Editing languages**, keep the languages you write in: **Add a language**, **Remove** and **Set as Preferred**. The preferred one is the language of new drawings. OK sends [Editing Languages](cmd:language.editing), and the choice is kept with your settings. See [Set the language of text](topic:set-the-language#editing).

A marked language that has no dictionary offers **Add a dictionary from a file...**: choose an `.aff` file and its `.dic` file, or a `.zip` or `.oxt` archive.

The desktop programs find the other file of a pair beside the first and keep the dictionary with your settings. The browser version asks for one file at a time, uses the dictionary at once, and keeps it only until you close the page.

Under **Display language**, choose the language of the window:

- **Use the system's language (now: ...)** follows your system, or your browser, and shows English when none of its languages is offered. It is the start.
- **English**, or a language by its own name: Dansk, Deutsch, Español, Français, Italiano, Português (Brasil) or Svenska.

Under the list, a translated language says that an AI translated it, with a link to how to send a correction. It also says which parts of the window are translated.

OK sends [Display Language](cmd:window.displayLanguage), and the window changes at once. The browser version fetches a translation the first time that language is shown, and shows English until it has come. The choice is kept with your settings.

Under **Regional format**, choose how the dates of print headers and footers are written: **As the system** (the start) or **As the display language**. OK sends [Regional Format](cmd:window.regionalFormat).

## Customize Ribbon {#customize-ribbon}

The **Main Tabs** list shows the ribbon's tabs in the order they stand. Tick **Developer** to show the Developer tab, where the ShapeSheet, Drawing Explorer, Protection and the shape operations are.

The Developer box is for this window only: it is not saved, so the next window starts with the tab off. The other tabs are ticked and greyed, because they always show.

## Advanced {#advanced}

Under **Editing options**:

- **Select shapes partially within area**: on, Area Select and Lasso Select also select the shapes they touch, not only the shapes wholly inside the area. This box is for this window only and is not saved.
- **Minimum distance between doubled connection points**: when you double a shape's connection points, no new point comes closer than this to another. An edge with no room is left as it is. Type a length with its unit, or a number in millimetres. It is 3 mm at first, and it takes 0.254 mm to 50.8 mm.

Under **Display**:

- **Show Shapes window ScreenTips**: on, a shape in the Shapes window shows its name when the pointer rests on it. It is on at first.
- **Show other ScreenTips**: on at first. It covers the tips that the ScreenTip style and the box above leave out. Those are the tips of the status bar, the panes, the page tabs, the dialogs and the prompt of a shape data field.
- **Show shortcut keys in ScreenTips**: on (the start), a tip's title says the key of its command.
- **Show this number of Recent Documents**: how many recent drawings the File view shows, from 0 to 50; Home shows ten at most. Type a number, or use **Less** and **More**. With 0 the File view shows none, but the list keeps them, so a larger number brings them back. See [Open a recent drawing](topic:reopen-drawings#menu).
- **Show New screen on launch**: on, DiaCraft starts on the File view's Home page, and **Back** shows the new drawing; off, it starts on the drawing. It takes effect the next time you start DiaCraft.
- **Show KeyTips with**, in the desktop app on a Mac only: what shows the letters over the ribbon, **Off**, **Option** or **Shift+Option**. See [The ribbon and its tabs](topic:the-ribbon#keytips).

Under **General**:

- **Run in developer mode**: off at first, and kept with your settings. It is not the Developer tab: the box that shows that tab is in Customize Ribbon. With it on, the Define Shape Data dialog shows the Name and Sort key boxes and Move Up and Move Down: see [Define a shape's data fields](topic:define-shape-data#developer-mode).

Two settings have no box on the page, and only a program can change them. [Enable AutoConnect](cmd:window.enableAutoConnect) is on at first. [Freeform Smoothing](cmd:window.freeformSmoothing) sets how much the Freeform tool smooths a stroke.

## OK and Cancel {#ok}

Nothing changes until you choose **OK**, which applies each setting you changed and leaves the others. **Cancel** or [Esc](key:Escape) closes the dialog and changes nothing. A distance outside the range is refused in words, and the dialog stays open so you can correct it.

The settings are kept in the same way in the desktop app and in the browser version. None of them is part of a drawing, so changing them never marks a drawing as changed.
