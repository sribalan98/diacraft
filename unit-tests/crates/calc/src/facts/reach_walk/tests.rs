use super::*;

use std::sync::Arc;

use crate::facts::tests::same_walk;

fn call(name: &str, args: Vec<Option<Expr>>) -> Expr {
    Expr::Call(Box::new(diacraft_formula::Call { qualifiers: Vec::new(), name: Arc::from(name), args }))
}

fn reference(path: &str, sheet: Option<&str>) -> Expr {
    let segment = |name: &str| diacraft_formula::Segment { name: Arc::from(name), index: None };
    let qualifiers = sheet.map(|s| vec![Qualifier::Path(vec![segment(s)])]).unwrap_or_default();
    Expr::Ref(Box::new(diacraft_formula::CellRef { qualifiers, path: vec![segment(path)] }))
}

/// A tree that no parser made, deeper than the recursion goes, is walked whole: the nodes are all counted and the flags are all found, from a leaf at
/// the bottom of a left chain, of a right chain and of calls inside calls, and with a depth that would overflow the stack of a walk that recursed
/// to the bottom.
#[test]
fn a_tree_deeper_than_the_recursion_is_walked_whole_by_a_stack_of_its_own() {
    for depth in [MAX_DEPTH - 1, MAX_DEPTH, MAX_DEPTH + 1, 3 * MAX_DEPTH] {
        // A chain of sums leaning to the left, a leaf that is a qualified reference at the bottom.
        let mut left = reference("PinX", Some("Sheet.4"));
        for _ in 0..depth {
            left = Expr::Binary(diacraft_formula::BinaryOp::Add, Box::new(left), Box::new(Expr::Bool(true)));
        }
        let (found, nodes) = reach(&left);
        assert!(found.qualified && !found.frame && !found.dynamic, "left chain of {depth}: {found:?}");
        assert_eq!(nodes, 2 * depth + 1, "left chain of {depth}");
        same_walk(&left, "left chain");
        // The same leaning to the right.
        let mut right = call("EVALTEXT", vec![None]);
        for _ in 0..depth {
            right = Expr::Binary(diacraft_formula::BinaryOp::Add, Box::new(Expr::Bool(false)), Box::new(right));
        }
        let (found, nodes) = reach(&right);
        assert!(found.dynamic && !found.qualified, "right chain of {depth}: {found:?}");
        assert_eq!(nodes, 2 * depth + 1, "right chain of {depth}");
        same_walk(&right, "right chain");
        // Calls inside calls: `PAR(IF(1, PAR(... Width)))`, a `PAR` that names a cell holds no frame of its own and one that names none does.
        let mut nested = reference("Width", None);
        for _ in 0..depth {
            nested = call("PAR", vec![Some(nested)]);
        }
        let (found, nodes) = reach(&nested);
        assert!(found.frame && !found.frame_own, "calls of {depth}: {found:?}");
        assert_eq!(nodes, depth + 1, "calls of {depth}");
        same_walk(&nested, "nested calls");
        let mut nested = Expr::Bool(true);
        for _ in 0..depth {
            nested = call("PAR", vec![Some(nested)]);
        }
        assert!(reach(&nested).0.frame_own, "a PAR that names no cell reads the shape's own pose, {depth} deep");
        same_walk(&nested, "nested calls naming nothing");
    }
}

/// A tree a million levels deep, which no stack of a thread holds a recursion of, is answered and does not overflow (and is leaked: its `Drop` is
/// the recursion that the walk is not).
#[test]
fn a_tree_a_million_levels_deep_does_not_overflow_the_stack() {
    let mut tree = reference("PinX", Some("Sheet.4"));
    for _ in 0..1_000_000 {
        tree = Expr::Unary(diacraft_formula::UnaryOp::Minus, Box::new(tree));
    }
    let (found, nodes) = reach(&tree);
    assert!(found.qualified);
    assert_eq!(nodes, 1_000_001);
    assert!(!names_a_cell(&Expr::Unary(diacraft_formula::UnaryOp::Minus, Box::new(Expr::Bool(true)))));
    assert!(names_a_cell(&tree));
    std::mem::forget(tree);
}
