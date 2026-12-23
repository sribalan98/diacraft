use super::*;
use crate::MAX_COLUMNS;

pub(super) fn bom(text: &str) -> String {
    format!("\u{feff}{text}")
}

#[test]
fn a_file_begins_with_the_byte_order_mark_and_every_record_ends_in_crlf() {
    let written = write_table(&["A", "B"], &[vec!["1", "2"], vec!["3", "4"]], Separator::Comma, 1 << 20).unwrap();
    assert_eq!(written.bytes, b"\xEF\xBB\xBFA,B\r\n1,2\r\n3,4\r\n");
    assert_eq!((written.records, written.guarded, written.cut), (3, 0, 0));
    let empty = Writer::new(Separator::Comma, 10).unwrap();
    assert_eq!((empty.records(), empty.byte_len()), (0, 3));
    assert_eq!(empty.finish().bytes, BYTE_ORDER_MARK);
}

#[test]
fn a_field_a_spreadsheet_would_run_gets_a_quote_before_it_and_is_counted() {
    let rows: &[&[&str]] = &[&["=1+2", "+SUM(A1)", "-1+2", "@cmd", "\u{ff1d}1", "\u{ff0b}1", "\u{ff0d}1", "\u{ff20}x", "=a,b", "-", "+", "'=kept"]];
    let mut writer = Writer::new(Separator::Comma, 1 << 20).unwrap();
    writer.record(rows[0]).unwrap();
    let written = writer.finish();
    let text = String::from_utf8(written.bytes).unwrap();
    assert_eq!(text, bom("'=1+2,'+SUM(A1),'-1+2,'@cmd,'\u{ff1d}1,'\u{ff0b}1,'\u{ff0d}1,'\u{ff20}x,\"'=a,b\",'-,'+,'=kept\r\n"));
    assert_eq!(written.guarded, 11, "eleven fields were marked: the last is only a field that begins with a quote");
}

#[test]
fn a_field_that_begins_with_a_tab_a_line_break_or_blanks_before_a_formula_is_guarded_too() {
    let rows: &[&[&str]] = &[&["\t1", "\r2", "\nx", " =1+2", "\u{a0}@x", "\t -5+1", " -5", "  +3.25", "x =1", "\u{3000}\u{ff1d}1", " "]];
    let mut writer = Writer::new(Separator::Comma, 1 << 20).unwrap();
    writer.record(rows[0]).unwrap();
    let written = writer.finish();
    let text = String::from_utf8(written.bytes).unwrap();
    assert_eq!(text, bom("'\t1,\"'\r2\",\"'\nx\",' =1+2,'\u{a0}@x,'\t -5+1,\" -5\",\"  +3.25\",x =1,'\u{3000}\u{ff1d}1,\" \"\r\n"));
    assert_eq!(written.guarded, 7, "a plain number after blanks and a formula start after other text are not marked");
}

#[test]
fn a_plain_number_is_written_as_it_is() {
    let numbers = ["-5", "+3.25", "-0.5", "+.5", "-5.", "-1e3", "+2.5E-4", "-12E+7", "5"];
    let notes = ["-", "+.", "-.e1", "-1e", "-1e+", "-1.2.3", "-5 ", "-5a", "- 5", "+-5", "-5e3.1", "--5", "-１"];
    let row: Vec<&str> = numbers.iter().chain(notes.iter()).copied().collect();
    let mut writer = Writer::new(Separator::Semicolon, 1 << 20).unwrap();
    writer.record(&row).unwrap();
    let written = writer.finish();
    let text = String::from_utf8(written.bytes).unwrap();
    let parts: Vec<&str> = text.trim_start_matches('\u{feff}').trim_end().split(';').collect();
    assert_eq!(&parts[..numbers.len()], &numbers, "no number is marked");
    for (made, note) in parts[numbers.len()..].iter().zip(notes) {
        assert_eq!(made.trim_matches('"'), format!("'{note}"), "{note:?} is no plain number");
    }
    assert_eq!(written.guarded, notes.len());
}

#[test]
fn a_field_past_the_cap_ends_in_an_ellipsis_and_is_counted() {
    let long = "x".repeat(40_000);
    let exact = "y".repeat(MAX_FIELD_CHARS);
    let short = "z".repeat(200);
    let mut writer = Writer::new(Separator::Comma, 1 << 20).unwrap();
    writer.record(&[long.as_str(), exact.as_str(), short.as_str()]).unwrap();
    let written = writer.finish();
    let text = String::from_utf8(written.bytes).unwrap();
    let fields: Vec<&str> = text.trim_start_matches('\u{feff}').trim_end().split(',').collect();
    assert_eq!(fields[0].chars().count(), MAX_FIELD_CHARS);
    assert!(fields[0].ends_with(ELLIPSIS) && fields[0].starts_with("xxx"));
    assert_eq!(fields[1], exact, "a field of the cap's length is whole");
    assert_eq!(fields[2], short);
    assert_eq!(written.cut, 1);
}

#[test]
fn the_guards_quote_counts_toward_the_cap() {
    let formula = format!("={}", "a".repeat(MAX_FIELD_CHARS));
    let mut writer = Writer::new(Separator::Comma, 1 << 20).unwrap();
    writer.record(&[formula.as_str()]).unwrap();
    let written = writer.finish();
    let text = String::from_utf8(written.bytes).unwrap();
    let field = text.trim_start_matches('\u{feff}').trim_end();
    assert_eq!(field.chars().count(), MAX_FIELD_CHARS);
    assert!(field.starts_with("'=a") && field.ends_with(ELLIPSIS));
    assert_eq!((written.guarded, written.cut), (1, 1));
}

#[test]
fn a_record_past_the_byte_cap_is_refused_and_changes_nothing() {
    let mut writer = Writer::new(Separator::Comma, 3 + 5 + 7).unwrap();
    writer.record(&["a", "b"]).unwrap();
    let before = writer.byte_len();
    assert!(matches!(writer.record(&["=bad", "a long field"]), Err(Error::Limit("file bytes"))));
    assert_eq!((writer.byte_len(), writer.records()), (before, 1));
    writer.record(&["c", "d"]).unwrap();
    let written = writer.finish();
    assert_eq!(written.bytes, b"\xEF\xBB\xBFa,b\r\nc,d\r\n");
    assert_eq!((written.guarded, written.cut), (0, 0), "a refused record counts nothing");
    assert!(matches!(write_table(&["a"], &[vec!["bb"]], Separator::Comma, 3 + 3 + 4 - 1), Err(Error::Limit("file bytes"))));
    assert!(write_table(&["a"], &[vec!["bb"]], Separator::Comma, 3 + 3 + 4).is_ok());
    assert!(matches!(Writer::new(Separator::Comma, 2), Err(Error::Limit("file bytes"))));
}

#[test]
fn records_have_the_header_s_width() {
    let mut writer = Writer::new(Separator::Comma, 1 << 20).unwrap();
    assert!(matches!(writer.record::<&str>(&[]), Err(Error::Invalid(_))));
    writer.record(&["a", "b"]).unwrap();
    assert!(matches!(writer.record(&["only"]), Err(Error::Invalid(_))));
    assert!(matches!(writer.record(&["1", "2", "3"]), Err(Error::Invalid(_))));
    assert_eq!(writer.records(), 1);
    let wide = vec!["x"; MAX_COLUMNS + 1];
    assert!(matches!(Writer::new(Separator::Comma, 1 << 20).unwrap().record(&wide), Err(Error::Limit("columns"))));
}
