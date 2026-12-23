//! The reason that a read of the data sets stops.

/// Why the parts stay parts held as bytes: `None` for parts that are another writer's.
pub(super) struct Held(pub(super) Option<&'static str>);

impl Held {
    pub(super) fn because(why: &'static str) -> Held {
        Held(Some(why))
    }
}
