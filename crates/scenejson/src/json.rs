//! Borrowed value spans and a bounded lexical pass; no JSON value tree is built.
use crate::{ErrorKind, ImportError, Limits};
use serde::de::IgnoredAny;
use std::ops::Range;

pub(crate) fn clean(bytes: &[u8]) -> &[u8] {
    bytes.strip_prefix(&[0xef, 0xbb, 0xbf]).unwrap_or(bytes)
}
fn white(byte: u8) -> bool {
    matches!(byte, b' ' | b'\t' | b'\r' | b'\n')
}
fn whitespace(bytes: &[u8], pos: &mut usize) {
    while bytes.get(*pos).is_some_and(|b| white(*b)) {
        *pos += 1;
    }
}
fn string_end(bytes: &[u8], start: usize) -> Result<usize, ImportError> {
    let mut p = start.checked_add(1).ok_or_else(ImportError::limit)?;
    while let Some(&b) = bytes.get(p) {
        p += 1;
        if b == b'"' {
            return Ok(p);
        }
        if b == b'\\' {
            p = p.checked_add(1).ok_or_else(ImportError::limit)?;
        }
    }
    Err(ImportError::malformed())
}
fn value_end(bytes: &[u8], start: usize) -> Result<usize, ImportError> {
    match bytes.get(start) {
        Some(b'"') => string_end(bytes, start),
        Some(b'{' | b'[') => {
            let mut depth = 0usize;
            let mut p = start;
            while let Some(&b) = bytes.get(p) {
                match b {
                    b'"' => {
                        p = string_end(bytes, p)?;
                        continue;
                    }
                    b'{' | b'[' => {
                        depth += 1;
                        if depth > 64 {
                            return Err(ImportError::limit());
                        }
                    }
                    b'}' | b']' => {
                        depth = depth.checked_sub(1).ok_or_else(ImportError::malformed)?;
                        if depth == 0 {
                            return Ok(p + 1);
                        }
                    }
                    _ => {}
                }
                p += 1;
            }
            Err(ImportError::malformed())
        }
        Some(_) => {
            let mut p = start;
            while bytes.get(p).is_some_and(|b| !white(*b) && !matches!(b, b',' | b'}' | b']')) {
                p += 1;
            }
            if p == start { Err(ImportError::malformed()) } else { Ok(p) }
        }
        None => Err(ImportError::malformed()),
    }
}

pub(crate) fn preflight(bytes: &[u8], limits: &Limits, work: &mut crate::ReadWork) -> Result<(), ImportError> {
    if bytes.len() > limits.max_file_bytes.min(64 << 20) {
        return Err(ImportError::new(ErrorKind::TooLarge, "scenejson_too_large", "the scene exceeds the input byte limit"));
    }
    let mut p = 0usize;
    let mut depth = 0usize;
    let mut tokens = 0u64;
    while let Some(&b) = bytes.get(p) {
        if white(b) {
            p += 1;
            continue;
        }
        tokens = tokens.checked_add(1).ok_or_else(ImportError::limit)?;
        work.tokens = tokens.min(limits.max_tokens.min(4_000_000));
        if tokens > limits.max_tokens.min(4_000_000) {
            return Err(ImportError::limit());
        }
        match b {
            b'"' => {
                p = string_end(bytes, p)?;
                continue;
            }
            b'{' | b'[' => {
                depth += 1;
                if depth > limits.max_json_depth.min(64) {
                    return Err(ImportError::limit());
                }
            }
            b'}' | b']' => {
                depth = depth.checked_sub(1).ok_or_else(ImportError::malformed)?;
            }
            _ => {}
        }
        p += 1;
    }
    let bytes_price = u64::try_from(bytes.len()).map_err(|_| ImportError::limit())?.checked_mul(3).ok_or_else(ImportError::limit)?;
    let peak = tokens.checked_mul(96).and_then(|n| n.checked_add(bytes_price)).ok_or_else(ImportError::limit)?;
    if peak > limits.max_live_bytes.min(512 << 20) {
        return Err(ImportError::new(
            ErrorKind::OutOfMemory,
            "scenejson_out_of_memory",
            "the scene needs more parsing memory than this read may hold",
        ));
    }
    if bytes_price.checked_add(tokens).ok_or_else(ImportError::limit)? > limits.max_work.min(250_000_000) {
        return Err(ImportError::limit());
    }
    serde_json::from_slice::<IgnoredAny>(bytes).map_err(|_| ImportError::malformed())?;
    Ok(())
}

/// Calls the visitor for root fields, borrowing values directly from the input.
pub(crate) fn object(bytes: &[u8], mut visit: impl FnMut(&str, Range<usize>) -> Result<(), ImportError>) -> Result<(), ImportError> {
    let mut p = 0usize;
    whitespace(bytes, &mut p);
    if bytes.get(p) != Some(&b'{') {
        return Err(ImportError::malformed());
    }
    p += 1;
    loop {
        whitespace(bytes, &mut p);
        if bytes.get(p) == Some(&b'}') {
            return Ok(());
        }
        if bytes.get(p) != Some(&b'"') {
            return Err(ImportError::malformed());
        }
        let end = string_end(bytes, p)?;
        let raw_key = bytes.get(p..end).ok_or_else(ImportError::malformed)?;
        // A hostile unknown key need never be decoded or retained.
        let key: Option<String> =
            if raw_key.len() <= 1538 { Some(serde_json::from_slice(raw_key).map_err(|_| ImportError::malformed())?) } else { None };
        p = end;
        whitespace(bytes, &mut p);
        if bytes.get(p) != Some(&b':') {
            return Err(ImportError::malformed());
        }
        p += 1;
        whitespace(bytes, &mut p);
        let end = value_end(bytes, p)?;
        if let Some(key) = key {
            visit(&key, p..end)?;
        }
        p = end;
        whitespace(bytes, &mut p);
        match bytes.get(p) {
            Some(b',') => p += 1,
            Some(b'}') => return Ok(()),
            _ => return Err(ImportError::malformed()),
        }
    }
}

pub(crate) fn array(bytes: &[u8], mut visit: impl FnMut(&[u8]) -> Result<(), ImportError>) -> Result<(), ImportError> {
    let mut p = 0;
    whitespace(bytes, &mut p);
    if bytes.get(p) != Some(&b'[') {
        return Err(ImportError::malformed());
    }
    p += 1;
    loop {
        whitespace(bytes, &mut p);
        if bytes.get(p) == Some(&b']') {
            return Ok(());
        }
        let end = value_end(bytes, p)?;
        visit(bytes.get(p..end).ok_or_else(ImportError::malformed)?)?;
        p = end;
        whitespace(bytes, &mut p);
        match bytes.get(p) {
            Some(b',') => p += 1,
            Some(b']') => return Ok(()),
            _ => return Err(ImportError::malformed()),
        }
    }
}

/// Count decoded UTF-8 bytes before serde allocates an escaped string.
pub(crate) fn capped_string(raw: &[u8], cap: usize) -> Result<(), ImportError> {
    if raw.first() != Some(&b'"') {
        return Ok(());
    }
    let mut at = 1usize;
    let mut count = 0usize;
    fn hex(raw: &[u8], at: usize) -> Result<u16, ImportError> {
        let mut n = 0u16;
        for c in raw.get(at..at.checked_add(4).ok_or_else(ImportError::limit)?).ok_or_else(ImportError::malformed)? {
            let v = diacraft_color::hex_digit(*c).ok_or_else(ImportError::malformed)?;
            n = n * 16 + u16::from(v);
        }
        Ok(n)
    }
    while let Some(c) = raw.get(at) {
        at += 1;
        if *c == b'"' {
            return Ok(());
        }
        let amount = if *c == b'\\' {
            let escape = *raw.get(at).ok_or_else(ImportError::malformed)?;
            at += 1;
            if escape == b'u' {
                let n = hex(raw, at)?;
                at += 4;
                if (0xd800..=0xdbff).contains(&n) {
                    if raw.get(at..at + 2) != Some(b"\\u") {
                        return Err(ImportError::malformed());
                    }
                    let low = hex(raw, at + 2)?;
                    if !(0xdc00..=0xdfff).contains(&low) {
                        return Err(ImportError::malformed());
                    }
                    at += 6;
                    4
                } else if (0xdc00..=0xdfff).contains(&n) {
                    return Err(ImportError::malformed());
                } else if n <= 0x7f {
                    1
                } else if n <= 0x7ff {
                    2
                } else {
                    3
                }
            } else {
                1
            }
        } else {
            1
        };
        count = count.checked_add(amount).ok_or_else(ImportError::limit)?;
        if count > cap {
            return Err(ImportError::limit());
        }
    }
    Err(ImportError::malformed())
}

#[cfg(kani)]
#[path = "../../../kani-tests/crates/scenejson/src/json/kani_proofs.rs"]
mod kani_proofs;
