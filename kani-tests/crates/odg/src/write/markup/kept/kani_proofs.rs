//! Kani harnesses of how the writer binds the prefixes of kept markup: what a prefix needs where it is written (`need_of`) and the namespace a name declares
//! (`declared_by`).
//!
//! **Not proved here** (strings, text searches: traps of `docs/proofs.md`): `declaration_ok` and `is_qname`. The unit tests hold them.

macro_rules! declaration_law {
    ($($name:ident: $n:literal),* $(,)?) => {
        $(
            #[kani::proof]
            #[kani::unwind(9)]
            fn $name() {
                let got = declaration_law::<$n>();
                kani::cover!(got.is_none(), "a name that declares nothing");
                kani::cover!(got.is_some(), "a declaration");
            }
        )*
    };
}

/// The characters the prefixes and the namespaces of `need_of`'s harness are drawn from.
const PREFIX_KINDS: &[u8; 2] = b"ab";

/// The characters of `declared_by`'s harness: those of `xmlns`, the colon, and a letter of a prefix.
const DECLARATION_KINDS: &[u8; 7] = b"xmlns:p";

/// A text of up to two characters of [`PREFIX_KINDS`], or none.
fn any_word(raw: &mut [u8; 2]) -> Option<&str> {
    let kinds: [u8; 2] = kani::any();
    kani::assume(kinds.iter().all(|k| usize::from(*k) < PREFIX_KINDS.len()));
    *raw = kinds.map(|k| PREFIX_KINDS[usize::from(k)]);
    let len: usize = kani::any();
    kani::assume(len <= 2);
    let there: bool = kani::any();
    there.then(|| std::str::from_utf8(raw.get(..len).unwrap_or(&[])).unwrap_or(""))
}

/// `need_of` (what a prefix of a new shape's kept markup needs where it is written) for **every** namespace it was read in, namespace the place binds it to (texts of
/// up to two characters, or none) and place on the writer's own start tag or not: written as it is exactly when the place binds it to the namespace it was read in; declared again,
/// to that namespace, when the place binds it otherwise or not at all and the markup is not on the writer's own tag; and left out when the model does not know its namespace, or when
/// it would need a declaration on the writer's own tag. **A prefix bound otherwise is never taken as the same.**
#[kani::proof]
#[kani::unwind(4)]
fn a_prefix_is_written_as_it_is_only_where_the_place_binds_it_to_the_namespace_it_was_read_in() {
    use super::{Need, need_of};
    let (mut ra, mut rb) = ([0u8; 2], [0u8; 2]);
    let (read, here) = (any_word(&mut ra), any_word(&mut rb));
    let on_tag: bool = kani::any();
    let got = need_of(read, here, on_tag);
    let follows = match (read, &got) {
        (None, Need::Unknown) => true,
        (Some(r), Need::Bound(uri)) => here == Some(r) && uri == r,
        (Some(r), Need::Declare(uri)) => here != Some(r) && !on_tag && uri == r,
        (Some(r), Need::Unknown) => here != Some(r) && on_tag,
        _ => false,
    };
    assert!(follows);
    kani::cover!(matches!(got, Need::Declare(_)) & here.is_some(), "a prefix the place binds to another namespace, declared again");
}

/// `declared_by` of every name of `N` characters of [`DECLARATION_KINDS`]: the default namespace (`""`) for `xmlns`; the prefix after `xmlns:` for a name that
/// begins with it, as the `.odg` reader reads a declaration (`read/values/names.rs`, `ns.rs`: **`xmlns:` with nothing after it is read as declaring the default namespace too**, which XML
/// Namespaces would not have, since a qualified name has a local part; the writer's callers refuse such a name as no qualified name
/// before they ask, but for the declarations of a base file's containers); and nothing for every other name.
fn declaration_law<const N: usize>() -> Option<usize> {
    use super::declared_by;
    let kinds: [u8; N] = kani::any();
    kani::assume(kinds.iter().all(|k| usize::from(*k) < DECLARATION_KINDS.len()));
    let raw: [u8; N] = kinds.map(|k| DECLARATION_KINDS[usize::from(k)]);
    let name = std::str::from_utf8(&raw).unwrap_or("x");
    let got = declared_by(name);
    let want = if raw[..] == *b"xmlns" { Some(&b""[..]) } else { raw.strip_prefix(b"xmlns:") };
    assert!(got.map(str::as_bytes) == want);
    got.map(str::len)
}

declaration_law! {
    a_name_of_five_characters_declares_the_default_namespace_exactly_when_it_is_xmlns: 5,
    a_name_of_six_characters_is_xmlns_and_its_colon_and_declares_the_default_namespace_or_is_no_declaration: 6,
    a_name_of_seven_characters_declares_a_prefix_of_one_character_or_nothing: 7,
}
