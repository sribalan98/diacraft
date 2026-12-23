//! The master-styles children of `styles.xml`: the layer set and the master pages.

use diacraft_container::xml::El;

use super::super::layers;
use super::{Masters, count_layer_set, hold_attrs, hold_layer_set, master_page};
use crate::error::OdgError;
use crate::read::kept::unread::Link;
use crate::read::styling::styles::StyleSet;
use crate::read::values::names::{Names, Ns};
use crate::read::{Reader, kept};

/// The children of `office:master-styles`: its layer set and its master pages.
pub(super) fn read_master_styles<'t>(
    r: &mut Reader,
    names: &mut Names<'t>,
    tree: &'t El,
    set: &mut StyleSet,
    child: &'t El,
    hold: bool,
    masters: &mut Masters<'t>,
) -> Result<(), OdgError> {
    let key = format!("styles.xml/{}", child.name);
    masters.holder = Some(child);
    hold_attrs(r, hold, &key, child)?;
    let path = [Link::of(tree), Link::of(child)];
    let mut read_in = 0usize;
    for item in child.elements() {
        r.saw_element();
        let m = names.enter(item);
        match names.element(item) {
            (Ns::Draw, "layer-set") if set.layers.is_none() => {
                set.layers = Some(layers::read_layer_set(r, names, item)?);
                // The document's layer set, each layer whole.
                set.doc.layer_set(r, names, item)?;
                if hold {
                    hold_layer_set(r, names, &path, item, &format!("{key}/{}", item.name))?;
                } else {
                    count_layer_set(r, names, item);
                }
                read_in += 1;
            }
            (Ns::Style, "master-page") => {
                let master = master_page(r, names, item)?;
                // A master page that holds no shape is kept whole, its attributes and children, whether or not a page is on it: a copy writes each, and one no page
                // names would be lost, as would the children of the others (a theme, notes). One that holds shapes is a background page, which keeps them as a page does.
                if !master.holds_shapes && !r.marks.marks(&master.name) {
                    r.kept_styles.note(names, item);
                    set.doc.keep_style(r, names, kept::odfdoc::Container::Master, item)?;
                }
                masters.list.push(master);
                read_in += 1;
            }
            _ => {
                r.keep("master_styles_child");
                super::hold_child(r, hold, &path, read_in, item)?;
            }
        }
        names.leave(m);
    }
    Ok(())
}
