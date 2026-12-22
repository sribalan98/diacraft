//! Kani harnesses of `cmd::file`: the path a save takes from its working file and its target name, the peak of a save, and the OpenDocument type an extension names.

/// A working file of a drawing from a number below 4: none (a new drawing), `.diacraft`, VSDX, `.odg`.
fn working_of(n: u8) -> Option<crate::file::FileFormat> {
    use crate::file::FileFormat;
    match n {
        0 => None,
        1 => Some(FileFormat::Diacraft),
        2 => Some(FileFormat::Vsdx),
        _ => Some(FileFormat::Odg),
    }
}

/// A kind of `.diacraft` file from a number below 3.
fn kind_of(n: u8) -> diacraft_native::Kind {
    match n {
        0 => diacraft_native::Kind::Drawing,
        1 => diacraft_native::Kind::Stencil,
        _ => diacraft_native::Kind::Template,
    }
}

/// One of the six VSDX types from a number below 3 and whether it allows macros.
fn variant_of(n: u8, macro_enabled: bool) -> diacraft_vsdx::Variant {
    let kind = match n {
        0 => diacraft_vsdx::Kind::Drawing,
        1 => diacraft_vsdx::Kind::Stencil,
        _ => diacraft_vsdx::Kind::Template,
    };
    diacraft_vsdx::Variant { kind, macro_enabled }
}

/// `save_path` (and the `.odg` model writer) over its **whole** product space: every working file (none, `.diacraft`, VSDX, `.odg`), stencil
/// or not, and every target (each of the three `.diacraft` kinds, each of the six VSDX types, `.odg` and `.otg`, a name of no type). The laws of the table of its documentation, each
/// two-sided: a stencil as an OpenDocument file is refused exactly for such a target and a stencil; a name of no type is refused with the working file it was asked for; `.diacraft` of a
/// kind is that kind whatever the drawing is; a VSDX type splices exactly for a VSDX drawing, into that type, is written from the model exactly for a `.diacraft` drawing and a new one,
/// and is written from the model for an `.odg` drawing too (a save across); an `.odg` or `.otg` is spliced exactly for an `.odg` drawing that is no stencil, written from the model exactly for a
/// `.diacraft` drawing, a new one and a VSDX drawing that are no stencil (a save across), each in the kind the name says; no OpenDocument target gives a VSDX path and no VSDX target an
/// OpenDocument one, and the only refusals are a stencil as an OpenDocument file and a name of no type. It never panics.
#[kani::proof]
fn a_save_takes_the_path_its_working_file_and_its_target_name() {
    use super::file::{SavePath, Target, Why, save_path};
    use crate::file::FileFormat;
    let (w, t, k, v): (u8, u8, u8, u8) = (kani::any(), kani::any(), kani::any(), kani::any());
    kani::assume(w < 4 && t < 4 && k < 3 && v < 3);
    let (stencil, macro_enabled, template): (bool, bool, bool) = (kani::any(), kani::any(), kani::any());
    let working = working_of(w);
    let odg_kind = if template { diacraft_odg::Variant::Template } else { diacraft_odg::Variant::Drawing };
    let target = match t {
        0 => Target::Diacraft(kind_of(k)),
        1 => Target::Vsdx(variant_of(v, macro_enabled)),
        2 => Target::Odg(odg_kind),
        _ => Target::Other,
    };
    let path = save_path(working, stencil, target);
    let odg = matches!(target, Target::Odg(_));
    let vsdx_target = matches!(target, Target::Vsdx(_));
    // A VSDX target is written from the model for a drawing with no VSDX file: a new drawing, a `.diacraft` drawing and an `.odg` drawing (a save across). An OpenDocument
    // target is written from the model for a new drawing, a `.diacraft` drawing and a VSDX drawing.
    let vsdx_from_model = matches!(working, None | Some(FileFormat::Diacraft | FileFormat::Odg));
    let odg_from_model = matches!(working, None | Some(FileFormat::Diacraft | FileFormat::Vsdx));
    assert!((path == SavePath::Refused(Why::StencilToOdg)) == (odg && stencil));
    assert!(matches!(path, SavePath::Refused(Why::NoType(_))) == (target == Target::Other));
    if let SavePath::Refused(Why::NoType(asked)) = path {
        assert!(asked == working);
    }
    assert!(matches!(path, SavePath::Native(_)) == matches!(target, Target::Diacraft(_)));
    if let (SavePath::Native(kind), Target::Diacraft(named)) = (path, target) {
        assert!(kind == named);
    }
    assert!(matches!(path, SavePath::VsdxSplice(_)) == (vsdx_target && working == Some(FileFormat::Vsdx)));
    if let (SavePath::VsdxSplice(into), Target::Vsdx(named)) = (path, target) {
        assert!(into == named);
    }
    assert!((path == SavePath::VsdxModel) == (vsdx_target && vsdx_from_model));
    assert!((path == SavePath::OdgSplice(odg_kind)) == (odg && !stencil && working == Some(FileFormat::Odg)));
    assert!((path == SavePath::OdgModel(odg_kind)) == (odg && !stencil && odg_from_model));
    // No save is refused for the format the drawing came from but a stencil as an OpenDocument file and a name of no type.
    assert!(matches!(path, SavePath::Refused(_)) == ((odg && stencil) || target == Target::Other));
    if odg {
        assert!(!matches!(path, SavePath::VsdxSplice(_) | SavePath::VsdxModel));
    }
    if vsdx_target {
        assert!(!matches!(path, SavePath::OdgSplice(_) | SavePath::OdgModel(_)));
    }
    kani::cover!(matches!(path, SavePath::VsdxSplice(_)) & macro_enabled, "a macro-enabled VSDX type spliced");
    kani::cover!((path == SavePath::VsdxModel) & working.is_none(), "a new drawing written as a VSDX type from its model");
    kani::cover!(
        (path == SavePath::OdgModel(diacraft_odg::Variant::Template)) & working.is_none(),
        "a new drawing written as an .otg from its model"
    );
}

/// `save_peak`, the arithmetic of `check_save_peak`, for **every** hold of the session and copy: the peak is exactly the two together and
/// 350 MiB, or the largest number where that passes it, so it is never less than the two (the count holds the trees of the formulas, so the sum is the estimate with no factor);
/// a save is given what the peak leaves beside the hold, never more than the peak, exactly when the peak is within the address space less its sixty-fourth, and is refused with
/// the figures the words give otherwise.
#[kani::proof]
fn a_save_is_given_what_its_peak_leaves_beside_the_hold_or_is_refused_past_the_address_space() {
    use super::file::save_peak;
    let (held, copy): (u64, u64) = (kani::any(), kani::any());
    let need = (u128::from(held) + u128::from(copy)).min(u128::from(u64::MAX));
    let space = u128::from(diacraft_sheetxml::model::ADDRESS_SPACE_BYTES);
    let most = space - space / 64;
    let fixed: u128 = 350 << 20;
    let peak_law = |p: u128| p == (need + fixed).min(u128::from(u64::MAX));
    match save_peak(held, copy) {
        Ok(beside) => {
            let peak = u128::from(beside) + u128::from(held);
            assert!(peak <= most && peak_law(peak) && peak >= need);
            kani::cover!(peak == most, "a save at the edge of what a save may hold");
        }
        Err((n, p, m)) => {
            assert!(u128::from(n) == need && u128::from(m) == most && u128::from(p) > most && peak_law(u128::from(p)) && u128::from(p) >= need);
            kani::cover!(p == u64::MAX, "a peak past the largest number");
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
