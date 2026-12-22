//! The statements of a flowchart.
//!
//! Every character is taken once, but for the line ends after a node, which are looked past for a link on the next line. Subgraphs are a count and not a call, so nothing recurses.

mod links;
mod nodes;
mod styles;

use crate::cursor::Cursor;
use crate::draft::Draft;
use crate::error::Refusal;
use crate::header::Direction;
use crate::ident;
use crate::label::{Written, take_text};
use crate::limits::{MAX_DEPTH, MAX_ID_CHARS, MAX_STATEMENTS, MAX_SUBGRAPHS};
use crate::notes::{Notes, class};

/// A subgraph whose `end` has not come: where it was opened, and what it is called in a count.
struct Open {
    at: usize,
    name: String,
}

pub(crate) struct Parser<'a> {
    cursor: Cursor<'a>,
    draft: Draft<'a>,
    open: Vec<Open>,
    /// The subgraphs so far. One whose id was there before is the same one.
    subgraphs: usize,
}

impl<'a> Parser<'a> {
    /// A parser of the statements of `text` from byte `at` on.
    pub(crate) fn new(text: &'a str, at: usize) -> Parser<'a> {
        Parser { cursor: Cursor::new(text, at), draft: Draft::default(), open: Vec::new(), subgraphs: 0 }
    }

    fn refuse<T>(&self, words: &str) -> Result<T, Refusal> {
        Err(Refusal::syntax(self.cursor.at, words))
    }

    /// Reads every statement.
    pub(crate) fn chart(mut self) -> Result<Draft<'a>, Refusal> {
        for _ in 0..=MAX_STATEMENTS {
            self.cursor.take_while(|c| c.is_whitespace() || c == ';');
            if self.cursor.is_done() {
                return match self.open.last() {
                    Some(open) => Err(Refusal::syntax(open.at, "a subgraph is not closed: end is expected on a line of its own after what it holds")),
                    None => Ok(self.draft),
                };
            }
            self.statement()?;
            self.cursor.skip_blanks();
            if !self.cursor.is_at_end() {
                return self.refuse("a link such as -->, an & between blanks or the end of the statement is expected");
            }
        }
        Err(Refusal::too_large(self.cursor.at, format!("it has more than {MAX_STATEMENTS} statements")))
    }

    fn statement(&mut self) -> Result<(), Refusal> {
        let word = ident::start(self.cursor.rest());
        let after = self.cursor.rest().get(word.len()..).and_then(|rest| rest.chars().next());
        let is_alone = after.is_none_or(|c| c.is_whitespace() || c == ';');
        match word {
            "subgraph" if is_alone => self.subgraph(word),
            "end" => self.end(word),
            "style" if is_alone => self.style(word),
            "classDef" if is_alone => self.class_def(word),
            "class" if is_alone => self.class(word),
            "linkStyle" if is_alone => self.link_style(word),
            "click" if is_alone => self.click(word),
            "direction" if is_alone && self.direction() => Ok(()),
            "accTitle" if is_alone || after == Some(':') => self.title(word),
            "accDescr" if is_alone || matches!(after, Some(':' | '{')) => self.description(word),
            _ => self.chain(),
        }
    }

    /// Takes the keyword `word` and the blanks after it.
    fn pass(&mut self, word: &str) {
        self.cursor.take(word.len());
        self.cursor.skip_blanks();
    }

    /// Takes an id. `wanted` is what is said where none stands.
    fn id(&mut self, wanted: &str) -> Result<&'a str, Refusal> {
        let id = ident::start(self.cursor.rest());
        if id.is_empty() {
            return self.refuse(wanted);
        }
        within_length(id, self.cursor.at)?;
        Ok(self.cursor.take(id.len()))
    }

    /// The rest of the statement, up to the line end or a `;`, without the blanks round it.
    fn words(&mut self) -> &'a str {
        self.cursor.take_while(|c| c != '\n' && c != ';').trim()
    }

    /// `subgraph id [title]`, `subgraph words` or `subgraph` alone.
    fn subgraph(&mut self, word: &str) -> Result<(), Refusal> {
        let at = self.cursor.at;
        self.pass(word);
        // What a title writes another way is told nowhere: only its words are, where the subgraph is counted.
        let shown = |title: &Written<'a>| title.shown("", &mut Notes::default());
        if self.cursor.peek() == Some('"') {
            let start = self.cursor.at.saturating_add(1);
            let title = Written::quoted(&mut self.cursor)?.unwrap_or_default();
            let words = self.cursor.between(start, self.cursor.at.saturating_sub(1));
            return self.open_subgraph(at, one_word(words), &shown(&title));
        }
        let words = take_text(&mut self.cursor, |c| matches!(c, '[' | '\n' | ';')).trim();
        if !self.cursor.eat("[") {
            return self.open_subgraph(at, one_word(words), &shown(&Written::plain(words)));
        }
        let title = match Written::quoted(&mut self.cursor)? {
            Some(title) => title,
            None => Written::plain(self.cursor.take_while(|c| !matches!(c, ']' | '\n'))),
        };
        self.cursor.skip_space();
        if !self.cursor.eat("]") {
            return Err(Refusal::syntax(at, "the bracket round the title of a subgraph is not closed"));
        }
        self.open_subgraph(at, words, &shown(&title))
    }

    fn open_subgraph(&mut self, at: usize, id: &'a str, title: &str) -> Result<(), Refusal> {
        if self.open.len() >= MAX_DEPTH {
            return Err(Refusal::too_large(at, format!("its subgraphs are nested deeper than {MAX_DEPTH} levels")));
        }
        let name = match (id, title) {
            (id, title) if id.is_empty() || id == title => title.to_owned(),
            (id, "") => id.to_owned(),
            (id, title) => format!("{id} ({title})"),
        };
        if id.is_empty() || self.draft.subgraphs.insert(id) {
            self.subgraphs = self.subgraphs.saturating_add(1);
            if self.subgraphs > MAX_SUBGRAPHS {
                return Err(Refusal::too_large(at, format!("it has more than {MAX_SUBGRAPHS} subgraphs")));
            }
            self.draft.notes.add(class::SUBGRAPHS_UNFRAMED, &name);
        }
        self.open.push(Open { at, name: if id.is_empty() { name } else { id.to_owned() } });
        Ok(())
    }

    fn end(&mut self, word: &str) -> Result<(), Refusal> {
        let mut after = self.cursor;
        after.take(word.len());
        after.skip_blanks();
        if !after.is_at_end() {
            return self.refuse(nodes::END_IS_NO_ID);
        }
        if self.open.pop().is_none() {
            return self.refuse("there is no open subgraph for this end: write End where it is meant as a node");
        }
        self.cursor = after;
        Ok(())
    }

    /// `direction` and one of the directions. `false` where `direction` is followed by anything else, and is a node.
    fn direction(&mut self) -> bool {
        let mut after = self.cursor;
        after.take("direction".len());
        after.skip_blanks();
        let word = after.take_while(|c| c.is_ascii_alphabetic());
        after.skip_blanks();
        let is_one = Direction::named(word.as_bytes()).is_some() && after.is_at_end();
        if is_one {
            self.draft.notes.add(class::DIRECTION_IGNORED, self.open.last().map_or("", |open| &open.name));
            self.cursor = after;
        }
        is_one
    }

    /// `click` and the node it is for. What it would run or open is passed and never looked at.
    fn click(&mut self, word: &str) -> Result<(), Refusal> {
        self.pass(word);
        let id = self.id("the id of a node is expected after click")?;
        self.draft.notes.add(class::CLICK_IGNORED, id);
        loop {
            take_text(&mut self.cursor, |c| matches!(c, '\n' | ';' | '"'));
            if self.cursor.peek() != Some('"') {
                return Ok(());
            }
            Written::quoted(&mut self.cursor)?;
        }
    }

    /// `accTitle: text`, up to the line end.
    fn title(&mut self, word: &str) -> Result<(), Refusal> {
        self.pass(word);
        if !self.cursor.eat(":") {
            return self.refuse("a colon is expected after accTitle");
        }
        self.draft.title = Some(Written::plain(self.cursor.take_while(|c| c != '\n')));
        Ok(())
    }

    /// `accDescr: text` or `accDescr { lines }`.
    fn description(&mut self, word: &str) -> Result<(), Refusal> {
        let at = self.cursor.at;
        self.pass(word);
        let text = if self.cursor.eat(":") {
            self.cursor.take_while(|c| c != '\n')
        } else if self.cursor.eat("{") {
            let text = self.cursor.take_while(|c| c != '}');
            if !self.cursor.eat("}") {
                return Err(Refusal::syntax(at, "the brace after accDescr is not closed"));
            }
            text
        } else {
            return self.refuse("a colon or a brace is expected after accDescr");
        };
        self.draft.description = Some(Written::plain(text));
        Ok(())
    }
}

/// `words` as the id they are too when they are one word, and else none.
fn one_word(words: &str) -> &str {
    if words.contains(char::is_whitespace) { "" } else { words }
}

/// Refuses `id`, which stands at byte `at`, when it is longer than an id may be. The name of a class is one too: a statement may give one class to very many nodes.
fn within_length(id: &str, at: usize) -> Result<(), Refusal> {
    // No character has less than a byte, so most ids are not counted.
    if id.len() > MAX_ID_CHARS && id.chars().count() > MAX_ID_CHARS {
        return Err(Refusal::too_large(at, format!("an id in it is longer than {MAX_ID_CHARS} characters")));
    }
    Ok(())
}
