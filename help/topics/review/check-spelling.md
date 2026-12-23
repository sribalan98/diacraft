---
id: check-spelling
title: Check spelling
summary: Go through the misspelled and repeated words of a drawing with F7, and keep your own dictionaries.
keywords: spelling, spell check, F7, proofing, misspelled, repeated word, ignore, ignore all, add to dictionary, change all, custom dictionaries, word list, suggestions
site: no
---
**Spelling** takes you through the words of a drawing that no dictionary knows, and words written twice. Press [F7](key:F7), or choose **Review**, then [Spelling](ctl:Spelling).

## Check a drawing {#run}

The check reads the text of every shape on every page, starting at the first shape selected, else the first shape of the page on view. It goes on to the next page and back round to where it began.

It does not read master shapes, Shape Data, comments, page names or layer names. It skips shapes marked **Do not check spelling**, hidden text and hidden layers. See [Set the language of text](topic:set-the-language).

While a word is shown, its page is on view, and the word is selected in its shape. The window stands to one side so that you can see it.

## The buttons {#buttons}

| Button | What it does |
|---|---|
| Ignore | Goes to the next word and changes nothing. The check does not stop at that place again until you close the drawing. |
| Ignore All | Leaves every copy of the word alone until you make or open another drawing. |
| Add | Puts the word in your dictionary. |
| Change | Puts the text of **Change to** in place of the word. |
| Change All | Changes every copy of the word, keeping capitals as they were. |
| Delete | Removes a repeated word and the space before it. |
| Delete All | Removes every repeat of the word. |

Each change is one step that [Undo](cmd:edit.undo) takes back. **Change All** and **Delete All** are one step each.

For a repeated word, **Change** is greyed. For a shape whose text is locked, only **Ignore**, **Ignore All** and **Add** work. **Change All** and **Delete All** leave words on locked layers, and say how many.

**Cancel** closes the window and keeps the changes made. **Options** opens the settings of the check.

When every word has been visited, the window says the check is complete. It names the languages it could not check, for want of a dictionary.

## Your words {#words}

Choose **Custom Dictionaries...** on the **Proofing** page of [Options](topic:options#proofing). The window lists your dictionaries, the default one first.

- **New** makes a dictionary. **Add...** takes a word list file, one word a line.
- **Edit Word List** adds, deletes and clears words. A word that starts with `#` is refused, because such a line of a word list is a comment.
- **Change Default** chooses where **Add** writes.
- **Remove** takes a dictionary off the list and keeps its file.
- **Dictionary language** limits a dictionary to text in one language.

Your dictionaries are settings of yours. They are never written into a drawing.
