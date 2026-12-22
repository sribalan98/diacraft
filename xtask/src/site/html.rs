//! Use a document parser here: even with its checks enabled, quick-xml 0.42's event reader accepts
//! illegal element names and multiple root elements. The site's XML grammar forbids both.

use super::File;
use super::links::Origins;
use roxmltree::{Document, Node, ParsingOptions};

/// The start of the address of a video on YouTube, as a page links it: `https://youtu.be/` and the video's id.
pub(super) const VIDEO_ADDRESS: &str = "https://youtu.be/";

/// The `type` of a script that holds data and no program: what a browser does not run, and what a content security policy does not see.
pub(super) const JSON_LD: &str = "application/ld+json";

/// The path of the Octicons `mark-github` icon (16 px grid; primer/octicons, MIT, its notice in `NOTICE`): the GitHub mark of the top bar's link, and the one inline drawing a
/// page may hold.
const GITHUB_MARK: &str = "M 6.766 11.328c-2.063-.25-3.516-1.734-3.516-3.656 0-.781.281-1.625.75-2.188-.203-.515-.172-1.609.063-2.062.625-.078 1.468.25 1.968.703.594-.187 1.219-.281 1.985-.281.765 0 1.39.094 1.953.265.484-.437 1.344-.765 1.969-.687.218.422.25 1.515.046 2.047.5.593.766 1.39.766 2.203 0 1.922-1.453 3.375-3.547 3.64.531.344.89 1.094.89 1.954v1.625c0 .468.391.734.86.547C 13.781 14.359 16 11.53 16 8.03 16 3.61 12.406 0 7.984 0 3.563 0 0 3.61 0 8.031a7.88 7.88 0 0 0 5.172 7.422c.422.156.828-.125.828-.547v-1.25c-.219.094-.5.156-.75.156-1.031 0-1.64-.562-2.078-1.609-.172-.422-.36-.672-.719-.719-.187-.015-.25-.093-.25-.187 0-.188.313-.328.625-.328.453 0 .844.281 1.25.86.313.452.64.655 1.031.655s.641-.14 1-.5c.266-.265.47-.5.657-.656";

/// The attributes the mark's `<svg>` has, and no other.
const GITHUB_MARK_ATTRIBUTES: [(&str, &str); 5] =
    [("viewBox", "0 0 16 16"), ("width", "16"), ("height", "16"), ("fill", "currentColor"), ("aria-hidden", "true")];

/// The elements a redirect page is made of, and the attributes they may have.
const REDIRECT_ELEMENTS: [&str; 8] = ["html", "head", "meta", "title", "link", "body", "p", "a"];
const REDIRECT_ATTRIBUTES: [&str; 9] = ["lang", "data-generated", "data-redirect", "charset", "http-equiv", "content", "rel", "href", "name"];

/// What the head of a page says of the page, as the parser reads it (character references resolved): the values the generated social cards and structured data are made from (`seo.rs`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Head {
    pub(super) title: String,
    pub(super) description: String,
    pub(super) og_title: String,
    pub(super) og_description: String,
    pub(super) og_image: String,
    pub(super) og_image_alt: Option<String>,
}

/// What a page says of a video it links, as the parser reads it (character references resolved, white space collapsed): what the structured data of the video is made from (`seo.rs`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Video {
    /// The address the link goes to: [`VIDEO_ADDRESS`] and the id.
    pub(super) address: String,
    /// The id YouTube gives the video: eleven letters, digits, `-` or `_`.
    pub(super) id: String,
    /// The path of the picture the link holds, on the pages' own site (`/assets/hashed/...`).
    pub(super) thumbnail: String,
    /// The words of the element the link is labelled by (`aria-labelledby`): the video's title.
    pub(super) name: String,
    /// The words of the element the link is described by (`aria-describedby`).
    pub(super) description: String,
    /// The `datetime` of the link's `<time>` that is a date (`YYYY-MM-DD`): the day the video was published.
    pub(super) upload_date: String,
    /// The `datetime` of the link's `<time>` that is a duration (`PT6M53S`): the video's length.
    pub(super) duration: String,
}

fn at(node: Node<'_, '_>, message: &str) -> String {
    let line = node.document().text_pos_at(node.range().start).row;
    format!("line {line}: {message}")
}

fn line_after(bytes: &[u8]) -> usize {
    bytes.iter().filter(|&&b| b == b'\n').count() + 1
}

pub(super) fn utf8(bytes: &[u8]) -> Result<&str, String> {
    std::str::from_utf8(bytes).map_err(|e| format!("line {}: XML: expected UTF-8: {e}", line_after(&bytes[..e.valid_up_to()])))
}

fn document(source: &str) -> Result<Document<'_>, String> {
    if source.len() as u64 > super::PAGE_BUDGET {
        return Err(format!("HTML alone exceeds the {}-byte budget", super::PAGE_BUDGET));
    }
    let start = source.trim_start_matches([' ', '\t', '\r', '\n']);
    if !start.starts_with("<!DOCTYPE html>") {
        let line = line_after(&source.as_bytes()[..source.len() - start.len()]);
        return Err(format!("line {line}: XML: expected <!DOCTYPE html>"));
    }
    // Only the literal, empty HTML5 doctype above is possible. The XML grammar rejects a second doctype;
    // the default entity resolver performs no I/O.
    let options = ParsingOptions { allow_dtd: true, ..ParsingOptions::default() };
    Document::parse_with_options(source, options).map_err(|e| {
        // These errors have no stored position in roxmltree: the parser discovered the missing element at EOF.
        let line = match e {
            roxmltree::Error::UnclosedRootNode | roxmltree::Error::NoRootNode | roxmltree::Error::UnexpectedEndOfStream => {
                line_after(source.as_bytes())
            }
            _ => e.pos().row as usize,
        };
        format!("line {line}: XML: {e}")
    })
}

/// roxmltree replaces non-scalar numeric references with U+FFFD. Reject them where XML expands references,
/// while preserving their literal spelling in comments, processing instructions and CDATA sections.
fn check_numeric_references(doc: &Document<'_>) -> Result<bool, String> {
    let source = doc.input_text();
    if !source.contains("&#") {
        return Ok(false);
    }
    let mut rest = source;
    while let Some(start) = rest.find(['<', '&']) {
        rest = &rest[start..];
        let delimiter = [("<!--", "-->"), ("<![CDATA[", "]]>"), ("<?", "?>")].into_iter().find(|(open, _)| rest.starts_with(open));
        if let Some((_, close)) = delimiter {
            // A well-formed document has already been parsed, so these delimiters are paired.
            rest = rest.split_once(close).ok_or("unterminated XML literal")?.1;
        } else if let Some(reference) = rest.strip_prefix("&#") {
            let (digits, tail) = reference.split_once(';').ok_or("unterminated XML reference")?;
            let code = if let Some(hex) = digits.strip_prefix('x') { u32::from_str_radix(hex, 16) } else { digits.parse() };
            if code.ok().and_then(char::from_u32).is_none() {
                let line = doc.text_pos_at(source.len() - rest.len()).row;
                return Err(format!("line {line}: XML: invalid character reference &#{digits};"));
            }
            rest = tail;
        } else {
            rest = &rest[1..];
        }
    }
    Ok(true)
}

/// Missing children point to the enclosing element. Duplicates point to the extra element.
fn required<'a, 's>(parent: Node<'a, 's>, tag: &str, attr: Option<(&str, &str)>) -> Result<Node<'a, 's>, String> {
    let mut found = parent.children().filter(|n| n.has_tag_name(tag) && attr.is_none_or(|(name, value)| n.attribute(name) == Some(value)));
    let label = attr.map_or(tag, |(_, value)| value);
    let first = found.next().ok_or_else(|| at(parent, &format!("missing {label}")))?;
    if let Some(extra) = found.next() {
        return Err(at(extra, &format!("duplicate {label}")));
    }
    Ok(first)
}

/// The [`Head`] of the page `source`. A page that has no title, description or `og:title`, `og:description` or `og:image` is an error, as is a duplicate of any of them.
pub(super) fn head(source: &str) -> Result<Head, String> {
    let doc = document(source)?;
    let head = required(doc.root_element(), "head", None)?;
    let meta = |key: &str, value: &str| -> Result<String, String> {
        let node = required(head, "meta", Some((key, value)))?;
        node.attribute("content").map(str::to_owned).ok_or_else(|| at(node, &format!("missing content for {value}")))
    };
    let title = required(head, "title", None)?.children().filter_map(|n| n.text().filter(|_| n.is_text())).collect::<String>();
    let alt = head
        .children()
        .filter(|n| n.has_tag_name("meta") && n.attribute("property") == Some("og:image:alt"))
        .map(|n| n.attribute("content").unwrap_or("").to_owned())
        .next();
    Ok(Head {
        title: title.trim().to_owned(),
        description: meta("name", "description")?,
        og_title: meta("property", "og:title")?,
        og_description: meta("property", "og:description")?,
        og_image: meta("property", "og:image")?,
        og_image_alt: alt,
    })
}

/// Whether `id` is the id of a video on YouTube: eleven letters, digits, `-` or `_`.
fn video_id(id: &str) -> bool {
    id.len() == 11 && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

/// The words of `node`: its text and its descendants', with the white space between them made one space.
fn words(node: Node<'_, '_>) -> String {
    let text: String = node.descendants().filter_map(|n| n.text().filter(|_| n.is_text())).collect();
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The words of the element whose id the attribute `attr` of `link` names (`aria-labelledby`, `aria-describedby`): one id, an element that has it, and words in it.
fn named_words(doc: &Document<'_>, link: Node<'_, '_>, attr: &str) -> Result<String, String> {
    let id =
        link.attribute(attr).map(str::trim).filter(|id| !id.is_empty()).ok_or_else(|| at(link, &format!("the link to a video has no {attr}")))?;
    if id.contains(char::is_whitespace) {
        return Err(at(link, &format!("the {attr} of the link to a video names one id, and `{id}` is more")));
    }
    let node = doc
        .descendants()
        .find(|n| n.is_element() && n.attribute("id") == Some(id))
        .ok_or_else(|| at(link, &format!("the {attr} of the link to a video names no element with the id `{id}`")))?;
    let text = words(node);
    if text.is_empty() {
        return Err(at(node, &format!("the element the link to a video names by {attr} has no words")));
    }
    Ok(text)
}

/// The videos a page links: each `<a data-video="">` is one, and says what the structured data of the video holds. The link goes to the video ([`VIDEO_ADDRESS`] and its id), holds
/// one picture whose `src` is a path of the site (the video's picture), and holds two `<time>` elements, one whose `datetime` is a date (the day it was published) and one whose `datetime` is a
/// duration (its length); its `aria-labelledby` names the element that holds the video's title and its `aria-describedby` the element that describes it. Anything else marked `data-video` is an
/// error, and so is a link that does not say all of this: the data would say what the page does not.
pub(super) fn videos(source: &str) -> Result<Vec<Video>, String> {
    let doc = document(source)?;
    let mut found = Vec::new();
    for link in doc.descendants().filter(|n| n.is_element() && n.has_attribute("data-video")) {
        if !link.has_tag_name("a") {
            return Err(at(link, "data-video marks the link to a video, an <a> element"));
        }
        let address = link.attribute("href").unwrap_or("");
        let id = address.strip_prefix(VIDEO_ADDRESS).filter(|id| video_id(id)).ok_or_else(|| {
            at(
                link,
                &format!(
                    "the link marked data-video goes to `{address}`, which is not the address of a video on YouTube ({VIDEO_ADDRESS} and its id)"
                ),
            )
        })?;
        let mut pictures = link.descendants().filter(|n| n.has_tag_name("img"));
        let (Some(picture), None) = (pictures.next(), pictures.next()) else {
            return Err(at(link, "the link to a video holds one picture, the video's"));
        };
        let thumbnail = picture.attribute("src").unwrap_or("");
        if !thumbnail.starts_with('/') || thumbnail.starts_with("//") {
            return Err(at(picture, &format!("the picture of a video is a path of the site, and `{thumbnail}` is not")));
        }
        let (mut dates, mut durations) = (Vec::new(), Vec::new());
        for time in link.descendants().filter(|n| n.has_tag_name("time")) {
            let value = time.attribute("datetime").unwrap_or("");
            if super::seo::valid_date(value) {
                dates.push(value);
            } else if super::seo::valid_duration(value) {
                durations.push(value);
            } else {
                return Err(at(
                    time,
                    &format!("the datetime `{value}` of a time in the link to a video is neither a date nor a duration (YYYY-MM-DD, or PT6M53S)"),
                ));
            }
        }
        let [upload_date] = dates[..] else {
            return Err(at(link, "the link to a video holds one time that is a date, the day the video was published"));
        };
        let [duration] = durations[..] else {
            return Err(at(link, "the link to a video holds one time that is a duration, the video's length"));
        };
        found.push(Video {
            address: address.to_owned(),
            id: id.to_owned(),
            thumbnail: thumbnail.to_owned(),
            name: named_words(&doc, link, "aria-labelledby")?,
            description: named_words(&doc, link, "aria-describedby")?,
            upload_date: upload_date.to_owned(),
            duration: duration.to_owned(),
        });
    }
    Ok(found)
}

/// The structured data of a page: JSON that is an object with the schema.org context and a type (`seo.rs` writes it; a browser and a search engine read it as text, so it must parse).
fn json_ld(script: Node<'_, '_>) -> Result<(), String> {
    if script.has_attribute("src") {
        return Err(at(script, "a JSON-LD script has its data inline and no src"));
    }
    let text: String = script.descendants().filter_map(|n| n.text().filter(|_| n.is_text())).collect();
    let value: serde_json::Value = serde_json::from_str(&text).map_err(|e| at(script, &format!("JSON-LD that is not JSON: {e}")))?;
    let object = value.as_object().ok_or_else(|| at(script, "JSON-LD must be one object"))?;
    if object.get("@context").and_then(serde_json::Value::as_str) != Some("https://schema.org") {
        return Err(at(script, "JSON-LD must have the context https://schema.org"));
    }
    if !object.get("@type").and_then(serde_json::Value::as_str).is_some_and(|t| !t.is_empty()) {
        return Err(at(script, "JSON-LD must have a @type"));
    }
    Ok(())
}

/// Whether `node` has exactly the attributes `expected`, each with that value, and none in a namespace.
fn has_exactly(node: Node<'_, '_>, expected: &[(&str, &str)]) -> bool {
    node.attributes().len() == expected.len() && node.attributes().all(|a| a.namespace().is_none() && expected.contains(&(a.name(), a.value())))
}

/// An `<svg>` of a page is the GitHub mark or an error. An inline drawing can run a script, load a file and name another site, and the checks of links, names and assets read
/// none of that. So the mark is pinned: its attributes, and one child, a `<path>` whose one attribute is the path, with nothing but white space beside it.
fn github_mark(svg: Node<'_, '_>) -> Result<(), String> {
    let mut children = svg.children().filter(|n| !(n.is_text() && n.text().is_some_and(|text| text.trim().is_empty())));
    let one_path = matches!(
        (children.next(), children.next()),
        (Some(path), None) if path.has_tag_name("path") && has_exactly(path, &[("d", GITHUB_MARK)]) && !path.has_children()
    );
    if one_path && has_exactly(svg, &GITHUB_MARK_ATTRIBUTES) { Ok(()) } else { Err(at(svg, "unsupported base or svg element")) }
}

fn structure(doc: &Document<'_>, canonical: Option<&str>) -> Result<(), String> {
    let root = doc.root_element();
    if !root.has_tag_name("html") {
        return Err(at(root, "expected html as the root element"));
    }
    let head = required(root, "head", None)?;
    let body = required(root, "body", None)?;
    for child in root.children() {
        if child.is_element() && child != head && child != body || child.is_text() && !child.text().unwrap_or("").trim().is_empty() {
            return Err(at(child, "only head and body belong directly under html"));
        }
    }
    if head.next_sibling_element() != Some(body) {
        return Err(at(body, "body must follow head"));
    }
    let title = required(head, "title", None)?;
    if !title.children().any(|n| n.is_text() && n.text().is_some_and(|s| !s.trim().is_empty())) {
        return Err(at(title, "empty title"));
    }
    let description = required(head, "meta", Some(("name", "description")))?;
    if description.attribute("content").is_none_or(|s| s.trim().is_empty()) {
        return Err(at(description, "empty description"));
    }
    for (tag, selector, field) in
        [("link", ("rel", "canonical"), "href"), ("meta", ("property", "og:url"), "content"), ("meta", ("property", "og:image"), "content")]
    {
        let node = required(head, tag, Some(selector))?;
        let value = node.attribute(field).ok_or_else(|| at(node, &format!("missing {field} for {}", selector.1)))?;
        if selector.1 != "og:image"
            && let Some(expected) = canonical
            && value != expected
        {
            return Err(at(node, &format!("expected {} to be {expected}; run cargo xtask site --write to refresh it", selector.1)));
        }
    }
    for element in root.descendants().filter(Node::is_element) {
        match element.tag_name().name() {
            "html" | "head" | "body" if element != root && element != head && element != body => {
                return Err(at(element, "misplaced html, head or body"));
            }
            "base" => return Err(at(element, "unsupported base or svg element")),
            "svg" => github_mark(element)?,
            _ if element.has_attribute("srcdoc") => return Err(at(element, "unsupported embedded document")),
            "script" if element.attribute("type") == Some(JSON_LD) => json_ld(element)?,
            "img" => validate_img(element)?,
            _ => {}
        }
    }
    Ok(())
}

fn validate_img(img: Node<'_, '_>) -> Result<(), String> {
    let positive = |s: &str| s.bytes().all(|b| b.is_ascii_digit()) && s.bytes().any(|b| b != b'0');
    if !img.has_attribute("alt")
        || !img.has_attribute("src") && !img.has_attribute("srcset")
        || !img.attribute("width").is_some_and(positive)
        || !img.attribute("height").is_some_and(positive)
    {
        return Err(at(img, "img requires alt, src or srcset, and positive integer width and height"));
    }
    Ok(())
}

/// The structure of a page at the old address of a merged help topic (`cargo xtask help --write`): a refresh to the topic's page, one plain link to the same page, its
/// canonical address, and nothing else. `domain` is the site's, when the canonical address is held to it.
fn redirect_structure(doc: &Document<'_>, domain: Option<&str>) -> Result<(), String> {
    let root = doc.root_element();
    if !root.has_tag_name("html") {
        return Err(at(root, "expected html as the root element"));
    }
    for node in doc.descendants().filter(Node::is_element) {
        let tag = node.tag_name().name();
        if !REDIRECT_ELEMENTS.contains(&tag) {
            return Err(at(node, &format!("a redirect page holds no {tag} element")));
        }
        if let Some(attr) = node.attributes().find(|a| !REDIRECT_ATTRIBUTES.contains(&a.name())) {
            return Err(at(node, &format!("a redirect page holds no {} attribute", attr.name())));
        }
    }
    let head = required(root, "head", None)?;
    let body = required(root, "body", None)?;
    let title = required(head, "title", None)?;
    if !title.children().any(|n| n.is_text() && n.text().is_some_and(|s| !s.trim().is_empty())) {
        return Err(at(title, "empty title"));
    }
    let refresh = required(head, "meta", Some(("http-equiv", "refresh")))?;
    let to = refresh
        .attribute("content")
        .and_then(|content| content.strip_prefix("0; url="))
        .filter(|to| to.starts_with('/') && !to.starts_with("//") && !to.contains(['#', '?', ' ']))
        .ok_or_else(|| at(refresh, "a redirect page refreshes at once to a page of the site: content=\"0; url=/folder/name.html\""))?;
    let links: Vec<Node<'_, '_>> = body.descendants().filter(|n| n.has_tag_name("a")).collect();
    let [link] = links.as_slice() else { return Err(at(body, "a redirect page holds one link, to where it sends the reader")) };
    if link.attribute("href") != Some(to) {
        return Err(at(*link, &format!("the link of a redirect page goes to `{to}`, as its refresh does")));
    }
    let canonical = required(head, "link", Some(("rel", "canonical")))?;
    let route = to.trim_start_matches('/');
    let route = route.strip_suffix(".html").unwrap_or(route);
    if let Some(domain) = domain
        && canonical.attribute("href") != Some(format!("{domain}/{route}").as_str())
    {
        return Err(at(canonical, &format!("expected canonical to be {domain}/{route}, the page the redirect goes to")));
    }
    Ok(())
}

/// Check the source before replacing settings-dependent values in it.
pub(super) fn before_write(source: &str) -> Result<(), String> {
    let doc = document(source)?;
    check_numeric_references(&doc)?;
    if xtask::pages::help::site::is_redirect(source) { redirect_structure(&doc, None) } else { structure(&doc, None) }
}

pub(super) fn parse(name: &str, source: &str, origins: &Origins, file: &mut File) -> Result<(), String> {
    let route = name.strip_suffix("index.html").filter(|parent| parent.is_empty() || parent.ends_with('/')).or_else(|| name.strip_suffix(".html"));
    let canonical = format!("{}/{}", origins.domain, route.ok_or("invalid HTML filename")?);
    let doc = document(source)?;
    let numeric_refs = check_numeric_references(&doc)?;
    let allowed = super::allowed(name);
    let denied = super::denied(name);
    file.redirect = xtask::pages::help::site::is_redirect(source);
    if file.redirect {
        redirect_structure(&doc, Some(&origins.domain))?;
    } else {
        structure(&doc, Some(&canonical))?;
    }
    for node in doc.descendants() {
        if node.is_element() {
            collect(node, file).map_err(|e| at(node, &e))?;
        }
        if numeric_refs {
            let text = node.text().filter(|_| node.is_text()).into_iter().chain(node.attributes().map(|a| a.value()));
            for value in text {
                super::brands(value, &allowed, &denied).and_then(|()| super::links::hosts(value, origins, name)).map_err(|e| at(node, &e))?;
            }
        }
    }
    Ok(())
}

fn collect(node: Node<'_, '_>, file: &mut File) -> Result<(), String> {
    let tag = node.tag_name().name();
    for attr in node.attributes().filter(|a| a.namespace().is_none()) {
        let value = attr.value();
        match (tag, attr.name()) {
            (_, "id") if value.is_empty() || !file.ids.insert(value.to_owned()) => return Err(format!("empty or duplicate id {value:?}")),
            ("a" | "area", "href") | (_, "action" | "formaction" | "cite") => file.links.push(value.to_owned()),
            (_, "src" | "poster") | ("object", "data") => file.assets.push(value.to_owned()),
            ("link", "href") if node.attribute("rel") != Some("canonical") => file.assets.push(value.to_owned()),
            ("meta", "content") if node.attribute("property") == Some("og:image") || node.attribute("name") == Some("twitter:image") => {
                file.assets.push(value.to_owned())
            }
            (_, "srcset" | "imagesrcset") => {
                for candidate in value.split(',') {
                    let url = candidate.split_ascii_whitespace().next().ok_or("empty srcset candidate")?;
                    file.assets.push(url.to_owned());
                }
            }
            _ => {}
        }
    }
    Ok(())
}
