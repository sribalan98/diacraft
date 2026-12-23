//! A tile of a custom fill pattern as a `draw:fill-image` of DiaCraft's own: named by the hash of its picture, whose package entry the name gives (`tiles::picture_name`).

/// The prefix of DiaCraft's own fill images: the tiles of custom fill patterns (`tiles.rs`).
pub(crate) const TILE_PREFIX: &str = "DiaCraft_20_tile_20_";

/// A tile of a custom fill pattern as a `draw:fill-image` of DiaCraft's own: named by the hash of its picture, whose package entry the name gives (`tiles::picture_name`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) struct TileDef {
    pub hash: u64,
}

impl TileDef {
    pub(crate) fn name(self) -> String {
        format!("{TILE_PREFIX}{:016x}", self.hash)
    }

    pub(crate) fn display_name(self) -> String {
        format!("DiaCraft tile {:016x}", self.hash)
    }

    /// The tile a name spells: the canonical form only.
    pub(crate) fn of_name(name: &str) -> Option<TileDef> {
        let rest = name.strip_prefix(TILE_PREFIX)?;
        (rest.len() == 16 && rest.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))).then_some(())?;
        Some(TileDef { hash: u64::from_str_radix(rest, 16).ok()? })
    }

    /// The element, as `office:styles` holds it: `xlink` is the prefix of the XLink namespace where it is put (`declare` declares the ones that are new).
    pub(crate) fn element(self, draw: &str, xlink: &str, declare: &str) -> String {
        format!(
            "<{draw}:fill-image{declare} {draw}:name=\"{}\" {draw}:display-name=\"{}\" {xlink}:href=\"{}\" {xlink}:type=\"simple\" {xlink}:show=\"embed\" {xlink}:actuate=\"onLoad\"/>",
            self.name(),
            self.display_name(),
            crate::write::splice::styles::tiles::picture_name(self.hash)
        )
    }
}
