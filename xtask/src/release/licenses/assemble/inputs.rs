//! Everything the notices are made from.

use super::{Build, Package};
use crate::release::licenses::assemble::allowed::Allowed;

/// Everything the notices are made from.
#[derive(Debug, Clone)]
pub struct Inputs {
    pub packages: Vec<Package>,
    pub builds: Vec<Build>,
    pub allowed: Allowed,
}

impl Inputs {
    /// The inputs of one file of notices: the same packages and licences, and only the builds of the given target triples (the web build has a
    /// file of its own).
    pub fn only(&self, triples: &[&str]) -> Inputs {
        Inputs {
            packages: self.packages.clone(),
            builds: self.builds.iter().filter(|b| triples.contains(&b.triple.as_str())).cloned().collect(),
            allowed: self.allowed.clone(),
        }
    }
}
