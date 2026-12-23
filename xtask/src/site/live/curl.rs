//! `curl`, against one site.

use super::{Fetch, MAX_BODY, USAGE};
use crate::site::live::response::Response;
use std::io::Read;
use std::process::{Command, Stdio};

const MAX_HEAD: u64 = 256 * 1024;

/// The place `curl` puts a body nobody wants.
const SINK: &str = if cfg!(windows) { "NUL" } else { "/dev/null" };

/// `curl`, against one site.
pub(in crate::site) struct Curl {
    pub(super) base: String,
}

impl Curl {
    pub(in crate::site) fn new(base: &str) -> Result<Curl, String> {
        Ok(Curl { base: parse_base(base)? })
    }
}

impl Fetch for Curl {
    fn origin(&self) -> Option<&str> {
        Some(&self.base)
    }

    fn get(&self, path: &str, if_none_match: Option<&str>, body: bool) -> Result<Response, String> {
        if !path.starts_with('/') || path.chars().any(|c| c.is_whitespace() || c.is_control()) {
            return Err(format!("`{path}` is not a path of the site"));
        }
        let url = format!("{}{path}", self.base);
        // `-q` first: no `.curlrc`. The head goes to the output with the body (when it is wanted), and the size `curl` counted after both.
        let mut args: Vec<String> =
            ["-q", "--silent", "--show-error", "--max-time", "90", "--connect-timeout", "20", "-D", "-", "-w", "\n@@size=%{size_download}\n"]
                .iter()
                .map(|a| (*a).to_owned())
                .collect();
        if body {
            args.extend(["--compressed".to_owned(), "-o".to_owned(), "-".to_owned()]);
        } else {
            args.extend(["-H".to_owned(), "Accept-Encoding: br, gzip".to_owned(), "-o".to_owned(), SINK.to_owned()]);
        }
        if let Some(etag) = if_none_match {
            if etag.chars().any(char::is_control) {
                return Err("an ETag with a control character in it".into());
            }
            args.extend(["-H".to_owned(), format!("If-None-Match: {etag}")]);
        }
        args.extend(["--url".to_owned(), url]);
        let mut child = Command::new("curl").args(&args).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                "curl is not installed: this check runs it".to_owned()
            } else {
                format!("curl: failed to start: {e}")
            }
        })?;
        let (Some(mut stdout), Some(stderr)) = (child.stdout.take(), child.stderr.take()) else {
            return Err("curl: no output to read".into());
        };
        // What it says on stderr is read while the output is, so that neither fills its pipe and stops it.
        let said = std::thread::spawn(move || {
            let mut text = Vec::new();
            // A failed read of an error message leaves what was read: the message is only for the person.
            let _ = stderr.take(64 * 1024).read_to_end(&mut text);
            String::from_utf8_lossy(&text).into_owned()
        });
        let limit = if body { MAX_BODY + MAX_HEAD } else { MAX_HEAD };
        let mut out = Vec::new();
        let read = stdout.by_ref().take(limit + 1).read_to_end(&mut out);
        let too_much = out.len() as u64 > limit;
        if too_much || read.is_err() {
            // Nobody wants the rest: stop it, and say so. (A kill of a program that has ended already is no error to report.)
            let _ = child.kill();
        }
        let status = child.wait().map_err(|e| format!("curl: {e}"))?;
        let said = said.join().unwrap_or_default();
        if too_much {
            return Err(format!("{path}: more than {limit} bytes of output: the check reads text of at most {MAX_BODY}"));
        }
        read.map_err(|e| format!("curl: {e}"))?;
        if !status.success() {
            return Err(format!("curl failed ({status}) for {path}: {}", said.trim()));
        }
        parse_response(&out)
    }
}

/// `https://host` or `http://host:port`, with no path and nothing that could pass as an option or a second address.
pub(in crate::site) fn parse_base(text: &str) -> Result<String, String> {
    let (scheme, rest) = if let Some(rest) = text.strip_prefix("https://") {
        ("https", rest)
    } else if let Some(rest) = text.strip_prefix("http://") {
        ("http", rest)
    } else {
        return Err(format!("`{text}` is not an address with https:// or http://\n{USAGE}"));
    };
    let host = rest.strip_suffix('/').unwrap_or(rest);
    if host.is_empty() || host.len() > 253 || !host.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '.' | ':')) {
        return Err(format!("`{text}` must be a host and perhaps a port, and nothing else (no path, query, fragment or user)\n{USAGE}"));
    }
    Ok(format!("{scheme}://{host}"))
}

/// The last place in `hay` where `needle` starts.
fn rfind(hay: &[u8], needle: &[u8]) -> Option<usize> {
    hay.windows(needle.len()).rposition(|window| window == needle)
}

/// The end of a head: the first blank line, and where the next part begins.
fn head_end(bytes: &[u8]) -> Option<(usize, usize)> {
    let crlf = bytes.windows(4).position(|w| w == b"\r\n\r\n").map(|at| (at, at + 4));
    let lf = bytes.windows(2).position(|w| w == b"\n\n").map(|at| (at, at + 2));
    match (crlf, lf) {
        (Some(a), Some(b)) => Some(if a.0 <= b.0 { a } else { b }),
        (a, b) => a.or(b),
    }
}

/// What `curl -D - -w "\n@@size=%{size_download}\n"` printed: the head of each response (informational ones too), the body of the last, and the size.
pub(in crate::site) fn parse_response(raw: &[u8]) -> Result<Response, String> {
    const MARK: &[u8] = b"\n@@size=";
    let at = rfind(raw, MARK).ok_or("curl printed no size line")?;
    let after = raw.get(at + MARK.len()..).ok_or("curl printed no size")?;
    let digits = String::from_utf8_lossy(after.split(|b| *b == b'\n').next().unwrap_or(&[])).trim().to_owned();
    let size: u64 = digits.parse().map_err(|_| format!("curl printed the size `{digits}`, which is no number"))?;
    let mut rest = raw.get(..at).ok_or("curl printed no response")?;
    loop {
        if !rest.starts_with(b"HTTP/") {
            return Err("curl printed no response head".into());
        }
        let (end, next) = head_end(rest).ok_or("the head of a response is not finished")?;
        let head = String::from_utf8_lossy(rest.get(..end).unwrap_or(&[])).into_owned();
        let after_head = rest.get(next..).unwrap_or(&[]);
        let mut lines = head.lines();
        let status_line = lines.next().unwrap_or("");
        let status: u16 = status_line
            .split_whitespace()
            .nth(1)
            .and_then(|code| code.parse().ok())
            .filter(|code| (100..=599).contains(code))
            .ok_or_else(|| format!("`{status_line}` is not a status line"))?;
        let mut headers = Vec::new();
        for line in lines.filter(|l| !l.trim().is_empty()) {
            let (name, value) = line.split_once(':').ok_or_else(|| format!("`{line}` is not a header"))?;
            headers.push((name.trim().to_ascii_lowercase(), value.trim().to_owned()));
        }
        if status < 200 {
            rest = after_head;
            continue;
        }
        return Ok(Response { status, headers, size, body: after_head.to_vec() });
    }
}
