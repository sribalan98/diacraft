use super::super::tests::bom;
use super::*;
use crate::delimited;
use crate::{Writer, write_table};

fn file(rows: &[&[&str]], separator: Separator) -> String {
    let mut writer = Writer::new(separator, 1 << 20).unwrap();
    for row in rows {
        writer.record(row).unwrap();
    }
    String::from_utf8(writer.finish().bytes).unwrap()
}

#[test]
fn a_field_is_quoted_for_the_separator_a_quote_a_line_break_or_a_blank_at_either_end() {
    let rows: &[&[&str]] = &[&["Desk, oak", "Ana's \"big\" desk", "a\nb", "a\r\nb", " Lamp", "Lamp ", "", "plain", "semi;colon", "tab\tin"]];
    assert_eq!(
        file(rows, Separator::Comma),
        bom("\"Desk, oak\",\"Ana's \"\"big\"\" desk\",\"a\nb\",\"a\r\nb\",\" Lamp\",\"Lamp \",,plain,semi;colon,tab\tin\r\n")
    );
}

#[test]
fn the_separator_decides_which_fields_need_quotes() {
    let rows: &[&[&str]] = &[&["Desk, oak", "Ana's \"big\" desk", "", "A-1", "x;y", "t\tt"]];
    assert_eq!(file(rows, Separator::Semicolon), bom("Desk, oak;\"Ana's \"\"big\"\" desk\";;A-1;\"x;y\";t\tt\r\n"));
    assert_eq!(file(rows, Separator::Tab), bom("Desk, oak\t\"Ana's \"\"big\"\" desk\"\t\tA-1\tx;y\t\"t\tt\"\r\n"));
}

#[test]
fn a_nul_is_written_as_a_blank() {
    assert_eq!(file(&[&["a\0b", "\0"]], Separator::Comma), bom("a b,\" \"\r\n"));
}

#[test]
fn separators_have_words_and_characters() {
    assert_eq!(Separator::default(), Separator::Comma);
    assert_eq!(Separator::ALL.map(Separator::character), [',', ';', '\t']);
    assert_eq!(Separator::ALL.map(Separator::word), ["comma", "semicolon", "tab"]);
    assert_eq!(Separator::from_word("Semicolon"), Some(Separator::Semicolon));
    assert_eq!(Separator::from_word(" TAB "), Some(Separator::Tab));
    assert_eq!(Separator::from_word("pipe"), None);
    assert_eq!(Separator::from_word(""), None);
}

/// What a record reads back as by this crate's reader with the separator `separator`.
fn read_back(bytes: &[u8], separator: Separator) -> Vec<Vec<String>> {
    let (text, _) = crate::encoding::decode(bytes, None).unwrap();
    let rows = delimited::read(&text, separator.character()).unwrap();
    rows.iter().map(|r| r.iter().map(|c| c.display().into_owned()).collect()).collect()
}

#[test]
fn a_record_of_one_empty_field_is_two_quotes_so_that_it_reads_back() {
    let text = file(&[&["Name"], &[""], &["x"]], Separator::Comma);
    assert_eq!(text, bom("Name\r\n\"\"\r\nx\r\n"));
    assert_eq!(read_back(text.as_bytes(), Separator::Comma), [["Name"], [""], ["x"]]);
}

#[test]
fn what_is_written_reads_back_as_the_same_records() {
    let rows: Vec<Vec<String>> = vec![
        vec!["Text".into(), "Name".into(), "Note".into()],
        vec!["Desk, oak".into(), "Ana's \"big\" desk".into(), "".into()],
        vec!["line\nbreak".into(), " lead".into(), "trail ".into()],
        vec!["caf\u{e9} \u{1f600}".into(), "tab\there".into(), "semi;colon".into()],
        vec!["\"".into(), "\"\"".into(), "a\r\nb".into()],
    ];
    let header = &rows[0];
    for separator in Separator::ALL {
        let written = write_table(header, &rows[1..], separator, 1 << 20).unwrap();
        assert_eq!(read_back(&written.bytes, separator), rows, "{separator:?}");
    }
}

#[test]
fn a_guarded_field_reads_back_with_its_quote_and_nothing_else_changes() {
    let rows = [vec!["Text".to_owned(), "Number".to_owned()], vec!["=1+2".to_owned(), "-5".to_owned()]];
    let written = write_table(&rows[0], &rows[1..], Separator::Comma, 1 << 20).unwrap();
    assert_eq!(read_back(&written.bytes, Separator::Comma), vec![rows[0].clone(), vec!["'=1+2".to_owned(), "-5".to_owned()]]);
    assert_eq!(written.guarded, 1);
}

/// A small deterministic generator, so that the test needs no crate and says the same every run.
fn next(state: &mut u64) -> u64 {
    *state = state.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
    *state >> 33
}

#[test]
fn generated_text_reads_back_whole() {
    const PIECES: [&str; 14] = [",", ";", "\t", "\"", "\r\n", "\n", " ", "a", "Z9", "\u{e9}", "\u{4e2d}", "\u{1f600}", "'", "x"];
    let mut state = 7_u64;
    for round in 0..200 {
        let width = 1 + usize::try_from(next(&mut state) % 5).unwrap();
        let mut records: Vec<Vec<String>> = Vec::new();
        for _ in 0..4 {
            let mut record = Vec::new();
            for _ in 0..width {
                let mut field = String::new();
                for _ in 0..(next(&mut state) % 6) {
                    field.push_str(PIECES[usize::try_from(next(&mut state)).unwrap() % PIECES.len()]);
                }
                // A field that begins with a tab or a line break is guarded (its own test): here the text goes through as it is.
                if field.starts_with(['\t', '\r', '\n']) {
                    field.insert(0, 'x');
                }
                record.push(field);
            }
            records.push(record);
        }
        let separator = Separator::ALL[round % 3];
        let written = write_table(&records[0], &records[1..], separator, 1 << 20).unwrap();
        assert_eq!(read_back(&written.bytes, separator), records, "round {round}: {separator:?}");
    }
}
