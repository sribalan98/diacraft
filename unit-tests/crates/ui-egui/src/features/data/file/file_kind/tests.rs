use super::*;

#[test]
fn a_files_name_says_what_it_is() {
    for workbook in ["a.xlsx", "A.XLSM", "old.xls", "b.xlsb", "c.xlw", "/web/3/Plan.Xlsx"] {
        assert_eq!(FileKind::of_path(workbook), FileKind::Workbook, "{workbook}");
    }
    for text in ["a.csv", "a.tsv", "a.txt", "a", "a.xlsx.csv", ""] {
        assert_eq!(FileKind::of_path(text), FileKind::Text, "{text}");
    }
}
