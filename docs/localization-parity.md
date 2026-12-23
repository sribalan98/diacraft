# Localization parity

> **Last reviewed:** 2026-12-17

This page says which parts of DiaCraft are translated, and into which languages. The target is the reference app's desktop
edition. The reference app was never taken apart: what it does comes from public documentation and public sample files. The
files DiaCraft writes are tested by opening them in the reference app, in LibreOffice Draw and in draw.io.

**Headline:** English is the default (measured). Seven other languages translate part of the window (measured: a test holds
every catalog to the full list of texts of the translated parts). The languages of the reference app are not compared.

## Languages

| Language | Catalog | Status |
|---|---|---|
| English | Source language | Default and fallback |
| Danish | [catalog](../i18n/app/locales/da/diacraft.tsv), [style note](translating.md#danish-style-note), [glossary](../i18n/app/locales/da/glossary.tsv) | Partial |
| French | [catalog](../i18n/app/locales/fr/diacraft.tsv), [style note](translating.md#french-style-note), [glossary](../i18n/app/locales/fr/glossary.tsv) | Partial |
| German | [catalog](../i18n/app/locales/de/diacraft.tsv), [style note](translating.md#german-style-note), [glossary](../i18n/app/locales/de/glossary.tsv) | Partial |
| Italian | [catalog](../i18n/app/locales/it/diacraft.tsv), [style note](translating.md#italian-style-note), [glossary](../i18n/app/locales/it/glossary.tsv) | Partial |
| Portuguese (Brazil) | [catalog](../i18n/app/locales/pt-br/diacraft.tsv), [style note](translating.md#brazilian-portuguese-style-note), [glossary](../i18n/app/locales/pt-br/glossary.tsv) | Partial |
| Spanish | [catalog](../i18n/app/locales/es/diacraft.tsv), [style note](translating.md#spanish-style-note), [glossary](../i18n/app/locales/es/glossary.tsv) | Partial |
| Swedish | [catalog](../i18n/app/locales/sv/diacraft.tsv), [style note](translating.md#swedish-style-note), [glossary](../i18n/app/locales/sv/glossary.tsv) | Partial |

Each of the seven translates the same parts of the window:

- the ribbon, the mini toolbar and the right-click menu of the drawing, with the spelling rows of an open text's menu;
- the line under an open text that says a spelling dictionary is loading;
- the frame of the Options dialog and its Language and Proofing pages;
- the Spelling and Custom Dictionaries windows;
- the Distribute Shapes, Move Shapes and Array Shapes dialogs.

The rest of the window, the command line, the help topics and the website are in English.

## Interface language

- **File, Options, Language** lists **Use the system's language** under **Display language**, and each language by its own name.
  OK applies the choice at once, on the desktop and in the browser, and keeps it with the settings (`[interface] language`).
- The first choice follows the system. A system in any Portuguese gets Brazilian Portuguese. A system in no offered language
  gets English.
- The command `window.displayLanguage {code}` does the same for a program. For one run, `--lang <code>`, `DIACRAFT_LANG` and,
  in the browser, `?lang=<code>` choose a language without saving it.
- **Regional format** chooses whether the dates of print headers and footers follow the system or the display language
  (`window.regionalFormat`).
- The display language changes no document text and no editing language.

## Catalogs

- A catalog is `i18n/app/locales/<code>/diacraft.tsv`: UTF-8 rows of a context, the English text and the translation, separated
  by tabs. `i18n/languages.toml` lists the languages.
- A label with no row shows in English.
- Each catalog has a row for every row of the [list of the texts](../i18n/app/source.tsv). A test holds it so, and another checks
  that the window's faces have a glyph for each character. `cargo xtask i18n report` says which rows a catalog lacks.
- [Translating](translating.md) says how to correct a translation.

## Document language and help

- DiaCraft edits right-to-left text.
- It reads and writes the language tags of text runs in VSDX, `.odg` and `.diacraft` files.
- It takes the editing language from the system at the first start.
- It checks spelling while text is edited and in the Spelling window (F7). Programs check spelling by command. [Gaps](gaps.md)
  says what the check leaves out.
- The help is in English: the Help pane, ScreenTips, F1 help, the title bar's search and the Help tab.
- A printed header or footer writes its date and time in the formats of the system's region, from CLDR's data. A date in the
  Shape Data window is written in the US form.
