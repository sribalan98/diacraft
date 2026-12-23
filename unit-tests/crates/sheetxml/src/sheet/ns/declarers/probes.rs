use super::Declarers;

impl Declarers {
    pub(in crate::sheet::ns) fn len(&self) -> usize {
        match self {
            Declarers::One(_) => 1,
            Declarers::Many(list) => list.len(),
        }
    }
}
