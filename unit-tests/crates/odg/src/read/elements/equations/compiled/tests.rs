use super::super::*;
use super::*;
use crate::read::elements::equations::tests::*;

#[test]
fn a_chain_is_visited_once_each_with_no_recursion() {
    let env = env();
    let n = MOST_EQUATIONS;
    let formulas: Vec<String> = (0..n).map(|i| if i == 0 { "1".to_owned() } else { format!("?f{}+1", i - 1) }).collect();
    // Each names the one before; the first is the last in the list, so the walk goes down the whole chain.
    let names: ByName<'_> = (0..n).map(|i| (Box::leak(format!("f{i}").into_boxed_str()) as &str, (n - 1 - i) as u32)).collect();
    let mut reversed: Vec<Compiled> = Vec::new();
    for i in (0..n).rev() {
        reversed.push(compile(formulas.get(i).map_or("", String::as_str), &names, &env));
    }
    let mut work = Work::default();
    let values = evaluate_all(&reversed, &env, &mut work);
    assert_eq!(work.equations, n as u64);
    assert_eq!(values.first().map(|v| v.value), Some(n as f64), "the last of the chain is first in the list");
    assert!(work.ops < 4 * n as u64, "{}", work.ops);
}

#[test]
fn a_diamond_is_linear_and_not_two_to_the_n() {
    let env = env();
    let n = 5_000usize;
    // Equation i is `?f(i-1)+?f(i-2)`: a naive evaluation takes 2^n steps.
    let formulas: Vec<String> = (0..n).map(|i| if i < 2 { "1".to_owned() } else { format!("(?f{}+?f{})*0.5", i - 1, i - 2) }).collect();
    let names: ByName<'_> = (0..n).map(|i| (Box::leak(format!("f{i}").into_boxed_str()) as &str, i as u32)).collect();
    let compiled: Vec<Compiled> = formulas.iter().map(|f| compile(f, &names, &env)).collect();
    let mut work = Work::default();
    let values = evaluate_all(&compiled, &env, &mut work);
    assert_eq!(work.equations, n as u64);
    assert!(work.ops <= 8 * n as u64, "{}", work.ops);
    assert!(values.iter().all(|v| v.error.is_none() && (v.value - 1.0).abs() < 1e-9));
}

/// What a compiled formula holds grows with the operations and the text, which is what the caller charges.
#[test]
fn a_compiled_formula_holds_its_operations_names_and_translation() {
    let env = env();
    let n = ByName::new();
    let short = compile("1+1", &n, &env);
    let long = compile(&("1+".repeat(1_000) + "1"), &n, &env);
    let own = std::mem::size_of::<Compiled>();
    assert!(short.bytes() >= own + 3 * std::mem::size_of::<Op>() + short.text.len(), "{}", short.bytes());
    assert!(long.bytes() >= own + 2_001 * std::mem::size_of::<Op>() + long.text.len(), "{}", long.bytes());
    // The sum of its parts, as the allocator was asked for them.
    for c in [&short, &long, &compile("$1+?a*logwidth", &[("a", 0)].into_iter().collect(), &env)] {
        let parts = own + c.ops.capacity() * std::mem::size_of::<Op>() + (c.deps.capacity() + c.mods.capacity()) * 4 + c.text.capacity();
        assert_eq!(c.bytes(), parts);
    }
    // A formula in error holds nothing but itself.
    assert_eq!(compile("(", &n, &env).bytes(), own);
}

/// Many back-edges into the first equation of a long chain, and a few cycles that overlap it: the walk's steps are linear in the
/// equations and the dependencies they name, and every equation of the one big cycle is `#REF!` (marking the
/// stack from the target of each back-edge down would be quadratic).
#[test]
fn many_back_edges_into_a_long_chain_cost_steps_linear_in_the_dependencies() {
    let env = env();
    let n = MOST_EQUATIONS;
    // f0 reads f1; f(i) reads f(i+1) and f0, so each entry of the chain has a back-edge to the first; the last reads f0 alone. Three more
    // equations form cycles of their own that overlap nothing but read the chain.
    let mut formulas: Vec<String> = (0..n)
        .map(|i| {
            if i == 0 {
                "?f1".to_owned()
            } else if i + 1 == n {
                "?f0".to_owned()
            } else {
                format!("?f{}+?f0", i + 1)
            }
        })
        .collect();
    formulas.extend(["?x1+1".to_owned(), "?x2+?x0".to_owned(), "?x0+?f5".to_owned()]);
    let names: ByName<'_> = (0..n)
        .map(|i| (Box::leak(format!("f{i}").into_boxed_str()) as &str, i as u32))
        .chain((0..3).map(|k| (Box::leak(format!("x{k}").into_boxed_str()) as &str, (n + k) as u32)))
        .collect();
    let compiled: Vec<Compiled> = formulas.iter().map(|f| compile(f, &names, &env)).collect();
    let edges: u64 = compiled.iter().map(|c| c.deps.len() as u64).sum();
    let mut work = Work::default();
    let values = evaluate_all(&compiled, &env, &mut work);
    assert!(values.iter().all(|v| v.error == Some("#REF!")), "the chain is one cycle and the others read it or are on cycles");
    assert_eq!(work.equations, (n + 3) as u64);
    assert!(work.steps <= 4 * (compiled.len() as u64 + edges), "{} steps for {} equations and {edges} dependencies", work.steps, compiled.len());
}
