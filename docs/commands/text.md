# Text commands

<!-- generated: commands text -->
| Id | Label | Menu | Shortcut | Parameters | Kind |
| --- | --- | --- | --- | --- | --- |
| `dictionary.add_word` | Add to Dictionary | Review > Proofing |  | word: text, one word of at most 64 characters; dictionary: text, optional, the name or file of the dictionary (default the default one, made as Custom.dic when there is none) | edit |
| `dictionary.attach` | Attach Custom Dictionary | Review > Proofing |  | file: text, the path of a word list to copy in, one word a line in UTF-8 or UTF-16; language: text, optional, all or a language tag (default all) | edit |
| `dictionary.clear` | Clear Custom Dictionary | Review > Proofing |  | dictionary: text, the name or file of the dictionary whose every word is removed | edit |
| `dictionary.detach` | Remove Custom Dictionary | Review > Proofing |  | dictionary: text, the name or file of the dictionary to take off the list, its file staying | edit |
| `dictionary.list` | List Custom Dictionaries | Review > Proofing |  | none | query |
| `dictionary.new` | New Custom Dictionary | Review > Proofing |  | name: text, the dictionary's name; language: text, optional, all or a language tag such as en-US (default all) | edit |
| `dictionary.remove_word` | Remove from Dictionary | Review > Proofing |  | word: text, the word; dictionary: text, optional, the name or file of the dictionary (default the default one) | edit |
| `dictionary.set_default` | Set Default Dictionary | Review > Proofing |  | dictionary: text, the name or file of the dictionary Add writes to | edit |
| `dictionary.set_language` | Set Dictionary Language | Review > Proofing |  | dictionary: text, the name or file of the dictionary; language: text, all or a language tag | edit |
| `dictionary.words` | Show Dictionary Words | Review > Proofing |  | dictionary: text, optional, the name or file of the dictionary (default the default one) | query |
| `document.language` | Set Document Language | Review > Language |  | language: text, the drawing's language as a language tag such as en-US or fr-FR, never no language. It is written to DocLangID and to the language of the core properties together, in the tag's canonical case, and no run of text is rewritten | edit |
| `edit.find` | Find | Home > Editing |  | what: text, what to find, up to 1,024 characters. The special characters are ^t a tab, ^l a manual line break, ^- an optional hyphen, ^? any one character and ^^ a caret; scope: selection, page or all, default page. With selection it looks in `ids` and the shapes inside them, and with all in every page in the order they are numbered: the foreground pages, then the background pages; page: whole number, optional. The id of the page for the scope selection or page (default: the first page holding all of `ids`, else the first page that is not a background); ids: array of whole numbers. The shapes selected, for the scope selection; in: array of text, shape_data, shape_name or user_cell, where to look. The default is ["text"]; match_case: true or false, default false; whole_words: true or false, default false (a word is letters, digits and `_`, so `for` is not in `forest`); after: {page, id, place, row, offset}, optional, a match's place. The list starts at the first match after the characters before `offset` there, and goes round to the start of the scope when it reaches the end (see wrap); wrap: true or false, optional. The default is true, see after; limit: whole number from 1 to 10,000, default 100. The answer is {matches: [{page, id, place (text, shape_data, shape_name or user_cell), row, start, end (in characters of the text the place shows), shape_name, context}], truncated, wrapped, shapes, unread}. Its unread is the sections of shape data or user-defined cells with more than 20,000 rows in a shape, which are not read | query |
| `edit.replace` | Replace | Home > Editing |  | what: text, what to find, as in edit.find; with: text, what takes its place, at most 100,000 characters (empty takes the matches out). A replacement may write at most 64 MiB of text in all; scope: selection, page or all, as in edit.find; page: whole number, optional, as in edit.find; ids: array of whole numbers. The shapes selected, as in edit.find; in: array of text, shape_data, shape_name or user_cell, where to look. The default is ["text"], as in edit.find; match_case: true or false, default false; whole_words: true or false, default false; at: {page, id, place, row, start, end}, optional, one match as edit.find lists it, so that only that one is replaced. It is an error if that match is gone, and without it every match in the scope is replaced, as one undo step. The answer is {replaced, shapes, pages, skipped: [{page, id, place, row, start, end, why}], skipped_total, locked, unread, next: {page, id, place, row, offset}}. A match is left when it is in a field's result or in a cell a formula works out. It is also left when the result would not be allowed there (a name that is empty, text of a shape that is too long, a number in a cell of text). Every match of a shape on a locked layer is left, a member of a group by its own layers, and counted in locked as well as in skipped_total. A call that replaces nothing because every match left is on a locked layer fails | edit |
| `language.add_dictionary` | Add Proofing Dictionary | Review > Language |  | aff: text, optional, the path of a Hunspell .aff file, with dic; dic: text, optional, the path of its .dic file; file: text, optional. The path of a zip archive or LibreOffice extension (.oxt) holding pairs, instead of aff and dic; language: text, optional, the language a single pair is for, when its name says none or another | edit |
| `language.at` | Show Language | Review > Language |  | ids: array of whole numbers, optional, the shapes whose text to read (a group is read through the shapes inside it, and its own words with them when it shows any), none for the drawing's language; page: whole number, optional. The id of the page (default: the first page holding all the shapes); start: whole number, optional, and with end. It reads only the characters from start up to end of the one shape named, counted in characters from 0 and not counting its fields, as text.format counts them. A point (start equal to end) reads the run before it, the one text typed there joins; end: whole number, optional, see start | query |
| `language.dictionaries` | Show Proofing Dictionaries | Review > Language |  | none | query |
| `language.editing` | Editing Languages | File > Options > Language |  | languages: array of text, optional, the person's editing languages as language tags such as en-US, the first the preferred one, replacing the list: at least one and at most 32, none twice and never x-none. Left out, the list is told and not changed. It is the person's setting and not the drawing's, with no undo step, and a program that keeps settings keeps it | query |
| `language.kinds` | Show Kinds of Text | Review > Language |  | none | query |
| `language.list` | List Languages | Review > Language |  | filter: text, optional, words that the tag or the English name of a language must hold, in any case, at most 256 characters, none keeps every language; in_document: boolean, optional, true to list only the languages the open drawing holds | query |
| `language.remove_dictionary` | Remove Proofing Dictionary | Review > Language |  | language: text, the language whose added dictionary is removed, never a system or shipped one | edit |
| `proofing.options` | Proofing Options | Review > Proofing |  | check_as_you_type: boolean, optional, marks while text is edited; hide_errors: boolean, optional, hide the marks; ignore_uppercase: boolean, optional, words in capitals are right; ignore_numbers: boolean, optional. Words with numbers are right; ignore_internet: boolean, optional, web, mail and file addresses are not read; flag_repeated: boolean, optional, flag a word written twice in a row; main_dictionary_only: boolean, optional, custom dictionaries are not used | edit |
| `spelling.change` | Change Spelling | Review > Proofing |  | page: whole number, optional. The id of the shape's page (default: the first page holding the shape); id: whole number, the shape; start: whole number. The first character of the word, counted as shape.set_text counts; end: whole number, the character after it; word: text, the word expected there. It is refused when the text changed under it; to: text, what takes its place | edit |
| `spelling.change_all` | Change All Spellings | Review > Proofing |  | word: text, the word to change wherever it is a whole word, in any case; to: text, what takes its place, in the case of what it replaces; language: text, optional. Only words in runs of this language; resume: object, optional. A position of spelling.next to go on from, which the answer gives moved to where the text has it after the change; until: object, optional, where the walk ends, moved the same way | edit |
| `spelling.check` | Check Spelling | Review > Proofing |  | ids: array of whole numbers, optional, the shapes to check, a group with its members, none for the whole page or drawing; page: whole number, optional. The id of the one page to check, or of the page holding ids; max: whole number, optional, the most findings, at most 10000 (the default); budget: whole number, optional. Bytes of text read in this call, held from 65536 to 16777216 (default 1048576); from: object, optional, the resume of an earlier answer, to go on from there; suggestions: whole number, optional, from 0 to 20. It is how many suggestions each finding carries (default 5) | query |
| `spelling.check_text` | Check Text Spelling | Review > Proofing |  | text: text, the text to check, at most 1000000 characters; language: text, optional, the language of all of the text, a tag such as en-US (default the drawing's language); spans: array of objects {start, end, language}, optional. Stretches of characters and their languages, ascending and apart, at most 256, not with language; suggestions: whole number, optional, from 0 to 20, how many suggestions each finding carries (default 5) | query |
| `spelling.delete` | Delete Repeated Word | Review > Proofing |  | page: whole number, optional. The id of the shape's page (default: the first page holding the shape); id: whole number, the shape; start: whole number. The first character of the repeated word; end: whole number, the character after it; word: text, the word expected there | edit |
| `spelling.delete_all` | Delete All Repeated Words | Review > Proofing |  | word: text, the word whose every repeat is deleted; resume: object, optional. A position of spelling.next to go on from, which the answer gives moved to where the text has it after the change; until: object, optional, where the walk ends, moved the same way | edit |
| `spelling.ignore` | Ignore | Review > Proofing |  | page: whole number, optional. The id of the shape's page (default: the first page holding the shape); id: whole number, the shape; nth: whole number, optional. Which of the shapes of that id on the page, counted from 0 (default 0); start: whole number. The first character of the word, counted as shape.set_text counts; end: whole number, the character after it; word: text, the word expected there, refused when it is no misspelled or repeated word. The check does not stop at that place again, and an open editor does not mark it, until the drawing is closed or another is opened. A change of the word or of the text just round it makes it a finding again. Nothing is saved and it is no undo step | edit |
| `spelling.ignore_all` | Ignore All | Review > Proofing |  | word: text, the word left alone until another drawing is made or opened | edit |
| `spelling.ignored` | Show Ignored Words | Review > Proofing |  | none | query |
| `spelling.next` | Find Next Spelling | Review > Proofing |  | from: object, optional, where to go on from, as an earlier answer's resume: {page, id, at, nth, page_index, wrapped}. In it page and id are whole numbers and at counts characters of the shape's text, and none starts at the first shape of the first page; until: object, optional. Where the walk ends, as an earlier answer gave it in until, none being from; budget: whole number, optional. Bytes of text read in this call, held from 65536 to 16777216 (default 1048576); suggestions: whole number, optional, from 0 to 20, how many suggestions the finding carries (default 5) | query |
| `spelling.suggest` | Suggest Spellings | Review > Proofing |  | word: text, the word; language: text, optional, its language (default the drawing's language); max: whole number, optional, from 0 to 20, how many suggestions (default 5) | query |
| `text.block` | Show Text Block | Home > Tools |  | id: whole number, the shape; page: whole number, optional, the id of the page (default: the first page with the shape) | query |
| `text.block_move` | Move Text Block | Home > Tools |  | id: whole number, the shape; dx: number, inches to the right on the page; dy: number, inches up on the page; page: whole number, optional, the id of the page (default: the first page with the shape) | edit |
| `text.block_resize` | Resize Text Block | Home > Tools |  | id: whole number, the shape; x: number, inches from the page's left edge to the corner of the block that is at (0, 0) of the block's own frame. The corners are listed in that order by text.block, the first being it; y: number, inches from the page's bottom edge to that same corner; width: number, more than 0. The block's size along its own x axis in inches; height: number, more than 0, along its own y axis; page: whole number, optional, the id of the page (default: the first page with the shape) | edit |
| `text.block_rotate` | Rotate Text Block | Home > Tools |  | id: whole number, the shape; angle: number, optional, degrees counterclockwise, the angle TxtAngle is set to (give angle or by, not both); by: number, optional, degrees counterclockwise on the page that the block turns about its pin. A shape that is mirrored on the page changes TxtAngle the other way, so the text turns as asked; page: whole number, optional, the id of the page (default: the first page with the shape) | edit |
| `text.box` | Text Box | Insert > Text |  | page: whole number, the id of the page; x: number. Where the box's centre goes, in inches from the page's left edge; y: number, where the box's centre goes, in inches from the page's bottom edge; width: number, optional, more than 0. The box's width in inches (default 1, or 0.3194 for a vertical box); height: number, optional, more than 0, the box's height in inches (default 0.25, or 2.1111 for a vertical box); text: text, optional. What the box says (default nothing); vertical: boolean, optional, true for a vertical text box, whose words run down it (`TextDirection` 1, default false) | edit |
<!-- end generated -->

## Results

| Id | Answer and effect |
|---|---|
| `dictionary.add_word` | `{dictionary, word, changed, saved, save_error?}`: adds the word to the dictionary named, or to the default one. The first Add makes `Custom.dic`. A person's setting, never written into a drawing ([Spelling](#spelling)) |
| `dictionary.attach` | `{dictionary, changed, dictionaries, saved, save_error?}`: copies a word list in as a dictionary of the person's ([Spelling](#spelling)) |
| `dictionary.clear` | `{dictionary, changed, dictionaries, saved, save_error?}`: removes every word of the dictionary ([Spelling](#spelling)) |
| `dictionary.detach` | `{dictionary, changed, dictionaries, saved, save_error?}`: takes the dictionary off the list, and its file stays ([Spelling](#spelling)) |
| `dictionary.list` | An array of `{name, file, language, default, words}`, one for each of the person's dictionaries ([Spelling](#spelling)) |
| `dictionary.new` | `{dictionary, changed, dictionaries, saved, save_error?}`: makes an empty dictionary, for all languages or one ([Spelling](#spelling)) |
| `dictionary.remove_word` | `{dictionary, word, changed, saved, save_error?}`: takes the word out of the dictionary ([Spelling](#spelling)) |
| `dictionary.set_default` | `{dictionary, changed, dictionaries, saved, save_error?}`: makes the dictionary the one Add writes to ([Spelling](#spelling)) |
| `dictionary.set_language` | `{dictionary, changed, dictionaries, saved, save_error?}`: ties the dictionary to all languages or to one. A dictionary tied to `en` serves `en-US` and `en-GB` ([Spelling](#spelling)) |
| `dictionary.words` | `{dictionary, words, skipped}`: the words of the dictionary ([Spelling](#spelling)) |
| `document.language` | `{language, name, core}`: sets the drawing's language, `DocLangID` and the core properties' language together ([Language of text](#language-of-text)) |
| `edit.find` | `{matches: [{page, id, place, row?, start, end, shape_name?, context}], truncated, wrapped, shapes}`: Find, in document order, from the place `after` names and going round to the start of the scope. A query: not journaled, no undo step ([Find and Replace](#find-and-replace)) |
| `edit.replace` | `{replaced, shapes, pages, skipped: [{page, id, place, row?, start, end, why}], skipped_total, locked, next?}`: Replace All as one undo step, or `Replace` for one match, where `next` is where to go on from. A match the command may not replace is left and listed, and so is every match of a shape on a locked layer, counted in `locked` too. When every match left is on a locked layer and none is replaced, the command fails ([Find and Replace](#find-and-replace)) |
| `language.add_dictionary` | `{added: [{name, language}], folder, kept}`: copies a Hunspell pair into the person's folder, or keeps it for the visit in the browser ([Spelling](#spelling)) |
| `language.at` | `{scope, language, name, mixed?, first, no_proofing, document}`: the language at the caret, of a range, of shapes or of the drawing ([Language of text](#language-of-text)) |
| `language.dictionaries` | `{folders: {person, shipped}, dictionaries, loaded, memory, checked: {shapes, bytes, cache_hits}}`: the folders, the dictionaries found and those loaded ([Spelling](#spelling)) |
| `language.editing` | `{editing: [{tag, name}], preferred, changed}`: the person's editing languages, replaced when `languages` is given ([Language of text](#language-of-text)) |
| `language.kinds` | `{asian, complex, rtl}`: the kinds of text the drawing holds ([Language of text](#language-of-text)) |
| `language.list` | `{preferred, languages: [{tag, name, editing, in_document, proofing, source}]}`, the person's editing languages first ([Language of text](#language-of-text)) |
| `language.remove_dictionary` | `{language, removed}`: removes a dictionary the person added ([Spelling](#spelling)) |
| `proofing.options` | The seven options (`check_as_you_type`, `hide_errors`, `ignore_uppercase`, `ignore_numbers`, `ignore_internet`, `flag_repeated`, `main_dictionary_only`), with `changed` listing those changed, and `saved` and `save_error?` ([Spelling](#spelling)) |
| `spelling.change` | `{changed, page, id, start, end}`: replaces the word expected at `start` to `end`, in one undo step ([Spelling](#spelling)) |
| `spelling.change_all` | `{occurrences, shapes, locked, says?}`, with `resume` and `until` moved: changes every whole word that is `word`, in any case, in one undo step ([Spelling](#spelling)) |
| `spelling.check` | `{findings, unchecked, more, resume, cut}`: lists the findings of the shapes, the page or the drawing ([Spelling](#spelling)) |
| `spelling.check_text` | `{findings: [{start, end, word, language, kind, suggestions}], unchecked, cut}`: checks a program's text before the program writes it ([Spelling](#spelling)) |
| `spelling.delete` | `{changed, page, id, start, end}`, with `end` equal to `start`: deletes a repeated word with the white space before it, in one undo step ([Spelling](#spelling)) |
| `spelling.delete_all` | `{occurrences, shapes, locked, says?}`, with `resume` and `until` moved: deletes every repeat of the word, in one undo step ([Spelling](#spelling)) |
| `spelling.ignore` | `{page, id, nth, start, end, word, changed}`: passes over one place until another drawing is made or opened. No undo step ([Spelling](#spelling)) |
| `spelling.ignore_all` | `{ignored, changed}`: passes over the word everywhere until another drawing is made or opened ([Spelling](#spelling)) |
| `spelling.ignored` | `{words, places}`: the words and the places ignored ([Spelling](#spelling)) |
| `spelling.next` | `{found, more, done, resume, until, unchecked, cut}`, where `found` is `{page, id, start, end, word, language, kind, nth, suggestions, locked}`: the next finding, and `done` at the end ([Spelling](#spelling)) |
| `spelling.suggest` | `{suggestions, language, ready}`: the suggestions for a word ([Spelling](#spelling)) |
| `text.block` | `{page, id, corners, pin, width, height, angle, direction}`: where the shape's text block is on the page, in inches. Its `corners` are in the block's own order, (0, 0) first. Its `angle` is `TxtAngle`, and its `direction` the way the text runs, both in degrees ([Text boxes and the text block](#text-boxes-and-the-text-block)) |
| `text.block_move` | `{page, id, changed}`: moves the text block by a distance on the page ([](#text-boxes-and-the-text-block)) |
| `text.block_resize` | `{page, id, changed}`: puts the block's corner at (0, 0) of its own frame at `x`, `y`, and sizes it along its own axes ([](#text-boxes-and-the-text-block)) |
| `text.block_rotate` | `{page, id, changed}`: sets `TxtAngle`, or turns the block by `by` degrees on the page, counterclockwise ([](#text-boxes-and-the-text-block)) |
| `text.box` | `{page, id, width, height}`, the size in inches: a box of text that is a shape with no master, across or vertical ([Text boxes and the text block](#text-boxes-and-the-text-block)) |

## The text of a shape

A shape's text is kept in parts: the characters, the `cp`, `pp` and `tp` markers that start a run, a paragraph and a tab list, and
the `fld` fields with the text they display. The markers and the rows they name must stay in step, so an edit of the text changes
the characters and nothing else. Typing over `cd` to give `ce` in `<cp IX="0"/>ab<cp IX="1"/>cd<fld IX="0">3</fld>` saves as
`<cp IX="0"/>ab<cp IX="1"/>ce<fld IX="0">3</fld>`.

* **The editable text** of a shape is the characters of the text it shows, the `Chars` parts end to end: its own text, and when it
  holds none its master's (below).
* A field is not in it: a field is not typed over, and its result is the field's. Neither is a marker.
* A **range** `start` to `end` is counted in **characters** (Unicode scalar values, not bytes) of the editable text, from 0. `end` is
  not in the range, and `start == end` is a point where characters are inserted.

**`shape.set_text {id, text, start, end, page?}` replaces the characters of the range with `text`.**

* Both `start` and `end` are given, or neither. `start` is at most `end`, and `end` at most the number of characters. The result is
  at most 100,000 characters.
* A range the text does not have is a `BadParams` error, and changes nothing.
* `text` may be empty: a range taken away. A call that changes nothing (a point and no text) is no undo step.

No specification says what typing does to a run, so this is DiaCraft's own. **A range edit never removes or moves a
marker or a field**, whatever the range covers.

* A range that holds a field leaves it where it is, with the characters of the range gone from before and after it.
* The characters typed join **the run of the first character replaced**.
* At a point they join **the run of the character before it**, so what is typed at the end of a run is that run's, and not the next
  one's. At the start of the text they join the run of the first character.
* A part left with no characters is taken out, and its markers stay. So the next characters typed after the marker are that run's
  own.
* A text with no characters takes them after its leading markers, and ahead of any field. A shape with no text gets one run, as the
  whole-text form makes.

**Without `start` and `end`** the command is the whole-text form: `text` is the shape's text, as one run, and the markers and fields go
with the old text.

* The exception is a `text` that is what the shape shows already: its characters, with the results of its fields in place.
* Then nothing is touched, and it is no undo step, as replacing it would only lose the runs and fields of text that did not change.
* Empty text takes the text away.

A shape that holds no `Text` of its own shows its master's: a member of a group master, or a shape of a master with
a label. A shape whose own `Text` is empty shows no text, and the master's plays no part.

* So **taking the text away of a shape that shows its master's text leaves it a `Text` of its own with nothing in it.** That holds for
  `shape.set_text` with an empty `text`, and for a range that covers every character.
* The compartment of a UML Interface whose attributes are set to the empty text shows nothing, and is as tall as its least height. It
  grows and shrinks with the lines, and an empty one is its least.
* A shape that has no master text to show keeps no `Text` for an empty text.
* The empty `Text` is what each file says for it: `<Text/>` in a VSDX file, and an element of the `.diacraft` package.
* In an `.odg` the shape's text is carried in DiaCraft's data. A save of the drawing's own `.odg` carries it too, as a Save As does.
* Edit > Replace with nothing does the same for a text it takes every character out of.
* The window's text box opens on the characters the shape shows, the master's placeholder among them. So a person
  selects it and deletes it there, and the shape is left that empty `Text`.

**A shape edits the text it shows.** No specification says what an editor opens on for a shape that shows its master's
text, or what typing there does, so this is DiaCraft's own.

* A shape that holds no `Text` of its own shows its master's. So those are the characters the window's text box opens on, with all
  of them selected on F2 or a double click.
* They are the characters a range of `shape.set_text`, `text.insert`, `text.format` and `shape.formatting` counts, and the place a
  `text.insert_field` goes to.
* A UML compartment that has not been typed in is the eighteen characters of `+ attribute : Type`. `shape.set_text {text: "Int",
  start: 14, end: 18}` makes it `+ attribute : Int`.

**Typing edits it as if it were the shape's own.**

* The first change gives the shape a `Text` of its own, made of the master's parts (characters, markers and fields) with the change
  made in them.
* That is one undo step, which gives the inherited text back when it is undone.
* **The markers stay** (holds as for any text), and the rows they name are found by inheritance as they were. So the
  runs the master's text showed (bold, size, colour, alignment) are the runs the shape's own text has. A range of `text.format`
  splits them as it splits any.
* **A change that changes nothing writes nothing.** A point with no text, and a window's text box ended (Escape, Ctrl+Enter or a click
  away) with the characters it opened on, leave the shape with no `Text`. So it goes on inheriting, and they are no undo step.
* Taking every character away leaves the empty `Text`.
* A range past the characters the shape shows is `BadParams`, in the words every range has. A shape that shows no text has none to
  count.
* A shape with a `Text` of its own, empty or not, is edited as ever, and so is one whose master has no text (or only markers) to show.
* This holds for a group as for any shape. The group's label (a master's group shape that has text) and a member's text are each
  edited as the shape's own, and neither touches the other.
* A group that sends typing to the member on top of its stack (`IsTextEditTarget` FALSE) sends it to that member's
  shown text.
* `shape.set_text` without a range is the whole-text form, with and the exception for text the shape shows already.

**`text` is checked as XML must have it.** The controls other than a line break and a tab, and U+FFFE and U+FFFF, are `BadParams`.
Otherwise a save would fail naming only the page.

**After the edit** the cells that read the text (`SHAPETEXT(TheText)`, `TEXTWIDTH(TheText)`, `Sheet.4!TheText`) and what reads those
are worked out again, and no other cell.

* For this the text is a cell of the shape called `TheText`, and the calculation follows its readers as it follows those of any cell.
* A text edit is not compared with an earlier document. So a page the calculation cannot compare (two shapes with one `ID` in one
  list) is not worked out whole for it.
* **An instance's inherited cell that calls `SHAPETEXT`** holds, in an opened file, its own row's value or its master's cache
  ([](themes.md)). This edit works it out, and gives the instance its own cell, `F` `Inh` with the value worked out.

## Editing text in the window

The window's editor holds the characters of the text the shape shows: its own, or its master's when it holds none.

* It draws each field where it stands in the text, and names it under the block as a chip that takes no key and no pointer. The chip
  is the field's result, with "Fields:" before them, and a hover text saying it is not typed over.
* When the edit ends it sends the change from the text the shape holds at that moment.
* The rules the window adds are, below,
  and [](file.md) and [](file.md).

**How an edit is sent.** The editor shows the characters, and shows the fields as something that cannot be edited.

* To commit, it takes the box's text `new` and the shape's characters `old`. It finds the longest common prefix, of `p` characters,
  and then the longest common suffix of what is left, of `q` characters. `p + q` is at most the shorter of the two lengths.
* It sends `shape.set_text {id, text: new[p .. len(new) - q], start: p, end: len(old) - q}`. When nothing differs it sends nothing.
* The paragraphs of the text as it will be are read for each paragraph of the text with that edit made: its direction (`Flags`),
  alignment (`HorzAlign`), and left and right indents in inches, as the renderer reads them. The read changes nothing.

The text box holds the characters only, **the ones the shape shows**: its master's when it holds no text of its own.

* The fields are drawn where they stand in the text, and named under the block, in order, as pieces that cannot be
  typed into. The caret passes over a field.
* What the box sends has the characters that a file cannot hold taken out first: the controls other than a line break and a tab, and
  U+FFFE and U+FFFF. So a paste that carries them does not make the engine refuse the label and lose it.
* The box takes at most 100,000 characters.
* A box that is open on another shape when one more opens is sent first.

**Text is edited where the shape shows it**, and DiaCraft keeps its own colours.

* F2 or a double click selects the whole shown label in pale blue. The caret appears after an editing key or a click in the text.
* Typing a letter on a selected shape replaces the label with that letter. The caret blinks right after it, where the next letter goes.
* Releasing a drag with the Text tool opens an empty box, with the caret blinking on its first line.
* The caret is teal, and the block has a dotted teal outline.
* While the editor is open these are not drawn: the selection's box and its resize and rotation handles, the handles of a connector's
  legs and of a callout's leader, and the AutoConnect arrows.
* **The renderer draws the text** in the shape's faces, sizes, colours, alignment, margins, indents, bullets and line breaks. It draws
  from a copy of the drawing that holds the typed text, so a block sized from its text is that size while typing.
* The renderer splits the page at that label, so shapes in front cover the selection and the live letters, just as they cover the
  committed label.
* The caret, the selection, the keys and an input method's composition are the editor's. Its rows and characters are put where the
  renderer drew them.
* **After the edit ends** the committed text is drawn over its block until the page's next picture arrives. So the first frame after
  Escape, Ctrl+Enter or a click away shows it.
* Letters lighter than the pale blue's reading contrast are drawn dark where they are selected.
* **Not built:** a shape or a block turned on the page is edited upright over its middle, and vertical text (`TextDirection` 1) is
  edited across.

The shape's right-click menu has **Edit Text** between Add Comment and Data. Which texts it refuses is DiaCraft's own.

* **Edit Text** comes after Add Comment in the shape's, a lane's and a phase's right-click menu. It and the window command
  `window.editText {id?}` open the box as F2 and a double click do.
* That is on the shape `id` of the page on view, which is selected, or on the one shape selected.
* The menu's row names the shape right-clicked. So with several selected it opens that one, and selects it alone.
* **They refuse in words**, and the row is quiet, in these cases: nothing or several shapes selected and no `id`, a shape the page on
  view does not have, and a guide, which holds no text.
* They refuse **a text that is locked**: the shape the text goes to has `LockTextEdit` on, as it inherits it. A group whose
  `IsTextEditTarget` is FALSE sends the text to its top member.
* A one-dimensional shape holds text as any other does.
* **A connector's own menu has the row too**, between Delete and Bring to Front, with the same command, verdict and refusals. Its menu
  lists Cut, Copy, Paste, Delete, Edit Text, Bring to Front and Send to Back.
* On a selection of a connector and another shape, the shape menu's row opens the shape right-clicked, a connector too. The connector
  rows stay last.
* The command has no key of its own: F2 stays the drawing's key.

**A text that is locked opens by no way in.** F2, a double click, typing on the shape selected, the Text tool's click on it and Edit
Text all come to one place. It opens no box, and puts the reason in the status bar.

The specifications say where a connector's text is (`TxtPinX` and `TxtPinY`), and not where its editor goes, so this
is DiaCraft's own.

* **The box of a one-dimensional shape (a connector or a line) opens centred on its text block**: the box round the block's four
  corners on the page.
* Its middle is the text's place, which a connector DiaCraft routes keeps on the middle of its middle leg
  ([](connectors.md)).
* So it sits on the line where the text is drawn, and not at the middle of the box round a route that turns a corner, which is off the
  line.
* It is as wide as the block, held between 96 and 420 points as every box is. So a connector with no text (or a short one, or an
  upright one) has a box to type in.
* The block is read again only when the drawing has changed.
* A shape with two dimensions keeps its box over the shape.

**A right-to-left paragraph is edited right to left, as the drawing shows it.**

* The rows, the alignment, the indents and the line breaks are the renderer's.
* The editor's layout shapes right-to-left runs, puts the rows of a line in visual order, and moves the caret by the screen.
* **Left and Right move the caret one letter to the left and the right on the screen**, whatever the order of the characters in the
  text.
* **Home and End go to the first and the last character of the row, whichever side of it each is on.** The editor takes the two keys
  itself, as the row's edges on the screen differ where a row holds both directions. Ctrl with either is the whole text's.
* The pointer's hit, a drag, and Shift with the arrows select by the screen, in text of both directions. An input method's composition
  is taken as it is in any box.
* The direction each paragraph is read in is the engine's, for **the text as it will be once what was typed is sent**.
* There is one paragraph for each line feed, and one more. Each takes the cells of the run that holds its last character, and typed
  characters join the run the commit gives them. At most 4,096 paragraphs are read.
* The base direction is the cell `Flags`, **never guessed from the first letter**. So the first word of a paragraph turned right to
  left is on the right, whatever it is. Where the paragraphs differ, each takes the direction of its first strong letter.
* Text with no right-to-left paragraph and no right-to-left letter is read left to right.

**Arabic and Hebrew need a face with their letters.** Hack and Ubuntu Light have none.

* So behind the proportional faces one face is added for each script, from the machine's database. It is the face the drawing falls
  back on when it may be taken, else the first of a short list of open families that may be taken, by the checks the interface faces
  pass.
* None is added when the machine has none. Then the box shows a box for each letter, the missing-letter box, and does not crash.

**Typing, F2, the Text tool's click and a double click on a group send the text where the group's `IsTextEditTarget`
says.** The double click's part is DiaCraft's own.

* The cell is found by inheritance, and reads TRUE when nothing gives one: the group takes the text itself.
* FALSE sends it to the member on top of the stack, the last in document order that is drawn. A member deleted from its master, or a
  guide, is passed over.
* **The walk goes on through a member that is a group with its own cell FALSE**, at most 8 levels down. A member group with TRUE takes
  the text itself.
* The box opens over that member, and the group stays selected. So typing on a selected class edits its name.
* The cell is read when the edit begins: a change moves no text that is already there.
* A group with no member that is drawn takes the text itself.
* **A group whose `SelectMode` is 0 has no members in the pointer's scene**, and typing on it still reaches its last member. The box is
  drawn over that member, from the place the engine finds for it, and the member's text is what changes.

Members:

* **A member that is selected on its own is typed into, whatever its group says.**
* **A double click on a member that is selected on its own, with the pointer on it, edits that member**, and so does **the Text tool's
  click on it**. An org chart position's selected `name` member holds `LockTextEdit`, and then refuses it in the lock's words.
* A second click on a selected group selects the member under the pointer ([](shapes.md)).
* **The second click of a double click does not go in to the member under it.** So a double click on a group, selected by the first
  click of the pair or before it, edits the group's text target, and not the member that the second click would have picked.
* A click, a pause and a double click edit a member that is not the last.
* The edit is one `shape.set_text` of the member and one undo step. The window state's `editingText` is true while the box is open.

**A double click on a shape whose `EventDblClick` calls `OPENGROUPWIN()` (or its old spelling `_OPENGROUPWIN()`) opens no text box.**
DiaCraft has no group window.

* The cell is found by inheritance and looked at, never worked out, and the call stands in for the default.
* On a **group** nothing opens, nothing is changed, and the status bar says:

```text
Double clicking this group opens a group window, and DiaCraft has no group windows, so nothing was opened.
```

* On a shape that is **no group** nothing opens, and nothing is said.
* A cell that calls anything else (`OPENTEXTWIN()`, `DEFAULTEVENT()`), one that does not parse, and a shape with none, are the default.

A text box that is open is sent before the window runs any command that changes the document or leaves the drawing
area.

* That is every engine command that is not a query, and the window's `page.select`, `edit.select`, `edit.selectAll`,
  `window.backstage` and `window.tab`.
* It is sent before Save, Save As, `New`, Open, Export, and the close check ask.
* So Undo with a box open takes back the label (one undo step) and not the step before it. A page change sends the label to the page
  it was typed on, and a close finds the drawing changed.
* A query (`document.inspect`) and a view command (zoom, panels, theme, tool) leave the box open.
* Ctrl+N, Ctrl+O, Ctrl+S and Ctrl+Shift+S work from the box. The other shortcuts are the box's: Ctrl+Z in it undoes typing.
* The title carries the star while a label has been typed and not sent.

## Text boxes and the text block

These are the commands the window's Text tool and Text Block tool are made from. The reference application was never taken apart:
every rule here that a specification does not give is DiaCraft's own.

**`text.box {page, x, y, width?, height?, text?, vertical?}` adds a text box centred at (`x`, `y`)**, in paper inches, as `shape.drop`
places a shape.

* Without a size it is **1 inch by 0.25 inch**, the size of the text boxes in files. A drag gives a centre and a size.
* `text` is what `shape.set_text` accepts: the controls other than a line break and a tab, and U+FFFE and U+FFFF, are `BadParams`, and
  it holds at most 100,000 characters.
* The box goes on top, in one undo step, "Set Text". Its `ID` is above every `ID` the page has held ([](clipboard.md)).
* With Auto Size on, a box put past the page's edge grows the page by whole sheets in the same undo step, as `shape.drop` does
  ([](page.md), [](page.md)).
* The block commands do not grow the page. Auto Size is specified for a shape put or moved past the edge, no specification says a text
  block past the edge grows the page, and they move no shape's box.
* A size that is not more than 0, a place or size more than a million drawing units from the origin, and a full page are refused, and
  change nothing.

A vertical box holds `TextDirection` 1. Its size and place are the reference application's, as seen there.

* `text.box {vertical: true}` makes the same box with `TextDirection` 1 of its own, so its words run down it. The columns go from the
  right edge to the left, an East Asian letter upright and the others on their sides ([](format.md)).
* Without a size it is **0.3194 inch wide and 2.1111 inches tall**. A size given is kept as given.
* The step is the same, "Set Text".
* A box not asked to be vertical holds no `TextDirection` of its own.
* `x` and `y` are where the centre goes, as for any box. Where a *click* of the vertical tool puts the centre is the window's rule,
  below.

No specification gives a text box's cells, so they are DiaCraft's own. A text box is **a shape with no master**, holding
its own cells.

* The Text tool's grade says it makes "a box of text independent of any shape". Files hold shapes with no master as a matter of
  course, and a master would put a master in every drawing that no stencil holds.
* The cells are those of a shape made from a master: the pose cells, and `LocPinX` and `LocPinY` as the formulas written on
  creation.
* It has the seven text-block cells with the formulas a public page prints (`Width*1`, `Width*0.5` and the rest), and links to the root
  style. So its text is the root's: 12 point, black, in the middle of the block.
* It takes **fill, line and effects**, as the grade says. One `Geometry` section holds a rectangle that fills the box (`NoFill` 0,
  `NoLine` 0).
* The shape holds `FillPattern` 0 and `LinePattern` 0, so it paints nothing until a fill or a line is chosen. Then `shape.format`
  ([](format.md), [](format.md)) makes the pattern solid.
* It has the Rectangle master's four connection points, so a connector can be glued to it.
* It has no name: `NAME()` answers `Sheet.<id>`.
* It does not grow with its text, as no cell of it reads `TEXTHEIGHT` or `TEXTWIDTH`. So text longer than the box wraps to the box's
  width, and spills out of it, centred and not clipped, until a person sizes the box: `shape.resize`, or the Text Block tool's
  handles.

**`text.block {id, page?}`** (a query) says where the text block of any shape is.

* `corners` are the four corners of the block on the page, in inches, in the order of the block's own frame: (0, 0), (`width`, 0),
  (`width`, `height`), (0, `height`).
* `pin` is the block's pin on the page, the point it turns about. `width` and `height` are the block's own, in inches.
* `angle` is the cell `TxtAngle`, in degrees. `direction` is the way the text runs on the page, in degrees: `Angle` plus `TxtAngle`, or
  minus it under one flip.
* A cell found nowhere has its default formula's value, so a shape with no text cells has a block the size of the shape.

**The block's frame** is the specification's: subtract the local pin, negate x under `FlipX` and y under `FlipY`, turn by `TxtAngle`,
and add the pin.

The seven cells travel as a set, with no partial case in files.

* A shape with **none** of the seven cells, on itself, its master or a style, is given all seven before the first is changed, with
  the default formulas and their values.
* A shape that has any keeps what it has. An instance whose master holds them holds only the ones it changed.

The tool "moves ... the text area apart from the shape, which then keeps that offset". `text.block_move` moves the
block by a distance on the page.

* The distance is carried into the shape's frame: down through the groups the shape is in, then the shape's turn and flips. `TxtPinX`
  and `TxtPinY` change by it.
* A coordinate that does not change is not written, and keeps its formula. A written one is a value of its own. `BOUND` and
  `SETATREF` keep themselves.
* So the block moves with the shape when the shape moves, and a later resize of the shape leaves a pin that is a value where it was.
* A cell a `GUARD` protects is a `Failed` error, and nothing changes.
* A distance of nothing is no undo step (`changed` false).

Like [](shapes.md). `text.block_resize` gives the block a size along its own axes, with its corner at (0, 0) of its
own frame at a point of the page.

* `TxtWidth` and `TxtHeight` are written.
* The local pin is worked out again for the size given. A pin at the middle stays at the middle while `TxtLocPinX` is `TxtWidth*0.5`,
  and one that is a value stays where it is.
* `TxtPinX` and `TxtPinY` are the corner carried by the block's turn and the shape's flips. So the corner lands there, whatever the
  shape's angle, flips and `TxtAngle`.
* The shape, `TxtAngle` and the local pin's cells are not written.
* The text wraps to the block's width.
* A block that has the size and the place already is no undo step.

`TxtAngle` gives the angle. `text.block_rotate` turns the block **about its pin**.

* `TxtAngle` sets its orientation.
* `by` is a turn on the page, counterclockwise. The cell changes by it, or by its negative when the shape's picture on the page is a
  mirror image: an odd number of the shape and its groups flipped once. So the text turns as asked, and never mirrors.
* `angle` sets the cell, kept from just over -180 up to 180 degrees, as the rotate rule ([](shapes.md)) keeps `Angle`. A
  quarter turn is exact, and whole turns are no turn.
* For a native connector, the handle writes a formula that makes up for the connector's angle. An explicit local turn stores the
  numeric angle.
* In either case a `GUARD`, which files often hold there, is a `Failed` error.
* The Home tab's Rotate Text 90 degrees button is `text.block_rotate` with `by` 90. No desktop page says the direction or the steps it
  takes, so a quarter turn counterclockwise on the page is DiaCraft's own.

**Connectors and labels.** The cells of a connector's label are the cells of any shape's text block, and the commands write them.

* They are worked out again with what reads them, and nothing else is done to the route or glue during the gesture.
* When a native straight or right-angle connector reroutes, a pin that was not moved, or only turned, follows half the total path
  length.
* A dragged pin follows its fraction of the total length, and its signed distance across the leg that carries it. As the leg changes
  direction, its left side turns with it.
* A handle turn (`by`) keeps the directed heading through a move of the target. An explicit local `angle` stays relative to the
  connector's frame.
* These choices survive a native save and reopen.
* Older native drawings can store a moved pin and a local angle without saying which gesture made them. On the first move of a target,
  DiaCraft recovers a movement it can tell from the old path, and treats an explicit numeric angle as local.

The text of a member of a group that is flipped is not mirrored. The renderer and these commands cancel the
flips of the groups above a shape in its text block, about the block's local pin, as the shape's own flip is cancelled. So the block's
corners and `direction` are where the text is drawn.

### The Text tool and the Text Block tool

| Control | Sends |
|---|---|
| Text tool, the edit ends with characters in it | `text.box {page, x, y, text}` and, for a drag, `width` and `height` (all in paper inches, the middle of the box). A click on a shape sends `shape.set_text`, as the Pointer Tool's edit does |
| Text Block tool, a drag released | `text.block_move {id, dx, dy}`, `text.block_resize {id, x, y, width, height}` (the corner at (0, 0) of the block's frame, and its sides along its axes), `text.block_rotate {id, by}`. The block drawn is read from `text.block` |
| Home, Paragraph, Rotate Text | `text.block_rotate {id, by: 90}` for every shape selected (one `command.batch`, one undo step, for several) |

**The Text tool** sends `text.box` with the centre and size of the click (the default size) or of the drag.

* It sends `vertical` when it is the vertical tool (Insert, Text Box, Vertical Text Box).
* It sends `text` when it has the characters. A box sent empty and left empty would be one more shape for the person to delete. The
  box can be opened for typing before it is sent, as the text box of a label is.

**The Text Block tool** reads `text.block` for the four corners and the pin, to draw its rectangle, handles and rotation handle.

* It sends `text.block_move` with the drag's distance, and `text.block_resize` with the corner that stays and the size.
* It sends `text.block_rotate` with `by`, the change of the net angle: `direction` before and after.
* All are sent on release, one undo step each.

**A click of the vertical tool** on bare page does not centre the box on the click. The centre goes 0.1333 inch to the left of it and
0.1333 inch above it, from the place the grid snaps the click to.

* In the reference application, a click at (4, 6) put the pin at (3.8667, 6.1333).
* A drag keeps the size and the place dragged, as for the Text tool.
* The Insert tab's **Text Box** button takes the row last chosen from its arrow.

As in the reference application, the Text Box split button's own part is the row of its menu chosen last.

* Draw Horizontal Text Box turns on the Text tool, and Vertical Text Box turns on the vertical tool, once that row is chosen.
* The button's caption stays Text Box. Its icon, its accessible name and its tip follow the row.
* Only a choice in that menu moves it: not Ctrl+2, not the Home tab's Text button, and not a command.
* The choice is the window's. No cell holds it, it takes no undo step, and a drawing made in the same window keeps it.

No specification says what the vertical tool's click on a shape does.

* It types into that shape as the Text tool does, and leaves the way its text runs alone. The reference application does the same.
* While words are typed, a vertical box shows them across.
* When a selected connector's model block has no area, the Text Block tool accepts a body drag from the laid-out horizontal label. The
  rotation handle and any model resize handles come first.
* The label hit uses its text rows, and the same page transform as the renderer. A competing hit on another shape keeps its normal
  selection.

No specification says whether the tool stays on.

* The Text tool is used up by the box it opens: the Pointer Tool is back while the person types.
* The box is sent when the edit ends with characters in it (Esc, Ctrl+Enter or a click away), so a box left empty is never made.
* A click or a drag places the box on the grid, and Alt turns the grid off.
* While a box the tool opened is open, there is no shape for the formatting controls to act on.

The tool "moves, resizes and rotates the text area apart from the shape".

* With the tool on, a click selects a shape (a top-level one) and draws its block. That is the rectangle, the pin it turns about, the
  eight handles of the block's own frame, and a rotation handle above the edge that is the top of the text.
* The shape's own handles are not drawn.
* A drag of the block's body is a move, and the block's middle goes to the grid. A drag of a handle is a resize.
* A drag of the rotation handle is a turn, in the steps of the shape's own rotation handle ([](shapes.md)).
* Each is drawn from a preview while the button is down, and sent once on release.
* The tool stays on until Esc or the Pointer Tool.

## Language of text

Each run of text holds its language in the `LangID` cell of its `Character` row, and a drawing holds a default, `DocLangID`. A run with
no cell takes the drawing's language. An empty value, `x-none`, `zxx` and `none` mean no language.

**The language of runs and shapes** is `text.format {language}`.

* With `start` and `end` it writes the characters of one shape. The runs at the ends of the range are split, and each run made keeps
  the other cells of the run it came from.
* Without a range it writes every run of each shape, and a row that a master gives becomes the shape's own.
* A shape with no text is given row 0, so text typed into it takes the language.
* A program may write `x-none`. One call is one undo step.

**Do not check spelling** is `text.format {no_proofing}`.

* It writes `NoProofing` 1 or 0 on each shape named, as a cell of the shape, and never changes a `LangID`.
* The cell is for the whole shape, so a range names its shape.
* The spelling check leaves such a shape out.

**The drawing's language** is `document.language {language}`.

* It writes `DocLangID` and the core properties' language together, and rewrites no run and no style.
* No language is refused. The same language again is no undo step.

**A drawing a person makes** takes the person's preferred editing language, the first of `[language] editing`, as `DocLangID`, the core
language and the root style's `LangID`.

* This holds for the blank drawing and a sample.
* A drawing made from a template keeps the template's languages, and a template that states none takes the preferred language.
* A run with no profile (`DIACRAFT_NO_PREFS`) makes the blank drawing in `en-US`.
* Nothing else of the person's settings goes into a drawing.

**The editing languages** are the person's own setting (`[language] editing`), the first the preferred one.

* `language.editing {languages}` replaces the list: at least one, at most 32, none twice, never `x-none`. Without `languages` it only
  tells them.
* It is no undo step, and changes no drawing. A program that keeps settings saves what it changed.

**A drawing that states no language** (no `DocLangID` and no core language) is read in the preferred editing language, and in `en-US`
for a program with no profile. The renderer, the formula measure and the queries read it so.

**`language.list`** lists every language of the table, the person's editing languages, and the languages the drawing holds.

* The editing languages come first, then the rest by English name.
* `proofing` is `ready`, `loading`, `missing` or `unreadable`. The `source` of a ready one is `built-in`, `shipped`, `system` or
  `added`.
* The dictionaries of the editing languages and of the drawing are read, and the others are not. No language has neither.
* `filter` keeps the entries whose tag or name holds the words, and `in_document` keeps the drawing's own.

**`language.at`** answers for the caret (`start` equal to `end`: the run before it), a range, the shapes named, or, with no `ids`, the
drawing.

* `language` is a tag, `x-none` or `mixed`.
* `first` is the language of the first run read, which the status bar names.
* `no_proofing` is `true`, `false`, `mixed`, or `null` for the drawing.
* A very long text is read as far as 100,000 runs, and `cut` says so.

**`language.kinds`** tells which groups of controls a received drawing needs.

* `asian` is East Asian text, or a `TextDirection` or `AsianFont` away from its default.
* `complex` is complex-script text, or a `ComplexScriptFont` away from its default.
* `rtl` is right-to-left text, or a paragraph `Flags` away from its default.
* A face that is empty, 0 or the theme's (`THEMEVAL`) is at its default.
* The drawing is read once for each change, up to 1,000,000 characters.

**`LANGUAGE(tag or number)`** in a formula gives the LCID number of the tag, from the same table, in any case. So `LANGUAGE("en-us")`
and `LANGUAGE("en-US")` are 1033. A tag with no number there is `#VALUE!`.

## Spelling

The check reads every shape's text on every page: the foreground pages, then the background pages, shapes back to front, and a group
before its members.

* It reads no master, Shape Data, comment, page name, layer name or cell.
* A shape with `NoProofing`, `HideText` or all its layers hidden is left out.
* A shape with `LockTextEdit`, or on a locked layer, is read and not edited.
* A shape that shows its master's text is read as its own.

**What is flagged.** A word no dictionary of its run's language knows, and a word written twice.

* Words in capitals, words with numbers, and web, mail and file addresses are skipped, unless that is turned off.
* East Asian letters are never checked, except Hangul in a run whose language is Korean.
* A word over 64 characters is skipped, and a text past a million characters is checked up to there.
* A paragraph over 64 KiB is checked in pieces.
* A field splits the word it stands in.

**Languages with no dictionary.** Their runs are never flagged. The answer names them in `unchecked`. `x-none` runs are not
named.

**`spelling.next {from?, until?, budget?, suggestions?}`** finds the next one.

* A position is `{page, id, at, nth, page_index, wrapped}`. `at` counts characters of the shape's text, as `shape.set_text` does.
* The call reads at most `budget` bytes of text (64 KiB to 16 MiB, 1 MiB by default) and 50,000 shapes, then answers `more`.
* Give `resume` back as `from`, and `until` as `until`. With no `until`, the walk starts afresh, and ends where it began.
* A shape gone from under a position resumes at the start of its page.
* The end answers `done: true`.

**`spelling.check {ids?, page?, max?, budget?, from?, suggestions?}`** lists findings: at most 10,000, and 1,000 a shape.
**`spelling.check_text {text, language? or spans?, suggestions?}`** proofs a program's text before it writes it, at most 1,000,000
characters. **`spelling.suggest {word, language?, max?}`** suggests.

**Change and Delete** name the word they expect at `start` to `end`. So a text that changed under it is refused, and nothing is
written.

* Change is one undo step, and so is Delete, which takes a repeated word with the white space before it.
* A shape with `LockTextEdit`, or on a locked layer, refuses both.

**`spelling.change_all {word, to, language?, resume?, until?}`** changes every whole word that is `word`, in any case, in one undo step.

* Each replacement takes the case of what it replaces: all capitals, a first capital, or as given.
* It searches text, so a word in capitals changes too.

**`spelling.delete_all {word, resume?, until?}`** deletes every repeat of the word.

* A `resume` or `until` position of `spelling.next` comes back moved to where the text has it after the change, so a walk goes on from
  the right character.
* Both refuse whole past 65,536 occurrences, 4,096 shapes or 256 MiB of text.
* Shapes on locked layers are left, counted in `locked`, and said in `says`.

**Ignore** (`spelling.ignore {page?, id, nth?, start, end, word}`) passes over one place: a misspelled or repeated word of one shape,
kept with the 24 characters of its paragraph before and after it.

* `spelling.next`, `spelling.check` and an open editor do not stop at it or mark it again, until another drawing is made or opened.
* Text typed next to it, or a different word there, makes it a finding again.
* It is not saved, and is no undo step. It may be asked of a shape locked for text editing. At most 10,000 places are kept.
* `spelling.ignored` counts them in `places`.

**Ignore All** (`spelling.ignore_all {word}`) is the drawing's too, and passes the word everywhere.

**The person's settings**.

* `dictionary.list`, `words`, `add_word`, `remove_word`, `new`, `attach`, `detach`, `set_default`, `set_language` and `clear` keep
  several word lists, one the default. The first Add makes `Custom.dic`.
* A dictionary tied to `en` serves `en-US` and `en-GB`, and one tied to `en-US` only `en-US`.
* `proofing.options` turns `check_as_you_type`, `hide_errors`, `ignore_uppercase`, `ignore_numbers`, `ignore_internet`,
  `flag_repeated` and `main_dictionary_only`. Grammar is not offered.
* Each answer names what changed, and says `saved: false` with `save_error` when it could not be kept.
* Nothing of them goes into a drawing. A batch refuses each command that changes them ([](README.md)).

**Dictionaries.**

* `language.dictionaries` shows the folders, what was found, and what is loaded.
* `language.add_dictionary {aff, dic}` or `{file}` (a `.zip` or `.oxt`) copies a Hunspell pair into the person's folder.
  `language.remove_dictionary {language}` removes one the person added.
* The answer of an add names `added`, the `folder`, and where the dictionary is `kept` (`folder`).
* The browser keeps no folder. There the pair is given to the check as bytes, used at once, and kept until the page is closed: `kept`
  is `visit`, and `folder` is null. `language.remove_dictionary` takes out one added in the same visit.
* A run with no settings and no browser has no folder.
* Where automation is kept to folders, both need a write grant for that folder.
* English is built into the desktop programs. The browser version fetches the English dictionaries from its site, and hands them to
  the check.

**The host.** A program gives the session the person's settings, and saves what a command changes: at once, or later from the changes
the session holds.

**The window** marks a misspelled word while its text is edited, and nowhere else.

* It asks for the text as it will be once it is sent, in the languages of its runs. No command is added.
* The check reads about 64 KiB a frame, and never waits for a dictionary.
* The rows of a marked word on the editor's menu run `spelling.suggest`, `spelling.ignore_all` and `dictionary.add_word`. The last two
  leave the editor open.
* A suggestion and Delete Repeated Word change the editor's own text, so they are part of its one `shape.set_text` when the edit ends.
* `proofing.options` `check_as_you_type` false, or `hide_errors` true, turns the marks off.

**The Spelling window** (`window.spelling`, F7; `window.spellingAct`) walks `spelling.next`, and every button sends one command of this
section.

* The shape of a word is open for reading only, with the word selected.
* Options opens `window.proofingOptions`, and its Custom Dictionaries button opens `window.customDictionaries`. Both change the person's
  settings only.

## Find and Replace

`edit.find` and `edit.replace` are Home > Editing > Find > Find... and Replace.... The window's two dialogs run them (`window.find`). A
program calls them straight, and neither opens a dialog.

**What matches.** `what` is literal text of 1 to 1,024 characters, with four special characters, the ones the Special list
names.

* `^t` is a tab, and `^l` a manual line break (U+2028). A line feed ends a paragraph, and is an ordinary character here.
* `^-` is an optional hyphen (U+00AD), and `^?` any one character.
* `^^` is a caret. A caret before any other character is a caret.
* **The spelling of the four is DiaCraft's own**: the specification names the characters, and not what is typed for them.
* A match is a run of characters that the pattern's equal one for one, so its length is the pattern's. Matches never overlap.
* **Match case** compares the characters as stored, whatever caps formatting shows. Without it a character equals its lower case,
  when that is a single character.
* **Whole words** needs a match not to touch a word character (a letter, a digit or `_`) on either side. So `for` is in `for`, and
  not in `forest`.
* Match character width and Match Kana type, listed for Japanese text, are **not built**. The window has no Regional option for Kana,
  which shows them.

**Where it looks.** `in` is any of `text`, `shape_data`, `shape_name` and `user_cell`: Shape text, Shape data, Shape name and
User-defined cell. It is **`["text"]` by default**, which is DiaCraft's own.

* *Shape text* is what the shape's text block shows, a field's result in place: a date field is found by its date.
* **A shape with no `Text` of its own shows its master shape's** ([](#the-text-of-a-shape)), an instance and a member of
  one alike. So a label that a stencil's master gives is found on every shape that shows it, once for each.
* `start` and `end` count the characters of that text. A shape with an empty `Text` of its own shows none.
* A master is not searched: what is found is what a shape of a page shows.
* Text that `HideText` hides is still the shape's text, and is searched and replaced, as it is copied.
* *Shape name* is the shape's `Name`, or its `NameU` with no `Name`.
* *Shape data* and *user cell* are the `Value` cell of each row of the `Property` and `User` sections, as the shape and its master
  together have it. The labels are not searched. So a row the master gives is found on each instance.
* A cell is a place when it holds text, and a number is found as its text.
* A cell a formula works out is searched by its saved value, and, with no value saved, by what the formula works out to. The formula's
  own words are not searched, and a formula that gives nothing is no place.
* A match is told by its **place** (`text`, `shape_data`, `shape_name`, `user_cell`), its `row` for the last two, and `start` and `end`
  in characters of the text the place shows. It gives the shape's name, and a `context` of twenty characters either side, made safe to
  show.
* A shape that is a guide, or is deleted from its master, is not searched.
* **A section of rows with more than 20,000 rows in a shape is not read.** Its rows are charged, and the answer's `unread` counts such
  sections, so nothing is dropped without being said.

**Scope, order and Find Next.** `scope` is one of three:

* `selection`: the shapes in `ids` on `page`, and every member of a group among them;
* `page`: the page named, else the first that holds all of `ids`, else the first;
* `all`: every page, in the document's order.

The order is document order: pages in the order they are numbered ([](page.md): the foreground pages, then the background
pages). On a page a group comes before its members, and in a shape its name, its text, its shape data rows and its user rows.

* **`after: {page, id, place, row, offset}`** starts the list at the first match after the characters before `offset` in that place.
* **`wrap`** (true by default) goes on from the start of the scope up to the place when the end is reached (`wrapped`).
* Find Next is `after` the end of the last match, with a `limit` of 1.
* A place whose shape is not in the scope is no place: the list starts at the start.
* `limit` is 1 to 10,000 (100 by default), and `truncated` says there are more.
* `edit.find` is a query: it is not journaled, and changes nothing.

**Replace.** `edit.replace` replaces every match of the scope, or with **`at: {page, id, place, row, start, end}`** only that
one, which must still be a match. The error says so in words, and changes nothing.

* It is **one undo step** (`Replace All`, or `Replace` for one), and none when nothing changed.
* A text is rewritten in **one pass** over its parts. The characters outside the matches stay in their runs, and the text replacing a
  match joins the run of the match's first character.
* A match across runs takes the characters of the later runs out of them, and every marker and field stays
  ([](#the-text-of-a-shape)).
* **A shape that shows its master's text takes it as its own** when a match in it is replaced. That is a `Text` made of
  the master's parts with the change in them, which the same undo takes back.
* The master, and the other shapes that show its text, are not written. A shape with nothing replaced (no match, only matches that
  are left, or a locked layer) goes on showing the master's.
* With no part left, it holds an empty `Text` of its own.
* The ODF data of the text goes with it, as `shape.set_text`'s range does.
* A name's `Name` (and `NameU` when it was the same) takes the name replaced into it, checked as `shape.rename` checks one
  ([Names](shapes.md#names-and-the-drawing-explorer)). It is a rename: a formula or a link that read the shape by its name reads it by
  `Sheet.<ID>`, and a formula that reads its name (`NAME()`) is worked out again.
* A cell is rewritten as it is kept: a quoted-string formula stays one with the string replaced in it, and a constant stays a constant.

**A match is left, and listed with why in `skipped`** (the first 100; `skipped_total` is exact), when:

* it touches what a field shows, its cell is worked out by a formula, or a `GUARD` protects its cell;
* the result is not allowed there. That is an empty name, a control character or a name past 255 characters. It is also a name
  another shape of its level holds or that reads as `Sheet.<number>` of another shape, or a constant cell of text that would read as
  a number;
* the text would be more than 100,000 characters and longer than it was. A shorter text is always allowed, and the text of the whole
  replacement is within its budget.

What reads a changed text or cell (`SHAPETEXT(TheText)`, a reference to a user cell) is worked out again for the page, once. The text of
`with` is checked as the text of a shape is (no control character but a tab and a line feed), and may be empty.

* The Replace dialog replaces **shape text** alone, as the dialog lists no place. The command takes all four.
* **A shape on a locked layer is passed over**. Every match of it is left, with the reason that its shape is on
  a locked layer, and counted in `locked` as well as in `skipped_total`.
* That holds whatever the scope: a page, the drawing, or a selection that holds a group, whose members go each by its own list.
* One match given by `at` on such a shape is refused in words. `edit.find` still finds them.
* The Replace dialog's line tells them apart: `Replaced 1 match. 2 matches on locked layers left.`

**The work.** Every search and every replacement is charged to one budget of **2^29 steps** before it is done. Past it, it is
refused in words, with the way out:

```text
the search is too large to finish
```

* A step is charged for each character passed or compared. A text that is plain and matches case is charged a step for each byte.
* 8 steps are charged for each shape passed, and 400 for each row of shape data, counted over the shape, its master and the styles
  before any is merged.
* One step is charged for each part of a master's text, markers included, for each shape that shows it. One reader of the document
  maps each master once for a search or a replacement, however many shapes ask.
* So a pattern and a text made to be slow (a thousand characters of `a` and a `b`, against ten megabytes of `a`) cost what they are
  charged, and no more.
* A listing is at most 10,000 matches, and a Replace All at most 1,000,000. Every match counts, those that are left as well as those
  replaced.
* The contexts of a long text's matches are made in one pass over it.

**A replacement writes at most 64 MiB of text in all.**

* Each text, name and cell is held to a text's longest, 100,000 characters, which is no cap on the drawing: 76,000 shapes by a long
  `with` is 76,000 times that.
* The process's memory budget is judged after the edit has made its copy. So the plan charges the bytes of every text it will make
  **before it makes it**, and is refused in words past the budget, with nothing changed.
* The charge is an upper bound: the whole text a match is in, `with` once for each match, and the plan's own. For a text a shape takes
  from its master it adds the list of its parts and the markup a part keeps.
* `with` is at most 100,000 characters, a text's longest.
* A walk goes no deeper than the model allows, and visits at most a page's cap of shapes.
* The budget includes the text parts and kept markup copied for each changed shape. If they exceed the budget, the drawing stays as it
  was: try replacing in a selection, or on one page.

**The dialogs.** Home > Editing > Find has **Find...** and **Replace...**.

* Ctrl+F is Find, which is DiaCraft's own: the specification names no key for Find. It gives Alt+H, FD, R for Replace, and Ctrl+H is
  Flip Horizontal, so Replace has no key of its own.
* **Both are non-modal**: a floating window over the drawing area that does not shade the window or take its keys and pointer. It has a
  close button, Escape in its box, and `window.find {close: true}` to close it.
* Find what keeps the earlier searches (the button beside it), and Special inserts the four characters.
* The scope is Selection (enabled when shapes are selected), Current page (the default) or All pages.
* The Find dialog has the four places, and the options Match case and Find whole words only.
* A **Found in** line says where the match is (the text block, the shape name, the data row or the user-defined cell, with the shape
  and its page), and what a button did or why it could not.
* **Find Next** runs `edit.find` from the match the dialog is at. Then it shows its page (`page.select`), selects its shape
  (`edit.select`), and moves the view to it when it is out of sight.
* **Replace** replaces the match the dialog is at, and goes on to the next. With no match to be at, it finds one first.
* **Replace All** is one `edit.replace`. Enter in Find what is Find Next.
* `window.find` (`mode`, `what`, `with`, `scope`, `in`, `match_case`, `whole_words`, `action`, `close`) opens it, sets its boxes, and
  does what a button does, for a program. Its state is `find` in the window state.

**Not built.**

* Match character width and Match Kana type.
* Replacing in names, shape data and user-defined cells is the command's, and not the Replace dialog's.
* The data rows' labels and prompts are not searched. There are no regular expressions: the specification lists none.
* There is no Find in text being edited: a text box that is open is searched as the drawing holds it.
* The master's text of a member that an instance does not list is not searched, as such a member has no `ID` on the page. That is a
  drop of a master of more than 5,000 descendants ([](stencils.md)).
* Replace does not read `LockTextEdit`.
