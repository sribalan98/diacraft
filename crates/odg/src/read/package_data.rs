//! Reading what a file's package holds beside its drawing, with no model of the drawing.

use super::Reader;
use crate::error::OdgError;
use crate::limits::Limits;
use crate::package::data::PackageData;
use crate::report::ReadReport;

/// The package data of the file `bytes`, and the report of the read that gave it.
///
/// The whole file is read, since what a shape shows and names decides what the package data is: a picture a frame shows is the shape's and no part of the package, and an automatic style that nothing
/// names is held beside the drawing. Each shape is let go of once its element of the page has been read ([`Reader::keep_no_shapes`]), with the page's kept markup, its glued ends and its index, so
/// the pages the package data is taken from hold no shape. The charges are at the most those of [`crate::read()`], which also works out the records of glue formulas, so a file that it reads is read here.
pub(crate) fn package_data(bytes: &[u8], limits: &Limits) -> Result<(PackageData, ReadReport), OdgError> {
    let mut reader = Reader::new(limits);
    reader.keep_no_shapes();
    let doc = reader.read_drawing(bytes)?;
    doc.check_limits().map_err(OdgError::Model)?;
    Ok((PackageData::of(&doc), reader.finish()))
}
