//! A held value of an OpenDocument object, as its element and back: a `held` with its group, or a `link` for a hyperlink round a shape.

use diacraft_container::xml::El;
use diacraft_doc::{Held, HeldGroup, Passthrough};

use super::{Keyed, Ordinals, value_of, word_of};
use crate::model::CodecError;
use crate::model::decode::{Dec, Ours};
use crate::model::encode::Encoder;
use crate::model::kept::Rest;
use crate::model::stamp::Stamp;
use crate::model::vocab::{at, el};
use crate::sheet::ns::Scope;

/// The groups of a `held` value. A hyperlink round a shape is an element of its own (`link`), since the list of these words is closed (`docs/diacraft-format.md` 5.3).
const GROUPS: [(&str, HeldGroup); 8] = [
    ("fill", HeldGroup::Fill),
    ("line", HeldGroup::Line),
    ("line-ends", HeldGroup::LineEnds),
    ("shadow", HeldGroup::Shadow),
    ("text", HeldGroup::Text),
    ("frame", HeldGroup::Frame),
    ("glue", HeldGroup::Glue),
    ("geometry", HeldGroup::Geometry),
];

impl Encoder<'_> {
    pub(in crate::model) fn held(&mut self, h: &Held, keyed: &mut Keyed<'_>, ordinal: usize) -> Result<El, CodecError> {
        let Held { group, stamp, attrs, kept } = h;
        let mut e = if *group == HeldGroup::Link {
            self.elem(el::LINK)
        } else {
            let mut e = self.elem(el::HELD);
            e.attrs.push((at::GROUP.to_owned(), group_word(*group).to_owned()));
            // The frame's value and a circle's centre form have no stamp: absent, as it is in the model.
            if let Some(stamp) = stamp {
                e.attrs.push((at::STAMP.to_owned(), stamp.text()));
            }
            e
        };
        self.raw_attrs(&mut e, attrs)?;
        self.kept(&mut e, kept)?;
        self.take_keyed(&mut e, keyed, "held", &format!("{}.{ordinal}", group_word(*group)))?;
        Ok(e)
    }
}

impl Dec<'_> {
    /// The held value `e`, an element called `local`: a `held` with its group, or a `link`.
    pub(in crate::model) fn held(&mut self, (e, local): (&El, &str), sc: &Scope<Ours>, ordinals: &mut Ordinals) -> Result<Held, CodecError> {
        let link = local == el::LINK;
        let (mut group, mut stamp) = (link.then_some(HeldGroup::Link), None);
        self.fields(e, sc, |d, n, v| {
            match n {
                _ if link => return Ok(false),
                at::GROUP => group = Some(value_of(&GROUPS, &v).ok_or_else(|| d.bad("a held value of a group the vocabulary does not list"))?),
                at::STAMP => stamp = Some(Stamp::parse(&v).ok_or_else(|| d.bad("a stamp that is not 16 lowercase hex digits"))?),
                _ => return Ok(false),
            }
            Ok(true)
        })?;
        let attrs_unknown = self.native_attrs(sc)?;
        let Some(group) = group else { return Err(self.bad("a held value with no group")) };
        let mut rest = Rest::default();
        let mut nodes = Passthrough::new();
        self.children(e, sc, Some(&mut nodes), |d, child, _, csc| d.rest_child(&mut rest, child, csc))?;
        let ordinal = ordinals.next(group_word(group));
        self.finish_record(attrs_unknown, nodes, "held", &format!("{}.{ordinal}", group_word(group)));
        Ok(Held { group, stamp, attrs: rest.raw, kept: rest.kept })
    }
}

/// The word the unknown content of a held value of `group` is kept under: that of the group, and `link` for a hyperlink.
pub(super) fn group_word(group: HeldGroup) -> &'static str {
    if group == HeldGroup::Link { el::LINK } else { word_of(&GROUPS, group) }
}
