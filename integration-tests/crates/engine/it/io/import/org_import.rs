use crate::support::native_common::Dir;
use diacraft_engine::Session;
use serde_json::{Value, json};

const EMPLOYEES: &str =
    "Identifier,Reports To,Name,Title,Team\nA,,Mina,Director,Design\nB,A,Jae,Manager,Print\nC,B,Lou,Analyst,Print\nD,A,Ren,Editor,Design\n";

fn input(path: &str) -> Value {
    json!({"path":path,"mapping":{"identifier":0,"reports_to":1,"name":2,"title":3,"properties":[0,2,3,4]}})
}

#[test]
fn org_import_file_new_completes_the_four_employee_graph() {
    let dir = Dir::new();
    let path = dir.write("people.csv", EMPLOYEES.as_bytes());
    let mut s = Session::isolated();
    s.execute("file.new", &json!({"template":"organization_chart_wizard","units":"metric","wizard":{"input":input(&path)}})).unwrap();
    let info = s.execute("orgchart.info", &json!({})).unwrap();
    assert_eq!((info["positions"].as_u64(), info["links"].as_u64()), (Some(4), Some(3)));
    assert_eq!(s.document().unwrap().page(1).unwrap().connects.len(), 6);
}

/// The words a position shows, the name then the title: its `name` member's fields where it has one (found by `org_group::parts` at any depth it reads), then the group's
/// own.
fn words(doc: &diacraft_doc::Document, page: u32, id: u32) -> Vec<String> {
    let at = doc.find_shape(diacraft_doc::Owner::Page(page), id).unwrap();
    let shown = |id: u32| {
        diacraft_engine::draw::text_view(doc, page, id).map(|v| v.fields.into_iter().map(|f| f.text).collect::<Vec<_>>()).unwrap_or_default()
    };
    let mut out = diacraft_engine::draw::relayout::org_group::parts(doc, &at).name().map(|m| shown(m.id)).unwrap_or_default();
    out.extend(shown(id));
    out
}

#[test]
fn org_import_display_columns_remain_the_same_editable_shape_data_fields() {
    let dir = Dir::new();
    let path = dir.write("columns.csv", b"Key,Lead,Employee,Job\nA,,Mina,Director");
    for same in [false, true] {
        let mut s = Session::isolated();
        s.execute("file.new", &json!({"template":"organization_chart_wizard"})).unwrap();
        let params = json!({"path":path,"mapping":{"identifier":0,"reports_to":1,"name":2,"title":if same {2} else {3},"properties":[0,2,3]}});
        s.execute("orgchart.import", &params).unwrap();
        let data = s.execute("shapedata.list", &json!({"id":1})).unwrap();
        let fields = data["fields"].as_array().unwrap();
        let employee = fields.iter().find(|f| f["label"] == "Employee").unwrap();
        assert_eq!(employee["row"], "Name");
        s.execute("shapedata.set", &json!({"id":1,"row":employee["row"],"value":"Revised"})).unwrap();
        assert_eq!(words(s.document().unwrap(), 1, 1), ["Revised", if same { "Revised" } else { "Director" }]);
    }
}

#[test]
fn org_import_txt_comma_and_semicolon_crlf_cases() {
    let dir = Dir::new();
    let records = "Position,Reports To,Name\r\nQ17,,Mira Vale\r\nQ42,Q17,Len Reed\r\n";
    let path = dir.write("people.txt", records.as_bytes());
    let params = json!({"path":path,"mapping":{"identifier":0,"reports_to":1,"name":2,"properties":[0,2]}});
    let mut s = Session::isolated();
    s.execute("file.new", &json!({"template":"organization_chart_wizard","wizard":{"input":params}})).unwrap();
    // Each position is a group of four IDs, the group, the band, the name member the band holds and the frame: the second record's position is 5.
    let report: u32 = 5;
    let info = s.execute("orgchart.info", &json!({"ids":[1,report]})).unwrap();
    assert_eq!((&info["selected"][1]["manager"], &info["selected"][1]["position_id"]), (&json!(1), &json!(report)), "{info}");
    assert_eq!(s.document().unwrap().page(1).unwrap().connects.len(), 2);
    for (id, name) in [(1, "Mira Vale"), (report, "Len Reed")] {
        assert_eq!(words(s.document().unwrap(), 1, id)[0], name);
    }
    let original = s.document().unwrap().clone();
    std::fs::write(&path, records.replace(',', ";")).unwrap();
    let err = s.execute("orgchart.import", &params).unwrap_err().to_string();
    assert!(err.contains("two columns"), "{err}");
    assert_eq!(s.document(), Some(&original));
}

#[test]
fn org_import_headerless_out_of_order_employees_keep_source_row_identity() {
    let dir = Dir::new();
    let path = dir.write("late-manager.tsv", b"002\t01\tChild\n01\t\tParent");
    let mut s = Session::isolated();
    s.execute("file.new", &json!({"template":"organization_chart_wizard"})).unwrap();
    let mapping = json!({"identifier":0,"reports_to":1,"name":2,"properties":[0]});
    let mut params = json!({"path":path,"headers":false,"mapping":mapping});
    let made = s.execute("orgchart.import", &params).unwrap();
    let rows = made["rows"].as_array().unwrap();
    let shape = |row: u32| rows.iter().find(|v| v["row"] == row).unwrap()["id"].as_u64().unwrap();
    let info = s.execute("orgchart.info", &json!({"ids":[shape(0)]})).unwrap();
    assert_eq!(info["selected"][0]["manager"], shape(1));
    let fields = s.execute("shapedata.list", &json!({"id":shape(0)})).unwrap();
    assert!(fields["fields"].as_array().unwrap().iter().any(|f| f["label"] == "Column 1" && f["value"] == "002"));
    let before = s.document().unwrap().clone();
    for invalid in [
        json!({"identifier":0,"reports_to":0,"name":2}),
        json!({"identifier":0,"reports_to":1,"name":3}),
        json!({"identifier":0,"reports_to":1,"name":2,"properties":[2,2]}),
    ] {
        params["mapping"] = invalid;
        assert!(s.execute("orgchart.import", &params).is_err());
        assert_eq!(s.document(), Some(&before));
    }
}

fn verify_people(s: &mut Session) {
    let page = s.document().unwrap().first_foreground_page().unwrap();
    let ids: Vec<_> = page.shapes.iter().map(|p| p.id).collect();
    assert_eq!(page.shapes.len(), 7);
    assert_eq!(page.connects.len(), 6);
    let page = page.id;
    let info = s.execute("orgchart.info", &json!({"ids":ids,"page":page})).unwrap();
    let mut positions = std::collections::BTreeMap::new();
    for sel in info["selected"].as_array().unwrap().iter().filter(|v| v["position"] == true) {
        let id = u32::try_from(sel["id"].as_u64().unwrap()).unwrap();
        let data = s.execute("shapedata.list", &json!({"page":page,"id":id})).unwrap();
        let fields = data["fields"].as_array().unwrap();
        let get = |label: &str| fields.iter().find(|f| f["label"] == label).unwrap()["value"].as_str().unwrap().to_owned();
        assert_eq!(words(s.document().unwrap(), page, id), [get("Name"), get("Title")]);
        positions.insert(get("Identifier"), (id, sel.clone(), get("Name"), get("Title"), get("Team")));
    }
    for (key, role, parent, name, title, team) in [
        ("A", "Executive", None, "Mina", "Director", "Design"),
        ("B", "Manager", Some("A"), "Jae", "Manager", "Print"),
        ("C", "Position", Some("B"), "Lou", "Analyst", "Print"),
        ("D", "Position", Some("A"), "Ren", "Editor", "Design"),
    ] {
        let (_, s, n, t, g) = &positions[key];
        assert_eq!(s["kind"], role);
        assert_eq!(s["manager"], json!(parent.map(|key| positions[key].0)));
        assert_eq!((n.as_str(), t.as_str(), g.as_str()), (name, title, team));
    }
    let center = |key: &str| {
        let corners = diacraft_engine::draw::shape_corners(s.document().unwrap(), page, positions[key].0).unwrap();
        (corners.iter().map(|p| p.0).sum::<f64>() / 4., corners.iter().map(|p| p.1).sum::<f64>() / 4.)
    };
    assert!(center("A").1 > center("B").1 && center("B").1 > center("C").1);
    assert!((center("B").0 - center("D").0).abs() > 1.);
}

#[test]
fn org_import_reopens_the_completed_graph_in_all_three_formats() {
    let dir = Dir::new();
    let path = dir.write("people.tsv", EMPLOYEES.replace(',', "\t").as_bytes());
    for ext in ["diacraft", "vsdx", "odg"] {
        let mut s = Session::isolated();
        s.execute("file.new", &json!({"template":"organization_chart_wizard","units":"us"})).unwrap();
        s.execute("orgchart.import", &input(&path)).unwrap();
        verify_people(&mut s);
        assert_eq!(s.stencils().open_builtins(), ["orgchart"]);
        assert_eq!(s.history().unwrap().undo_len(), 1);
        let file = dir.path(&format!("graph.{ext}"));
        s.execute("file.save_as", &json!({"path":file})).unwrap();
        let mut back = Session::isolated();
        back.execute("file.open", &json!({"path":file})).unwrap();
        verify_people(&mut back);
        let page = back.document().unwrap().first_foreground_page().unwrap().id;
        let first = back.execute("orgchart.info", &json!({"page":page})).unwrap()["roots"][0].as_u64().unwrap();
        back.execute("shapedata.set", &json!({"id":first,"page":page,"row":"Name","value":"Edited"})).unwrap();
        assert_eq!(
            words(back.document().unwrap(), page, u32::try_from(first).unwrap())[0],
            "Edited",
            "the name the person gave shows on the name's home"
        );
    }
}

#[test]
fn org_import_handles_missing_and_cyclic_supervisors_and_refuses_duplicate_keys_atomically() {
    let dir = Dir::new();
    for (records, action, pages, positions) in [
        ("A,,Alpha,T,Z\nB,X,Beta,T,Z", "yes", 2, 2),
        ("A,,Alpha,T,Z\nB,X,Beta,T,Z", "no", 1, 0),
        ("A,,Alpha,T,Z\nB,X,Beta,T,Z", "cancel", 1, 0),
        ("A,,Alpha,T,Z\nB,C,Beta,T,Z\nC,B,Gamma,T,Z", "yes", 1, 1),
        ("A,,Alpha,T,Z\nB,C,Beta,T,Z\nC,B,Gamma,T,Z", "cancel", 1, 0),
    ] {
        let path = dir.write("disconnected.csv", format!("Identifier,Reports To,Name,Title,Team\n{records}").as_bytes());
        let mut p = input(&path);
        p["disconnected"] = json!(action);
        let mut s = Session::isolated();
        s.execute("file.new", &json!({"template":"organization_chart_wizard","wizard":{"input":p}})).unwrap();
        assert_eq!(s.document().unwrap().pages.len(), pages);
        let info = s.execute("orgchart.info", &json!({})).unwrap();
        assert_eq!(info["document_positions"], positions);
        for p in s.document().unwrap().pages.iter() {
            assert!(p.connects.is_empty());
            assert_eq!(p.shapes.len(), usize::from(positions > 0));
        }
    }
    let mut s = Session::isolated();
    s.execute("file.new", &json!({})).unwrap();
    s.execute("page.rename", &json!({"id":1,"name":"Keep"})).unwrap();
    let before = s.document().unwrap().clone();
    let path = dir.write("duplicate.csv", EMPLOYEES.replace("D,A,Ren", "B,A,Ren").as_bytes());
    for (command, params) in
        [("orgchart.import", input(&path)), ("file.new", json!({"template":"organization_chart_wizard","wizard":{"input":input(&path)}}))]
    {
        let error = s.execute(command, &params).unwrap_err().to_string();
        assert!(error.contains("duplicate") && error.contains('B'), "{error}");
        assert_eq!(s.document(), Some(&before));
        assert_eq!(s.history().unwrap().undo_len(), 1);
    }
}

#[test]
fn org_import_worksheet_and_named_range_keep_typed_lookalike_keys_and_repeated_headings() {
    use diacraft_opc::PackageWriter;
    let mut zip=PackageWriter::new(br#"<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/></Types>"#).unwrap();
    let rel = "http://schemas.openxmlformats.org/package/2006/relationships";
    let doc = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
    let sheet = "http://schemas.openxmlformats.org/spreadsheetml/2006/main";
    for (path, xml) in [
        (
            "/_rels/.rels",
            format!(r#"<Relationships xmlns="{rel}"><Relationship Id="b" Type="{doc}/officeDocument" Target="book.xml"/></Relationships>"#),
        ),
        (
            "/book.xml",
            format!(
                r#"<workbook xmlns="{sheet}" xmlns:r="{doc}"><sheets><sheet name="Staff" sheetId="1" r:id="s"/></sheets><definedNames><definedName name="People">Staff!$A$2:$D$4</definedName></definedNames></workbook>"#
            ),
        ),
        (
            "/_rels/book.xml.rels",
            format!(r#"<Relationships xmlns="{rel}"><Relationship Id="s" Type="{doc}/worksheet" Target="people.xml"/></Relationships>"#),
        ),
        (
            "/people.xml",
            format!(
                r#"<worksheet xmlns="{sheet}"><sheetData>
<row r="2"><c r="A2" t="str"><v>Field</v></c><c r="B2" t="str"><v>Field</v></c><c r="C2" t="str"><v>Name</v></c><c r="D2" t="str"><v>FTE</v></c></row>
<row r="3"><c r="A3"><v>1</v></c><c r="C3" t="str"><v>Chief</v></c><c r="D3"><v>1</v></c></row>
<row r="4"><c r="A4" t="str"><v>1</v></c><c r="B4"><v>1</v></c><c r="C4" t="str"><v>Deputy</v></c><c r="D4"><v>0.75</v></c></row>
</sheetData></worksheet>"#
            ),
        ),
    ] {
        zip.add_with(path, xml.as_bytes(), Some(false)).unwrap();
    }
    let dir = Dir::new();
    let path = dir.write("people.xlsx", &zip.finish().unwrap());
    for choice in [0, 1] {
        let mut s = Session::isolated();
        s.execute("file.new", &json!({"template":"organization_chart_wizard"})).unwrap();
        let made = s
            .execute("orgchart.import", &json!({"path":path,"choice":choice,"mapping":{"identifier":0,"reports_to":1,"name":2,"properties":[0,2,3]}}))
            .unwrap();
        assert_eq!((made["positions"].as_u64(), made["links"].as_u64()), (Some(2), Some(1)));
        for (i, kind) in ["number", "string"].into_iter().enumerate() {
            let data = s.execute("shapedata.list", &json!({"id":made["rows"][i]["id"]})).unwrap();
            let fields = data["fields"].as_array().unwrap();
            assert_eq!(fields.iter().find(|f| f["label"] == "Field").unwrap()["type"], kind);
            assert_eq!(fields.iter().find(|f| f["label"] == "FTE").unwrap()["type"], "number");
        }
    }
}

#[test]
fn org_import_refuses_files_outside_the_read_root_and_rolls_back_a_late_invalid_field() {
    use diacraft_engine::file_access::{AutomationRoots, confine_automation};
    let dir = Dir::new();
    let other = Dir::new();
    let path = dir.write("employees.csv", EMPLOYEES.as_bytes());
    let roots = AutomationRoots::new(&[std::path::Path::new(&other.path(""))], &[]).unwrap().unwrap();
    let mut s = Session::isolated();
    s.execute("file.new", &json!({"template":"organization_chart_wizard"})).unwrap();
    let before = s.document().unwrap().clone();
    assert!(confine_automation(Some(&roots), || s.execute("orgchart.import", &input(&path))).is_err());
    assert!(
        confine_automation(Some(&roots), || s.execute(
            "file.new",
            &json!({
                "template":"organization_chart_wizard","wizard":{"input":input(&path)}
            })
        ))
        .is_err()
    );
    let invalid = dir.write("bad.csv", EMPLOYEES.replace("Editor", "a".repeat(33000).as_str()).as_bytes());
    assert!(s.execute("orgchart.import", &input(&invalid)).is_err());
    assert_eq!(s.document(), Some(&before));
    assert_eq!(s.history().unwrap().undo_len(), 0);
}

#[test]
fn org_import_refuses_employee_and_page_limits_before_creating_the_first_position() {
    let dir = Dir::new();
    let mut s = Session::isolated();
    s.execute("file.new", &json!({"template":"organization_chart_wizard"})).unwrap();
    let original = s.document().unwrap().clone();
    for (count, message) in [(513, "512"), (65, "64")] {
        let mut data = "Identifier,Reports To,Name,Title,Team\n".to_owned();
        for i in 0..count {
            data.push_str(&format!("{i},,Employee,Title,Team\n"));
        }
        let path = dir.write("too-many.csv", data.as_bytes());
        let err = s.execute("orgchart.import", &input(&path)).unwrap_err().to_string();
        assert!(err.contains(message), "{err}");
        assert_eq!(s.document(), Some(&original));
        assert_eq!(s.history().unwrap().undo_len(), 0);
    }
}

#[test]
fn org_import_appends_to_occupied_drawings_and_refuses_stale_preview_indices() {
    let dir = Dir::new();
    let path = dir.write("staff.csv", EMPLOYEES.as_bytes());
    let mut s = Session::isolated();
    s.execute("file.new", &json!({"template":"organization_chart","units":"metric"})).unwrap();
    let original = s.document().unwrap().clone();
    let fingerprint = diacraft_engine::org_import::open_source(&path, None).unwrap().fingerprint;
    let mut p = input(&path);
    p["fingerprint"] = json!(fingerprint);
    std::fs::write(&path, EMPLOYEES.replace("Analyst", "Designer")).unwrap();
    assert!(s.execute("orgchart.import", &p).unwrap_err().to_string().contains("changed"));
    assert_eq!(s.document(), Some(&original));
    let made = s.execute("orgchart.import", &input(&path)).unwrap();
    assert_eq!(made["pages"], json!([2]));
    assert_eq!(s.document().unwrap().page(1), original.page(1));
    assert_eq!(s.document().unwrap().page(2).unwrap().connects.len(), 6);
    s.execute("edit.undo", &json!({})).unwrap();
    assert_eq!(s.document(), Some(&original));
    let fragment = dir.write("orphan.csv", b"Identifier,Reports To,Name,Title,Team\nA,,Mina,Chief,X\nB,X,Lou,Editor,Y");
    let mut p = input(&fragment);
    for decision in ["no", "cancel"] {
        p["disconnected"] = json!(decision);
        let result = s.execute("orgchart.import", &p).unwrap();
        assert_eq!(result["cancelled"], true);
        assert!(s.execute("file.new", &json!({"template":"organization_chart_wizard","wizard":{"input":p}})).is_err());
        assert_eq!(s.document(), Some(&original));
    }
}

#[test]
fn org_import_drops_the_positions_of_the_family_the_page_chose() {
    // The wizard's drops go through the same rule as a drop from the Shapes window: a page whose chosen family is Round takes Round positions.
    let dir = Dir::new();
    let path = dir.write("people.csv", EMPLOYEES.as_bytes());
    let mut s = Session::isolated();
    s.execute("file.new", &json!({"template":"organization_chart_wizard"})).unwrap();
    s.execute("orgchart.change_family", &json!({"family":"round"})).unwrap();
    let made = s.execute("orgchart.import", &input(&path)).unwrap();
    let doc = s.document().unwrap();
    for row in made["rows"].as_array().unwrap() {
        let id = u32::try_from(row["id"].as_u64().unwrap()).unwrap();
        let page = u32::try_from(row["page"].as_u64().unwrap()).unwrap();
        let at = doc.find_shape(diacraft_doc::Owner::Page(page), id).unwrap();
        let master = doc.master(doc.shape(&at).unwrap().master.unwrap()).unwrap();
        // Round's series is 385 (0x181).
        // The identity is the `BaseID` (the `UniqueID` is a GUID of its own).
        assert!(master.raw.get("BaseID").unwrap_or_default().starts_with("{D1AC0181-"), "{row}: {:?}", master.raw.get("BaseID"));
    }
}
