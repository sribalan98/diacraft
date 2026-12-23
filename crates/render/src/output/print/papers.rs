//! The papers a print knows: the table a page's `PaperKind` is looked up in, and the paper a page prints on when its code is not there.

/// The paper a code that is not in [`PAPERS`] prints on: US Letter (**ours**, as a new drawing's page is Letter). Files hold such
/// codes: 0, 256 and 32767.
pub const DEFAULT_PAPER: u32 = 1;

/// The papers whose size we know, by the Windows paper code `PaperKind` holds. **Source:**:
/// its codes in its order, each size in its units, and `DEVMODEA`'s size where .NET's differs. A code R2 gives no size for is not
/// here, and neither is a code it gives wider than tall (its Q3), but for Ledger, which is held upright as Tabloid is. Code 12 is the JIS
/// B4 at 257 by 364 mm, where R2 gives 250 by 354 mm. The sheet's way round is the page's `PrintPageOrientation`'s, not the paper's.
pub const PAPERS: &[Paper] = &[
    Paper { kind: 1, name: "Letter", width: 8.5, height: 11.0 },
    Paper { kind: 2, name: "Letter Small", width: 8.5, height: 11.0 },
    Paper { kind: 3, name: "Tabloid", width: 11.0, height: 17.0 },
    Paper { kind: 4, name: "Ledger", width: 11.0, height: 17.0 },
    Paper { kind: 5, name: "Legal", width: 8.5, height: 14.0 },
    Paper { kind: 6, name: "Statement", width: 5.5, height: 8.5 },
    Paper { kind: 7, name: "Executive", width: 7.25, height: 10.5 },
    Paper { kind: 8, name: "A3", width: mm(297.0), height: mm(420.0) },
    Paper { kind: 9, name: "A4", width: mm(210.0), height: mm(297.0) },
    Paper { kind: 10, name: "A4 Small", width: mm(210.0), height: mm(297.0) },
    Paper { kind: 11, name: "A5", width: mm(148.0), height: mm(210.0) },
    Paper { kind: 12, name: "B4 (JIS)", width: mm(257.0), height: mm(364.0) },
    Paper { kind: 13, name: "B5 (JIS)", width: mm(182.0), height: mm(257.0) },
    Paper { kind: 14, name: "Folio", width: 8.5, height: 13.0 },
    Paper { kind: 15, name: "Quarto", width: mm(215.0), height: mm(275.0) },
    Paper { kind: 16, name: "10 x 14 in", width: 10.0, height: 14.0 },
    Paper { kind: 17, name: "11 x 17 in", width: 11.0, height: 17.0 },
    Paper { kind: 18, name: "Note", width: 8.5, height: 11.0 },
    Paper { kind: 19, name: "Envelope 9", width: 3.875, height: 8.875 },
    Paper { kind: 20, name: "Envelope 10", width: 4.125, height: 9.5 },
    Paper { kind: 21, name: "Envelope 11", width: 4.5, height: 10.375 },
    Paper { kind: 22, name: "Envelope 12", width: 4.75, height: 11.0 },
    Paper { kind: 23, name: "Envelope 14", width: 5.0, height: 11.5 },
    Paper { kind: 24, name: "C sheet", width: 17.0, height: 22.0 },
    Paper { kind: 25, name: "D sheet", width: 22.0, height: 34.0 },
    Paper { kind: 26, name: "E sheet", width: 34.0, height: 44.0 },
    Paper { kind: 27, name: "Envelope DL", width: mm(110.0), height: mm(220.0) },
    Paper { kind: 28, name: "Envelope C5", width: mm(162.0), height: mm(229.0) },
    Paper { kind: 29, name: "Envelope C3", width: mm(324.0), height: mm(458.0) },
    Paper { kind: 30, name: "Envelope C4", width: mm(229.0), height: mm(324.0) },
    Paper { kind: 31, name: "Envelope C6", width: mm(114.0), height: mm(162.0) },
    Paper { kind: 32, name: "Envelope C65", width: mm(114.0), height: mm(229.0) },
    Paper { kind: 33, name: "Envelope B4", width: mm(250.0), height: mm(353.0) },
    Paper { kind: 34, name: "Envelope B5", width: mm(176.0), height: mm(250.0) },
    Paper { kind: 36, name: "Envelope Italy", width: mm(110.0), height: mm(230.0) },
    Paper { kind: 37, name: "Envelope Monarch", width: 3.875, height: 7.5 },
    Paper { kind: 38, name: "Envelope Personal", width: 3.625, height: 6.5 },
    Paper { kind: 40, name: "German Standard Fanfold", width: 8.5, height: 12.0 },
    Paper { kind: 41, name: "German Legal Fanfold", width: 8.0, height: 13.0 },
    Paper { kind: 42, name: "B4 (ISO)", width: mm(250.0), height: mm(353.0) },
    Paper { kind: 43, name: "Japanese Postcard", width: mm(100.0), height: mm(148.0) },
    Paper { kind: 44, name: "9 x 11 in", width: 9.0, height: 11.0 },
    Paper { kind: 45, name: "10 x 11 in", width: 10.0, height: 11.0 },
    Paper { kind: 47, name: "Envelope Invite", width: mm(220.0), height: mm(220.0) },
    Paper { kind: 50, name: "Letter Extra", width: 9.5, height: 12.0 },
    Paper { kind: 51, name: "Legal Extra", width: 9.5, height: 15.0 },
    Paper { kind: 52, name: "Tabloid Extra", width: 11.69, height: 18.0 },
    Paper { kind: 53, name: "A4 Extra", width: 9.27, height: 12.69 },
    Paper { kind: 54, name: "Letter Transverse", width: 8.5, height: 11.0 },
    Paper { kind: 55, name: "A4 Transverse", width: mm(210.0), height: mm(297.0) },
    Paper { kind: 56, name: "Letter Extra Transverse", width: 9.5, height: 12.0 },
    Paper { kind: 57, name: "A Plus", width: mm(227.0), height: mm(356.0) },
    Paper { kind: 58, name: "B Plus", width: mm(305.0), height: mm(487.0) },
    Paper { kind: 59, name: "Letter Plus", width: 8.5, height: 12.69 },
    Paper { kind: 60, name: "A4 Plus", width: mm(210.0), height: mm(330.0) },
    Paper { kind: 61, name: "A5 Transverse", width: mm(148.0), height: mm(210.0) },
    Paper { kind: 62, name: "B5 (JIS) Transverse", width: mm(182.0), height: mm(257.0) },
    Paper { kind: 63, name: "A3 Extra", width: mm(322.0), height: mm(445.0) },
    Paper { kind: 64, name: "A5 Extra", width: mm(174.0), height: mm(235.0) },
    Paper { kind: 65, name: "B5 Extra", width: mm(201.0), height: mm(276.0) },
    Paper { kind: 66, name: "A2", width: mm(420.0), height: mm(594.0) },
    Paper { kind: 67, name: "A3 Transverse", width: mm(297.0), height: mm(420.0) },
    Paper { kind: 68, name: "A3 Extra Transverse", width: mm(322.0), height: mm(445.0) },
    Paper { kind: 70, name: "A6", width: mm(105.0), height: mm(148.0) },
    Paper { kind: 82, name: "Double Japanese Postcard Rotated", width: mm(148.0), height: mm(200.0) },
    Paper { kind: 88, name: "B6 (JIS)", width: mm(128.0), height: mm(182.0) },
    Paper { kind: 93, name: "PRC 16K", width: mm(146.0), height: mm(215.0) },
    Paper { kind: 94, name: "PRC 32K", width: mm(97.0), height: mm(151.0) },
    Paper { kind: 95, name: "PRC 32K Big", width: mm(97.0), height: mm(151.0) },
    Paper { kind: 96, name: "PRC Envelope 1", width: mm(102.0), height: mm(165.0) },
    Paper { kind: 97, name: "PRC Envelope 2", width: mm(102.0), height: mm(176.0) },
    Paper { kind: 98, name: "PRC Envelope 3", width: mm(125.0), height: mm(176.0) },
    Paper { kind: 99, name: "PRC Envelope 4", width: mm(110.0), height: mm(208.0) },
    Paper { kind: 100, name: "PRC Envelope 5", width: mm(110.0), height: mm(220.0) },
    Paper { kind: 101, name: "PRC Envelope 6", width: mm(120.0), height: mm(230.0) },
    Paper { kind: 102, name: "PRC Envelope 7", width: mm(160.0), height: mm(230.0) },
    Paper { kind: 103, name: "PRC Envelope 8", width: mm(120.0), height: mm(309.0) },
    Paper { kind: 104, name: "PRC Envelope 9", width: mm(229.0), height: mm(324.0) },
    Paper { kind: 105, name: "PRC Envelope 10", width: mm(324.0), height: mm(458.0) },
];

/// US Letter, the paper of last resort. `PAPERS` always holds it, and the fallback is a literal so that no lookup can fail.
pub(super) const LETTER: Paper = Paper { kind: 1, name: "Letter", width: 8.5, height: 11.0 };

/// A kind of paper: the code `PaperKind` holds, its name, and its size when held upright.
#[derive(Debug, PartialEq)]
pub struct Paper {
    pub kind: u32,
    pub name: &'static str,
    /// Inches across, upright: at most `height`.
    pub width: f64,
    pub height: f64,
}

const fn mm(n: f64) -> f64 {
    n / 25.4
}

/// The paper a code names, if it is in [`PAPERS`].
pub fn paper(kind: u32) -> Option<&'static Paper> {
    PAPERS.iter().find(|p| p.kind == kind)
}

/// The papers Page Setup lists, in the table's order: Letter to Note and the C, D and E sheets. `page.paper` takes any code of
/// [`PAPERS`].
pub fn listed_papers() -> impl Iterator<Item = &'static Paper> {
    PAPERS.iter().filter(|p| matches!(p.kind, 1..=18 | 24..=26))
}
