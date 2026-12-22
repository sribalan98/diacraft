//! The scenario files the memory-price tests read.

use super::*;

pub(super) fn scenario_unknown_million() -> Vec<u8> {
    VsdxBuilder::new().page(PageSpec::new(1, "P").shapes(&shape(1, &"<z/>".repeat(1_000_000)))).build()
}

pub(super) fn scenario_unknown_one_part_of_six_million() -> Vec<u8> {
    VsdxBuilder::new().page(PageSpec::new(1, "P").shapes(&shape(1, &"<z/>".repeat(5_990_000)))).build()
}

pub(super) fn scenario_unknown_four_parts() -> Vec<u8> {
    let part = format!("<PageContents xmlns=\"{NS_2012}\"><Shapes>{}</Shapes></PageContents>", shape(1, &"<z/>".repeat(4_990_000)));
    let mut b = VsdxBuilder::new();
    for k in 1..=4u32 {
        b = b.page(PageSpec::new(k, "P").part(&part));
    }
    b.build()
}

pub(super) fn scenario_empty_cells_million() -> Vec<u8> {
    let cells: String = (0..1_000).map(|i| format!("<Cell N=\"C{i}\"/>")).collect();
    let shapes: String = (0..1_000).map(|i| shape(i, &cells)).collect();
    VsdxBuilder::new().page(PageSpec::new(1, "P").shapes(&shapes)).build()
}

pub(super) fn scenario_empty_cells_four_parts() -> Vec<u8> {
    let cells: String = (0..2_490).map(|i| format!("<Cell N=\"C{i}\"/>")).collect();
    let shapes: String = (0..1_000).map(|i| shape(i, &cells)).collect();
    pages_of(&shapes, 4)
}

pub(super) fn scenario_empty_rows_million() -> Vec<u8> {
    let rows: String = (0..1_000).map(|i| format!("<Row N=\"r{i}\"/>")).collect();
    let section = format!("<Section N=\"User\">{rows}</Section>");
    let shapes: String = (0..1_000).map(|i| shape(i, &section)).collect();
    VsdxBuilder::new().page(PageSpec::new(1, "P").shapes(&shapes)).build()
}

pub(super) fn scenario_valued_cells() -> Vec<u8> {
    let cells: String = (0..1_000).map(|i| format!("<Cell N=\"C{i}\" V=\"{i}\" U=\"IN\" F=\"Width*{i}\"/>")).collect();
    let shapes: String = (0..700).map(|i| shape(i, &cells)).collect();
    VsdxBuilder::new().page(PageSpec::new(1, "P").shapes(&shapes)).build()
}

pub(super) fn scenario_kept_attributes() -> Vec<u8> {
    let cells: String = (0..1_000)
        .map(|i| format!("<Cell N=\"C{i}\" V=\"{i}\" a=\"aaaa\" b=\"bbbbbbbb\" c=\"cccccccccccc\" d=\"d\" e=\"eeeeeeeeeeeeeeeeeeee\"/>"))
        .collect();
    let shapes: String = (0..400).map(|i| shape(i, &cells)).collect();
    VsdxBuilder::new().page(PageSpec::new(1, "P").shapes(&shapes)).build()
}

pub(super) fn scenario_empty_shapes_million() -> Vec<u8> {
    let shapes: String = (0..1_000_000u32).map(|i| format!("<Shape ID=\"{i}\"/>")).collect();
    VsdxBuilder::new().page(PageSpec::new(1, "P").shapes(&shapes)).build()
}

pub(super) fn scenario_sections() -> Vec<u8> {
    let inner: String = (0..8_192).map(|i| format!("<Section N=\"S{i}\"/>")).collect();
    let shapes: String = (0..100).map(|i| format!("<Shape ID=\"{i}\">{inner}</Shape>")).collect();
    VsdxBuilder::new().page(PageSpec::new(1, "P").shapes(&shapes)).build()
}

pub(super) fn scenario_text() -> Vec<u8> {
    let text: String = (0..2_000).map(|i| format!("<cp IX=\"{i}\"/>some words here <fld IX=\"{i}\">F{i}</fld><pp IX=\"{i}\"/>")).collect();
    let shapes: String = (0..200).map(|i| shape(i, &format!("<Text>{text}</Text>"))).collect();
    VsdxBuilder::new().page(PageSpec::new(1, "P").shapes(&shapes)).build()
}

pub(super) fn scenario_connects() -> Vec<u8> {
    let connects: String = (0..500_000)
        .map(|i| format!("<Connect FromSheet=\"{i}\" FromCell=\"BeginX\" FromPart=\"9\" ToSheet=\"1\" ToCell=\"PinX\" ToPart=\"3\"/>"))
        .collect();
    VsdxBuilder::new().page(PageSpec::new(1, "P").shapes(&shape(1, "")).connects(&connects)).build()
}

pub(super) fn scenario_pages_sharing_one_part() -> Vec<u8> {
    crate::read::reader::timing::pages_sharing_one_part(1_000, 1_500)
}

pub(super) fn scenario_masters() -> Vec<u8> {
    VsdxBuilder::new().without_masters_part().with(masters_pkg(30_000)).build()
}

pub(super) fn scenario_master_instances() -> Vec<u8> {
    let master = MasterSpec::new(1, "M").shapes(&typical_shape(1));
    let members: String = (0..20_000).map(|i| shape_with(i + 100, " Master=\"1\"", "")).collect();
    VsdxBuilder::new().master(master).page(PageSpec::new(1, "P").shapes(&members)).build()
}

pub(super) fn scenario_long_formulas() -> Vec<u8> {
    let cells: String =
        (0..1_000).map(|i| format!("<Cell N=\"C{i}\" V=\"1\" F=\"(Width+Height)*(PinX-PinY)+(Width+Height)*(PinX-PinY)+{i}\"/>")).collect();
    let shapes: String = (0..800).map(|i| shape(i, &cells)).collect();
    VsdxBuilder::new().page(PageSpec::new(1, "P").shapes(&shapes)).build()
}

pub(super) fn scenario_pictures() -> Vec<u8> {
    // Three pictures of 90 MiB each, shown by a shape each: the bytes are what a photograph is, noise.
    let mut seed = 0x9E37_79B9_7F4A_7C15u64;
    let mut noise = |n: usize| -> Vec<u8> {
        (0..n)
            .map(|_| {
                seed ^= seed << 13;
                seed ^= seed >> 7;
                seed ^= seed << 17;
                (seed >> 24) as u8
            })
            .collect()
    };
    let one = |k: u32| format!("<Shape ID=\"{k}\" Type=\"Foreign\"><ForeignData ForeignType=\"Bitmap\"><Rel r:id=\"rId{k}\"/></ForeignData></Shape>");
    let shapes: String = (1..=3u32).map(one).collect();
    let mut page = PageSpec::new(1, "P").shapes(&shapes);
    let mut pkg = Pkg::new();
    for k in 1..=3u32 {
        page = page.rel(
            &format!("rId{k}"),
            "http://schemas.openxmlformats.org/officeDocument/2006/relationships/image",
            &format!("../media/image{k}.png"),
        );
        pkg = pkg.part(&format!("/visio/media/image{k}.png"), "image/png", noise(90 * 1024 * 1024));
    }
    VsdxBuilder::new().page(page).with(pkg).build()
}

pub(super) fn scenario_long_values(name: &str) -> Vec<u8> {
    // Cells of nearly 1 MiB each (an attribute may be a MiB), 150 to a page of 150 MiB: the pages are the package, and each value is held by the tree
    // and by the model while its part is read.
    let pages: u32 = if name == "long_values_600" { 4 } else { 6 };
    let value = "9".repeat(1024 * 1024 - 64);
    let cells: String = (0..150).map(|i| format!("<Cell N=\"C{i}\" V=\"{value}\"/>")).collect();
    let mut b = VsdxBuilder::new();
    for k in 1..=pages {
        b = b.page(PageSpec::new(k, "P").shapes(&shape(1, &cells)));
    }
    b.pkg().stored().build()
}

pub(super) fn scenario_formula_strings(name: &str) -> Vec<u8> {
    // Cells whose formula is one string literal of a million characters: the text is in the part, in the tree, in the formula, and in the one node of its tree
    // (the strings of a tree are copies of the text), 120 to a page of 120 MB.
    let pages: u32 = if name == "formula_strings_3" { 3 } else { 8 };
    let literal = "x".repeat(1_000_000);
    let cells: String = (0..120).map(|i| format!("<Cell N=\"C{i}\" V=\"1\" F=\"&quot;{literal}&quot;\"/>")).collect();
    let mut b = VsdxBuilder::new();
    for k in 1..=pages {
        b = b.page(PageSpec::new(k, "P").shapes(&shape(1, &cells)));
    }
    b.build()
}

pub(super) fn scenario_document_passthrough() -> Vec<u8> {
    VsdxBuilder::new().document_extra(&"<z/>".repeat(3_000_000)).page(PageSpec::new(1, "P").shapes(&"<Shape ID=\"1\"/>".repeat(10))).build()
}

pub(super) fn scenario_cell_extra() -> Vec<u8> {
    let cells: String = (0..1_000)
        .map(|i| {
            if i % 2 == 0 {
                format!("<Cell N=\"C{i}\" V=\"1\">some text of the cell {i}</Cell>")
            } else {
                format!("<Cell N=\"C{i}\" V=\"1\"><RefBy ID=\"{i}\" Del=\"1\"/><?NewValue V?></Cell>")
            }
        })
        .collect();
    let shapes: String = (0..400).map(|i| shape(i, &cells)).collect();
    VsdxBuilder::new().page(PageSpec::new(1, "P").shapes(&shapes)).build()
}

pub(super) fn scenario_deep_groups() -> Vec<u8> {
    let inner = shape(9999, &"<Cell N=\"X\" V=\"1\"/>".repeat(8));
    let members: String = (0..2_000).map(|i| nested_shapes(60, &shape(i, "")) + &inner).collect();
    VsdxBuilder::new().page(PageSpec::new(1, "P").shapes(&members)).build()
}

pub(super) fn scenario_styles_65k() -> Vec<u8> {
    let styles: String = (1..=65_535u32).map(|i| format!("<StyleSheet ID=\"{i}\" Name=\"S{i}\" NameU=\"S{i}\" LineStyle=\"0\" FillStyle=\"0\" TextStyle=\"0\"><Cell N=\"LineWeight\" V=\"0.01\"/></StyleSheet>")).collect();
    VsdxBuilder::new().more_styles(&styles).build()
}

pub(super) fn scenario_foreign_many() -> Vec<u8> {
    let one = |k: u32| {
        format!(
            "<Shape ID=\"{k}\" Type=\"Foreign\"><ForeignData ForeignType=\"Bitmap\" CompressionType=\"PNG\"><Rel r:id=\"rId{k}\"/></ForeignData></Shape>"
        )
    };
    let shapes: String = (1..=200_000u32).map(one).collect();
    VsdxBuilder::new().page(PageSpec::new(1, "P").shapes(&shapes)).build()
}

// The parts of a diagram's shape, each alone in 80,000 shapes (four pages of 20,000), to see which price is high.
pub(super) fn scenario_typ(name: &str) -> Vec<u8> {
    let direct = |formulas: bool| {
        [
            cell_u("PinX", "1.5", "IN"),
            cell_u("PinY", "2.25", "IN"),
            cell_u("Width", "1", "IN"),
            cell_u("Height", "0.75", "IN"),
            if formulas { cell_f("LocPinX", "0.5", "Width*0.5") } else { cell("LocPinX", "0.5") },
            if formulas { cell_f("LocPinY", "0.375", "Height*0.5") } else { cell("LocPinY", "0.375") },
            cell("Angle", "0"),
            cell("FlipX", "0"),
            cell("FlipY", "0"),
            cell_u("LineWeight", "0.01", "IN"),
            cell("LineColor", "0"),
            cell("FillForegnd", "#ffffff"),
            if formulas { cell_f("TxtPinX", "0.5", "Width*0.5") } else { cell("TxtPinX", "0.5") },
            if formulas { cell_f("TxtPinY", "0.375", "Height*0.5") } else { cell("TxtPinY", "0.375") },
        ]
        .concat()
    };
    let rows = |formulas: bool| -> String {
        let body: String = (1..=5)
                .map(|r| {
                    if formulas {
                        format!("<Row T=\"LineTo\" IX=\"{r}\"><Cell N=\"X\" V=\"{r}\" U=\"IN\" F=\"Width*{r}\"/><Cell N=\"Y\" V=\"1\" U=\"IN\" F=\"Height*1\"/></Row>")
                    } else {
                        format!("<Row T=\"LineTo\" IX=\"{r}\"><Cell N=\"X\" V=\"{r}\" U=\"IN\"/><Cell N=\"Y\" V=\"1\" U=\"IN\"/></Row>")
                    }
                })
                .collect();
        format!("<Section N=\"Geometry\" IX=\"0\"><Cell N=\"NoFill\" V=\"0\"/><Cell N=\"NoLine\" V=\"0\"/>{body}</Section>")
    };
    let inner = |id: u32| match name {
        "typ_bare" => shape_with(id, " Type=\"Shape\" Name=\"Box\" NameU=\"Box\" LineStyle=\"0\" FillStyle=\"0\" TextStyle=\"0\"", ""),
        "typ_direct" => shape(id, &direct(false)),
        "typ_direct_f" => shape(id, &direct(true)),
        "typ_rows" => shape(id, &rows(false)),
        "typ_rows_f" => shape(id, &rows(true)),
        _ => shape(id, "<Text><cp IX=\"0\"/>Hello world</Text>"),
    };
    let shapes: String = (0..20_000u32).map(inner).collect();
    pages_of(&shapes, 4)
}

// 200,000 cells in 200 shapes, with the formula `f` (or none): what a node of a tree costs is the difference between a file with and a file without.
pub(super) fn scenario_fn(name: &str) -> Vec<u8> {
    let f = match name {
        "fn_none" => String::new(),
        "fn_refs" => " F=\"Sheet.1!Width+Sheet.2!Height+Sheet.3!PinX+Prop.A.B.Value\"".to_owned(),
        "fn_calls" => " F=\"IF(Width>1,MAX(Height,2),MIN(PinX,PinY))\"".to_owned(),
        "fn_nums" => " F=\"1+2+3+4+5+6+7+8+9+10+11+12\"".to_owned(),
        _ => " F=\"LongerNameOfACellThatIsHere+AnotherLongerNameOfACell+ThirdLongerNameOfACell\"".to_owned(),
    };
    let cells: String = (0..1_000).map(|i| format!("<Cell N=\"C{i}\" V=\"1\"{f}/>")).collect();
    let shapes: String = (0..200).map(|i| shape(i, &cells)).collect();
    VsdxBuilder::new().page(PageSpec::new(1, "P").shapes(&shapes)).build()
}

pub(super) fn scenario_typical_20k() -> Vec<u8> {
    typical_pages(5_000, 4)
}

pub(super) fn scenario_typical_60k() -> Vec<u8> {
    typical_pages(20_000, 3)
}

pub(super) fn scenario_typical_80k() -> Vec<u8> {
    typical_pages(20_000, 4)
}

pub(super) fn scenario_typical_100k() -> Vec<u8> {
    typical_pages(20_000, 5)
}

pub(super) fn scenario_typical_120k() -> Vec<u8> {
    typical_pages(20_000, 6)
}

pub(super) fn scenario_typical_140k() -> Vec<u8> {
    typical_pages(20_000, 7)
}

pub(super) fn scenario_gigabyte(name: &str) -> Vec<u8> {
    // 16 page parts of some 63 MiB: a gigabyte of XML in all, a little under the package cap of 1 GiB. Each part is `shapes` shapes with two cells: 400,000 are 3.6
    // million items, which the pool left by a gigabyte of package (1.45 GB) cannot hold at the dearest a tree can be (1.3 GB and the room for the text): the first part is
    // refused before it is parsed (`gigabyte_dear_parts`). 200,000 are 1.8 million items, 0.7 GB at the bound: each is read until the pool is spent (`gigabyte`). The
    // shapes are padded by a name until the sixteen parts are 1,060,000,000 bytes (the numbers of the shapes are of different lengths, so the padding is found by making
    // one part and measuring it).
    let shapes: u32 = if name == "gigabyte" { 200_000 } else { 400_000 };
    let make = |pad: usize| -> String {
        let name = "n".repeat(pad);
        (0..shapes).map(|i| shape_with(i, &format!(" Name=\"{name}\""), &(cell("Width", "1") + &cell("Height", "2")))).collect()
    };
    let mut pad = 100;
    let mut one = make(pad);
    pad = (pad + 1_060_000_000 / 16 / shapes as usize).saturating_sub(one.len() / shapes as usize);
    one = make(pad);
    let mut b = VsdxBuilder::new();
    for i in 1..=16 {
        b = b.page(PageSpec::new(i, "P").shapes(&one));
    }
    b.build()
}

// Three parts of 256 MiB the drawing does not read, stored: a file of 805 MB held by the caller, inflated into a package of 805 MB, and each part copied into the
// model as a part the document holds, which is 2.4 GB beside the process's own.
pub(super) fn scenario_embeddings(name: &str) -> Vec<u8> {
    let (n, size) = if name == "embeddings_three_stored" { (3, 256 * 1024 * 1024) } else { (5, 200 * 1024 * 1024) };
    let zeros = vec![0u8; size];
    let mut pkg = Pkg::new();
    for k in 1..=n {
        pkg = pkg.part(&format!("/visio/embeddings/oleObject{k}.bin"), "application/vnd.openxmlformats-officedocument.oleObject", &zeros);
    }
    VsdxBuilder::new().page(PageSpec::new(1, "P").shapes(&shape(1, ""))).with(pkg).pkg().stored().build()
}

pub(super) fn scenario_pictures_gigabyte() -> Vec<u8> {
    // Four pictures of 250 MiB that no compression takes anything from, stored: a file of a gigabyte, held by the caller, inflated into a package of a
    // gigabyte, and each picture copied into the model when a shape shows it.
    let mut seed = 0x2545_F491_4F6C_DD1Du64;
    let mut noise = |n: usize| -> Vec<u8> {
        (0..n)
            .map(|_| {
                seed ^= seed << 13;
                seed ^= seed >> 7;
                seed ^= seed << 17;
                (seed >> 24) as u8
            })
            .collect()
    };
    let one = |k: u32| format!("<Shape ID=\"{k}\" Type=\"Foreign\"><ForeignData ForeignType=\"Bitmap\"><Rel r:id=\"rId{k}\"/></ForeignData></Shape>");
    let shapes: String = (1..=4u32).map(one).collect();
    let mut page = PageSpec::new(1, "P").shapes(&shapes);
    let mut pkg = Pkg::new();
    for k in 1..=4u32 {
        page = page.rel(
            &format!("rId{k}"),
            "http://schemas.openxmlformats.org/officeDocument/2006/relationships/image",
            &format!("../media/image{k}.png"),
        );
        pkg = pkg.part(&format!("/visio/media/image{k}.png"), "image/png", noise(250 * 1024 * 1024));
    }
    VsdxBuilder::new().page(page).with(pkg).pkg().stored().build()
}

pub(super) fn scenario_every_budget() -> Vec<u8> {
    // Every kind of thing a file can ask for, each in a part of its own and at a size that is a share of the pool: unknown elements kept in a part, empty
    // cells, cells with values, units and formulas, rows, the text of 200 shapes, the shapes of a diagram, connects, thirty thousand masters, twenty
    // thousand styles, two pictures of 100 MB, and a theme. The pool is spent in the last page, so every kind is in the model when it is refused.
    let cells: String = (0..300).map(|i| format!("<Cell N=\"C{i}\"/>")).collect();
    let empty_cells: String = (0..1_000).map(|i| shape(i, &cells)).collect();
    let valued: String = (0..300).map(|i| format!("<Cell N=\"C{i}\" V=\"{i}\" U=\"IN\" F=\"Width*{i}\"/>")).collect();
    let valued: String = (0..300).map(|i| shape(i, &valued)).collect();
    let rows: String = (0..300).map(|i| format!("<Row N=\"r{i}\"/>")).collect();
    let rows: String = (0..1_000).map(|i| shape(i, &format!("<Section N=\"User\">{rows}</Section>"))).collect();
    let text: String = (0..1_000).map(|i| format!("<cp IX=\"{i}\"/>some words <fld IX=\"{i}\">F{i}</fld>")).collect();
    let text: String = (0..200).map(|i| shape(i, &format!("<Text>{text}</Text>"))).collect();
    let diagram: String = (0..8_000u32).map(typical_shape).collect();
    let connects: String = (0..100_000)
        .map(|i| format!("<Connect FromSheet=\"{i}\" FromCell=\"BeginX\" FromPart=\"9\" ToSheet=\"1\" ToCell=\"PinX\" ToPart=\"3\"/>"))
        .collect();
    let mut seed = 0x3C6E_F372_FE94_F82Bu64;
    let mut noise = |n: usize| -> Vec<u8> {
        (0..n)
            .map(|_| {
                seed ^= seed << 13;
                seed ^= seed >> 7;
                seed ^= seed << 17;
                (seed >> 24) as u8
            })
            .collect()
    };
    let picture =
        |k: u32| format!("<Shape ID=\"{k}\" Type=\"Foreign\"><ForeignData ForeignType=\"Bitmap\"><Rel r:id=\"rId{k}\"/></ForeignData></Shape>");
    let image = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/image";
    let styles: String = (1..=20_000u32).map(|i| format!("<StyleSheet ID=\"{i}\" Name=\"S{i}\" LineStyle=\"0\" FillStyle=\"0\" TextStyle=\"0\"><Cell N=\"LineWeight\" V=\"0.01\"/></StyleSheet>")).collect();
    let theme = format!("<a:theme xmlns:a=\"urn:x\" name=\"{}\"><a:themeElements/></a:theme>", "t".repeat(1_000_000));
    let last = shape(1, &"<z/>".repeat(4_500_000));
    VsdxBuilder::new()
        .without_masters_part()
        .more_styles(&styles)
        .theme(theme.as_bytes())
        .with(masters_pkg(30_000))
        .page(PageSpec::new(1, "A").shapes(&shape(1, &"<z/>".repeat(1_500_000))))
        .page(PageSpec::new(2, "B").shapes(&empty_cells))
        .page(PageSpec::new(3, "C").shapes(&valued))
        .page(PageSpec::new(4, "D").shapes(&rows))
        .page(PageSpec::new(5, "E").shapes(&text))
        .page(PageSpec::new(6, "F").shapes(&diagram).connects(&connects))
        .page(PageSpec::new(7, "G").shapes(&(picture(1) + &picture(2))).rel("rId1", image, "../media/image1.png").rel(
            "rId2",
            image,
            "../media/image2.png",
        ))
        .page(PageSpec::new(8, "H").shapes(&last))
        .with(Pkg::new().part("/visio/media/image1.png", "image/png", noise(100 * 1024 * 1024)).part(
            "/visio/media/image2.png",
            "image/png",
            noise(100 * 1024 * 1024),
        ))
        .pkg()
        .stored()
        .build()
}

pub(super) fn scenario_chains_after_unknown_elements() -> Vec<u8> {
    // Seven pages of unknown elements (11 million of them: the pool is nearly spent on the model), then a page of 31,500 chains of 190 nested elements, one child
    // each: 5,985,000 items that cost 335 bytes each in the tree, where a bound of 224 an item let it be parsed (it aborted under the limit).
    let mut b = VsdxBuilder::new();
    for (k, count) in [2_000_000usize, 2_000_000, 2_000_000, 2_000_000, 1_000_000, 1_000_000, 1_000_000].into_iter().enumerate() {
        b = b.page(PageSpec::new(k as u32 + 1, "F").shapes(&shape(1, &"<z/>".repeat(count))));
    }
    b.page(PageSpec::new(8, "L").part(&chains_part(31_500))).build()
}

// Empty cells in two pages (1,250 or 1,750 in each of a thousand shapes: 2.5 million or 3.5 million), then a page of 125 million characters in UTF-16: 250 MB in the
// package and 375 MB of text, which the parse decoded into a string of its own and copied again for the one line break written as CR LF, and nothing counted
// (with 2.5 million cells it aborted under the limit).
pub(super) fn scenario_utf16_text_after_cells_2500k() -> Vec<u8> {
    utf16_text_after_cells(1_250)
}

pub(super) fn scenario_utf16_text_after_cells_3500k() -> Vec<u8> {
    utf16_text_after_cells(1_750)
}

pub(super) fn scenario_utf16_text_alone() -> Vec<u8> {
    utf16_text_page(VsdxBuilder::new().page(PageSpec::new(1, "L").part("<PageContents/>")).pkg(), 1, 125_000_000).build()
}
