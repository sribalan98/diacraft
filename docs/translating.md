# Translations of DiaCraft

This page says how to correct a translation, how to see the correction before it is built in, and how each language is written.

## Where the words are

Each language has a catalog: `i18n/app/locales/<code>/diacraft.tsv`. [`i18n/README.md`](../i18n/README.md) says what a row holds. The languages are listed in `i18n/languages.toml`.

An AI model wrote the translations. The ribbon, the mini toolbar, the right-click menu of the drawing, the Language and Proofing pages of Options and some dialogs are translated; the rest of the window is English. Corrections are welcome.

Each language has a style note on this page and a glossary beside its catalog, `glossary.tsv`. The note says how the language is written, and the glossary gives the word for each core term, with the reason.

## One English text, two meanings

A row is found by its context and its English text. Most rows of the ribbon have the context `ribbon`. An English text that means two things has a second row, in a context that names the place:

| Context | The place | Texts |
|---|---|---|
| `ribbon.bullet` | The Bullets menu | None |
| `ribbon.data-graphic` | The menus of a data graphic | Callout, Center |
| `ribbon.fill` | The patterns of a fill | Grid, Solid |
| `ribbon.font` | The box of the font size | Size |
| `ribbon.group` | The name of a group | Design |
| `ribbon.tab` | The name of a tab | Insert |
| `ribbon.tool` | A drawing tool | Line |

The [list of the texts](../i18n/app/source.tsv) has a note in its fourth column for each of these rows and for other words that need one: read it before you choose a word. A row with no context belongs to a dialog.

Each catalog has a row for every row of the list. `cargo xtask i18n report` says which rows a catalog lacks, and which rows it holds that the list has not.

`cargo xtask brands` reads every catalog. A translation holds no product name that it refuses, but `draw.io` where the English text of its row has it.

## See a correction before it is built in

1. Make a folder with a folder for your language inside it, for example `my-translation/de/`.
2. Put a file named `diacraft.tsv` in it with the rows you want to change, as they should read.
3. Start DiaCraft with the variable `DIACRAFT_I18N_DIR` set to the folder.
4. Choose the language in File, Options, Language.

Your rows replace the built-in ones. The rows you do not have stay. A catalog past 2 MiB is not used, a row past 16 KiB is left out, and what is wrong goes to the log. This is a feature of the desktop app.

## Send the correction

Open an issue or a pull request at the [public repository](https://github.com/intergrado/diacraft) with the file, or the rows you changed, and say which language. Keep every row's English text as it is: it is the row's key.

## Rules for every language

A row and its correction follow the style note of the language below and its glossary.

- **One term, one word.** A term of the glossary is written the same way in every row. A new term is chosen from the meaning of
  the English text, never from another program's translation, and goes into the glossary with its reason.
- **Names stay as written:** DiaCraft, ShapeSheet, the names of other programs and products, file types, font names, and cell and
  function names.
- **A plain word for a part of the window.** Where another program coined a name for its own part, describe the part in plain
  words.
- **Capitals.** Only the first word of a label and proper names take a capital, unless the language's spelling asks for more.
- **Three dots.** A command that opens a dialog keeps the three dots of the English text, with no space before them.
- **Full stops.** A sentence ends with one, and a label has none.
- **`&`** is written as the language's word for "and".
- **A reason after a name**, or why a control is off, starts in lower case and has no full stop, as the English text does.
- **Measurements** keep the form the window's boxes read in every language: a point for decimals and the unit as DiaCraft writes
  it (`2.5 mm`, `0.25 in`, `1 1/2 pt`, `90°`).
- **Length.** A label that is cut or pushes a control off the ribbon is shortened in the catalog, by a shorter wording or the
  shorter of two right words. Never cut a word, never abbreviate with a full stop, and never change the layout for one language.

## Brazilian Portuguese style note

### Words

- **Brazilian words.** Write what people in Brazil say at a computer: `arquivo`, `salvar`, `excluir`, `tela`, `usuário`, `grade`.
  The European words are wrong here: `ficheiro`, `guardar`, `eliminar`, `ecrã`, `utilizador`, `grelha`.
- **Diagram words.** `forma` (shape), `conector`, `fluxograma`, `organograma`, `raia` (swimlane), `camada` (layer), `modelo`
  (template), `desenho` (drawing).
- **English words that stay.** Common usage keeps `software`, `mouse`, `zoom`, `link`, `layout`, `design`, `feedback`, `online`,
  `site`, `e-mail` and `backup`, with no italics and no quotation marks.
- **Borrowed words with a Portuguese spelling** take it: `hiperlink`, `contêiner`, `estêncil` (plural `estênceis`), `ícone`,
  `macro`.
- The ribbon is `barra de comandos`.

### Tone

- Speak to the person as `você`, most often left unsaid: `Selecione uma forma`. Never `tu`, `o senhor` or `a senhora`.
- Be direct and neutral. No `por favor`, no exclamation mark, no joke.
- Do not give the person a gender: `Selecione uma forma`, not `Você está pronto`.

### The form of each kind of text

| Text | Form | Example |
|---|---|---|
| A command: a button, a menu row, a check box | The infinitive | `Colar`, `Enviar para trás`, `Mostrar grade` |
| A tab, a group, a pane, a window, a gallery | A noun | `Área de transferência`, `Estilos de forma` |
| An instruction or a hint in a box | The imperative of `você` | `Selecione uma forma para dar um estilo a ela.` |
| A state | A short phrase with no verb where it reads well | `Revisão de texto pronta` |
| A reason in brackets after a name | Lower case, no period | `(nenhum documento aberto)` |
| A choice in a list | A noun or an adjective | `Paisagem`, `Tracejado` |

An adjective agrees with the noun of its list: `Sombra`, so `Centralizada`. A row that serves lists of both genders takes the
masculine, which reads as the level or the kind: `Baixo`, `Médio`. A word whose two places want two forms has a row for each:
`Nenhum` for no bullet, `Nenhuma` for no line end.

### Capital letters and punctuation

- Labels take capitals as in `Colar especial...` and `Enviar para trás`: Portuguese writes no capital on each word of a title. An
  English text that begins in lower case stays in lower case.
- The name of a window or a pane keeps its capital inside a label: `Janela Dados da forma`, `Opções de Colar`. Languages, months
  and days of the week are in lower case.
- No space before `:`, `;`, `?`, `!`, `%` or `°`. One space after a comma or a colon.
- Quotation marks are the curved double ones, `“Raia”`; inside them, the single ones, `‘ ’`. `&` is `e`: `Régua e grade`.
- A slash joins two choices with no spaces: `Mostrar/ocultar subordinados`. A name that is only such a pair cannot break over two
  lines, so the name of a group takes `ou`: `Mostrar ou ocultar`.
- No abbreviation with a period (`Config.`). Units are the only short forms.

### Numbers, units and dates

- A count or a share is written the Brazilian way: a comma for decimals, a point for thousands, `%` joined to the number
  (`1.000`, `12,5%`).
- A date is day, month, year: `15/12/2026`, `15 de dezembro de 2026`. The clock has 24 hours: `14:30`.

### When a label is too long

Portuguese runs about a quarter longer than English: drop an article, or take the shorter of two words the glossary allows. The
row of an editing language in Options, Language is the tightest place. The language's name, `(preferido)` and the state of
proofing share one line, so a state is as short as the English one (`Revisão de texto: do sistema`, `Erro ao ler o dicionário`).
A word that the place already says is left out: under the heading `Distribuição horizontal` a button is `Espaços iguais` and
`Centros`, with no word for the direction.

## Danish style note

The note describes common Danish usage. No other program's Danish text was read.

### Words

- **Everyday words.** The rows use the words people say: "fil", "side", "figur", "tegning", "lag", "skrifttype", "udklipsholder".
- **English words that stay.** Danish keeps "design", "layout", "link", "zoom", "feedback", "support" and "online". "Makro" and
  "ikon" take the Danish spelling.
- **Names of keys** stay as the English text writes them.
- **One text, two places.** Most English texts have one row, and its Danish text fits every place the ribbon shows it. A text that
  needs two Danish words has a row for each place: "Centrér" is the command and "Midt" is the place between left and right.

### Form

| Point | Rule | Example |
|---|---|---|
| Address | The reader is "du", in lower case. Wording that addresses nobody is better. | "tilføjet af dig" |
| A command | A button or a menu row that does something is an imperative. | "Markér alt" |
| A name | A tab, a group, a gallery, a pane or a choice is a noun or an adjective. | "Sideopsætning", "Lodret" |
| A verb in -ere | Its imperative takes é. The mark tells "Gruppér" from the noun "grupper". | "Kopiér", "Formatér figur" |
| Capitals | As for every language. | "Justér tekst" |
| Compounds | A compound is one word. A hyphen joins a name, an abbreviation or a number to a Danish word. | "baggrundsside", "CAD-tegning", "3D-rotation" |
| `&`, three dots | As for every language. | "Lineal og gitter", "Erstat..." |
| Quotation marks | The marks of the English text stay. | "Indsæt 'Svømmebane' før" |
| Full stop, reasons | As for every language. | "Tegningen har intet regelsæt.", "markér en figur" |

### Numbers, units and dates

| Kind | Rule | Example |
|---|---|---|
| Percent | A space stands before the sign. | "25 %" |
| Degrees | No space stands before the sign. | "90°" |
| Other numbers | A comma marks decimals and a point marks thousands. | "1.234,5" |
| Dates | The day comes first, then the month and the year. | "15. december 2026", "15.12.2026" |

## French style note

The language is the French of France, in words that readers in Belgium, Switzerland and Canada also use. The words are those of
everyday office work: no slang, and no English word where French has a common one.

| Subject | Rule | Example |
|---|---|---|
| Address | `vous`, never `tu`. A sentence that tells the person what to do is in the imperative, with no "veuillez". | Sélectionnez une forme pour lui donner un style. |
| A command | The infinitive, with the article of the thing it acts on. | Coller, Insérer une image, Fermer la fenêtre |
| A thing or a place | A tab, pane, window, gallery, heading or feature is a noun with no article. A feature's own name inside a longer label keeps its capital. | Insertion, Presse-papiers, Volet Commentaires |
| A group of the ribbon | A noun, or the infinitive when the group is named by what its buttons do. | Police, Organiser |
| A choice in a list | A noun or an adjective. An adjective agrees with the noun the list is about. | Paysage; Horizontale (orientation) |
| Capitals | Capitals keep their accents. | À propos de DiaCraft, Édition |
| `:` `;` `?` `!` `%` | A no-break space (U+00A0) before the mark. The narrow no-break space is not used: the window's typeface has no glyph for it. | Champ : {name}, 25 % |
| Quotation marks | « and », each with a no-break space inside. | Insérer « Couloir » avant |
| Apostrophe | The typographic one (U+2019). | Jeu d’icônes |
| `&` | Written "et". | Règle et grille |
| Numbers in a sentence | A decimal comma. Thousands take a no-break space from five digits. | 1,5 and 10 000 |
| Dates | Day, month in lower case, year. The short form is day/month/year. | 15 décembre 2026, 15/12/2026 |
| Keys | As a French keyboard labels them. | Échap |
| Names with parts | The general word first, then the parts with commas. | Triangle, base creusée, vide |
| Words kept in English | Names of products, formats and programming interfaces. "Zoom", "macro" and "design" are French words. | DiaCraft, ShapeSheet |
| Length | The short everyday word. | Synonymes |
| One row, several places | A row may serve a group and a button. The form that fits the place seen most wins. A text that needs two forms has a row for each place. | Insertion (the tab), Insérer (a button) |

## German style note

### Words

- **Use the everyday German word** where German has one: `Form` for a shape, `Schablone` for a stencil, `Ebene` for a layer,
  `Verbinder` for a connector, `Zwischenablage` for the clipboard.
- **Keep the English words that German speakers use themselves:** Layout, Container, Link, Hyperlink, Icon, Zoom, Code, Feedback,
  Support, Workflow, Tooltip, Add-In, Add-On, Master. Unit symbols stay as they are.
- **One term each.** `Ausrichten` is to align and `Einrasten` is to snap. `Stil` is a style, `Design` is a theme and `Entwurf` is
  the Design tab.
- **Plain descriptions** of parts that another program named: `Befehlsleiste` for the ribbon, `Textprüfung` for proofing.

### Form of each kind of text

| Text | Form | Example |
|---|---|---|
| A command, a button, a row of a menu | The object first and the verb last, in the infinitive | `Text bearbeiten`, `Seite einrichten` |
| A command that only says where a thing goes | The direction alone | `In den Vordergrund`, `Nach vorn` |
| A group, a gallery, a pane, a tab | A noun, or the infinitive of what the group does | `Zwischenablage`, `Formstile`, `Anordnen` |
| A check box | The thing it shows, or an infinitive | `Lineal`, `Seitenumbrüche vermeiden` |
| A choice of a list | A noun or an adverb, with no article | `Hochformat`, `Von links nach rechts` |
| A sentence to the person | `Sie`, never `du` | `Wählen Sie eine Form aus, um ihr einen Stil zu geben.` |
| A state | A short clause with no pronoun | `Schriftarten werden geladen` |
| Why a control is off, a fragment in lower case in English | An infinitive phrase or a clause, lower case but for its nouns | `zuerst ein Design anwenden` |

### Spelling and punctuation

- **Capital letters as German spelling has them:** the first word and every noun. English title case is not copied:
  `Am Raster einrasten`, not `Am Raster Einrasten`.
- **A compound is one word:** `Seitenumbrüche`, `Datengrafik`. A hyphen joins a name, a number or an abbreviation to the word:
  `ShapeSheet-Entwurf`, `3D-Drehung`, `CAD-Zeichnung`.
- **`&` is `und`.** A choice of two takes a slash and the shared part once: `Ein-/Ausblenden`.
- **Quotation marks are `„` and `“`.** A colon and a semicolon take no space before them.
- **Spelling follows the current rules:** `ä`, `ö`, `ü` and `ß` are written out, `dass` and `Paragraf` as the reform has them.

### Numbers, units and dates

- **A space stands between a number and the per cent sign:** `25 %`. A degree sign follows its number with no space: `90°`.
- **Dates follow the regional format.** A date written out in a text is day, month, year: `15.12.2026`.
- German words are longer than English ones, so the length rule for every language matters most here.

## Italian style note

| Subject | Rule | Example |
|---|---|---|
| Everyday words | Use the word an Italian speaker uses for the thing in a drawing program. | `forma`, `disegno`, `livello`, `sfondo`, `sfumatura` |
| English words kept | Keep the words that Italian usage keeps in English. They take no plural ending. | `file`, `font`, `link`, `layout`, `zoom`, `report`, `macro`, `stencil`, `software` |
| Names | Product and format names stay as written. | DiaCraft, ShapeSheet, SharePoint, Visual Basic |
| Address | Speak to the person as `tu`. Never use `Lei` or `voi`. A sentence that states a fact stays impersonal. | `Seleziona una forma per darle uno stile.` |
| Commands | A button or a menu item that does something is a verb in the imperative of `tu`. | `Incolla`, `Raggruppa`, `Porta in primo piano` |
| Names of places | A group, a pane, a gallery or a window is a noun with no article. Leave out a preposition where the label stays clear. | `Appunti`, `Stili forma`, `Formato contenitore` |
| Capitals | A window's own name keeps its capital after `Finestra` or `Riquadro`. | `Incolla speciale...`, `Finestra Dati forma` |
| Agreement | An adjective agrees with the noun it stands for, also when only the menu names that noun. | `Scostata in basso` (for `ombra`), `Basso` (for `abbellimento`) |
| Places | Say where with a preposition, not with a noun. | `A sinistra`, `Al centro`, `In alto`, `In mezzo` |
| Accents | Write accented letters as letters, never with an apostrophe after the vowel. | `Accessibilità`, `Proprietà`, `Novità` |
| Apostrophe | Use the straight apostrophe, as the English text does. | `Contatta l'assistenza` |
| Punctuation | No space stands before `:`, `;`, `?`, `!` or `...`. | `Trova...`, `Campo: {name}` |
| Quotation marks | A quoted name stands between `«` and `»`. | `Inserisci «Corsia» prima` |
| Percentages | A percentage has no space before `%`. | `25%` |
| Other numbers and dates | In a sentence a decimal takes a comma, and a date is day, month, year. | `1,5`, `15 dicembre 2026` |
| Length | Shorten first the article and the preposition, then the word. Here an abbreviation with a full stop is allowed, as the last choice. | `Opzioni riempimento...` |

## Spanish style note

The Spanish catalog is in international Spanish: one catalog for Spain and the Americas.

| Subject | Rule | Example |
|---|---|---|
| Variety | Where countries differ, take the word that every one of them reads easily. | `archivo`, not `fichero`; `agregar`, not `añadir`; `presionar`, not `pulsar` |
| Everyday words | Take the word people say in an office or a drawing class, not a copy of the English form. | `diagrama de flujo`, `organigrama`, `cuadrícula`, `portapapeles` |
| English kept | Keep the English words that Spanish speakers use unchanged. | `software`, `web`, `zoom`, `copyright`; DiaCraft, ShapeSheet, CAD |
| Address | Speak to the person rarely. Use the polite form with no pronoun, and no word that depends on the person's gender. | `Seleccione una forma`, not `Selecciona una forma` |
| Commands | A button, a menu row or a check box that does something is an infinitive. | `Copiar`, `Alinear a la izquierda` |
| Names | A tab, group, pane, list or dialog is a noun where its English name is one. A text format takes its everyday name. | `Portapapeles`, `Fuente`, `Negrita` |
| Reasons | As for every language. | `seleccione una forma` |
| Capitals | Sentence case. | `Pegado especial`, not `Pegado Especial` |
| Agreement | An adjective that stands alone takes the gender and number of the thing it names. | `Decorativas` over the callouts, `Integrados` over the themes |
| Punctuation | A question opens with `¿` and an exclamation with `¡`. Quotation marks are `«` and `»`. | `Buscar...`, `Insertar «Carril» antes` |
| Abbreviations | A plural abbreviation doubles its letters, with a space between the pairs. | `EE. UU.` |
| Numbers | A percentage and an angle take their sign with no space. | `25%`, `90°` |
| Dates | The catalog holds no date. DiaCraft writes a date in the regional format. | |
| Length | A label fits its button. | `Nuevo catálogo (EE. UU.)` |

## Swedish style note

The note describes common Swedish usage and copies no other program's interface.

**Voice.** Write as people speak to each other at work: plain and friendly. Address the person as `du`, in lower case, and only
where a sentence needs a person. Most labels name an action or a thing and address nobody.

**The form of a label.**

| Label | Form | Example |
|---|---|---|
| A command: a button or a menu row | The imperative, verb first | `Klistra in`, `Gruppera`, `Infoga bild` |
| A thing: a tab, a group, a gallery, a pane | A noun with no article | `Teckensnitt`, `Stycke`, `Former` |
| A switch that shows or hides a thing | The noun of what shows | `Linjal`, `Rutnät`, `Stödlinjer` |
| A choice in a list | A noun, or an adjective or adverb in its neuter form | `Ingen fyllning`, `Stående`, `Vågrätt` |
| A sentence in a tip or on a page | A whole sentence with its full stop | `Håll ned Esc för att avsluta.` |
| A reason in brackets after a name | Lower case and no full stop, as the English text | `(inget dokument är öppet)` |

**Capitals.** Sentence case, as in `Klistra in special...` and `Lägg till i grupp`. Names keep their spelling: DiaCraft,
ShapeSheet, PowerPoint, Word, SharePoint, Visual Basic, Esc.

**Compounds.** A compound is one word: `textruta`, `sidbrytningar`, `kopplingspunkt`. Never write it as two words. A hyphen joins
a name, an abbreviation or a digit to a word: `ShapeSheet-design`, `CAD-ritning`, `3D-rotation`, `COM-tillägg`.

**Words.**

- Use the everyday Swedish word where people have one: `teckensnitt`, `urklipp`, `rutnät`, `vågrätt` and `lodrätt`.
- Keep the loanwords Swedish has taken in, with Swedish spelling and endings: `design`, `layout`, `zoom`, `tema`, `makro`, `ikon`,
  `stencil`, `feedback`, `support`, `online`.
- `Ta bort` serves both Delete and Remove, which everyday Swedish does not tell apart.
- In the ribbon, prefer the shorter of two right words.

**Punctuation.**

- Quotation marks are `”` at both ends: `Infoga ”Simbana” före`.
- A colon, a semicolon and a question mark have no space before them.
- `&` is `och`: in Swedish the sign belongs to company names. A slash between two choices has no spaces: `Visa/dölj`.

**Numbers, units and dates.**

- A percentage has a space before the sign: `25 %`.
- Running text uses a decimal comma, and a space between thousands.
- A date is `2026-12-15` or `15 december 2026`, and the clock has 24 hours. The names of months and days are in lower case.
