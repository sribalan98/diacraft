use std::collections::HashSet;

use diacraft_doc::{Cell, CellAddr, CellName, Document, Owner, Value};

use super::super::tests::decision;
use super::Units;
use crate::stencil::{self, MasterSpec, ensure_master_in, find_master};

#[test]
fn the_two_sizes_are_the_two_the_samples_show_and_neither_is_the_other_rounded() {
    let m = decision();
    assert_eq!(m.size_in(Units::Us), (1.0, 0.75));
    assert_eq!((m.width, m.height), (1.0, 0.75), "the listed size is the US one");
    let (w, h) = m.size_in(Units::Metric);
    assert_eq!((w * 25.4, h * 25.4), (25.0, 15.0), "to the last digit");
}

#[test]
fn each_size_has_its_own_identity_and_a_master_of_one_size_has_one() {
    let m = decision();
    let (us, metric) = (m.guid_for(Units::Us), m.guid_for(Units::Metric));
    assert_eq!(us, "{D1AC0002-0001-4000-8000-000000000002}");
    assert_eq!(metric, "{D1AC0002-0002-4000-8000-000000000002}");
    assert_eq!(m.identities(), [us, metric.clone()]);
    let others: HashSet<String> = stencil::all_masters().flat_map(MasterSpec::identities).collect();
    let all: usize = stencil::all_masters().map(|m| m.identities().len()).sum();
    assert_eq!(others.len(), all, "no identity is two masters'");
    let data = find_master("data").unwrap();
    assert_eq!(data.guid_for(Units::Metric), data.guid(), "a master with one size has one identity");
    assert_eq!(data.identities(), [data.guid()]);
    assert_eq!(stencil::stencil_of_guid(&metric), Some(stencil::FLOWCHART_ID));
}

fn page_unit(unit: Option<&str>, paper: Option<&str>) -> Document {
    let mut doc = Document::new_blank();
    let page = std::sync::Arc::make_mut(doc.pages.get_mut(0).unwrap());
    let sheet = std::sync::Arc::make_mut(&mut page.sheet);
    for (name, unit) in [("DrawingScale", unit), ("PageScale", paper)] {
        sheet.cells.remove(&CellName::new(name));
        if let Some(unit) = unit {
            sheet.cells.insert(CellName::new(name), Cell::constant(Value::from_text("1")).with_unit(unit));
        }
    }
    doc
}

#[test]
fn a_page_is_metric_when_its_drawing_scale_shows_a_metric_length() {
    for unit in ["MM", "mm", "CM", "M", "KM"] {
        assert_eq!(Units::of_page(&page_unit(Some(unit), Some("IN")), 1), Units::Metric, "{unit}");
    }
    for unit in ["IN", "IN_F", "FT", "YD", "MI", "PT", "NM", "DL", "garbage", "", "DEG"] {
        assert_eq!(Units::of_page(&page_unit(Some(unit), None), 1), Units::Us, "{unit}");
    }
    // The page scale's unit speaks where the drawing scale says nothing, and nothing at all is US.
    assert_eq!(Units::of_page(&page_unit(None, Some("MM")), 1), Units::Metric);
    assert_eq!(Units::of_page(&page_unit(None, None), 1), Units::Us);
    assert_eq!(Units::of_page(&page_unit(Some("DL"), Some("CM")), 1), Units::Metric, "a drawing scale of no stated length is passed over");
    assert_eq!(Units::of_page(&Document::new_blank(), 99), Units::Us);
    assert_eq!(Units::of_drawing(None), Units::Us);
    assert_eq!(Units::of_drawing(Some(&page_unit(Some("MM"), None))), Units::Metric);
}

#[test]
fn the_drawings_units_are_those_of_its_first_page_that_is_no_background() {
    let mut doc = page_unit(Some("MM"), None);
    doc.add_page(None).unwrap();
    std::sync::Arc::make_mut(doc.pages.get_mut(0).unwrap()).background = true;
    assert_eq!(Units::of_drawing(Some(&doc)), Units::Us);
}

#[test]
fn a_master_of_each_size_holds_its_units_its_exact_size_its_rows_and_its_menu() {
    for (units, unit, size) in [(Units::Us, "IN", (1.0, 0.75)), (Units::Metric, "MM", (25.0 / 25.4, 15.0 / 25.4))] {
        let mut doc = Document::new_blank();
        let id = ensure_master_in(&mut doc, decision(), units).unwrap();
        assert_eq!(ensure_master_in(&mut doc, decision(), units).unwrap(), id, "copied once");
        let master = doc.master(id).unwrap();
        assert_eq!(master.raw.get("Prompt"), None, "no prompt is known, so none is written");
        // The `UniqueID` is a GUID of its own, and the identity of the size is the `BaseID`'s.
        assert_ne!(master.unique_id.as_deref(), Some(decision().guid_for(units).as_str()));
        assert_eq!(master.raw.get("BaseID"), Some(decision().guid_for(units).as_str()));
        for name in ["PageWidth", "PageHeight"] {
            assert_eq!(master.sheet.cell(name).unwrap().unit.as_deref(), Some(unit), "{units:?} {name}");
        }
        let shape = master.shapes.get(0).unwrap();
        for (name, want) in [("Width", size.0), ("Height", size.1)] {
            let cell = shape.sheet.cell(name).unwrap();
            assert_eq!(cell.unit.as_deref(), Some(unit), "{units:?} {name}");
            assert_eq!(cell.value.as_ref().and_then(Value::number), Some(want), "{units:?} {name}: every digit");
        }
        let property = shape.sheet.sections.iter().find(|s| s.name.as_str() == "Property").unwrap();
        assert_eq!(property.rows.len(), 7);
        let actions = shape.sheet.sections.iter().find(|s| s.name.as_str() == "Actions").unwrap();
        assert_eq!(actions.rows.len(), 3);
        // Every cached value agrees with the size to the last digits, the metric ones too.
        for (name, of) in [("PinX", size.0 / 2.0), ("LocPinX", size.0 / 2.0), ("PinY", size.1 / 2.0), ("LocPinY", size.1 / 2.0)] {
            let got = shape.sheet.cell(name).and_then(|c| c.value.as_ref()).and_then(Value::number).unwrap();
            assert!((got - of).abs() < 1e-14, "{units:?} {name}: {got} for {of}");
        }
        let on_master = |row: &str, cell: &str| {
            let address = CellAddr::in_row("Actions", None, diacraft_doc::RowKey::name(row), cell);
            let at = diacraft_doc::ShapeRef::top(Owner::Master(id), 0);
            diacraft_doc::Resolver::new(&doc).resolve(&diacraft_doc::SheetRef::Shape(at), &address).and_then(|r| r.value.cell.cloned())
        };
        assert_eq!(on_master("Row_1", "Menu").unwrap().value.unwrap().text(), "%Properties");
        assert!(on_master("SetDefaultSize", "Action").is_none(), "no formula: the restore is a command of ours");
        // Both resize rows are hidden on a fresh drop, and neither is disabled.
        for row in ["SetDefaultSize", "ResizeWithText"] {
            assert_eq!(on_master(row, "Invisible").unwrap().value.unwrap().text(), "1", "{row}");
            assert!(on_master(row, "Disabled").is_none(), "{row}");
        }
        doc.validate().unwrap();
    }
}
