//! **Our own figures of the containers and cards**: Web Containers and Mobile Cards and Containers,
//! written from the words about each look (M18): a card is the group's own outline, and its picture areas, texts, fields and buttons are named
//! parts that stretch with it. The texts the spec lists are the parts' words; where the spec says only that short texts are there, the words are DiaCraft's own.
//!
//! * Our rule: the Grid holds 32 picture places, as many rows and columns as its rows Rows Count (1 to 8) and Columns Count (1 to 4) say are shown, the others hidden, each
//!   place sized to share the card with a gap of 5 pt between them.

use super::kit::{self, Bx, Kit, Span, Style, WHOLE, fill, hide, line, noline, part, rect, rounded};
use super::look::Wf;

const fn s(a: f64, b: f64) -> Span {
    Span::S(a, b)
}

/// Draws the container or card master of `wf`.
#[expect(clippy::too_many_lines, reason = "drawing table: one arm per figure")]
pub(in crate::stencil) fn draw(wf: &Wf, k: &mut Kit) {
    match wf.kind() {
        "alert-box" => alert(k),
        "contact-details-container" => contact_details(k),
        "container" => {
            k.path(rect(0.0, 0.0, 1.0, 1.0));
            k.add(fill(part("Heading strip", (s(0.0, 1.0), Span::End(0.0, 6.0)), vec![rect(0.0, 0.0, 1.0, 1.0)]), kit::SHADE));
            k.text("Heading", (Span::In(1.5, 1.5), Span::End(0.0, 6.0)), k.t(0, "Heading"), 10.0, Style::LEFT);
        }
        "dialog-box" => dialog(k),
        "footer" => footer(k),
        "image-and-text-container" => {
            card(k);
            k.image("Image", (s(0.0, 1.0), s(0.36, 1.0)));
            k.text("Heading", (Span::In(2.0, 2.0), s(0.88, 0.98)), k.t(0, "Heading"), 10.0, Style::BOLD_LEFT);
            k.text("Title", (Span::In(2.0, 2.0), s(0.2, 0.32)), k.t(1, "Title"), 12.0, Style::BOLD_LEFT);
            k.text("Details", (Span::In(2.0, 2.0), s(0.06, 0.18)), k.t(2, "Add details"), 10.0, Style::HINT);
        }
        "internet-browser" => browser(k),
        "login-page-container" => login(k, false),
        "payment-gateway-container" => payment(k, false),
        "product-description-container" => {
            card(k);
            k.image("Image", (s(0.0, 1.0), s(0.45, 1.0)));
            k.text("Heading", (Span::In(2.0, 2.0), s(0.9, 0.98)), k.t(0, "Heading"), 10.0, Style::BOLD_LEFT);
            k.text("Product Title", (Span::In(3.0, 3.0), s(0.33, 0.42)), k.t(1, "Product Title"), 14.0, Style::BOLD_LEFT);
            k.text("Description", (Span::In(3.0, 3.0), s(0.18, 0.32)), k.t(2, "Add product description"), 10.0, Style::HINT);
            let stars: Vec<_> = (0..5).map(|n| kit::star(Bx(0.2 * f64::from(n), 0.0, 0.2 * f64::from(n) + 0.2, 1.0))).collect();
            k.add(noline(fill(part("Rating", (Span::Start(3.0, 25.0), s(0.06, 0.14)), stars), kit::DARK)));
        }
        "social-post-container" => social(k, false),
        "video-clip-container-1" => {
            card(k);
            k.video("Video", (s(0.0, 1.0), s(0.4, 1.0)));
            k.text("Heading", (Span::In(2.0, 2.0), s(0.88, 0.98)), k.t(0, "Heading"), 10.0, Style { colour: kit::PAPER, ..Style::BOLD_LEFT });
            k.text("Title", (Span::In(2.0, 2.0), s(0.2, 0.34)), k.t(1, "Title"), 12.0, Style::BOLD_LEFT);
            k.text("Details", (Span::In(2.0, 2.0), s(0.05, 0.19)), k.t(2, "Add details"), 10.0, Style::HINT);
        }
        "video-clip-container-2" => {
            card(k);
            k.video("Video", (s(0.0, 0.45), s(0.0, 1.0)));
            k.text("Heading", (Span::In(2.0, 2.0), s(0.82, 0.96)), k.t(0, "Heading"), 10.0, Style { colour: kit::PAPER, ..Style::BOLD_LEFT });
            k.text("Details", (s(0.48, 0.98), s(0.2, 0.45)), k.t(1, "Add details"), 10.0, Style::HINT);
            k.text("Title", (s(0.48, 0.98), s(0.5, 0.75)), k.t(2, "Title"), 12.0, Style::BOLD_LEFT);
        }
        "video-player-container" => {
            card(k);
            k.video("Video", (s(0.0, 1.0), s(0.4, 1.0)));
            k.add(fill(part("Controls", (s(0.0, 1.0), s(0.4, 0.46)), vec![rect(0.0, 0.0, 1.0, 1.0)]), kit::DARK));
            k.text("Heading", (Span::In(2.0, 2.0), s(0.93, 0.99)), k.t(0, "Heading"), 10.0, Style { colour: kit::PAPER, ..Style::BOLD_LEFT });
            k.text("Video Title", (Span::In(3.0, 3.0), s(0.3, 0.38)), k.t(1, "Video Title"), 14.0, Style::BOLD_LEFT);
            k.avatar("User picture", (Span::Start(3.0, 8.0), s(0.2, 0.28)));
            k.text("User", (Span::In(13.0, 3.0), s(0.2, 0.28)), k.t(2, "User"), 10.0, Style::LEFT);
            k.text("Description", (Span::In(3.0, 3.0), s(0.04, 0.18)), k.t(3, "Description"), 10.0, Style::HINT);
        }
        "window" => {
            k.path(rect(0.0, 0.0, 1.0, 1.0));
            k.add(noline(fill(part("Title bar", (s(0.0, 1.0), Span::End(0.0, 9.0)), vec![rect(0.0, 0.0, 1.0, 1.0)]), kit::SHADE)));
            k.add(part("Close", (Span::End(2.0, 5.0), Span::End(2.0, 5.0)), kit::cross(Bx::ALL)));
            k.add(noline(fill(part("Button bar", (s(0.0, 1.0), Span::Start(0.0, 12.0)), vec![rect(0.0, 0.0, 1.0, 1.0)]), kit::SHADE)));
            k.plain_button("Button 1", (Span::End(30.0, 24.0), Span::Start(2.5, 7.0)), k.t(1, "Button 1"), 10.0);
            k.plain_button("Button 2", (Span::End(3.0, 24.0), Span::Start(2.5, 7.0)), k.t(2, "Button 2"), 10.0);
            k.text("Window Title", (Span::In(3.0, 10.0), Span::End(0.0, 9.0)), k.t(0, "Window Title"), 12.0, Style::BOLD_LEFT);
        }
        "16-9-frame" | "3-2-frame" | "5-3-frame" => phone(k),
        "contact-information-card" => contact_card(k),
        "contact-list-item" => {
            card(k);
            k.avatar("Picture", (Span::Start(3.0, 14.0), Span::At(0.5, 14.0)));
            k.text("Heading", (Span::In(20.0, 3.0), s(0.55, 0.85)), k.t(0, "Heading"), 9.0, Style::HINT);
            k.text("List heading", (Span::In(20.0, 3.0), s(0.15, 0.55)), k.t(1, "List heading"), 12.0, Style::BOLD_LEFT);
        }
        "email-list-item" => {
            card(k);
            k.avatar("Picture", (Span::Start(3.0, 14.0), Span::At(0.5, 14.0)));
            k.text("Heading", (Span::In(20.0, 20.0), s(0.68, 0.92)), k.t(0, "Heading"), 9.0, Style::HINT);
            k.text("Number", (Span::End(3.0, 18.0), s(0.68, 0.92)), k.t(1, "#1234"), 9.0, Style::RIGHT);
            k.text("List heading", (Span::In(20.0, 3.0), s(0.38, 0.66)), k.t(2, "List heading"), 12.0, Style::BOLD_LEFT);
            k.text("Address", (Span::In(20.0, 3.0), s(0.08, 0.36)), k.t(3, "email@domain.com"), 10.0, Style::LEFT);
        }
        "grid" => grid(k),
        "image-and-text-card-1" => {
            card(k);
            k.image("Image", (s(0.0, 1.0), s(0.45, 1.0)));
            k.text("Heading", (Span::In(2.0, 2.0), s(0.35, 0.43)), k.t(0, "Heading"), 12.0, Style::BOLD_LEFT);
            k.text("Line 1", (Span::In(2.0, 2.0), s(0.24, 0.34)), k.t(1, ""), 10.0, Style::LEFT);
            k.text("Line 2", (Span::In(2.0, 2.0), s(0.12, 0.23)), k.t(2, ""), 9.0, Style::HINT);
            k.text("Link", (Span::In(2.0, 2.0), s(0.02, 0.1)), k.t(3, "Hyperlink"), 10.0, Style { align: 0, ..Style::LINK });
        }
        "image-and-text-card-2" => side_card(k, false),
        "list-item" | "list-item-with-button" | "list-item-with-icon" => {
            card(k);
            k.avatar("Picture", (Span::Start(3.0, 16.0), Span::At(0.5, 16.0)));
            let room = if wf.kind() == "list-item" { 3.0 } else { 22.0 };
            k.text("List heading", (Span::In(22.0, room), s(0.5, 0.85)), k.t(0, "List heading"), 12.0, Style::BOLD_LEFT);
            k.text("Date", (Span::In(22.0, room), s(0.15, 0.5)), k.t(1, "March 29, 2017"), 10.0, Style::HINT);
            if wf.kind() == "list-item-with-button" {
                k.add(noline(fill(part("Button", (Span::End(3.0, 16.0), Span::At(0.5, 7.0)), vec![rounded(1.0, true)]), kit::DARK)));
            } else if wf.kind() == "list-item-with-icon" {
                k.add(part("Icon", (Span::End(4.0, 6.0), Span::At(0.5, 6.0)), vec![kit::chevron(Bx::ALL)]));
            }
        }
        "login-card" => login(k, true),
        "media-tile" => {
            card(k);
            k.image("Image", (s(0.0, 1.0), s(0.45, 1.0)));
            k.text("Heading", (Span::In(2.0, 2.0), s(0.88, 0.98)), k.t(0, "Heading"), 10.0, Style::BOLD_LEFT);
            k.text("Tag", (Span::In(2.0, 2.0), s(0.36, 0.44)), k.t(1, "#Add text"), 9.0, Style { align: 0, colour: kit::LINK, ..Style::TEXT });
            k.text("Media heading", (Span::In(2.0, 2.0), s(0.17, 0.35)), k.t(2, "Add heading"), 11.0, Style::BOLD_LEFT);
            k.text("Details", (Span::In(2.0, 2.0), s(0.03, 0.16)), k.t(3, "Add details"), 9.0, Style::HINT);
        }
        "payment-gateway-card" => payment(k, true),
        "profile-card-1" => {
            card(k);
            k.avatar("Picture", (Span::Start(3.0, 16.0), Span::At(0.5, 16.0)));
            k.text("Name", (Span::In(22.0, 3.0), s(0.5, 0.85)), k.t(0, "Name"), 12.0, Style::BOLD_LEFT);
            k.text("Status", (Span::In(22.0, 3.0), s(0.15, 0.5)), k.t(1, "Status"), 10.0, Style::HINT);
        }
        "profile-card-2" => {
            card(k);
            k.avatar("Picture", (Span::At(0.5, 22.0), s(0.38, 0.95)));
            k.text("Name", (Span::In(3.0, 3.0), s(0.18, 0.34)), k.t(0, "Name"), 12.0, Style::BOLD);
            k.text("Status", (Span::In(3.0, 3.0), s(0.03, 0.18)), k.t(1, "Status"), 10.0, Style { colour: kit::MUTED, ..Style::TEXT });
        }
        "social-media-card" => social(k, true),
        "text-tile" => {
            card(k);
            k.text("Heading", (Span::In(2.0, 2.0), s(0.62, 0.95)), k.t(0, "Heading"), 12.0, Style::BOLD_LEFT);
            k.text("Tag", (Span::In(2.0, 2.0), s(0.36, 0.6)), k.t(1, "#Add text"), 9.0, Style { align: 0, colour: kit::LINK, ..Style::TEXT });
            k.text("Text", (Span::In(2.0, 2.0), s(0.05, 0.34)), k.t(2, "Add text"), 10.0, Style::HINT);
        }
        "video-and-text-card-1" => {
            card(k);
            k.video("Video", (s(0.0, 1.0), s(0.45, 1.0)));
            k.text("Heading", (Span::In(2.0, 2.0), s(0.32, 0.42)), k.t(0, "Heading"), 12.0, Style::BOLD_LEFT);
            k.text("Line", (Span::In(2.0, 2.0), s(0.14, 0.31)), k.t(1, ""), 10.0, Style::HINT);
            k.text("Link", (Span::In(2.0, 2.0), s(0.03, 0.12)), k.t(2, "Hyperlink"), 10.0, Style { align: 0, ..Style::LINK });
        }
        "video-and-text-card-2" => side_card(k, true),
        _ => card(k),
    }
}

/// A card's outline: the group's own rounded rectangle.
fn card(k: &mut Kit) {
    k.path(rounded(1.5, false));
}

/// The alert box: a header strip with a warning sign and its title, the message, an OK button and a close mark.
fn alert(k: &mut Kit) {
    k.add(part("Frame", WHOLE, vec![rect(0.0, 0.0, 1.0, 1.0)]));
    k.add(noline(fill(part("Header", (s(0.0, 1.0), Span::End(0.0, 12.0)), vec![rect(0.0, 0.0, 1.0, 1.0)]), kit::SHADE)));
    let sign = vec![kit::poly(&[(0.5, 0.95), (0.03, 0.08), (0.97, 0.08)]), line(&[(0.5, 0.7), (0.5, 0.38)]), kit::oval(0.5, 0.24, 0.04, 0.04)];
    k.add(part("Warning", (Span::Start(3.0, 7.0), Span::End(2.5, 7.0)), sign));
    k.add(part("Close", (Span::End(3.0, 5.0), Span::End(3.5, 5.0)), kit::cross(Bx::ALL)));
    k.text("Alert Header", (Span::In(13.0, 10.0), Span::End(0.0, 12.0)), k.t(0, "Alert Header"), 12.0, Style::BOLD_LEFT);
    k.text("Message", (Span::In(5.0, 5.0), Span::In(20.0, 14.0)), k.t(1, "Enter some message here.."), 11.0, Style::LEFT);
    k.button("OK", (Span::End(4.0, 22.0), Span::Start(4.0, 8.0)), k.t(2, "OK"), 10.0);
}

/// The contact details card: a title, labelled fields in two columns and a button.
#[expect(clippy::cast_precision_loss, reason = "the contact form's ten hints fill five rows, numbered 0 to 4, exact in f64")]
fn contact_details(k: &mut Kit) {
    card(k);
    k.text("Title", (Span::In(5.0, 5.0), s(0.84, 0.96)), "Contact", 16.0, Style::BOLD_LEFT);
    const HINTS: [&str; 10] = ["First name", "Last name", "Email", "Phone", "Street", "City", "State", "Postal code", "Country", "Website"];
    const NAMES: [&str; 10] = ["Field 1", "Field 2", "Field 3", "Field 4", "Field 5", "Field 6", "Field 7", "Field 8", "Field 9", "Field 10"];
    for (n, (hint, name)) in HINTS.iter().zip(NAMES).enumerate() {
        let (col, row) = (n % 2, n / 2);
        let x = if col == 0 { s(0.04, 0.48) } else { s(0.52, 0.96) };
        let top = 0.78 - 0.13 * row as f64;
        k.input(name, (x, s(top - 0.09, top)), hint, 10.0);
    }
    k.button("Submit", (Span::End(5.0, 30.0), s(0.04, 0.12)), "Submit", 11.0);
}

/// The dialog box: a close mark, the message, and OK and Cancel along a bottom strip.
fn dialog(k: &mut Kit) {
    k.path(rect(0.0, 0.0, 1.0, 1.0));
    k.add(part("Close", (Span::End(3.0, 5.0), Span::End(3.0, 5.0)), kit::cross(Bx::ALL)));
    k.add(noline(fill(part("Bottom strip", (s(0.0, 1.0), Span::Start(0.0, 14.0)), vec![rect(0.0, 0.0, 1.0, 1.0)]), kit::SHADE)));
    k.text("Message", (Span::In(6.0, 12.0), Span::In(16.0, 10.0)), k.t(0, ""), 12.0, Style::LEFT);
    k.button("OK", (Span::End(32.0, 24.0), Span::Start(3.0, 8.0)), k.t(1, "OK"), 10.0);
    k.plain_button("Cancel", (Span::End(4.0, 24.0), Span::Start(3.0, 8.0)), k.t(2, "Cancel"), 10.0);
}

/// The footer (FN): a top bar, four columns of links, two social marks and the copyright line.
#[expect(clippy::cast_precision_loss, reason = "the footer has four columns of five links, exact in f64")]
fn footer(k: &mut Kit) {
    k.path(rect(0.0, 0.0, 1.0, 1.0));
    k.add(noline(fill(part("Top bar", (s(0.0, 1.0), s(0.92, 1.0)), vec![rect(0.0, 0.0, 1.0, 1.0)]), kit::DARK)));
    const COLUMNS: [[&str; 5]; 4] = [
        ["Products", "Overview", "Features", "Pricing", "Updates"],
        ["Resources", "Guides", "Support", "Forum", "Blog"],
        ["About", "Team", "Careers", "News", "Partners"],
        ["Legal", "Privacy", "Terms", "Licence", "Contact"],
    ];
    const NAMES: [[&str; 5]; 4] = [
        ["Heading 1", "Link 1", "Link 2", "Link 3", "Link 4"],
        ["Heading 2", "Link 5", "Link 6", "Link 7", "Link 8"],
        ["Heading 3", "Link 9", "Link 10", "Link 11", "Link 12"],
        ["Heading 4", "Link 13", "Link 14", "Link 15", "Link 16"],
    ];
    for (c, (words, names)) in COLUMNS.iter().zip(NAMES).enumerate() {
        let x0 = 0.04 + 0.16 * c as f64;
        for (r, (word, name)) in words.iter().zip(names).enumerate() {
            let top = 0.86 - 0.13 * r as f64;
            let style = if r == 0 { Style::BOLD_LEFT } else { Style::HINT };
            k.text(name, (s(x0, x0 + 0.15), s(top - 0.11, top)), word, if r == 0 { 12.0 } else { 10.0 }, style);
        }
    }
    k.add(fill(part("Social 1", (Span::End(18.0, 8.0), Span::At(0.62, 8.0)), vec![kit::disc()]), kit::SHADE));
    k.add(fill(part("Social 2", (Span::End(6.0, 8.0), Span::At(0.62, 8.0)), vec![kit::disc()]), kit::SHADE));
    k.text("Copyright", (WHOLE.0, s(0.02, 0.14)), "2016 Company", 12.0, Style::TEXT);
}

/// The internet browser: a top section of a tab, the navigation buttons and an address field over an empty page area.
fn browser(k: &mut Kit) {
    k.add(part("Frame", WHOLE, vec![rect(0.0, 0.0, 1.0, 1.0)]));
    k.add(noline(fill(part("Top section", (s(0.0, 1.0), Span::End(0.0, 26.0)), vec![rect(0.0, 0.0, 1.0, 1.0)]), kit::SHADE)));
    k.add(fill(
        part("Tab", (Span::Start(4.0, 50.0), Span::End(0.0, 9.0)), vec![kit::poly(&[(0.0, 0.0), (0.06, 1.0), (0.94, 1.0), (1.0, 0.0)])]),
        kit::PAPER,
    ));
    k.add(part("Back", (Span::Start(4.0, 7.0), Span::End(13.0, 7.0)), vec![kit::chevron_left(Bx::ALL)]));
    k.add(part("Forward", (Span::Start(13.0, 7.0), Span::End(13.0, 7.0)), vec![kit::chevron(Bx::ALL)]));
    k.add(part("Reload", (Span::Start(22.0, 7.0), Span::End(13.0, 7.0)), vec![Bx::ALL.arc((0.5, 0.5), (0.35, 0.35), 0.4, 5.6)]));
    k.input("Address", (Span::In(32.0, 4.0), Span::End(12.5, 8.0)), "", 10.0);
}

/// The login card: a logo, a title, the two fields, a button and the links.
fn login(k: &mut Kit, mobile: bool) {
    card(k);
    k.worded(part("Logo", (Span::At(0.5, 30.0), s(0.82, 0.94)), vec![rect(0.0, 0.0, 1.0, 1.0)]), "LOGO", 12.0, Style::BOLD);
    k.text("Title", (Span::In(8.0, 8.0), s(0.72, 0.8)), "Sign in", 16.0, Style::BOLD);
    k.input("Email", (Span::In(8.0, 8.0), s(0.6, 0.68)), "Email", 11.0);
    k.input("Password", (Span::In(8.0, 8.0), s(0.49, 0.57)), "Password", 11.0);
    k.add(part("Remember box", (Span::Start(8.0, 3.5), s(0.42, 0.45)), vec![rect(0.0, 0.0, 1.0, 1.0)]));
    k.text("Remember", (Span::In(13.0, 8.0), s(0.4, 0.47)), "Remember me", 10.0, Style::LEFT);
    k.button("Sign in", (Span::In(8.0, 8.0), s(0.28, 0.36)), "Sign in", 12.0);
    k.text("Forgot", (Span::In(8.0, 8.0), s(0.2, 0.26)), "Forgot password?", 10.0, Style::LINK);
    if !mobile {
        k.rule("Separator", Span::In(8.0, 8.0), 0.17);
        k.text("Or", (Span::At(0.5, 10.0), s(0.14, 0.2)), "or", 9.0, Style::HINT);
        k.text("Help", (Span::In(8.0, 8.0), s(0.03, 0.09)), "Need help?", 10.0, Style::LINK);
    }
    k.text("Create", (Span::In(8.0, 8.0), s(0.09, 0.15)), "Create an account", 10.0, Style::LINK);
}

/// The payment card: the amount and the order, the card fields and a button to pay.
#[expect(clippy::cast_precision_loss, reason = "the payment card has three tabs, exact in f64")]
fn payment(k: &mut Kit, mobile: bool) {
    card(k);
    if mobile {
        k.text("Amount label", (Span::In(6.0, 6.0), s(0.9, 0.96)), "Amount", 10.0, Style::HINT);
        k.text("Amount", (Span::In(6.0, 6.0), s(0.82, 0.9)), "0.00", 20.0, Style::BOLD_LEFT);
        for (n, (name, word)) in [("Tab 1", "Card"), ("Tab 2", "Wallet"), ("Tab 3", "Bank")].into_iter().enumerate() {
            let x0 = 0.04 + 0.31 * n as f64;
            let face = if n == 0 {
                fill(part(name, (s(x0, x0 + 0.3), s(0.72, 0.79)), vec![rect(0.0, 0.0, 1.0, 1.0)]), kit::SHADE)
            } else {
                part(name, (s(x0, x0 + 0.3), s(0.72, 0.79)), vec![rect(0.0, 0.0, 1.0, 1.0)])
            };
            k.worded(face, word, 10.0, Style::TEXT);
        }
        k.input("Card number", (Span::In(6.0, 6.0), s(0.6, 0.68)), "Card number", 11.0);
        k.input("Name", (Span::In(6.0, 6.0), s(0.49, 0.57)), "Name on card", 11.0);
        k.input("Expiry", (s(0.04, 0.48), s(0.38, 0.46)), "MM/YY", 11.0);
        k.input("Security code", (s(0.52, 0.96), s(0.38, 0.46)), "CVC", 11.0);
        k.text("Total", (Span::In(6.0, 6.0), s(0.26, 0.33)), "Total", 11.0, Style::BOLD_LEFT);
        k.button("Pay", (Span::In(6.0, 6.0), s(0.08, 0.16)), "Pay", 12.0);
    } else {
        k.worded(part("Logo", (Span::Start(6.0, 30.0), s(0.82, 0.94)), vec![rect(0.0, 0.0, 1.0, 1.0)]), "LOGO", 12.0, Style::BOLD);
        k.text("Order", (s(0.04, 0.46), s(0.66, 0.76)), "Order summary", 14.0, Style::BOLD_LEFT);
        k.text("Item", (s(0.04, 0.3), s(0.55, 0.64)), "Item", 11.0, Style::LEFT);
        k.text("Price", (s(0.3, 0.46), s(0.55, 0.64)), "0.00", 11.0, Style::RIGHT);
        k.rule("Separator", s(0.04, 0.46), 0.52);
        k.text("Total", (s(0.04, 0.3), s(0.4, 0.5)), "Total", 12.0, Style::BOLD_LEFT);
        k.text("Amount", (s(0.3, 0.46), s(0.4, 0.5)), "0.00", 12.0, Style { align: 2, bold: true, ..Style::TEXT });
        k.add(part("Divider", (s(0.5, 0.5), s(0.08, 0.92)), vec![line(&[(0.5, 0.0), (0.5, 1.0)])]));
        k.input("Card number", (s(0.54, 0.96), s(0.72, 0.84)), "Card number", 11.0);
        k.input("Expiry", (s(0.54, 0.74), s(0.55, 0.67)), "MM/YY", 11.0);
        k.input("Security code", (s(0.76, 0.96), s(0.55, 0.67)), "CVC", 11.0);
        k.button("Pay", (s(0.54, 0.96), s(0.1, 0.22)), "Pay now", 12.0);
    }
}

/// A post: a user picture and name, the text, a picture, reaction marks and a comment field.
#[expect(clippy::cast_precision_loss, reason = "the post has two reaction marks, exact in f64")]
fn social(k: &mut Kit, mobile: bool) {
    card(k);
    k.avatar("User picture", (Span::Start(4.0, 12.0), Span::End(4.0, 12.0)));
    if mobile {
        k.text("Name", (Span::In(20.0, 4.0), Span::End(4.0, 6.0)), "User name", 12.0, Style::BOLD_LEFT);
        k.text("Time", (Span::In(20.0, 4.0), Span::End(10.0, 6.0)), "2 hours ago", 9.0, Style::HINT);
        k.text("Post", (Span::In(4.0, 4.0), s(0.68, 0.78)), "A short line of the post", 11.0, Style::LEFT);
        k.image("Picture", (s(0.0, 1.0), s(0.18, 0.66)));
        let marks = [("Like", "Like", kit::heart(Bx(0.0, 0.0, 0.25, 1.0))), ("Comment", "Comment", kit::bubble(Bx(0.0, 0.0, 0.25, 1.0)))];
        for (n, (name, word, glyph)) in marks.into_iter().enumerate() {
            let x0 = 0.05 + 0.3 * n as f64;
            let at = k.add(part(name, (s(x0, x0 + 0.06), s(0.06, 0.12)), vec![glyph]));
            let _ = at;
            k.text(if n == 0 { "Likes" } else { "Comments" }, (s(x0 + 0.07, x0 + 0.28), s(0.05, 0.13)), word, 10.0, Style::LEFT);
        }
        k.text("Shares", (s(0.7, 0.95), s(0.05, 0.13)), "Share", 10.0, Style::RIGHT);
        k.text("Count", (s(0.7, 0.95), s(0.13, 0.18)), "12 likes", 9.0, Style { align: 2, ..Style::HINT });
    } else {
        k.text("Heading", (Span::In(20.0, 4.0), Span::End(4.0, 6.0)), k.t(0, "Heading"), 10.0, Style::HINT);
        k.text("Name", (Span::In(20.0, 4.0), Span::End(10.0, 6.0)), k.t(2, "Enter Name"), 12.0, Style::BOLD_LEFT);
        k.text("Post", (Span::In(4.0, 4.0), s(0.8, 0.86)), k.t(1, "Post"), 10.0, Style::BOLD_LEFT);
        k.text("Text", (Span::In(4.0, 4.0), s(0.72, 0.8)), k.t(3, ""), 10.0, Style::LEFT);
        k.image("Picture", (s(0.0, 1.0), s(0.24, 0.71)));
        k.add(part("Like", (Span::Start(4.0, 6.0), s(0.16, 0.21)), vec![kit::heart(Bx::ALL)]));
        k.add(part("Comment", (Span::Start(14.0, 6.0), s(0.16, 0.21)), vec![kit::bubble(Bx::ALL)]));
        k.add(part("Share", (Span::Start(24.0, 6.0), s(0.16, 0.21)), vec![kit::chevron(Bx::ALL)]));
        k.input("Comment field", (Span::In(4.0, 4.0), s(0.03, 0.12)), k.t(4, ""), 10.0);
    }
}

/// A side card: a picture or a video at its left and its texts at its right.
fn side_card(k: &mut Kit, video: bool) {
    card(k);
    if video {
        k.video("Video", (s(0.0, 0.4), s(0.0, 1.0)));
    } else {
        k.image("Image", (s(0.0, 0.4), s(0.0, 1.0)));
    }
    k.text("Heading", (s(0.43, 0.97), s(0.72, 0.92)), k.t(0, ""), 12.0, Style::BOLD_LEFT);
    k.text("Line 1", (s(0.43, 0.97), s(0.46, 0.7)), k.t(1, ""), 10.0, Style::LEFT);
    k.text("Line 2", (s(0.43, 0.97), s(0.22, 0.44)), k.t(2, ""), 9.0, Style::HINT);
    k.text("Number", (s(0.43, 0.97), s(0.04, 0.2)), k.t(3, "#1234"), 9.0, Style { align: 0, colour: kit::LINK, ..Style::TEXT });
}

/// A phone frame: the outline round the screen, a speaker slot, a camera dot and a home button; Dark Frame darkens the outline.
fn phone(k: &mut Kit) {
    k.path(rounded(8.0, false));
    k.fill("IF(User.Dark,RGB(64,68,78),RGB(255,255,255))");
    k.add(fill(part("Screen", (s(0.06, 0.94), s(0.1, 0.9)), vec![rect(0.0, 0.0, 1.0, 1.0)]), kit::PAPER));
    k.add(fill(part("Speaker", (Span::At(0.5, 12.0), Span::End(4.0, 1.5)), vec![kit::pill()]), kit::SHADE));
    k.add(fill(part("Camera", (Span::At(0.62, 2.0), Span::End(3.75, 2.0)), vec![kit::disc()]), kit::SHADE));
    k.add(part("Home", (Span::At(0.5, 7.0), Span::Start(1.5, 7.0)), vec![kit::disc()]));
}

/// The contact information card: a title, a separator and rows of an icon and a text.
#[expect(clippy::cast_precision_loss, reason = "the contact card has four rows, exact in f64")]
fn contact_card(k: &mut Kit) {
    card(k);
    k.text("Title", (Span::In(6.0, 6.0), s(0.88, 0.96)), "Contact", 18.0, Style::BOLD_LEFT);
    k.rule("Separator", Span::In(6.0, 6.0), 0.85);
    let rows: [(&str, &str, &str, Vec<crate::stencil::family_general::figure::Path>); 4] = [
        ("Phone", "Phone", "+00 000 000 000", vec![kit::phone(Bx::ALL)]),
        ("Email", "Email", "name@domain.com", kit::envelope(Bx::ALL)),
        ("Address", "Address", "Street, City", vec![kit::house(Bx::ALL)]),
        ("Website", "Website", "www.domain.com", kit::magnifier(Bx::ALL)),
    ];
    const LABELS: [&str; 4] = ["Phone label", "Email label", "Address label", "Website label"];
    for (n, ((name, label, value, glyph), label_name)) in rows.into_iter().zip(LABELS).enumerate() {
        let top = 0.78 - 0.16 * n as f64;
        k.add(part(name, (Span::Start(6.0, 7.0), s(top - 0.05, top)), glyph));
        k.text(label_name, (Span::In(16.0, 6.0), s(top - 0.04, top)), label, 9.0, Style::HINT);
        k.text(
            if n == 0 {
                "Phone value"
            } else if n == 1 {
                "Email value"
            } else if n == 2 {
                "Address value"
            } else {
                "Website value"
            },
            (Span::In(16.0, 6.0), s(top - 0.1, top - 0.04)),
            value,
            11.0,
            Style::LEFT,
        );
    }
}

/// The grid.
fn grid(k: &mut Kit) {
    k.path(rect(0.0, 0.0, 1.0, 1.0));
    k.user("Rows", "MAX(LOOKUP(Prop.RowsCount,\"1;2;3;4;5;6;7;8\"),0)+1");
    k.user("Cols", "MAX(LOOKUP(Prop.ColumnsCount,\"1;2;3;4\"),0)+1");
    let gap = "1.7639*IF(Sheet.5!DropOnPageScale>0,Sheet.5!DropOnPageScale,1)/25.4";
    let (gw, gh) = (kit::g("Width"), kit::g("Height"));
    let cw = format!("(({gw}-{gap}*(Sheet.5!User.Cols+1))/Sheet.5!User.Cols)");
    let ch = format!("(({gh}-{gap}*(Sheet.5!User.Rows+1))/Sheet.5!User.Rows)");
    const NAMES: [&str; 32] = [
        "Place 1", "Place 2", "Place 3", "Place 4", "Place 5", "Place 6", "Place 7", "Place 8", "Place 9", "Place 10", "Place 11", "Place 12",
        "Place 13", "Place 14", "Place 15", "Place 16", "Place 17", "Place 18", "Place 19", "Place 20", "Place 21", "Place 22", "Place 23",
        "Place 24", "Place 25", "Place 26", "Place 27", "Place 28", "Place 29", "Place 30", "Place 31", "Place 32",
    ];
    for (n, name) in NAMES.iter().enumerate() {
        let (r, c) = (n / 4, n % 4);
        let px = format!("{gap}+{c}*({cw}+{gap})+{cw}*0.5");
        let py = format!("{gh}-{gap}-{r}*({ch}+{gap})-{ch}*0.5");
        // One path a place: its box and its diagonals, so the grid stays within a master's sections.
        // An open path of the box and its diagonals (a filled path is one run).
        let mut place = rect(0.0, 0.0, 1.0, 1.0).open();
        place.segs.push(crate::stencil::family_general::figure::Seg::Move(
            crate::stencil::family_general::figure::w(0.0),
            crate::stencil::family_general::figure::h(0.0),
        ));
        place.segs.push(crate::stencil::family_general::figure::Seg::Line(
            crate::stencil::family_general::figure::w(1.0),
            crate::stencil::family_general::figure::h(1.0),
        ));
        place.segs.push(crate::stencil::family_general::figure::Seg::Move(
            crate::stencil::family_general::figure::w(0.0),
            crate::stencil::family_general::figure::h(1.0),
        ));
        place.segs.push(crate::stencil::family_general::figure::Seg::Line(
            crate::stencil::family_general::figure::w(1.0),
            crate::stencil::family_general::figure::h(0.0),
        ));
        let member = kit::Member { frame: Some([px, py, format!("MAX({cw},0)"), format!("MAX({ch},0)")]), ..part(name, WHOLE, vec![place]) };
        k.add(hide(fill(member, kit::SHADE), &format!("OR({c}>=Sheet.5!User.Cols,{r}>=Sheet.5!User.Rows)")));
    }
}
