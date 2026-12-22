//! The children of an element that is not a paragraph, as [`Builder::plain`] builds them.

use crate::xml::El;

use super::super::{QName, Refusal, breaks_namespaces, names};
use super::{Builder, Ctx, Item, KeyedEl, Parent, Seg, Txt, is_blank, pi};

/// The empty listed children, and the names of those that hold something.
struct PlainState<'a> {
    /// Where each empty child stands among the items, in order.
    voids: Vec<usize>,
    /// The names of the listed children that hold something (at most one for each name of the list).
    solid: Vec<QName<'a>>,
    /// The children of the name the placed rule gives so far.
    rows: usize,
}

/// One parent's children, while the segment loop walks them.
struct Plain<'b, 'r, 'a, 'w> {
    builder: &'b mut Builder<'r, 'a, 'w>,
    parent: Parent<'r, 'a>,
    ctx: Ctx,
    depth: usize,
    items: &'b mut Vec<Item<'a>>,
    keyed: &'b mut Vec<KeyedEl<'a>>,
    state: PlainState<'a>,
}

impl<'b, 'r, 'a, 'w> Plain<'b, 'r, 'a, 'w> {
    /// The segment loop, and the children it leaves out and puts in order when it ends.
    fn run(mut self, segs: Vec<Seg<'a>>, drop_blank: bool) -> Result<(), Refusal> {
        for seg in segs {
            match seg {
                Seg::Text(t) if drop_blank && is_blank(&t) => {}
                Seg::Text(t) => {
                    self.builder.bytes(t.len());
                    let txt = Txt::Plain(t);
                    let h = txt.hash();
                    self.items.push(Item::Text(txt, h));
                }
                Seg::El(e) => self.plain_element(e)?,
                Seg::Pi(target, data) => self.items.push(pi(target, data)),
            }
        }
        self.drop_voids();
        if let Some(rule) = self.builder.rules.unordered.iter().find(|u| self.parent.name.is(&u.parent)) {
            self.builder.reorder(self.items, rule.children);
        }
        Ok(())
    }

    /// One child element of the parent: built, placed in order, and kept out of the items when it is an empty listed child.
    fn plain_element(&mut self, e: &'a El) -> Result<(), Refusal> {
        let name = self.parent.name;
        let rules = self.builder.rules;
        // The container's children were built, with the names of the definitions read, before the walk began ([`names::resolve`]).
        let prebuilt = if self.depth == 1 { self.builder.naming.as_mut().and_then(|n| n.next_child(rules.free_names, name)) } else { None };
        // A child that counts as nothing under this parent is not read, but for whether it breaks a constraint of XML Namespaces 1.0: a
        // part that does is bytes, wherever the break stands.
        if self.builder.is_ignored_child(name, e) {
            self.builder.steps(1);
            self.builder.breaks |= breaks_namespaces(e, self.builder.work);
            return Ok(());
        }
        let mut c = match prebuilt {
            Some(names::Slot::Built(built)) => built,
            // A copy of a definition that is already there counts as that one.
            Some(names::Slot::Dropped) => {
                self.builder.steps(1);
                return Ok(());
            }
            None => self.builder.build(e, self.ctx, self.depth + 1)?,
        };
        if let Some(placing) = self.parent.placing
            && c.name.is(&placing.rule.child)
        {
            c = self.builder.place_in_order(c, placing, self.state.rows);
            self.state.rows += 1;
        }
        // Not inside a paragraph, however deep: its content is text and marks, and an element in it is content. Listed anywhere, or under this parent.
        let listed = !self.ctx.in_para
            && (rules.absent_when_empty.iter().any(|n| c.name.is(n))
                || rules.absent_when_empty_under.iter().any(|u| name.is(&u.parent) && u.children.iter().any(|n| c.name.is(n))));
        let (name, at) = (c.name, self.items.len());
        let void = listed && self.builder.holds_nothing(e, name);
        self.builder.place(c, self.items, self.keyed);
        if listed {
            if !void {
                if !self.state.solid.contains(&name) {
                    self.state.solid.push(name);
                }
            } else if self.items.len() > at {
                self.state.voids.push(at);
            }
        }
        Ok(())
    }

    /// Left out once every copy of a name is known: an empty one beside a full one of its name stays.
    fn drop_voids(&mut self) {
        let Plain { builder, items, state, .. } = self;
        let PlainState { voids, solid, .. } = state;
        voids.retain(|at| matches!(items.get(*at), Some(Item::El(c)) if !solid.contains(&c.name)));
        if voids.is_empty() {
            return;
        }
        let mut gone = voids.iter().copied().peekable();
        let mut index = 0usize;
        items.retain(|_| {
            let leave = gone.peek() == Some(&index);
            if leave {
                gone.next();
            }
            index += 1;
            !leave
        });
        builder.steps(index);
    }
}

impl<'r, 'a, 'w> Builder<'r, 'a, 'w> {
    /// Children of an element that is not a paragraph: blank text between children is ignored when the element holds no other text.
    pub(super) fn plain(
        &mut self,
        segs: Vec<Seg<'a>>,
        parent: Parent<'r, 'a>,
        ctx: Ctx,
        depth: usize,
        items: &mut Vec<Item<'a>>,
        keyed: &mut Vec<KeyedEl<'a>>,
    ) -> Result<(), Refusal> {
        let drop_blank = self.drops_blank(&segs, parent.name);
        let plain = Plain { builder: self, parent, ctx, depth, items, keyed, state: PlainState { voids: Vec::new(), solid: Vec::new(), rows: 0 } };
        plain.run(segs, drop_blank)
    }

    /// Whether blank text between the children of `name` is dropped: the element has a child, no text that is not blank, and is not exact.
    fn drops_blank(&self, segs: &[Seg<'a>], name: QName<'a>) -> bool {
        let has_child = segs.iter().any(|s| !matches!(s, Seg::Text(_)));
        let has_text = segs.iter().any(|s| matches!(s, Seg::Text(t) if !is_blank(t)));
        let exact = self.rules.exact_text.iter().any(|n| name.is(n));
        has_child && !has_text && !exact
    }
}
