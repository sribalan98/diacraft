use super::*;
use crate::read::elements::equations::tests::*;

#[test]
fn the_translation_is_term_by_term_and_the_value_follows_the_odf_rules() {
    let (text, v) = read("logwidth*0.5", &[]);
    assert_eq!(text, "Width/(1 in)*2540*0.5", "The translation, with no brackets round the first operand of a product");
    assert_eq!(v, Eval { value: 2000.0, error: None });
    let (text, v) = read("if($0-5000,width,?f0)", &[("f0", "logwidth*0.5")]);
    assert_eq!(text, "IF((User.ODFMod0-5000)>0,21600,User.ODFEq0)");
    assert_eq!(v.value, 2000.0, "at 3000 the test is not positive, so the else-branch is taken");
    let (text, v) = read("2*pi + abs(-3) - sqrt(16)", &[]);
    assert_eq!(text, "2*PI()+ABS(-3)-SQRT(16)");
    assert!((v.value - (2.0 * std::f64::consts::PI + 3.0 - 4.0)).abs() < 1e-12);
    let (text, v) = read("min(1,2)+max(3,4)+atan2(1,1)*0+tan(0)+sin(0)+cos(0)+atan(0)", &[]);
    assert_eq!(text, "MIN(1,2)+MAX(3,4)+ATAN2(1,1)*0+TAN(0)+SIN(0)+COS(0)+ATAN(0)");
    assert_eq!(v.value, 1.0 + 4.0 + 1.0);
    let (text, _) = read("left+top+right+bottom+width+height+xstretch+ystretch", &[]);
    assert_eq!(text, "0+0+21600+21600+21600+21600+0+0");
    let (text, v) = read("hasfill+hasstroke", &[]);
    assert_eq!(text, "IF(FillPattern=0,0,1)+IF(LinePattern=0,0,1)");
    assert_eq!(v.value, 2.0);
}

#[test]
fn arithmetic_errors_are_the_errors_a_cell_gives() {
    assert_eq!(read("1/0", &[]).1.error, Some("#DIV/0!"));
    assert_eq!(read("1/(2-2)", &[]).1.error, Some("#DIV/0!"));
    assert_eq!(read("sqrt(0-1)", &[]).1.error, Some("#NUM!"));
    assert_eq!(read("1e308*10", &[]).1.error, Some("#NUM!"));
    // The branch not taken is not run.
    assert_eq!(read("if(1,5,1/0)", &[]).1, Eval { value: 5.0, error: None });
    // An error reaches what reads it.
    let (_, v) = read("?f0+1", &[("f0", "1/0")]);
    assert_eq!(v.error, Some("#DIV/0!"));
}

#[test]
fn numbers_are_written_as_plain_decimals_and_read_with_their_exponents() {
    for (source, shown, value) in [
        ("5", "5", 5.0),
        ("2.50", "2.50", 2.5),
        (".5", "0.5", 0.5),
        ("5.", "5", 5.0),
        ("007", "007", 7.0),
        ("1e2", "100", 100.0),
        ("1E2", "100", 100.0),
        ("2e+2", "200", 200.0),
        ("2E-1", "0.2", 0.2),
        ("2.5e1", "25", 25.0),
        ("1e-3", "0.001", 0.001),
    ] {
        let (text, v) = read(source, &[]);
        assert_eq!(text, shown, "{source}");
        assert_eq!(v, Eval { value, error: None }, "{source}");
    }
    // A number that runs into a word is two tokens and a syntax error.
    assert_eq!(read("5e", &[]).1.error, Some("#NAME?"));
    assert_eq!(read("1e+", &[]).1.error, Some("#NAME?"));
    assert_eq!(read("1e999", &[]).1.error, Some("#NAME?"));
}

#[test]
fn every_function_gives_its_own_value() {
    for (source, want) in [
        ("sin(1)", 1f64.sin()),
        ("cos(1)", 1f64.cos()),
        ("tan(1)", 1f64.tan()),
        ("atan(1)", 1f64.atan()),
        ("atan2(1,2)", 1f64.atan2(2.0)),
        ("abs(0-2)", 2.0),
        ("sqrt(2)", 2f64.sqrt()),
        ("sqrt(0)", 0.0),
        ("min(3,2)", 2.0),
        ("max(3,2)", 3.0),
        ("min(2,3)", 2.0),
        ("max(2,3)", 3.0),
    ] {
        let (_, v) = read(source, &[]);
        assert_eq!(v, Eval { value: want, error: None }, "{source}");
    }
    assert_eq!(read("sqrt(0-0.5)", &[]).1.error, Some("#NUM!"));
}
