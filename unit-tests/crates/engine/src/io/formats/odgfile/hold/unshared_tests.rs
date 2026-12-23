use diacraft_doc::{
    Cell, CellAddr, CellEdit, CellName, CellWrite, ForeignData, Format, Master, Media, Owner, Part, PartRole, RawAttrs, Row, Section, SharedVec,
    Sheet, SheetRef, Style, Text, TextPart, Theme, Value, WriteOrigin,
};
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};

use super::*;

use crate::tally::io;

/// The page, and the chunk its shapes are in: what is held whenever a shape of the page was written.
pub(super) const PAGE_AND_CHUNK: u64 = ARC + size_of::<Page>() as u64 + CHUNK_BYTES;

/// A shape with a handful of cells, one a formula.
pub(super) fn shape(id: u32) -> ShapeBuilder {
    ShapeBuilder::new(id).cell_u("PinX", "1", "IN").cell_u("PinY", "2", "IN").cell_u("Width", "3", "IN").cell_u("Height", "1", "IN").formula(
        "LocPinX",
        "Width*0.5",
        "1.5",
    )
}

/// `after` with the parts of the document that are not pages (its sheet, styles, masters, themes, tables, title and properties) the very ones `before` holds,
/// as two versions of one drawing hold them: documents the builder makes apart have each their own, which the charge would count.
fn with_the_parts_of(before: &Document, mut after: Document) -> Document {
    after.sheet = Arc::clone(&before.sheet);
    after.styles = before.styles.clone();
    after.masters = before.masters.clone();
    after.themes = before.themes.clone();
    after.colors = Arc::clone(&before.colors);
    after.fonts = Arc::clone(&before.fonts);
    after.title = Arc::clone(&before.title);
    after.props = Arc::clone(&before.props);
    after.parts = before.parts.clone();
    after
}

pub(super) fn page_of(n: u32) -> Document {
    let mut page = PageBuilder::new();
    for id in 1..=n {
        page = page.shape(shape(id));
    }
    DocBuilder::new().page(1, page).build()
}

/// `doc` with `PinX` of each shape in `ids` written.
pub(super) fn written(doc: &Document, ids: &[u32], value: &str) -> Document {
    let mut after = doc.clone();
    for id in ids {
        let at = after.find_shape(Owner::Page(1), *id).unwrap();
        let write = CellWrite {
            addr: CellAddr::direct("PinX"),
            edit: CellEdit::Cell(diacraft_doc::Cell::constant(Value::from_text(value)).with_unit("IN")),
            origin: WriteOrigin::Drawing,
        };
        after.write_batch(vec![(SheetRef::Shape(at), write)]).unwrap();
    }
    after
}

/// What the version of shape `id` in `doc` holds by itself, priced as the walk prices it (its own formula trees included).
pub(super) fn own(doc: &Document, id: u32) -> u64 {
    let at = doc.find_shape(Owner::Page(1), id).unwrap();
    Sizer::default().shape(doc.shape(&at).unwrap())
}

/// The tree of the formula `Width*0.5`, which a shape's new version holds still when only a constant was written.
pub(super) fn formula_tree() -> u64 {
    ("Width*0.5".len() as u64) * FORMULA_TREE + NODE_BYTES
}

#[test]
fn a_version_that_the_next_shares_everything_with_holds_nothing() {
    let doc = page_of(10);
    assert_eq!(unshared_bytes(&doc, &doc.clone()), 0);
    assert_eq!(unshared_bytes(&doc, &doc), 0);
}

#[test]
fn an_edit_of_one_shape_leaves_the_chunk_and_the_old_shape_less_the_formulas_the_new_one_holds_still() {
    let before = page_of(10);
    let after = written(&before, &[4], "7");
    let held = unshared_bytes(&before, &after);
    // The shape's cells are its own, and the tree of `Width*0.5` is shared with the next version's cell, so it is not charged again.
    assert_eq!(held, PAGE_AND_CHUNK + own(&before, 4) - formula_tree(), "page and chunk, and the shape without the shared tree");
}

#[test]
fn what_an_edit_rewrites_is_charged_a_shape_at_a_time_and_nothing_more() {
    let before = page_of(100);
    let ids: Vec<u32> = (1..=100).collect();
    let one = unshared_bytes(&before, &written(&before, &[1], "7"));
    let all = unshared_bytes(&before, &written(&before, &ids, "7"));
    let per_shape = own(&before, 1) - formula_tree();
    // Two chunks of 64 hold the hundred; every one of them and every shape is the old version's.
    assert_eq!(all, ARC + size_of::<Page>() as u64 + 2 * CHUNK_BYTES + 100 * per_shape);
    assert!(all > 50 * one && one > per_shape);
}

#[test]
fn a_shape_taken_out_is_charged_with_all_it_holds_and_the_chunks_after_it_are_the_old_versions() {
    let before = page_of(70);
    let mut after = before.clone();
    let at = after.find_shape(Owner::Page(1), 3).unwrap();
    let page = Arc::make_mut(after.pages.get_mut(0).unwrap());
    page.shapes.remove(usize::try_from(at.path[0]).unwrap()).unwrap();
    // Both chunks are laid out again, the shapes in them are shared by `ID` but for the one that went.
    assert_eq!(unshared_bytes(&before, &after), ARC + size_of::<Page>() as u64 + 2 * CHUNK_BYTES + own(&before, 3));
}

#[test]
fn a_shape_added_costs_the_old_version_the_chunk_and_no_shape() {
    let before = page_of(10);
    let mut after = before.clone();
    let page = Arc::make_mut(after.pages.get_mut(0).unwrap());
    let extra = DocBuilder::new().page(1, PageBuilder::new().shape(ShapeBuilder::new(99).cell_u("PinX", "1", "IN"))).build();
    page.shapes.push(Arc::clone(extra.page(1).unwrap().shapes.get(0).unwrap()));
    assert_eq!(unshared_bytes(&before, &after), PAGE_AND_CHUNK);
}

#[test]
fn the_members_of_a_group_are_charged_one_by_one_and_the_group_for_its_own_cells() {
    let built = |x: &str| {
        let mut group = ShapeBuilder::new(50).group().cell_u("Width", "9", "IN");
        for id in 1..=5 {
            group = group.child(shape(id).cell_u("PinX", if id == 3 { x } else { "1" }, "IN"));
        }
        DocBuilder::new().page(1, PageBuilder::new().shape(group)).build()
    };
    let (before, after) = (built("1"), built("2"));
    // The two documents were built apart, so nothing is shared by pointer: the group, its chunk and every member are the old version's, less the formula trees
    // the new members hold with the same text (each tree is its own allocation here, so they are all charged).
    let total: u64 = [50, 1, 2, 3, 4, 5].iter().map(|id| own(&before, *id)).sum();
    let after = with_the_parts_of(&before, after);
    let sheet = Sizer::default().sheet(&before.page(1).unwrap().sheet);
    assert_eq!(unshared_bytes(&before, &after), PAGE_AND_CHUNK + CHUNK_BYTES + total + sheet);
}

#[test]
fn a_group_that_lost_all_its_members_is_charged_for_each_of_them_whole() {
    let mut group = ShapeBuilder::new(50).group().cell_u("Width", "9", "IN");
    for id in 1..=5 {
        group = group.child(shape(id).cell_u("PinX", "1", "IN"));
    }
    let before = DocBuilder::new().page(1, PageBuilder::new().shape(group)).build();
    let mut after = before.clone();
    let page = Arc::make_mut(after.pages.get_mut(0).unwrap());
    Arc::make_mut(page.shapes.get_mut(0).unwrap()).children = diacraft_doc::ShapeList::new();
    // The group is the same shape (its cells are shared with its new version, which holds the same ones: priced as before), and its members are no part of the
    // new version at all: the chunk they stood in, and each of them.
    let total: u64 = [50, 1, 2, 3, 4, 5].iter().map(|id| own(&before, *id)).sum();
    assert_eq!(unshared_bytes(&before, &after), PAGE_AND_CHUNK + CHUNK_BYTES + total);
}

#[test]
fn an_id_twice_pairs_nothing_for_certain_and_the_old_shapes_are_charged_whole() {
    let twice = |value: &str| {
        let page = PageBuilder::new().shape(shape(1).cell_u("PinX", value, "IN")).shape(shape(1).cell_u("PinX", value, "IN"));
        DocBuilder::new().page(1, page).build()
    };
    let (before, after) = (twice("1"), twice("2"));
    let both: u64 = before.pages.get(0).unwrap().shapes.iter().map(|s| Sizer::default().shape(s)).sum();
    // The two documents were built apart: the sheet of the page is the old version's too.
    let after = with_the_parts_of(&before, after);
    let sheet = Sizer::default().sheet(&before.page(1).unwrap().sheet);
    assert_eq!(unshared_bytes(&before, &after), ARC + size_of::<Page>() as u64 + CHUNK_BYTES + both + sheet);
}

/// A page of `n` shapes with five `Connect` rows, which the clones of the document share.
fn page_with_connects(n: u32) -> Document {
    let mut doc = page_of(n);
    let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
    page.connects = diacraft_doc::Connects::from_vec(vec![Connect::default(); 5]);
    doc
}

#[test]
fn the_connects_of_a_page_are_charged_when_the_next_version_has_another_list_of_them_and_not_when_it_shares_it() {
    let before = page_with_connects(10);
    let shared = written(&before, &[4], "7");
    assert!(before.page(1).unwrap().connects.shares_with(&shared.page(1).unwrap().connects));
    let held = unshared_bytes(&before, &shared);
    assert_eq!(held, PAGE_AND_CHUNK + own(&before, 4) - formula_tree(), "the connects the next version shares cost nothing");
    let mut copied = shared.clone();
    let page = Arc::make_mut(copied.pages.get_mut(0).unwrap());
    page.connects = diacraft_doc::Connects::from_vec(before.page(1).unwrap().connects.iter().cloned().collect());
    assert_eq!(unshared_bytes(&before, &copied), held + 5 * (size_of::<Connect>() as u64 + NODE_BYTES), "a list of its own costs a row of it each");
    // A page with no connects costs none of them, whatever the next version has.
    let none = page_of(10);
    assert_eq!(unshared_bytes(&none, &written(&none, &[4], "7")), PAGE_AND_CHUNK + own(&none, 4) - formula_tree());
}

#[test]
fn a_group_that_lost_a_group_is_charged_for_the_members_of_the_one_it_lost_too() {
    let inner = ShapeBuilder::new(60).group().child(shape(1)).child(shape(2));
    let outer = ShapeBuilder::new(50).group().child(inner).child(shape(3));
    let before = DocBuilder::new().page(1, PageBuilder::new().shape(outer)).build();
    let mut after = before.clone();
    let page = Arc::make_mut(after.pages.get_mut(0).unwrap());
    Arc::make_mut(page.shapes.get_mut(0).unwrap()).children = diacraft_doc::ShapeList::new();
    // The two lists of members (the outer group's and the inner group's), and each shape in them.
    let total: u64 = [50, 60, 1, 2, 3].iter().map(|id| own(&before, *id)).sum();
    assert_eq!(unshared_bytes(&before, &after), PAGE_AND_CHUNK + 2 * CHUNK_BYTES + total);
}

#[test]
fn a_group_taken_out_of_a_longer_list_is_charged_with_its_members_and_the_shapes_that_stay_are_shared() {
    let group = ShapeBuilder::new(50).group().child(shape(1)).child(shape(2));
    let before = DocBuilder::new().page(1, PageBuilder::new().shape(shape(10)).shape(group).shape(shape(11))).build();
    let mut after = before.clone();
    let page = Arc::make_mut(after.pages.get_mut(0).unwrap());
    page.shapes.remove(1).unwrap();
    let gone: u64 = [50, 1, 2].iter().map(|id| own(&before, *id)).sum();
    assert_eq!(
        unshared_bytes(&before, &after),
        PAGE_AND_CHUNK + CHUNK_BYTES + gone,
        "the chunk of the group's members, and each of them, besides the group"
    );
}

#[test]
fn a_shape_replaced_in_a_list_that_changed_length_is_charged_and_the_ones_it_shares_are_not() {
    let before = page_of(3);
    let mut after = written(&before, &[2], "7");
    let page = Arc::make_mut(after.pages.get_mut(0).unwrap());
    let extra = DocBuilder::new().page(1, PageBuilder::new().shape(ShapeBuilder::new(99).cell_u("PinX", "1", "IN"))).build();
    page.shapes.push(Arc::clone(extra.page(1).unwrap().shapes.get(0).unwrap()));
    assert_eq!(unshared_bytes(&before, &after), PAGE_AND_CHUNK + own(&before, 2) - formula_tree(), "shape 2 only: 1 and 3 are the same allocations");
}

#[test]
fn an_id_twice_in_a_list_that_changed_length_charges_both_old_shapes_whole() {
    let twice = DocBuilder::new().page(1, PageBuilder::new().shape(shape(1)).shape(shape(1))).build();
    let mut after = twice.clone();
    let extra = DocBuilder::new().page(1, PageBuilder::new().shape(ShapeBuilder::new(99).cell_u("PinX", "1", "IN"))).build();
    Arc::make_mut(after.pages.get_mut(0).unwrap()).shapes.push(Arc::clone(extra.page(1).unwrap().shapes.get(0).unwrap()));
    let both: u64 = twice.pages.get(0).unwrap().shapes.iter().map(|s| Sizer::default().shape(s)).sum();
    // Both of them are the very allocations the next version holds, and an `ID` twice pairs nothing for certain: they are charged all the same.
    assert_eq!(unshared_bytes(&twice, &after), PAGE_AND_CHUNK + both);
}

#[test]
fn two_lists_as_long_with_an_id_twice_are_paired_by_place_and_a_reordered_list_by_id() {
    let twice = DocBuilder::new().page(1, PageBuilder::new().shape(shape(1)).shape(shape(1))).build();
    let after = written(&twice, &[1], "7");
    // By place: the first is the one that was written (charged less the tree its new version holds still), and the second is the same allocation.
    let first = Sizer::default().shape(twice.pages.get(0).unwrap().shapes.get(0).unwrap());
    assert_eq!(unshared_bytes(&twice, &after), PAGE_AND_CHUNK + first - formula_tree());
    // The same two shapes the other way round: paired by `ID`, each is the very shape the next version holds, and only the chunk is the old version's.
    let before = page_of(2);
    let mut reordered = before.clone();
    let page = Arc::make_mut(reordered.pages.get_mut(0).unwrap());
    let (a, b) = (Arc::clone(page.shapes.get(0).unwrap()), Arc::clone(page.shapes.get(1).unwrap()));
    page.shapes = diacraft_doc::ShapeList::from_vec(vec![b, a]);
    assert_eq!(unshared_bytes(&before, &reordered), PAGE_AND_CHUNK);
}

#[test]
fn an_edit_of_one_member_of_a_group_charges_that_member_and_the_group_and_not_the_other_members() {
    let mut group = ShapeBuilder::new(50).group().cell_u("Width", "9", "IN");
    for id in 1..=5 {
        group = group.child(shape(id));
    }
    let before = DocBuilder::new().page(1, PageBuilder::new().shape(group)).build();
    let after = written(&before, &[3], "7");
    // The group's copy and the chunk it is in, the chunk of its members, and the one member that was written (less the tree its new version holds still).
    assert_eq!(unshared_bytes(&before, &after), PAGE_AND_CHUNK + CHUNK_BYTES + own(&before, 50) + own(&before, 3) - formula_tree());
}

/// A page of `n` shapes that hold one `Geometry` section of `rows` rows between them: one allocation, as the copies of a shape hold it (a paste, a file's copies).
pub(super) fn copies_sharing_a_section(n: u32, rows: u32) -> (Document, Arc<Section>) {
    let mut doc = page_of(n);
    let mut section = Section::new("Geometry", Some(0));
    for k in 1..=rows {
        section.rows.push(Arc::new(Row { ix: Some(k), ..Row::default() }));
    }
    let section = Arc::new(section);
    let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
    for at in 0..page.shapes.len() {
        let shape = page.shapes.get_mut(at).map(Arc::make_mut).unwrap();
        Arc::make_mut(&mut shape.sheet).sections.push(Arc::clone(&section));
    }
    (doc, section)
}

/// A cell written leaves a shape's sections shared with its next version, which holds them still: dropping the version it replaced frees none of
/// them, and the step is not charged for them (a move of ten thousand connectors would charge each its route of 4,000 rows). Its cells are charged.
#[test]
fn a_section_the_next_version_of_a_shape_holds_still_is_not_charged_to_the_version_it_replaced() {
    let (before, section) = copies_sharing_a_section(10, 100);
    let after = written(&before, &[4], "7");
    let rows = Sizer::default().section(&section);
    assert_eq!(unshared_bytes(&before, &after), PAGE_AND_CHUNK + own(&before, 4) - formula_tree() - rows, "the shape less its section");
}

/// A section that the versions an edit replaced share between them is one allocation, and is charged once, not once for each version (each copy given
/// a section of its own in place of the shared one, as routing connectors again gives each a route of its own).
#[test]
fn a_section_the_replaced_versions_of_many_shapes_share_is_charged_once() {
    let (before, section) = copies_sharing_a_section(10, 100);
    let mut after = before.clone();
    let page = Arc::make_mut(after.pages.get_mut(0).unwrap());
    for at in 0..page.shapes.len() {
        let shape = page.shapes.get_mut(at).map(Arc::make_mut).unwrap();
        let sheet = Arc::make_mut(&mut shape.sheet);
        let own = Section::clone(sheet.sections.last().unwrap());
        *sheet.sections.last_mut().unwrap() = Arc::new(own);
    }
    let rows = Sizer::default().section(&section);
    let one = own(&before, 1) - formula_tree() - rows;
    io::reset();
    assert_eq!(unshared_bytes(&before, &after), PAGE_AND_CHUNK + 10 * one + rows, "each shape less the section, and the section once");
    // The section priced once, and the ten new ones looked at once each for the formulas they hold.
    assert_eq!(io::rows_looked_at(), 100 + 10 * 100);
}

/// The sections the next versions share are looked at once for the formulas they hold, however many versions hold them.
#[test]
fn the_formulas_of_a_section_many_next_versions_share_are_looked_at_once() {
    let (before, _) = copies_sharing_a_section(10, 100);
    let ids: Vec<u32> = (1..=10).collect();
    let after = written(&before, &ids, "7");
    io::reset();
    unshared_bytes(&before, &after);
    assert_eq!(io::rows_looked_at(), 100, "the shared section, once");
}

pub(super) fn text_of(parts: Vec<TextPart>) -> Text {
    Text { parts, ..Text::default() }
}

#[test]
fn an_edit_of_a_text_of_a_hundred_thousand_parts_charges_the_vector_the_step_keeps() {
    let mut before = page_of(3);
    let page = Arc::make_mut(before.pages.get_mut(0).unwrap());
    let adjacent: Vec<TextPart> = (0..100_000).map(|_| TextPart::Chars(Arc::from("a"))).collect();
    Arc::make_mut(page.shapes.get_mut(1).unwrap()).text = Some(Arc::new(text_of(adjacent)));
    let mut after = before.clone();
    let page = Arc::make_mut(after.pages.get_mut(0).unwrap());
    let shape = Arc::make_mut(page.shapes.get_mut(1).unwrap());
    let mut parts = shape.text.as_ref().unwrap().parts.clone();
    parts[0] = TextPart::Chars(Arc::from("b"));
    shape.text = Some(Arc::new(text_of(parts)));
    let held = unshared_bytes(&before, &after);
    let vector = 100_000 * size_of::<TextPart>() as u64;
    // The chunk and the page, and the old shape with its text: a vector of 100,000 parts and the run behind each (less the formula its new version holds).
    assert_eq!(held, PAGE_AND_CHUNK + own(&before, 2) - formula_tree());
    assert!(held > vector, "{held} bytes charged for a vector of {vector}");
}

/// `n` cells of constants called `User0`, `User1`, ... in a sheet.
fn sheet_of(n: u32) -> Sheet {
    let mut sheet = Sheet::default();
    for k in 0..n {
        sheet.cells.insert(CellName::new(&format!("User{k}")), Cell::constant(Value::from_text("1")));
    }
    sheet
}

/// `sheet` with the cell `User0` written: a copy of the map, as an edit makes it.
fn written_sheet(sheet: &Arc<Sheet>) -> Arc<Sheet> {
    let mut again = Arc::clone(sheet);
    Arc::make_mut(&mut again).cells.insert(CellName::new("User0"), Cell::constant(Value::from_text("2")));
    again
}

#[test]
fn the_sheet_of_a_page_an_edit_replaced_is_charged_and_one_behind_the_same_pointer_is_not() {
    let mut before = page_of(10);
    Arc::make_mut(before.pages.get_mut(0).unwrap()).sheet = Arc::new(sheet_of(4_000));
    // A shape edited: the page is replaced, its sheet is the same allocation, and the sheet costs nothing.
    let shape_edit = written(&before, &[4], "7");
    assert_eq!(unshared_bytes(&before, &shape_edit), PAGE_AND_CHUNK + own(&before, 4) - formula_tree());
    // A page size written: the sheet's map of cells is copied, and the old copy is the step's, a cell of it at a time.
    let mut after = before.clone();
    let page = Arc::make_mut(after.pages.get_mut(0).unwrap());
    page.sheet = written_sheet(&page.sheet);
    let sheet = Sizer::default().sheet(&before.page(1).unwrap().sheet);
    assert_eq!(unshared_bytes(&before, &after), ARC + size_of::<Page>() as u64 + sheet);
    assert!(sheet >= 4_000 * size_of::<Cell>() as u64, "{sheet} bytes for 4,000 cells");
}

#[test]
fn the_sheet_of_the_document_an_edit_replaced_is_charged_and_the_sections_the_new_sheet_shares_are_not() {
    let mut before = page_of(2);
    before.sheet = Arc::new(sheet_of(500));
    let after = Document { sheet: written_sheet(&before.sheet), ..before.clone() };
    assert_eq!(unshared_bytes(&before, &after), Sizer::default().sheet(&before.sheet));
    // A section both sheets hold behind the one pointer is the new sheet's too: the old sheet is charged its cells and its vector of pointers.
    let mut section = Section::new("Scratch", None);
    section.rows.push(Arc::new(Row { ix: Some(0), ..Row::default() }));
    let section = Arc::new(section);
    let mut with = sheet_of(10);
    with.sections.push(Arc::clone(&section));
    before.sheet = Arc::new(with);
    let after = Document { sheet: written_sheet(&before.sheet), ..before.clone() };
    let pointer = size_of::<Arc<Section>>() as u64;
    assert_eq!(unshared_bytes(&before, &after), Sizer::default().sheet(&before.sheet) - Sizer::default().section(&section) + pointer);
    // And one the new sheet does not hold is charged whole, with the pointer to it.
    let mut without = written_sheet(&before.sheet);
    Arc::make_mut(&mut without).sections.clear();
    let after = Document { sheet: without, ..before.clone() };
    assert_eq!(unshared_bytes(&before, &after), Sizer::default().sheet(&before.sheet) + pointer);
}

/// A style with `id` and a sheet of `cells` cells.
fn style_of(id: u32, cells: u32) -> Arc<Style> {
    Arc::new(Style { id, sheet: Arc::new(sheet_of(cells)), ..Style::default() })
}

#[test]
fn a_style_an_edit_replaced_or_took_away_is_charged_with_its_sheet_and_a_list_that_is_the_same_list_costs_nothing() {
    let mut before = page_of(2);
    for id in 1..=3 {
        before.styles.push(style_of(id, 100));
    }
    let own_style = ARC + size_of::<Style>() as u64;
    assert_eq!(unshared_bytes(&before, &before.clone()), 0);
    let mut after = before.clone();
    let at = after.styles.iter().position(|s| s.id == 2).unwrap();
    let style = Arc::make_mut(after.styles.get_mut(at).unwrap());
    style.sheet = written_sheet(&style.sheet);
    let old = Sizer::default().sheet(&before.styles.get(at).unwrap().sheet);
    assert_eq!(
        unshared_bytes(&before, &after),
        CHUNK_BYTES + own_style + old,
        "the chunk, the style and the old copy of its sheet; the other styles are shared"
    );
    // Taken away: the whole of it.
    let mut gone = before.clone();
    gone.styles.remove(at).unwrap();
    assert_eq!(unshared_bytes(&before, &gone), CHUNK_BYTES + own_style + old);
    // The same sheet in a style that was only renamed: the sheet is shared and costs nothing.
    let mut renamed = before.clone();
    Arc::make_mut(renamed.styles.get_mut(at).unwrap()).name = Some(Arc::from("Other"));
    assert_eq!(unshared_bytes(&before, &renamed), CHUNK_BYTES + own_style);
}

#[test]
fn a_master_and_a_theme_an_edit_replaced_are_charged_and_the_bytes_of_a_theme_the_new_one_shares_are_not() {
    let mut before = page_of(2);
    before.masters.push(Arc::new(Master { id: 7, sheet: Arc::new(sheet_of(50)), ..Master::default() }));
    let mut after = before.clone();
    let master = Arc::make_mut(after.masters.get_mut(0).unwrap());
    master.sheet = written_sheet(&master.sheet);
    let sheet = Sizer::default().sheet(&before.masters.get(0).unwrap().sheet);
    assert_eq!(unshared_bytes(&before, &after), CHUNK_BYTES + ARC + size_of::<Master>() as u64 + sheet);
    // The connects of a master: not charged when the new one shares the list, charged when it holds another, and when the master is gone.
    let mut before = page_of(2);
    before.masters.push(Arc::new(Master { id: 8, connects: diacraft_doc::Connects::from_vec(vec![Connect::default(); 5]), ..Master::default() }));
    let own = CHUNK_BYTES + ARC + size_of::<Master>() as u64;
    let mut renamed = before.clone();
    Arc::make_mut(renamed.masters.get_mut(0).unwrap()).name = Some(Arc::from("Other"));
    assert_eq!(unshared_bytes(&before, &renamed), own, "the same list of connects: not charged");
    let mut other = before.clone();
    Arc::make_mut(other.masters.get_mut(0).unwrap()).connects = diacraft_doc::Connects::from_vec(vec![Connect::default(); 5]);
    let rows = 5 * (size_of::<Connect>() as u64 + NODE_BYTES);
    assert_eq!(unshared_bytes(&before, &other), own + rows, "another list: a row each");
    let mut gone = before.clone();
    gone.masters.remove(0).unwrap();
    assert_eq!(
        unshared_bytes(&before, &gone),
        own + Sizer::default().sheet(&before.masters.get(0).unwrap().sheet) + rows,
        "a master taken away: all of it"
    );
    let mut before = page_of(2);
    let bytes: Arc<[u8]> = Arc::from(vec![0_u8; 10_000]);
    before.themes.push(Arc::new(Theme { part: Arc::from("theme1.xml"), bytes: Arc::clone(&bytes), ..Theme::default() }));
    let own = ARC + size_of::<Theme>() as u64 + "theme1.xml".len() as u64;
    // The part replaced with the same bytes: the struct only. With other bytes: the old ones too.
    let mut same = before.clone();
    Arc::make_mut(same.themes.get_mut(0).unwrap()).major_font = None;
    assert_eq!(unshared_bytes(&before, &same), CHUNK_BYTES + own);
    let mut other = before.clone();
    Arc::make_mut(other.themes.get_mut(0).unwrap()).bytes = Arc::from(vec![1_u8; 10_000]);
    assert_eq!(unshared_bytes(&before, &other), CHUNK_BYTES + own + ARC + 10_000);
}

#[test]
fn the_tables_the_title_and_the_properties_are_charged_when_replaced() {
    let mut before = page_of(2);
    before.colors = Arc::new((0..10).map(|ix| diacraft_doc::ColorEntry { ix, rgb: Arc::from("#000000") }).collect());
    before.title = Arc::from("a title");
    let mut after = before.clone();
    after.colors = Arc::new(Vec::new());
    assert_eq!(unshared_bytes(&before, &after), ARC + 10 * (size_of::<diacraft_doc::ColorEntry>() as u64 + 7));
    let face = |name: &str| diacraft_doc::FaceName { name_u: Arc::from(name), raw: diacraft_doc::RawAttrs::new(), ext: Default::default() };
    before.fonts = Arc::new(vec![face("Arial"), face("Calibri")]);
    let mut after = before.clone();
    after.fonts = Arc::new(Vec::new());
    assert_eq!(unshared_bytes(&before, &after), ARC + 2 * size_of::<diacraft_doc::FaceName>() as u64 + (5 + 7) + 2 * NODE_BYTES);
    let mut after = before.clone();
    after.title = Arc::from("another");
    assert_eq!(unshared_bytes(&before, &after), ARC + "a title".len() as u64);
    let mut after = before.clone();
    after.props = Arc::new(diacraft_doc::DocProps { subject: Some(Arc::from("s")), ..diacraft_doc::DocProps::default() });
    assert_eq!(unshared_bytes(&before, &after), ARC + size_of::<diacraft_doc::DocProps>() as u64);
}

#[test]
fn a_page_the_next_version_lacks_is_charged_whole() {
    let before = page_of(5);
    let after = DocBuilder::new().page(2, PageBuilder::new()).build();
    let shapes: u64 = before.pages.get(0).unwrap().shapes.iter().map(|s| Sizer::default().shape(s)).sum();
    let after = with_the_parts_of(&before, after);
    assert_eq!(unshared_bytes(&before, &after), ARC + size_of::<Page>() as u64 + CHUNK_BYTES + shapes);
}

#[test]
fn a_picture_the_next_version_lacks_is_charged_with_its_bytes() {
    const BYTES: usize = 3_000_000;
    let media = Media { part: Arc::from("/pictures/image1.png"), content_type: Arc::from("image/png"), bytes: Arc::from(vec![7_u8; BYTES]) };
    let picture = shape(1).foreign(ForeignData { picture: Some(Arc::new(media)), ..ForeignData::default() });
    let before = DocBuilder::new().page(1, PageBuilder::new().shape(picture)).build();
    let after = with_the_parts_of(&before, page_of(1));
    let charged = unshared_bytes(&before, &after);
    assert!(charged >= BYTES as u64, "{charged} bytes for a picture of {BYTES}");
}

#[test]
fn one_picture_shown_by_two_shapes_of_a_step_is_charged_once() {
    const BYTES: usize = 3_000_000;
    let media =
        Arc::new(Media { part: Arc::from("/pictures/image1.png"), content_type: Arc::from("image/png"), bytes: Arc::from(vec![7_u8; BYTES]) });
    let one = shape(1).foreign(ForeignData { picture: Some(Arc::clone(&media)), ..ForeignData::default() });
    let two = shape(2).foreign(ForeignData { picture: Some(Arc::clone(&media)), ..ForeignData::default() });
    let before = DocBuilder::new().page(1, PageBuilder::new().shape(one).shape(two)).build();
    let after = with_the_parts_of(&before, DocBuilder::new().page(1, PageBuilder::new()).build());
    let charged = unshared_bytes(&before, &after);
    assert!(charged >= BYTES as u64, "{charged} bytes for a picture of {BYTES}");
    assert!(charged < (BYTES as u64) * 3 / 2, "{charged} bytes for one picture shown twice");
}

#[test]
fn a_picture_in_a_part_the_next_version_takes_away_is_charged_with_its_bytes_once() {
    const BYTES: usize = 3_000_000;
    let data: Arc<[u8]> = Arc::from(vec![7_u8; BYTES]);
    let part = Arc::new(Part {
        format: Format::Vsdx,
        name: Arc::from("/pictures/image1.png"),
        media_type: Arc::from("image/png"),
        role: PartRole::Other,
        manifest: RawAttrs::default(),
        rels: Arc::new(Vec::new()),
        bytes: Arc::clone(&data),
    });
    let media = Media { part: Arc::from("/pictures/image1.png"), content_type: Arc::from("image/png"), bytes: Arc::clone(&data) };
    let picture = shape(1).foreign(ForeignData { picture: Some(Arc::new(media)), ..ForeignData::default() });
    let mut before = DocBuilder::new().page(1, PageBuilder::new().shape(picture)).build();
    before.parts.push(part);
    let mut after = with_the_parts_of(&before, page_of(1));
    after.parts = SharedVec::new();
    let charged = unshared_bytes(&before, &after);
    assert!(charged >= BYTES as u64, "{charged} bytes for a picture of {BYTES} in a part");
    assert!(charged < (BYTES as u64) * 3 / 2, "{charged} bytes for one picture shown by a shape and held in a part");
}

#[test]
fn a_picture_in_a_part_the_next_version_holds_is_not_charged() {
    const BYTES: usize = 3_000_000;
    let data: Arc<[u8]> = Arc::from(vec![7_u8; BYTES]);
    let part = Arc::new(Part {
        format: Format::Vsdx,
        name: Arc::from("/pictures/image1.png"),
        media_type: Arc::from("image/png"),
        role: PartRole::Other,
        manifest: RawAttrs::default(),
        rels: Arc::new(Vec::new()),
        bytes: Arc::clone(&data),
    });
    let mut before = DocBuilder::new().page(1, PageBuilder::new().shape(shape(1))).build();
    before.parts.push(part);
    let after = written(&before, &[1], "7");
    let charged = unshared_bytes(&before, &after);
    assert!(charged < BYTES as u64, "{charged} bytes for a part of {BYTES} the next version keeps");
}

#[test]
fn a_picture_the_next_version_still_holds_is_not_charged() {
    const BYTES: usize = 3_000_000;
    let media = Media { part: Arc::from("/pictures/image1.png"), content_type: Arc::from("image/png"), bytes: Arc::from(vec![7_u8; BYTES]) };
    let picture = shape(1).foreign(ForeignData { picture: Some(Arc::new(media)), ..ForeignData::default() });
    let before = DocBuilder::new().page(1, PageBuilder::new().shape(picture)).build();
    let bare = DocBuilder::new().page(1, PageBuilder::new().shape(shape(1))).build();
    let picture_price = own(&before, 1) - own(&bare, 1);
    let after = written(&before, &[1], "7");
    let charged = unshared_bytes(&before, &after);
    assert_eq!(charged, PAGE_AND_CHUNK + own(&before, 1) - formula_tree() - picture_price);
}

/// A drawing of two pages showing one picture of 3,000,000 bytes: shape 1 on page 1, and shape 1 on page 2 (a member of a group when `grouped`), each through a
/// `ForeignData` of its own. The next version has page 1 without its shape, or without the whole page when `whole_page`, and page 2 behind the same pointer.
fn charge_when_page_two_keeps_the_picture(grouped: bool, whole_page: bool) -> u64 {
    const BYTES: usize = 3_000_000;
    let media =
        Arc::new(Media { part: Arc::from("/pictures/image1.png"), content_type: Arc::from("image/png"), bytes: Arc::from(vec![7_u8; BYTES]) });
    let copy = || shape(1).foreign(ForeignData { picture: Some(Arc::clone(&media)), ..ForeignData::default() });
    let second = if grouped { PageBuilder::new().shape(ShapeBuilder::new(50).group().child(copy())) } else { PageBuilder::new().shape(copy()) };
    let before = DocBuilder::new().page(1, PageBuilder::new().shape(copy())).page(2, second).build();
    let kept = Arc::clone(before.pages.get(1).unwrap());
    let mut after = with_the_parts_of(&before, DocBuilder::new().page(1, PageBuilder::new()).build());
    let blank = Arc::clone(after.pages.get(0).unwrap());
    after.pages = SharedVec::from_vec(if whole_page { vec![kept] } else { vec![blank, kept] });
    unshared_bytes(&before, &after)
}

#[test]
fn a_picture_another_shape_of_the_next_version_shows_is_not_charged() {
    const BYTES: usize = 3_000_000;
    let charged = charge_when_page_two_keeps_the_picture(false, false);
    assert!(charged < BYTES as u64, "{charged} bytes for a picture of {BYTES} that shape 1 of page 2 still shows");
}

#[test]
fn a_picture_a_group_of_the_next_version_shows_is_not_charged() {
    const BYTES: usize = 3_000_000;
    let charged = charge_when_page_two_keeps_the_picture(true, false);
    assert!(charged < BYTES as u64, "{charged} bytes for a picture of {BYTES} that a group on page 2 still shows");
}

#[test]
fn a_picture_another_page_of_the_next_version_shows_is_not_charged() {
    const BYTES: usize = 3_000_000;
    let charged = charge_when_page_two_keeps_the_picture(false, true);
    assert!(charged < BYTES as u64, "{charged} bytes for a picture of {BYTES} on a page the next version lacks while page 2 still shows it");
}
