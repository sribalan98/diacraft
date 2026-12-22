//! `panel.inspect` (a query): what each space of each enclosure holds, which breakers each schematic symbol names, and the parts that found no space. The
//! answer is [`crate::draw::panel::Inspection`]; at most 64 enclosures and 4,096 parts are read, and `cut` says when a limit stopped it. The rules that make the drawing it answers for
//! are [`crate::draw::panel`].

use serde_json::Value;

use crate::Session;
use crate::cmd::params::optional_whole;
use crate::cmd::{CommandSpec, has_document};
use crate::draw::panel;
use crate::error::{Result, bad, failed};

pub(in crate::cmd) fn specs() -> Vec<CommandSpec> {
    vec![cmd!(
        query "panel.inspect",
        "Inspect Panel",
        [],
        None,
        "page: whole number, optional, the id of one page (default: every page). Answers {enclosures: [{id, page, spaces, used: [{space, part, kind, circuit, load}], free}], \
         symbols: [{id, page, circuit, spaces, ambiguous}], conflicts: [{id, space, taken_by}], cut}. Its enclosures are the shapes of the drawing that are enclosures, each \
         with its spaces (8, 12 or 24), what is in each and which are free. Its symbols are the circuit symbols with the spaces of the breakers they name, and its conflicts \
         the parts on a space that another holds. It reads at most 64 enclosures and 4,096 parts, and cut says whether a limit stopped it. It changes nothing",
        has_document,
        inspect
    )]
}

fn inspect(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "panel.inspect";
    let page = optional_whole(p, "page", ID)?;
    let doc = s.document_or(ID)?;
    if let Some(page) = page
        && doc.page(page).is_none()
    {
        return Err(bad(ID, format!("there is no page {page}")));
    }
    serde_json::to_value(panel::inspect(doc, page)).map_err(|e| failed(ID, e.to_string()))
}
