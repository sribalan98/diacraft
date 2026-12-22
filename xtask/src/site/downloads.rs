//! The pages' download links against the release workflow. Each link of a page is the file of the release of the workspace's version, and each file is one that the release
//! workflow's last job expects in the release and lists in `SHA256SUMS.txt`: a link whose file the release never has would be a dead download.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use super::settings::{self, Settings};

/// Where the release workflow is, from the root of the repository.
pub(super) const WORKFLOW: &str = ".github/workflows/release.yml";

/// The most the workflow's text may be.
const MAX_WORKFLOW: u64 = 512 * 1024;

/// The files the release workflow's checksums job expects in the release, as patterns with `{version}` for the version (the tag without its `v`): each `"diacraft-$VERSION-..."` word of its
/// `expected=$(printf ... | sort` command. **The MCP bundles are not in it**: their words start `"diacraft-mcp-$VERSION-..."`, they are files of the release and no download of the
/// site (the site shows no button for one), and `xtask::release::mcp::BUNDLES` and a test of the workflow hold them to the same list.
pub(super) fn listed(workflow: &str) -> Result<Vec<String>, String> {
    let start =
        workflow.find("expected=$(printf").ok_or("the checksums job of the release workflow has no list of the files (`expected=$(printf`)")?;
    let list = workflow.get(start..).unwrap_or("");
    let end = list.find("| sort").ok_or("the list of the files in the release workflow is not sorted (`| sort`)")?;
    let names: Vec<String> = list
        .get(..end)
        .unwrap_or("")
        .split('"')
        .filter(|word| word.starts_with("diacraft-$VERSION-"))
        .map(|word| word.replace("$VERSION", "{version}"))
        .collect();
    if names.is_empty() {
        return Err("the checksums job of the release workflow lists no file (`\"diacraft-$VERSION-...\"`)".into());
    }
    Ok(names)
}

/// The names of the files in the release of the pages' own version, from the release workflow of the repository at `root`.
fn files(root: &Path, settings: &Settings) -> Result<BTreeSet<String>, String> {
    let path = root.join(WORKFLOW);
    let meta = fs::symlink_metadata(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    if !meta.is_file() || meta.len() > MAX_WORKFLOW {
        return Err(format!("{}: expected a file of at most {MAX_WORKFLOW} bytes", path.display()));
    }
    let text = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(listed(&text).map_err(|e| format!("{WORKFLOW}: {e}"))?.iter().map(|pattern| settings.file_name(pattern)).collect())
}

/// What the pages in `dir` (the folder of the pages, in the repository at `root`) link: every asset name of `site.json` is a file the release workflow lists, and every download link of every
/// page is an address in the folder of the release of the workspace's version, naming one of those files. A link with no file name yet (a draft of `site.json`) is not held to it.
pub(super) fn check(root: &Path, dir: &Path, settings: &Settings, pages: &[String]) -> Result<(), String> {
    let files = files(root, settings)?;
    for (id, pattern) in &settings.assets {
        if !pattern.is_empty() && !files.contains(&settings.file_name(pattern)) {
            return Err(format!(
                "site.json: assets.{id} is {pattern}, which the release workflow does not list: the release has none of that name (the list of `expected=$(printf` in {WORKFLOW})"
            ));
        }
    }
    let folder = settings::download_folder(settings);
    for page in pages {
        let path = dir.join(page);
        let text = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        // An anchor is `<a` and a space, and its first attribute is read as the others are: after a space (`<article` and `<abbr` are no anchors).
        for piece in text.split("<a").skip(1).filter(|piece| piece.starts_with(char::is_whitespace)) {
            let tag = piece.split('>').next().unwrap_or("");
            let Some(download) = super::app::attribute(tag, "data-download") else { continue };
            let asset = settings.asset(download).ok_or_else(|| format!("{page}: {download} is not one of the downloads"))?;
            if asset.is_empty() {
                continue;
            }
            let href = super::app::attribute(tag, "href").ok_or_else(|| format!("{page}: the link of {download} has no href"))?;
            // A file that came with a later release is none of this release's: the page of the release is its link, as a draft's is, and never the address of a file.
            if !xtask::release::version::release_has(&settings.version, download) {
                let release_page = settings::direct_address(settings, "");
                if href != release_page {
                    let first = xtask::release::version::DOWNLOAD_SINCE.iter().find(|(id, _)| *id == download).map_or("", |(_, since)| *since);
                    return Err(format!(
                        "{page}: the link of {download} is {href}, and that file first came with v{first}, so the release v{} has none: the link is the page of the release, {release_page}",
                        settings.version
                    ));
                }
                continue;
            }
            let name = href.strip_prefix(&folder).filter(|name| !name.is_empty() && !name.contains(['/', '?', '#'])).ok_or_else(|| {
                format!("{page}: the link of {download} is {href}, and not a file of the release v{}: {folder}<file>", settings.version)
            })?;
            let name = super::links::percent_decode(name).map_err(|e| format!("{page}: {href}: {e}"))?;
            if !files.contains(&name) {
                return Err(format!("{page}: the link of {download} is the file {name}, which the release workflow does not list ({WORKFLOW})"));
            }
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "../../../unit-tests/xtask/src/site/downloads/tests.rs"]
mod tests;
