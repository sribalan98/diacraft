use super::app::tests::Dir;
use super::html;
use super::links::Origins;
use super::settings::{self, DateSource};
use super::{finisher, inspect, inventory, workspace_licences, workspace_version};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use xtask::pages::help::keys::Keys;
use xtask::pages::help::site::{MARK, verify, write};

const DOMAIN: &str = "https://example.invalid";
const TABLE: &str = include_str!("tests.tsv");

const HEADERS: &str = "/*\n  Content-Security-Policy: default-src 'self'; script-src 'self'; connect-src 'self' https://api.github.com; img-src 'self'; style-src 'self'; frame-ancestors 'none'\n  X-Content-Type-Options: nosniff\n  Referrer-Policy: no-referrer\n  Permissions-Policy: camera=(), microphone=(), geolocation=()\n";

const HTML: &str = r##"<!DOCTYPE html><html lang="en"><head><title>Drawing</title><meta name="description" content="A drawing guide." />
<link rel="canonical" href="https://example.invalid/" /><meta property="og:url" content="https://example.invalid/" />
<meta property="og:image" content="https://example.invalid/art.png" /><link rel="stylesheet" href="/style.css" />
<link rel="manifest" href="/site.webmanifest" /></head><body><main id="start"><a href="/guides/g.html#open">Open</a>
<picture><source srcset="/small.webp 1x, /large.webp 2x" /><img src="/art.png" width="8" height="8" alt="A drawing" /></picture>
<script src="/download.js"></script></main></body></html>"##;

/// The Octicons `mark-github` path (16 px grid), as the file `icons/mark-github-16.svg` of primer/octicons has it.
const GITHUB_MARK: &str = "M 6.766 11.328c-2.063-.25-3.516-1.734-3.516-3.656 0-.781.281-1.625.75-2.188-.203-.515-.172-1.609.063-2.062.625-.078 1.468.25 1.968.703.594-.187 1.219-.281 1.985-.281.765 0 1.39.094 1.953.265.484-.437 1.344-.765 1.969-.687.218.422.25 1.515.046 2.047.5.593.766 1.39.766 2.203 0 1.922-1.453 3.375-3.547 3.64.531.344.89 1.094.89 1.954v1.625c0 .468.391.734.86.547C 13.781 14.359 16 11.53 16 8.03 16 3.61 12.406 0 7.984 0 3.563 0 0 3.61 0 8.031a7.88 7.88 0 0 0 5.172 7.422c.422.156.828-.125.828-.547v-1.25c-.219.094-.5.156-.75.156-1.031 0-1.64-.562-2.078-1.609-.172-.422-.36-.672-.719-.719-.187-.015-.25-.093-.25-.187 0-.188.313-.328.625-.328.453 0 .844.281 1.25.86.313.452.64.655 1.031.655s.641-.14 1-.5c.266-.265.47-.5.657-.656";

struct Fixture(PathBuf);

impl Fixture {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let path = std::env::temp_dir().join(format!("diacraft-site-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
        fs::create_dir(&path).unwrap();
        let site = Self(path);
        for (name, content) in [
            ("index.html", HTML),
            ("guides/g.html", &HTML.replace("invalid/\"", "invalid/guides/g\"").replace("id=\"start\"", "id=\"open\"")),
            ("style.css", "body {background-image:url('/paper.png')}"),
            ("download.js", "const api = 'https://api.github.com/repos/';"),
            ("site.webmanifest", r#"{"start_url":"/","icons":[{"src":"/icon.png"}]}"#),
            ("sitemap.xml", r#"<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9"><url><loc>https://example.invalid/</loc></url></urlset>"#),
            ("_headers", HEADERS),
            ("art.png", "art"),
            ("small.webp", "small"),
            ("large.webp", "large"),
            ("icon.png", "icon"),
            ("paper.png", "paper"),
        ] {
            site.write(name, content);
        }
        site
    }

    fn write(&self, name: &str, content: impl AsRef<[u8]>) {
        let path = self.0.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, content).unwrap();
    }

    fn rejects(&self, diagnostic: &str) {
        let err = check(&self.0, DOMAIN).unwrap_err();
        assert!(err.contains(diagnostic), "expected {diagnostic:?} in {err:?}");
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

fn rows_for(case: &str, count: usize) -> Vec<diacraft_testkit_base::tsv::Row> {
    let rows: Vec<_> = diacraft_testkit_base::tsv::rows(TABLE).into_iter().filter(|row| row.get("case") == case).collect();
    assert_eq!(rows.len(), count, "{case}");
    rows
}

/// The pages' check, for a site with this domain and the app at an address of its own that no test page names.
pub(super) fn check(dir: &Path, domain: &str) -> Result<(), String> {
    inspect(dir, &Origins::new(domain, "https://app.example.invalid"), inventory(dir)?).map(|_| ())
}

#[test]
fn valid_site_resolves_fragments_and_counts_shared_assets_once() {
    let site = Fixture::new();
    site.write("art.png", vec![0; 960_000]);
    site.write(
        "guides/g.html",
        HTML.replace("invalid/\"", "invalid/guides/g\"")
            .replace("id=\"start\"", "id=\"open\"")
            .replace("/guides/g.html#open", "../index.html?view=light&amp;size=s#start"),
    );
    check(&site.0, DOMAIN).unwrap();
}

#[test]
fn malformed_page_and_missing_head_metadata_fail() {
    let site = Fixture::new();
    for row in rows_for("malformed", 5) {
        let (from, to, diagnostic) = (row.get("from"), row.get("to"), row.get("diagnostic"));
        site.write("index.html", HTML.replace(from, to));
        site.rejects(diagnostic);
    }
}

#[test]
fn markup_location_for_invalid_xml_points_to_the_page_and_input_line() {
    let site = Fixture::new();
    for bad in [
        "<1bad/>",
        "<p>bad\u{1}text</p>",
        "<p title=\"bad\u{7}attribute\"/>",
        "<p>&#1;</p>",
        "<p>&#xD800;</p>",
        "<p title=\"&#1114112;\"/>",
        "<p>&unknown;</p>",
        "<p class=\"first\" class=\"second\"/>",
        "<p></span>",
        "<p></p></p>",
        "<p title=\"ok\" bad$name=\"v\"/>",
    ] {
        site.write("index.html", HTML.replace("<picture>", &format!("{bad}<picture>")));
        site.rejects("index.html: line 5: XML");
    }
    site.write("index.html", format!("{HTML}\n<html/>"));
    site.rejects("index.html: line 7: XML");
    site.write("index.html", HTML.trim_end_matches("</html>"));
    site.rejects("index.html: line 6: XML");
    let mut bad_encoding = HTML.as_bytes().to_owned();
    let offset = HTML.find("<picture>").unwrap();
    bad_encoding[offset] = 0xff;
    site.write("index.html", bad_encoding);
    site.rejects("index.html: line 5: XML");
}

#[test]
fn reference_spellings_in_comments_and_cdata_are_literal() {
    let site = Fixture::new();
    site.write("index.html", HTML.replace("<picture>", "<!-- &#xD800; --><?note &#1114112;?><p><![CDATA[&#1114112;]]></p><picture>"));
    check(&site.0, DOMAIN).unwrap();
}

#[test]
fn markup_location_for_invalid_html_points_to_the_element() {
    let site = Fixture::new();
    for row in rows_for("invalid_html", 4) {
        let (from, to, expected) = (row.get("from"), row.get("to"), row.get("diagnostic"));
        site.write("index.html", HTML.replace(from, to));
        site.rejects(&format!("index.html: {expected}"));
    }
}

#[test]
fn markup_location_is_reported_by_the_site_command_before_generation() {
    // The site folder is in a repository root, which holds the workspace's version: the pages are made for that release.
    let root = Fixture::new();
    root.write("Cargo.toml", "[workspace.package]\nversion = \"0.2.0\"\nlicense = \"MIT\"\n");
    root.write("LICENSE-MIT", "MIT");
    let site = root.0.join("site");
    // A draft: every download has a setting, and none has a name yet.
    let assets: Vec<String> = super::settings::DOWNLOADS.iter().map(|id| format!(r#""{id}":"""#)).collect();
    root.write(
        "site/site.json",
        format!(
            r#"{{"domain":"https://example.invalid","app_url":"https://app.example.invalid","repository":"owner/repo","assets":{{{}}}}}"#,
            assets.join(",")
        ),
    );
    root.write("site/index.html", HTML.replace("<link rel=\"canonical\"", "<link 2bad=\"y\""));
    for args in [&[][..], &["--write"][..]] {
        let error = super::run(&site, args).unwrap_err();
        assert!(error.contains("index.html: line 2: XML"), "{error}");
    }
}

/// The one inline drawing a page may hold is the GitHub mark of the top bar's link: an inline SVG can run a script, name other sites and load files that the
/// check does not see, so any other drawing, and the mark with anything added to it or changed, is refused.
#[test]
fn the_only_inline_drawing_a_page_may_hold_is_the_github_mark() {
    let site = Fixture::new();
    let page = |drawing: &str| HTML.replace("<picture>", &format!("{drawing}<picture>"));
    let svg = r#"<svg viewBox="0 0 16 16" width="16" height="16" fill="currentColor" aria-hidden="true">"#;
    let path = format!(r#"<path d="{GITHUB_MARK}"/>"#);
    for good in [format!("{svg}{path}</svg>"), format!("{svg}\n  {path}\n</svg>")] {
        site.write("index.html", page(&good));
        check(&site.0, DOMAIN).unwrap_or_else(|e| panic!("{good}: {e}"));
    }
    for bad in [
        r#"<svg/>"#.to_owned(),
        format!("{svg}</svg>"),
        format!("{svg}<path d=\"M0 0h16v16z\"/></svg>"),
        format!("{svg}{path}{path}</svg>"),
        format!("{svg}{path}<script>x()</script></svg>"),
        format!("{svg}{path}<style>a{{}}</style></svg>"),
        format!("{svg}<use href=\"https://example.com/x.svg#a\"/></svg>"),
        format!("{svg}<path d=\"{GITHUB_MARK}\" onclick=\"x()\"/></svg>"),
        format!("{svg}<path d=\"{GITHUB_MARK}\">words</path></svg>"),
        format!("{svg}words{path}</svg>"),
        format!("{svg}<!-- note -->{path}</svg>"),
        format!("{svg}<svg>{path}</svg></svg>"),
        format!("{}{path}</svg>", svg.replace("fill=\"currentColor\"", "fill=\"url(#a)\"")),
        format!("{}{path}</svg>", svg.replace(" aria-hidden=\"true\"", "")),
        format!("{}{path}</svg>", svg.replace("<svg ", "<svg onload=\"x()\" ")),
        format!("{}{path}</svg>", svg.replace("<svg ", "<svg style=\"color:red\" ")),
        format!("{}{path}</svg>", svg.replace("<svg ", "<svg xmlns:x=\"urn:x\" x:fill=\"currentColor\" ")),
        format!("{}{path}</svg>", svg.replace("viewBox=\"0 0 16 16\"", "viewBox=\"0 0 99 99\"")),
    ] {
        site.write("index.html", page(&bad));
        let error = check(&site.0, DOMAIN).unwrap_err();
        assert!(error.contains("unsupported base or svg element"), "{bad}: {error}");
    }
}

#[test]
fn images_need_alt_and_positive_dimensions() {
    let site = Fixture::new();
    for attr in ["alt=\"A drawing\"", "width=\"8\"", "height=\"8\""] {
        site.write("index.html", HTML.replace(attr, ""));
        site.rejects("img");
    }
    site.write("index.html", HTML.replace("width=\"8\"", "width=\"0\""));
    site.rejects("img");
}

#[test]
fn links_fragments_and_picture_candidates_must_exist() {
    let site = Fixture::new();
    for row in rows_for("links", 4) {
        let (from, to, diagnostic) = (row.get("from"), row.get("to"), row.get("diagnostic"));
        site.write("index.html", HTML.replace(from, to));
        site.rejects(diagnostic);
    }
}

#[test]
fn every_text_file_and_url_attribute_is_checked_for_foreign_hosts() {
    for row in rows_for("foreign_host", 6) {
        let (name, body) = (row.get("name"), row.get("body"));
        let site = Fixture::new();
        site.write(name, body);
        site.rejects(name);
    }
    let site = Fixture::new();
    site.write("index.html", HTML.replace("/guides/g.html#open", "java&#115;cript:alert(1)"));
    site.rejects("index.html");
}

/// A page may link the documentation it cites (the help of LibreOffice, the foundation's wiki, draw.io's documentation), and that is all the allowance is: another host is refused in a
/// page, and those hosts are refused in a script, a style, the data of the site and any picture or script a page loads from them.
#[test]
fn a_page_may_link_the_documentation_it_cites_and_nothing_else_may_name_those_hosts() {
    let sources = [
        "https://help.libreoffice.org/latest/en-US/text/shared/02/18010000.html",
        "https://wiki.documentfoundation.org/index.php?oldid=886199",
        "https://www.drawio.com/docs/features/",
    ];
    let site = Fixture::new();
    for url in sources {
        site.write(
            "index.html",
            HTML.replace(
                "<a href=\"/guides/g.html#open\">Open</a>",
                &format!("<a href=\"/guides/g.html#open\">Open</a><a href=\"{url}\">Source</a>"),
            ),
        );
        check(&site.0, DOMAIN).unwrap();
    }
    for url in [
        "https://docs.libreoffice.org/x.html",
        "https://drawio.com/docs/",
        "https://www.drawio.com.unlisted.invalid/docs/",
        "http://www.drawio.com/docs/",
    ] {
        site.write(
            "index.html",
            HTML.replace(
                "<a href=\"/guides/g.html#open\">Open</a>",
                &format!("<a href=\"/guides/g.html#open\">Open</a><a href=\"{url}\">Source</a>"),
            ),
        );
        site.rejects("origin");
    }
    // A picture or a script from those hosts is a request the page makes: an external asset, refused.
    for row in rows_for("external_asset", 2) {
        let (from, to, diagnostic) = (row.get("from"), row.get("to"), row.get("diagnostic"));
        site.write("index.html", HTML.replace(from, to));
        site.rejects(diagnostic);
    }
    site.write("index.html", HTML);
    // A file that is no page keeps the old rule.
    for row in rows_for("foreign_host_youtube", 4) {
        let (name, body) = (row.get("name"), row.get("body"));
        let site = Fixture::new();
        site.write(name, body);
        site.rejects(name);
    }
}

/// A page may link the project's videos on YouTube (the tour, the Short, the channel) at the two hosts their addresses use, and that is all the allowance is: a picture or a script
/// from YouTube is an external asset and refused (the home page shows the tour's picture from its own site), another host of YouTube's or plain HTTP is refused in a page, and a file that is no
/// page may not name YouTube at all.
#[test]
fn a_page_may_link_videos_on_youtube_and_loads_nothing_from_it() {
    let link = |url: &str| {
        HTML.replace("<a href=\"/guides/g.html#open\">Open</a>", &format!("<a href=\"/guides/g.html#open\">Open</a><a href=\"{url}\">Watch</a>"))
    };
    let site = Fixture::new();
    for url in
        ["https://youtu.be/eEROjf1YHEA", "https://www.youtube.com/shorts/lcnmzfaxEDA", "https://www.youtube.com/@DiaCraft-app?sub_confirmation=1"]
    {
        site.write("index.html", link(url));
        check(&site.0, DOMAIN).unwrap();
    }
    for url in [
        "https://youtube.com/shorts/lcnmzfaxEDA",
        "https://m.youtube.com/watch?v=eEROjf1YHEA",
        "http://youtu.be/eEROjf1YHEA",
        "https://www.youtube.com.unlisted.invalid/x",
        "https://youtu.be.unlisted.invalid/x",
        "https://i.ytimg.com/vi/eEROjf1YHEA/hqdefault.jpg",
    ] {
        site.write("index.html", link(url));
        site.rejects("origin");
    }
    for row in rows_for("youtube_asset", 3) {
        let (from, to, diagnostic) = (row.get("from"), row.get("to"), row.get("diagnostic"));
        site.write("index.html", HTML.replace(from, to));
        site.rejects(diagnostic);
    }
    site.write("index.html", HTML);
    for row in rows_for("youtube_nonpage", 4) {
        let (name, body) = (row.get("name"), row.get("body"));
        let site = Fixture::new();
        site.write(name, body);
        site.rejects(name);
    }
}

#[test]
fn vendor_and_suite_bans_apply_to_names_and_content() {
    let site = Fixture::new();
    for term in xtask::release::brands::DENY.iter().chain(xtask::release::brands::BANNED_NAMES) {
        site.write("about.txt", format!("A {} guide", term.to_uppercase()));
        site.rejects("about.txt");
    }
    site.write("about.txt", "ordinary words: revisions, supervision");
    let term = xtask::release::brands::DENY.first().unwrap();
    site.write(&format!("{term}-guide.txt"), "example");
    site.rejects("-guide.txt");
}

/// The owner, 2026-11-25 ("Yes use it for SEO with no restrictions", for the site's pages only): a page may name the product anywhere, in its text, its
/// attributes and its head, in any case and through character references. The company's name and the other vendors' are refused in a page outside the
/// trademark line, as before, and the product's name is refused in the site's other files (its style, script and data) and in any file name.
#[test]
fn a_page_names_the_product_anywhere_and_the_company_only_in_the_trademark_line() {
    let site = Fixture::new();
    let trademark = xtask::release::brands::TRADEMARK;
    assert_eq!(xtask::release::brands::allowed_in("site/privacy.html"), [trademark]);
    let name = xtask::release::brands::SITE_PAGE_NAMES[0];
    let page =
        |body: &str| HTML.replace("<a href=\"/guides/g.html#open\">Open</a>", &format!("<a href=\"/guides/g.html#open\">Open</a><p>{body}</p>"));
    let encoded: String = name.chars().map(|c| format!("&#{};", u32::from(c))).collect();
    for body in [
        format!("A free {name} alternative. {trademark}"),
        format!("{} files (<code>.vsdx</code>) on Linux", name.to_uppercase()),
        format!("<span title=\"{name} for Mac\">{encoded} files</span>"),
    ] {
        site.write("index.html", page(&body));
        check(&site.0, DOMAIN).unwrap();
    }
    site.write("index.html", HTML.replace("<title>Drawing</title>", &format!("<title>Free {name} alternative</title>")));
    check(&site.0, DOMAIN).unwrap();
    // A guide is a page too.
    site.write("index.html", HTML);
    let guide = HTML.replace("invalid/\"", "invalid/guides/g\"").replace("id=\"start\"", "id=\"open\"");
    site.write("guides/g.html", guide.replace("<main id=\"open\">", &format!("<main id=\"open\"><p>Open {name} files</p>")));
    check(&site.0, DOMAIN).unwrap();
    // The company's name and another vendor's outside the trademark line, written out or through character references.
    let company = xtask::release::brands::DENY[0];
    let company_encoded: String = company.chars().map(|c| format!("&#{};", u32::from(c))).collect();
    for other in [format!("{trademark} Made by {company}."), format!("{company_encoded} files"), "A Lucidchart import".to_owned()] {
        site.write("index.html", page(&other));
        site.rejects("banned name");
    }
    // The product's name in a file of the site that is not a page, and in a file name.
    site.write("index.html", HTML);
    site.write("style.css", format!("/* {name} */ body {{background-image:url('/paper.png')}}"));
    site.rejects("banned name");
    site.write("style.css", "body {background-image:url('/paper.png')}");
    site.write(&format!("{name}-alternative.html"), page(""));
    site.rejects("banned name");
}

/// A page may name draw.io, the tool the comparison page sets DiaCraft beside (`xtask::release::brands::SITE_PAGE_NAMES`), in any case and through character references, as the
/// name has a dot in it and is one word; the tool's other name, and the name in any file that is not a page or in a file's name, are refused as the product's name is.
#[test]
fn a_page_may_name_draw_io_and_nothing_else_of_it_may_be_named() {
    let site = Fixture::new();
    let page =
        |body: &str| HTML.replace("<a href=\"/guides/g.html#open\">Open</a>", &format!("<a href=\"/guides/g.html#open\">Open</a><p>{body}</p>"));
    let encoded: String = "draw.io".chars().map(|c| format!("&#{};", u32::from(c))).collect();
    for body in
        ["Opens draw.io files".to_owned(), "Diagrams (<code>.drawio</code>)".to_owned(), format!("<span title=\"draw.io\">{encoded} files</span>")]
    {
        site.write("index.html", page(&body));
        check(&site.0, DOMAIN).unwrap();
    }
    // A word that only ends the same way, and the extension, are no name.
    site.write("index.html", page("withdraw.io, a flow.drawio and a .dio file"));
    check(&site.0, DOMAIN).unwrap();
    // Its other name is refused in a page, and the name in a file that is no page and in a file's name.
    site.write("index.html", page("Hosted at app.diagrams.net"));
    site.rejects("banned name diagrams.net");
    site.write("index.html", HTML);
    site.write("style.css", "/* draw.io */ body {background-image:url('/paper.png')}");
    site.rejects("banned name draw.io");
    site.write("style.css", "body {background-image:url('/paper.png')}");
    site.write("draw.io-alternative.html", page(""));
    site.rejects("banned name draw.io");
}

#[test]
fn page_budget_includes_transitive_and_responsive_assets() {
    for asset in ["large.webp", "icon.png", "paper.png", "download.js"] {
        let site = Fixture::new();
        site.write(asset, vec![b' '; 999_999]);
        site.rejects("1000000");
    }
}

#[test]
fn dependencies_of_styles_and_manifest_are_resolved() {
    let site = Fixture::new();
    site.write("style.css", "@import url('/other.css');");
    site.rejects("other.css");
    site.write("style.css", "body {}");
    site.write("site.webmanifest", r#"{"icons":[{"src":"/missing-icon.png"}]}"#);
    site.rejects("missing-icon.png");
}

#[test]
fn encoded_html_text_and_attributes_obey_the_same_brand_rules() {
    let site = Fixture::new();
    let term = xtask::release::brands::DENY.first().unwrap();
    let encoded = term.chars().map(|c| format!("&#{};", u32::from(c))).collect::<String>();
    for phrase in ["<title>Drawing</title>", "alt=\"A drawing\""] {
        site.write("index.html", HTML.replace(phrase, &phrase.replace("Drawing", &encoded).replace("A drawing", &encoded)));
        site.rejects("banned name");
    }
}

#[test]
fn protocol_relative_script_urls_cannot_point_at_a_single_label_host() {
    let site = Fixture::new();
    site.write("download.js", "fetch('//intranet/files')");
    site.rejects("intranet");
}

#[test]
fn headers_require_global_strict_policy_and_security_headers() {
    let site = Fixture::new();
    for row in rows_for("headers", 6) {
        let (from, to, diagnostic) = (row.get("from"), row.get("to"), row.get("diagnostic"));
        site.write("_headers", HEADERS.replace(from, to));
        site.rejects(diagnostic);
    }
}

/// A font of the site: a WOFF2 file named by its hash in `assets/hashed/`, read as bytes and never as text, counted in the weight of the pages
/// whose stylesheet names it, and allowed by the policy in so many words.
#[test]
fn a_font_is_a_hashed_woff2_file_that_the_policy_names() {
    // Bytes that are no UTF-8, as a font's are.
    let font = [&[0x77, 0x4f, 0x46, 0x32][..], &[0xff; 200_000][..]].concat();
    let name = format!("assets/hashed/text.{}.woff2", &super::parts::sha256(&font)[..12]);
    let cached = "\n/assets/hashed/*\n  Cache-Control: public, max-age=31536000, immutable\n";
    let with_font_src = HEADERS.replace("style-src 'self';", "style-src 'self'; font-src 'self';") + cached;
    let plain_style = "body {background-image:url('/paper.png')}";
    let font_style = format!("@font-face {{ font-family: Text; src: url(\"/{name}\") format(\"woff2\") }} {plain_style}");
    let site = Fixture::new();
    site.write(&name, &font);
    site.write("style.css", &font_style);

    // The policy has to say that fonts come from the site itself.
    site.write("_headers", HEADERS.to_owned() + cached);
    site.rejects("font-src 'self'");
    site.write("_headers", &with_font_src);
    check(&site.0, DOMAIN).unwrap();

    // The font counts in the weight of every page whose stylesheet names it, and of no other.
    site.write("art.png", vec![0; 850_000]);
    site.rejects("budget");
    site.write("style.css", plain_style);
    check(&site.0, DOMAIN).unwrap();
    site.write("style.css", &font_style);
    site.write("art.png", "art");

    // A font anywhere else, or of another kind, is refused: it would not be named by its hash, so it could not be kept.
    site.write("fonts/text.woff2", &font);
    site.rejects("fonts/text.woff2: a font is a .woff2 file in assets/hashed/");
    fs::remove_file(site.0.join("fonts/text.woff2")).unwrap();
    for kind in ["ttf", "otf", "woff", "eot"] {
        let other = format!("assets/hashed/text.{}.{kind}", &super::parts::sha256(&font)[..12]);
        site.write(&other, &font);
        site.rejects("a font is a .woff2 file in assets/hashed/");
        fs::remove_file(site.0.join(&other)).unwrap();
    }

    // The policy may not let fonts come from anywhere else.
    site.write("_headers", with_font_src.replace("font-src 'self'", "font-src 'self' https://fonts.example"));
    site.rejects("font-src");
}

// The site's checks over the pages `cargo xtask help --write` makes: the committed pages are what the help tree makes, and a tree with help topics beside the
// guides makes pages that pass every check a page passes, with their structured data and their place in the sitemap.

/// Copies the folder `from` to `to`.
fn copy(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), target).unwrap();
        }
    }
}

/// Publishes the topic in `file` with a page description of 150 characters where it says `site: no`; a topic that is published already stays as it is.
fn publish(file: &Path) {
    let text = fs::read_to_string(file).unwrap();
    let description = format!("A page of the help for {} ", file.file_stem().unwrap().to_str().unwrap());
    let description = format!("{description}{}", "x".repeat(150 - description.len()));
    fs::write(file, text.replacen("site: no\n", &format!("description: {description}\n"), 1)).unwrap();
}

#[test]
fn the_committed_pages_are_what_the_help_tree_makes() {
    let root = xtask::root();
    let finish = finisher(&root).unwrap();
    let keys = Keys::scan(&root).unwrap();
    assert_eq!(verify(&root, &keys, &*finish).unwrap(), Vec::<String>::new());
}

#[test]
fn a_redirect_page_of_a_merged_topic_passes_the_checks_of_the_site_and_is_not_in_its_sitemap() {
    let real = xtask::root();
    let temp = Dir::new("help-redirect");
    let root = temp.path();
    for folder in ["site", "help"] {
        copy(&real.join(folder), &root.join(folder));
    }
    for file in ["Cargo.toml", "LICENSE-MIT", "LICENSE-APACHE"] {
        fs::copy(real.join(file), root.join(file)).unwrap();
    }
    publish(&root.join("help/topics/start/home.md"));
    let topic = root.join("help/topics/design/page-setup.md");
    publish(&topic);
    let text = fs::read_to_string(&topic).unwrap();
    // The topic may have aliases of its own already: the new one joins them.
    let text = if text.contains("\naliases: ") {
        text.replacen("\naliases: ", "\naliases: old-page-setup, ", 1)
    } else {
        text.replacen("keywords:", "aliases: old-page-setup\nkeywords:", 1)
    };
    fs::write(&topic, text).unwrap();
    let list = root.join("help/published.txt");
    let listed = fs::read_to_string(&list).unwrap();
    fs::write(&list, format!("{listed}old-page-setup\n")).unwrap();
    let finish = finisher(root).unwrap();
    let keys = Keys::scan(&real).unwrap();
    write(root, &keys, &*finish).unwrap();
    assert_eq!(verify(root, &keys, &*finish).unwrap(), Vec::<String>::new());

    let site = root.join("site");
    let mut configured = settings::load(&site, &workspace_version(root).unwrap()).unwrap();
    configured.licences = workspace_licences(root).unwrap();
    let origins = Origins::new(&configured.domain, &configured.app_url);
    let check = || inspect(&site, &origins, inventory(&site).unwrap()).map(|_| ());
    settings::apply_with(&site, &configured, true, &DateSource::Keep).unwrap();
    check().unwrap();
    settings::apply(&site, &configured, false).unwrap();

    let stub_file = site.join("help/old-page-setup.html");
    let stub = fs::read_to_string(&stub_file).unwrap();
    assert!(stub.contains("data-redirect") && !stub.contains("ld+json") && !stub.contains("og:"), "{stub}");
    // `--write` reads the page before it writes anything, and takes a redirect page as it is.
    html::before_write(&stub).unwrap();
    let sitemap = fs::read_to_string(site.join("sitemap.xml")).unwrap();
    assert!(!sitemap.contains("old-page-setup"), "{sitemap}");
    assert!(sitemap.contains("/help/page-setup</loc>"), "{sitemap}");

    // A redirect page that says more than a redirect, goes nowhere, goes on to another redirect, or names another canonical address, is refused.
    let refused = |changed: String, words: &str| {
        fs::write(&stub_file, changed).unwrap();
        let found = check().unwrap_err();
        assert!(found.contains("old-page-setup.html") && found.contains(words), "{words}: {found}");
    };
    refused(stub.replace("<body>", "<body><script src=\"/download.js\"></script>"), "script");
    refused(stub.replace("/help/page-setup", "/help/missing"), "missing");
    refused(stub.replace("href=\"https://diacraft.dev/help/page-setup\"", "href=\"https://diacraft.dev/help/\""), "canonical");
    refused(stub.replace("<a href=", "<a onclick=\"x\" href="), "onclick");
    fs::write(&stub_file, &stub).unwrap();
    fs::write(site.join("help/again.html"), stub.replace("/help/page-setup", "/help/old-page-setup")).unwrap();
    let found = check().unwrap_err();
    assert!(found.contains("again.html") && found.contains("redirect"), "{found}");
}

#[test]
fn pages_made_from_help_topics_pass_the_checks_of_the_site_and_are_in_its_sitemap() {
    let real = xtask::root();
    let temp = Dir::new("help-pages");
    let root = temp.path();
    for folder in ["site", "help"] {
        copy(&real.join(folder), &root.join(folder));
    }
    for file in ["Cargo.toml", "LICENSE-MIT", "LICENSE-APACHE"] {
        fs::copy(real.join(file), root.join(file)).unwrap();
    }
    publish(&root.join("help/topics/start/home.md"));
    publish(&root.join("help/topics/design/page-setup.md"));
    let finish = finisher(root).unwrap();
    let keys = Keys::scan(&real).unwrap();
    write(root, &keys, &*finish).unwrap();
    assert_eq!(verify(root, &keys, &*finish).unwrap(), Vec::<String>::new());

    let site = root.join("site");
    let mut configured = settings::load(&site, &workspace_version(root).unwrap()).unwrap();
    configured.licences = workspace_licences(root).unwrap();
    settings::apply_with(&site, &configured, true, &DateSource::Keep).unwrap();
    inspect(&site, &Origins::new(&configured.domain, &configured.app_url), inventory(&site).unwrap()).unwrap();
    settings::apply(&site, &configured, false).unwrap();

    let sitemap = fs::read_to_string(site.join("sitemap.xml")).unwrap();
    for address in ["https://diacraft.dev/help/</loc>", "https://diacraft.dev/help/page-setup</loc>", "https://diacraft.dev/guides/agents</loc>"] {
        assert!(sitemap.contains(address), "{address}: {sitemap}");
    }
    let topic = fs::read_to_string(site.join("help/page-setup.html")).unwrap();
    assert!(topic.contains(MARK) && topic.contains("\"@type\": \"TechArticle\"") && topic.contains("\"inLanguage\": \"en\""), "{topic}");
    assert!(topic.contains("<link rel=\"canonical\" href=\"https://diacraft.dev/help/page-setup\" />"), "{topic}");
    assert!(topic.contains("Page Setup"), "{topic}");
    let home = fs::read_to_string(site.join("help/index.html")).unwrap();
    assert!(home.contains("\"@type\": \"CollectionPage\"") && home.contains("href=\"/help/page-setup.html\""), "{home}");
}
