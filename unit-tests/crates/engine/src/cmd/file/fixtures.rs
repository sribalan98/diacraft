//! Test entry points of the file commands.

use std::path::Path;

use diacraft_native::Kind as NativeKind;
use serde_json::Value;

use super::{make_native, save_time};
use crate::{Result, Session};

/// A save as a `.diacraft` file made and committed in one call, for the tests that call it by name: [`make_native`] and then [`Made::commit`].
pub(crate) fn save_native(s: &mut Session, cmd: &str, path: &Path, target: std::path::PathBuf, kind: NativeKind) -> Result<Value> {
    let time = save_time(s, true);
    make_native(s, cmd, path, target, kind, time)?.commit(s, cmd)
}
