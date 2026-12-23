//! Kani harnesses of `cmd::file`: the path a save takes from its working file and its target name, and the OpenDocument type an extension names.

use super::file::{SavePath, Target, Why, save_path};
use crate::file::{DrawioImage, FileFormat};

/// Any one of the values listed, each beside the variant it is of. The variants are the arms of a `match` with none for the rest: a new variant does not compile until it is listed, and
/// every value listed is drawn.
macro_rules! any_of {
    ($type:ty: $($variant:pat => $value:expr),+ $(,)?) => {{
        let _listed: fn($type) = |value| match value {
            $($variant => (),)+
        };
        let values = [$($value),+];
        let at: usize = kani::any();
        kani::assume(at < values.len());
        values[at]
    }};
}

/// Any working file of a drawing: none (a new drawing), or a file of any format.
fn any_working() -> Option<FileFormat> {
    any_of!(Option<FileFormat>:
        None => None,
        Some(FileFormat::Diacraft) => Some(FileFormat::Diacraft),
        Some(FileFormat::Vsdx) => Some(FileFormat::Vsdx),
        Some(FileFormat::Odg) => Some(FileFormat::Odg),
        Some(FileFormat::Drawio) => Some(FileFormat::Drawio),
        Some(FileFormat::Excalidraw) => Some(FileFormat::Excalidraw),
    )
}

/// Any target of a save: every variant, with any kind, type or picture it can name.
fn any_target() -> Target {
    any_of!(Target:
        Target::Diacraft(_) => Target::Diacraft(any_native_kind()),
        Target::Vsdx(_) => Target::Vsdx(any_vsdx_type()),
        Target::Odg(_) => Target::Odg(any_opendocument_type()),
        Target::Drawio => Target::Drawio,
        Target::DrawioImage(_) => Target::DrawioImage(any_drawio_image()),
        Target::Excalidraw => Target::Excalidraw,
        Target::Other => Target::Other,
    )
}

/// Any of the three kinds of `.diacraft` file.
fn any_native_kind() -> diacraft_native::Kind {
    use diacraft_native::Kind;
    any_of!(Kind: Kind::Drawing => Kind::Drawing, Kind::Stencil => Kind::Stencil, Kind::Template => Kind::Template)
}

/// Any of the six VSDX types.
fn any_vsdx_type() -> diacraft_vsdx::Variant {
    use diacraft_vsdx::Kind;
    let kind = any_of!(Kind: Kind::Drawing => Kind::Drawing, Kind::Stencil => Kind::Stencil, Kind::Template => Kind::Template);
    diacraft_vsdx::Variant { kind, macro_enabled: kani::any() }
}

/// `.odg` or `.otg`.
fn any_opendocument_type() -> diacraft_odg::Variant {
    use diacraft_odg::Variant;
    any_of!(Variant: Variant::Drawing => Variant::Drawing, Variant::Template => Variant::Template)
}

/// `.drawio.svg` or `.drawio.png`.
fn any_drawio_image() -> DrawioImage {
    any_of!(DrawioImage: DrawioImage::Svg => DrawioImage::Svg, DrawioImage::Png => DrawioImage::Png)
}

/// `save_path` over its whole product space: **every** working file (none, and each [`FileFormat`]), stencil or not, and **every** target (each variant of [`Target`], with each of the three
/// `.diacraft` kinds, the six VSDX types, the two OpenDocument types and the two draw.io pictures). The path is exactly this:
/// - `.diacraft` of a kind is that kind, whatever the drawing is;
/// - a VSDX type is spliced into, as that type, for a VSDX drawing, and written from the model for every other;
/// - an `.odg` or `.otg` is refused for a stencil. For any other drawing it is of the kind the name says, spliced for an `.odg` drawing and written from the model for every other;
/// - a draw.io file, in a picture or not, and an Excalidraw scene are each refused for a stencil, in a refusal of their own, and written from the model for any other drawing;
/// - a name of no type is refused with the working file it was asked for.
///
/// Each path and each refusal is reached, and `save_path` never panics.
#[kani::proof]
fn a_save_takes_the_path_its_working_file_and_its_target_name() {
    let (working, stencil, target): (Option<FileFormat>, bool, Target) = (any_working(), kani::any(), any_target());
    let path = save_path(working, stencil, target);
    // Only a VSDX file and an OpenDocument drawing are spliced into, each by a save of its own format.
    let (on_vsdx, on_odg) = match working {
        Some(FileFormat::Vsdx) => (true, false),
        Some(FileFormat::Odg) => (false, true),
        None | Some(FileFormat::Diacraft | FileFormat::Drawio | FileFormat::Excalidraw) => (false, false),
    };
    let due = match target {
        Target::Diacraft(kind) => SavePath::Native(kind),
        Target::Vsdx(variant) if on_vsdx => SavePath::VsdxSplice(variant),
        Target::Vsdx(_) => SavePath::VsdxModel,
        Target::Odg(_) if stencil => SavePath::Refused(Why::StencilToOdg),
        Target::Odg(variant) if on_odg => SavePath::OdgSplice(variant),
        Target::Odg(variant) => SavePath::OdgModel(variant),
        Target::Drawio | Target::DrawioImage(_) if stencil => SavePath::Refused(Why::StencilToDrawio),
        Target::Drawio | Target::DrawioImage(_) => SavePath::DrawioModel,
        Target::Excalidraw if stencil => SavePath::Refused(Why::StencilToExcalidraw),
        Target::Excalidraw => SavePath::ExcalidrawModel,
        Target::Other => SavePath::Refused(Why::NoType(working)),
    };
    assert!(path == due);
    // No arm for the rest: a new path or refusal is placed here with an input that reaches it.
    match path {
        SavePath::Native(_) => {
            kani::cover!(stencil, "a stencil written as a `.diacraft` file");
        }
        SavePath::VsdxSplice(variant) => {
            kani::cover!(variant.macro_enabled, "a macro-enabled VSDX type spliced");
        }
        SavePath::VsdxModel => {
            kani::cover!(working.is_none(), "a new drawing written as a VSDX type from its model");
            kani::cover!(working == Some(FileFormat::Drawio), "a draw.io drawing written as a VSDX type from its model");
        }
        SavePath::OdgSplice(_) => {
            kani::cover!(true, "an OpenDocument drawing spliced");
        }
        SavePath::OdgModel(variant) => {
            kani::cover!((variant == diacraft_odg::Variant::Template) & working.is_none(), "a new drawing written as an .otg from its model");
            kani::cover!(working == Some(FileFormat::Excalidraw), "a drawing that stands on a scene written as an OpenDocument type from its model");
        }
        SavePath::DrawioModel => {
            kani::cover!(target == Target::Drawio, "a draw.io file");
            kani::cover!(target == Target::DrawioImage(DrawioImage::Png), "a draw.io file in a PNG picture");
        }
        SavePath::ExcalidrawModel => {
            kani::cover!(working == Some(FileFormat::Excalidraw), "a drawing that stands on a scene saved as one");
        }
        SavePath::Refused(Why::StencilToOdg) => {
            kani::cover!(true, "a stencil refused as an OpenDocument file");
        }
        SavePath::Refused(Why::StencilToDrawio) => {
            kani::cover!(target == Target::DrawioImage(DrawioImage::Svg), "a stencil refused as a draw.io file in an SVG picture");
        }
        SavePath::Refused(Why::StencilToExcalidraw) => {
            kani::cover!(true, "a stencil refused as a scene");
        }
        SavePath::Refused(Why::NoType(asked)) => {
            kani::cover!(asked.is_none(), "a name of no type for a new drawing");
        }
    }
}

/// `cmd::file::odg_variant_of_extension` for **every** extension of `N` bytes that is text: a drawing exactly for `odg` and a template exactly for `otg`, each in any
/// ASCII case, and nothing for every other text (`odg ` and `.odg` among those of four bytes). → what it gave.
fn odg_kind_law<const N: usize>() -> Option<diacraft_odg::Variant> {
    use super::file::odg_variant_of_extension;
    let raw: [u8; N] = kani::any();
    let Ok(text) = std::str::from_utf8(&raw) else { return None };
    let got = odg_variant_of_extension(text);
    let either = |b: u8, c: u8| b == c || b == c.to_ascii_uppercase();
    let named = |word: &[u8; 3]| N == 3 && either(raw[0], word[0]) && either(raw[1], word[1]) && either(raw[2], word[2]);
    assert!((got == Some(diacraft_odg::Variant::Drawing)) == named(b"odg"));
    assert!((got == Some(diacraft_odg::Variant::Template)) == named(b"otg"));
    got
}

#[kani::proof]
#[kani::unwind(5)]
fn an_extension_of_three_bytes_names_an_opendocument_drawing_or_template_exactly_for_odg_and_otg_in_any_case() {
    let got = odg_kind_law::<3>();
    kani::cover!(got == Some(diacraft_odg::Variant::Template), "a template");
    kani::cover!(got.is_none(), "another extension");
}

#[kani::proof]
#[kani::unwind(6)]
fn an_extension_of_four_bytes_names_no_opendocument_type() {
    assert!(odg_kind_law::<4>().is_none());
}
