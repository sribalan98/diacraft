//! A step of R11 that a page can fail, numbered as the rule numbers it (the clean, step 4, cannot fail).

/// A step of R11 that a page can fail, numbered as the rule numbers it (the clean, step 4, cannot fail).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// Step 1: the text is not Base64.
    Base64,
    /// Step 2: the bytes are not a DEFLATE stream.
    Inflate,
    /// Step 3: a `%` that is no escape, or bytes that are not UTF-8.
    UriDecode,
    /// Step 5: the text is not XML, or its root is not `mxGraphModel`.
    Parse,
}

impl Step {
    /// The step's number in R11.
    pub fn number(self) -> u8 {
        match self {
            Step::Base64 => 1,
            Step::Inflate => 2,
            Step::UriDecode => 3,
            Step::Parse => 5,
        }
    }

    /// The step in words.
    pub fn words(self) -> &'static str {
        match self {
            Step::Base64 => "Base64",
            Step::Inflate => "inflate",
            Step::UriDecode => "URI decoding",
            Step::Parse => "XML",
        }
    }
}
