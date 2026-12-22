//! What an employee file would make before it is imported: the employees, the pages, and the managers that are missing or unreachable.

pub struct Preview {
    pub employees: usize,
    pub pages: usize,
    pub missing: usize,
    pub unreachable: usize,
}

impl Preview {
    pub fn needs_decision(&self) -> bool {
        self.missing != 0 || self.unreachable != 0
    }
}
