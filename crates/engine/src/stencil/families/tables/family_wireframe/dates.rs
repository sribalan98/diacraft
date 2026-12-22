//! **The month a Calendar draws**: the group's rows Month, Year, Begin week on and Language give `User` rows of the month's number, the first column's weekday, the
//! language and the place of the first of the month, and each part reads them in fields, so that a change of a row redraws the month with no date stored. The month and day names are
//! DiaCraft's own seven languages' (`schedule::dates::LANGUAGES`, the Schedule calendars' list).

use super::kit::{self, Kit, Span, Style, field};
use super::look::FieldPart;
use crate::schedule::dates::LANGUAGES;

/// The items of the Month row: the number and the English name of each month.
const MONTH_ITEMS: &str = "01-January;02-February;03-March;04-April;05-May;06-June;07-July;08-August;09-September;10-October;11-November;12-December";

/// The items of the Begin week on row.
const DAY_ITEMS: &str = "Monday;Tuesday;Wednesday;Thursday;Friday;Saturday;Sunday";

/// The items of the Language row: DiaCraft's own languages, English first.
pub(in crate::stencil) fn language_items() -> String {
    LANGUAGES.iter().map(|(name, ..)| *name).collect::<Vec<_>>().join(";")
}

/// The month names of every language, twelve to a language, in the order of [`LANGUAGES`].
pub(in crate::stencil) fn month_names_list() -> String {
    LANGUAGES.iter().flat_map(|(_, months, _)| months.iter().copied()).collect::<Vec<_>>().join(";")
}

/// The two-letter day names of every language, seven to a language from Monday.
fn day_names() -> String {
    LANGUAGES.iter().flat_map(|(_, _, days)| days.iter().map(|d| d.chars().take(2).collect::<String>())).collect::<Vec<_>>().join(";")
}

/// The `User` rows of a month: its number (1 to 12), the year, the first column's weekday (0 Monday), the language, the column of the first of the month and the count of its days.
pub(in crate::stencil) fn rows(k: &mut Kit) {
    k.user("MonthN", format!("MAX(LOOKUP(Prop.Month,\"{MONTH_ITEMS}\"),0)+1"));
    k.user("YearN", "INT(MAX(MIN(Prop.Year,9999),1))");
    k.user("First", format!("MAX(LOOKUP(Prop.BeginWeekOn,\"{DAY_ITEMS}\"),0)"));
    k.user("Lang", format!("MAX(LOOKUP(Prop.Language,\"{}\"),0)", language_items()));
    k.user("Off", "MOD(WEEKDAY(DATE(User.YearN,User.MonthN,1))-1-User.First+7,7)");
    k.user(
        "Days",
        "IF(User.MonthN=2,IF(OR(AND(MOD(User.YearN,4)=0,MOD(User.YearN,100)<>0),MOD(User.YearN,400)=0),29,28),IF(OR(User.MonthN=4,User.MonthN=6,User.MonthN=9,User.MonthN=11),30,31))",
    );
}

/// The month's header, `November 2026`, as a field of the group's rows.
pub(in crate::stencil) fn header_formula() -> String {
    format!("INDEX(Sheet.5!User.MonthN-1+12*Sheet.5!User.Lang,\"{}\")&\" \"&Sheet.5!User.YearN", month_names_list())
}

/// The date in row `r` (0 to 5) and column `c` (0 to 6) of the grid, empty outside the month.
fn date_formula(r: u8, c: u8) -> String {
    let k = u32::from(r) * 7 + u32::from(c);
    format!("IF(AND({k}>=Sheet.5!User.Off,{k}<Sheet.5!User.Off+Sheet.5!User.Days),\"\"&({k}-Sheet.5!User.Off+1),\"\")")
}

/// What a date of the November 2026 the master drops with shows (a Sunday the 1st, the grid beginning on Monday).
fn date_on_drop(r: u8, c: u8) -> String {
    let k = i32::from(r) * 7 + i32::from(c);
    let day = k - 6 + 1;
    if (1..=30).contains(&day) { day.to_string() } else { String::new() }
}

/// Draws the month in the box of the whole group: a header strip, and seven columns of a day name and six dates each.
pub(in crate::stencil) fn month(k: &mut Kit) {
    rows(k);
    k.path(kit::rect(0.0, 0.0, 1.0, 1.0));
    let header = kit::fill(kit::part("Header", (Span::S(0.0, 1.0), Span::S(0.86, 1.0)), vec![kit::rect(0.0, 0.0, 1.0, 1.0)]), kit::SHADE);
    let header = kit::Member { text_height: Some(9.0 / 72.0), ..header };
    k.fields(header, vec![field(header_formula(), "November 2026")], Style::BOLD);
    let days: Vec<&str> = ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"].to_vec();
    for c in 0..7u8 {
        let name = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"][usize::from(c)];
        let x0 = f64::from(c) / 7.0;
        let column = kit::part(name, (Span::S(x0, x0 + 1.0 / 7.0), Span::S(0.0, 0.86)), vec![kit::rect(0.0, 0.0, 1.0, 1.0).open().unlined()]);
        let column = kit::Member { text_height: Some(7.0 / 72.0), ..column };
        // Seven lines as high as the column's seventh: the day's name, then six weeks.
        let column =
            ["TopMargin", "BottomMargin", "LeftMargin", "RightMargin"].into_iter().fold(column, |m, name| m.cell(name, kit::points_cell(0.0)));
        let mut parts: Vec<FieldPart> = Vec::with_capacity(7);
        let day = format!("INDEX(Sheet.5!User.Lang*7+MOD(Sheet.5!User.First+{c},7),\"{}\")", day_names());
        parts.push(FieldPart { line_after: true, ..field(day, days.get(usize::from(c)).copied().unwrap_or("")) });
        for r in 0..6u8 {
            parts.push(FieldPart { line_after: r < 5, ..field(date_formula(r, c), date_on_drop(r, c)) });
        }
        let at = k.fields(column, parts, Style { valign: 0, ..Style::TEXT });
        // The lines stand a seventh of the column's height apart on drop (a length on paper, as a text's size is, so a drawing scale leaves it as it is).
        k.spacing.push((at, "0.1689"));
    }
}
