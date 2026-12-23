//! The plant master of the garden test.

use std::sync::Arc;

use diacraft_doc::{Cell, Shape, ShapeList, ShapeType, Sheet, Value as Held};

use super::{Crop, cells, data_row, formula, inches, indexed_row, member, named_row, number, rectangle, section, string};

/// The plant's group: the group 5, the footprint 6, one art member 7 and the dates 8.
pub(super) fn plant_shape(crop: Crop) -> Shape {
    let sheet = plant_sheet(crop);
    let footprint = footprint_member();
    let art = art_member();
    let dates = dates_member();
    Shape {
        kind: ShapeType::Group,
        name: Some(Arc::from(crop.name)),
        name_u: Some(Arc::from(crop.name)),
        sheet: Arc::new(sheet),
        children: ShapeList::from_vec(vec![footprint, art, dates]),
        ..Shape::new(5)
    }
}

fn plant_sheet(crop: Crop) -> Sheet {
    let size = "GUARD(IF(Prop.Spacing>0,Prop.Spacing,1*IF(DropOnPageScale>0,DropOnPageScale,1)))";
    let mut sheet = Sheet {
        cells: cells(vec![
            ("PinX", inches(1.0)),
            ("PinY", inches(1.0)),
            ("Width", formula(size, 1.0)),
            ("Height", formula("GUARD(Width)", 1.0)),
            ("LocPinX", formula("Width*0.5", 0.5)),
            ("LocPinY", formula("Height*0.5", 0.5)),
            ("FillPattern", number(0.0)),
            ("LinePattern", number(0.0)),
            ("LockAspect", number(1.0)),
            ("LockRotate", number(1.0)),
            ("SelectMode", number(1.0)),
            ("IsTextEditTarget", number(0.0)),
            ("ObjType", number(4.0)),
        ]),
        ..Sheet::default()
    };
    let tint = Cell::with_formula("RGB(112,146,86)", Some(Held::from_text("#709256")));
    let user = section(
        "User",
        None,
        vec![],
        vec![
            named_row("DiaCraftPart", vec![("Value", string("plant"))]),
            named_row("Block", vec![("Value", number(0.0))]),
            named_row("BlockRow", vec![("Value", number(0.0))]),
            named_row("BlockColumn", vec![("Value", number(0.0))]),
            named_row("Tint", vec![("Value", tint)]),
        ],
    );
    let spacing = if crop.spacing > 0.0 { inches(crop.spacing) } else { number(0.0).with_unit("IN") };
    let data = section(
        "Property",
        None,
        vec![],
        vec![
            data_row("Variety", 0.0, string(crop.name), "", "0001"),
            data_row("Spacing", 2.0, spacing, "0.## u", "0002"),
            data_row("Sown", 5.0, number(0.0), "yyyy-MM-dd", "0003"),
            data_row("GermMin", 2.0, number(f64::from(crop.germ.0)), "0", "0004"),
            data_row("GermMax", 2.0, number(f64::from(crop.germ.1)), "0", "0005"),
        ],
    );
    let actions = section("Actions", None, vec![], vec![named_row("RepeatPlants", vec![("Menu", string("Repeat Plants..."))])]);
    for s in [user, data, actions] {
        sheet.push_section(s);
    }
    sheet
}

fn footprint_member() -> Arc<Shape> {
    member(
        6,
        "Footprint",
        ["Sheet.5!Width*0.5", "Sheet.5!Height*0.5", "Sheet.5!Width", "Sheet.5!Height"],
        vec![section(
            "Geometry",
            Some(0),
            vec![("NoShow", Cell::with_formula("Sheet.5!Prop.Spacing<=0", Some(Held::from_text("0"))))],
            vec![indexed_row(
                1,
                Some("Ellipse"),
                vec![
                    ("X", formula("Width*0.5", 0.5)),
                    ("Y", formula("Height*0.5", 0.5)),
                    ("A", formula("Width*1", 1.0)),
                    ("B", formula("Height*0.5", 0.5)),
                    ("C", formula("Width*0.5", 0.5)),
                    ("D", formula("Height*1", 1.0)),
                ],
            )],
        )],
        vec![
            ("FillPattern", number(0.0)),
            ("LinePattern", number(2.0)),
            ("LineColor", Cell::with_formula("Sheet.5!User.Tint", Some(Held::from_text("#709256")))),
        ],
    )
}

fn art_member() -> Arc<Shape> {
    member(
        7,
        "Art 1",
        [
            "Sheet.5!Width*0.5",
            "Sheet.5!Height*IF(Sheet.5!Prop.Spacing>0,0.7,0.5)",
            "Sheet.5!Width*IF(Sheet.5!Prop.Spacing>0,0.6,1)",
            "Sheet.5!Height*IF(Sheet.5!Prop.Spacing>0,0.6,1)",
        ],
        vec![rectangle(vec![("NoFill", number(0.0)), ("NoLine", number(1.0))])],
        vec![("LinePattern", number(0.0)), ("FillPattern", number(1.0)), ("FillForegnd", Cell::constant(Held::from_text("#3a7a2f")))],
    )
}

fn dates_member() -> Arc<Shape> {
    let mut dates = member(
        8,
        "Dates",
        ["Sheet.5!Width*0.5", "Sheet.5!Height*0.2", "Sheet.5!Width", "Sheet.5!Height*0.4"],
        vec![
            rectangle(vec![("NoFill", number(1.0)), ("NoLine", number(1.0))]),
            section(
                "Character",
                None,
                vec![],
                vec![indexed_row(0, None, vec![("Size", number(6.0 / 72.0).with_unit("PT")), ("Color", Cell::constant(Held::from_text("#1f3a2d")))])],
            ),
            section("Paragraph", None, vec![], vec![indexed_row(0, None, vec![("HorzAlign", number(1.0))])]),
        ],
        vec![
            ("LeftMargin", inches(0.0)),
            ("RightMargin", inches(0.0)),
            ("TopMargin", inches(0.0)),
            ("BottomMargin", inches(0.0)),
            ("VerticalAlign", number(1.0)),
            ("LockTextEdit", number(1.0)),
        ],
    );
    Arc::make_mut(&mut dates).kind = ShapeType::Shape;
    dates
}
