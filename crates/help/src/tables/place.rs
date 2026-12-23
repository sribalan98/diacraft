//! A place of the window.

/// A place of the window.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Place {
    /// `ribbon:<ControlId>`: a ribbon control, a menu item or a launcher.
    Ribbon(String),
    /// `group:<GroupId>`: a group of the ribbon.
    Group(String),
    /// `tab:<TabId>`: a tab of the ribbon.
    Tab(String),
    /// `dialog:<id>` or `dialog:<id>/<tab>`: a dialog, and a tab or page of it.
    Dialog {
        /// The dialog.
        id: String,
        /// The tab.
        tab: Option<String>,
    },
    /// `pane:<word>`: a pane.
    Pane(String),
    /// `backstage:<page>`: a page of the File view.
    Backstage(String),
    /// `window:<area>`: an area of the window.
    Window(String),
    /// `cmd:<command id>`: a command no control reaches.
    Command(String),
}

impl Place {
    /// Reads `kind:name`; `None` when it is not one of the kinds or the name is not a name.
    pub fn parse(text: &str) -> Option<Place> {
        let (kind, name) = text.split_once(':')?;
        if kind == "dialog" {
            let (id, tab) = match name.split_once('/') {
                Some((id, tab)) => (id, Some(tab)),
                None => (name, None),
            };
            return (name_ok(id) && tab.is_none_or(name_ok)).then(|| Place::Dialog { id: id.to_owned(), tab: tab.map(str::to_owned) });
        }
        if !name_ok(name) {
            return None;
        }
        let name = name.to_owned();
        Some(match kind {
            "ribbon" => Place::Ribbon(name),
            "group" => Place::Group(name),
            "tab" => Place::Tab(name),
            "pane" => Place::Pane(name),
            "backstage" => Place::Backstage(name),
            "window" => Place::Window(name),
            "cmd" => Place::Command(name),
            _ => return None,
        })
    }
}

/// A name in a place: letters, digits, underscores, dots and dashes.
fn name_ok(s: &str) -> bool {
    !s.is_empty() && s.len() <= 96 && s.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'.' | b'-'))
}
