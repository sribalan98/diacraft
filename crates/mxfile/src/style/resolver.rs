//! The keys of a style as they are set, piece by piece, in the order of [`Key`].

use super::{Key, Spec, Ty, Val, colour, keys, named};

/// What a value of a key, read as the key reads it, comes to.
enum Typed {
    /// No value: a `none`, or an empty text or colour. The key is taken away.
    Remove,
    /// A bad value: the key is taken away (so its built-in value applies), or given the value the type says instead, and the key is named in one warning.
    Bad(Option<Val>),
    /// A good value.
    Set(Val),
}

/// The keys of a style as they are set, piece by piece, in the order of [`Key`].
pub(super) struct Resolver {
    pub(super) vals: Vec<(Key, Val)>,
    /// The keys that had a bad value, each once, in the order they were met.
    pub(super) bad: Vec<Key>,
    pub(super) seen_bad: [bool; Key::COUNT],
    pub(super) max_number: f64,
}

impl Resolver {
    /// Sets `key` to `value` as the key reads it, or takes it away.
    pub(super) fn set(&mut self, key: Key, value: &str, text: Val) {
        let new = match typed(key, value, text, self.max_number) {
            Typed::Remove => None,
            Typed::Set(val) => Some(val),
            Typed::Bad(fallback) => {
                if let Some(seen) = self.seen_bad.get_mut(key as usize).filter(|seen| !**seen) {
                    *seen = true;
                    self.bad.push(key);
                }
                fallback
            }
        };
        match (self.vals.binary_search_by_key(&key, |(k, _)| *k), new) {
            (Ok(i), Some(val)) => {
                if let Some(slot) = self.vals.get_mut(i) {
                    slot.1 = val;
                }
            }
            (Ok(i), None) => {
                self.vals.remove(i);
            }
            (Err(i), Some(val)) => self.vals.insert(i, (key, val)),
            (Err(_), None) => {}
        }
    }

    /// A pair of the stylesheet's, whose value is a text of its own.
    pub(super) fn set_static(&mut self, key: &str, value: &'static str) {
        if let Some(key) = Key::from_name(key) {
            self.set(key, value, Val::Static(value));
        }
    }

    /// The pairs of a named style: those of the style it extends, then its own.
    pub(super) fn apply_named(&mut self, style: &named::Named) {
        let base = style.extends.and_then(named::find).map_or(&[][..], |base| base.pairs);
        for (key, value) in base.iter().chain(style.pairs) {
            self.set_static(key, value);
        }
    }
}

/// `value` as `key` reads it (S-R4, S-R5, S-R17). `text` is the value as a text of the style, which a key that holds text keeps; `max` is the largest number.
fn typed(key: Key, value: &str, text: Val, max: f64) -> Typed {
    if value == "none" {
        return Typed::Remove;
    }
    match key.ty() {
        Ty::Num(_) => keys::parse_number(value, max).map_or(Typed::Bad(None), |n| Typed::Set(Val::Num(n))),
        Ty::Flag(_) => Typed::Set(Val::Flag(keys::parse_flag(value))),
        Ty::Colour if value.is_empty() => Typed::Remove,
        Ty::Colour => colour::parse(value).map_or(Typed::Bad(Some(Val::Colour(Spec::Default))), |spec| Typed::Set(Val::Colour(spec))),
        Ty::Text | Ty::OneOf(_) if value.is_empty() => Typed::Remove,
        Ty::Text => Typed::Set(text),
        Ty::OneOf(words) if words.contains(&value) => Typed::Set(text),
        Ty::OneOf(_) => Typed::Bad(None),
    }
}
