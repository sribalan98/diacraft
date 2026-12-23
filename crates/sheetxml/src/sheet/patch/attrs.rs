//! The attributes of an element, brought from what the one model gives it to what the other does, and the count of the names compared for it.

use std::collections::HashMap;

use diacraft_container::xml::El;

thread_local! {
    static COMPARED: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

/// The longest list of attributes that is looked through for a name: a longer one is looked up in a map.
const SCANNED_AT_MOST: usize = 16;

/// A list of attributes by name: each name once, in the order it was first put.
#[derive(Default)]
struct Named<'a> {
    list: Vec<(&'a str, &'a str)>,
    /// Where each name is in `list`, once the list is longer than [`SCANNED_AT_MOST`]; empty until then.
    places: HashMap<&'a str, usize>,
}

impl<'a> Named<'a> {
    fn of(attrs: &'a [(String, String)]) -> Named<'a> {
        let mut named = Named::default();
        for (name, value) in attrs {
            named.put(name, value);
        }
        named
    }

    fn place(&self, name: &str) -> Option<usize> {
        if self.places.is_empty() {
            self.list.iter().position(|(held, _)| same_name(held, name))
        } else {
            compared(1);
            self.places.get(name).copied()
        }
    }

    fn value(&self, name: &str) -> Option<&'a str> {
        self.place(name).and_then(|at| self.list.get(at)).map(|(_, value)| *value)
    }

    /// `name` with `value`: in its place if the list has the name, else last.
    fn put(&mut self, name: &'a str, value: &'a str) {
        match self.place(name).and_then(|at| self.list.get_mut(at)) {
            Some(held) => held.1 = value,
            None => {
                self.list.push((name, value));
                if self.list.len() > SCANNED_AT_MOST {
                    // Each name stands once, so the map holds as many names as the front of the list it has met.
                    let met = self.places.len();
                    self.places.extend(self.list.iter().enumerate().skip(met).map(|(at, (name, _))| (*name, at)));
                }
            }
        }
    }
}

/// Counts `n` comparisons of attribute names.
fn compared(n: u64) {
    COMPARED.with(|c| c.set(c.get().saturating_add(n)));
}

/// How many attribute names the calling thread's patches have compared: the tests hold the work of [`sync_attrs`] to the number of the attributes, and not to its square.
#[must_use]
pub fn attribute_compares() -> u64 {
    COMPARED.with(std::cell::Cell::get)
}

fn same_name(a: &str, b: &str) -> bool {
    compared(1);
    a == b
}

/// Sets the attribute `name`, in its place if the element has it, else last.
pub fn set_attr(el: &mut El, name: &str, value: &str) {
    el.set_attr(name, value);
}

pub(super) fn remove_attr(el: &mut El, name: &str) {
    el.attrs.retain(|(k, _)| !same_name(k, name));
}

/// Makes the attributes of `el` say what `now` says where `now` differs from `base`, and leaves every other attribute as it is.
pub fn sync_attrs(el: &mut El, base: &[(String, String)], now: &[(String, String)]) {
    // One maker lists both, so they run in step up to the first attribute that one of them lacks or has in another place.
    let step = base.iter().zip(now).take_while(|((was, _), (is, _))| same_name(was, is)).count();
    let mut set = Named::default();
    for ((_, was), (name, is)) in base.iter().zip(now).take(step) {
        if was != is {
            set.put(name, is);
        }
    }
    let base = base.get(step..).unwrap_or_default();
    let now = now.get(step..).unwrap_or_default();
    let (was, is) = (Named::of(base), Named::of(now));
    let mut gone = Named::default();
    for (name, value) in base {
        if is.place(name).is_none() {
            gone.put(name, value);
        }
    }
    for (name, value) in now {
        if was.value(name) != Some(value.as_str()) {
            set.put(name, value);
        }
    }
    if gone.list.is_empty() && set.list.is_empty() {
        return;
    }
    let mut written = vec![false; set.list.len()];
    el.attrs.retain_mut(|(name, value)| {
        if gone.place(name).is_some() {
            return false;
        }
        if let Some(at) = set.place(name)
            && let (Some((_, new)), Some(done)) = (set.list.get(at), written.get_mut(at))
            && !*done
        {
            value.clear();
            value.push_str(new);
            *done = true;
        }
        true
    });
    for ((name, value), done) in set.list.iter().zip(written) {
        if !done {
            el.attrs.push(((*name).to_owned(), (*value).to_owned()));
        }
    }
}
