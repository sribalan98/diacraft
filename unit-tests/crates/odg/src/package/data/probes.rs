//! What a test asks of the read of a file's package data: its report, which [`read_package_data`](super::read_package_data) lets go of.

use super::PackageData;
use crate::error::OdgError;
use crate::limits::Limits;
use crate::report::ReadReport;

impl PackageData {
    /// The package data of the file `bytes` as [`read_package_data`](super::read_package_data) reads it, with the report of that read.
    pub fn read_reported(bytes: &[u8], limits: &Limits) -> Result<(PackageData, ReadReport), OdgError> {
        crate::read::package_data::package_data(bytes, limits)
    }
}
