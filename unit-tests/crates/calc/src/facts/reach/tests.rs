use crate::facts::tests::reach_of;

#[test]
fn a_formula_of_its_own_sheet_reaches_nothing_beyond_it() {
    for source in ["Width*0.5", "User.A+1", "Geometry1.X2*2", "IF(Width>1,Height,0)", "SQRT((EndX-BeginX)^2+(EndY-BeginY)^2)"] {
        assert!(!reach_of(source).beyond_own_sheet(), "{source}");
    }
}
