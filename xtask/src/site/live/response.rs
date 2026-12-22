//! One response: the status, its headers (names in lower case, in the order they came), the bytes that came (what `curl` counted, whatever it kept) and the body when it was asked for.

/// One response: the status, its headers (names in lower case, in the order they came), the bytes that came (what `curl` counted, whatever it kept) and the body when it was asked for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::site) struct Response {
    pub(in crate::site) status: u16,
    pub(in crate::site) headers: Vec<(String, String)>,
    pub(in crate::site) size: u64,
    pub(in crate::site) body: Vec<u8>,
}

impl Response {
    /// The first header of that name (lower case).
    pub(in crate::site) fn header(&self, name: &str) -> Option<&str> {
        self.headers.iter().find(|(n, _)| n == name).map(|(_, v)| v.as_str())
    }
}
