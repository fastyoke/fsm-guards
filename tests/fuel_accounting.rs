//! Proves the fuel counter is in-loop (not pre-walk).
//!
//! A pre-walk implementation would charge for ALL nodes upfront — including branches
//! that short-circuit and are never visited. These tests would FAIL on a pre-walk
//! implementation and PASS on the in-loop implementation in this crate.
//!
//! NOTE: `apply_value` decrements fuel for *every* node visited — operators AND
//! literals (bool, number, string, null). A plain `true` or `1` costs 1 fuel unit.
//! The `fuel_exactly_matches_node_count` test is calibrated against this behaviour.

use fsm_guards::{evaluate, EvalCtx, GuardError};
use serde_json::json;

/// {"or": [true, <deep-branch>]} with fuel:10.
///
/// Short-circuit: `or` returns true on the first truthy arg and never visits
/// the right branch. Only 2 nodes are visited (the `or` itself + the literal `true`).
/// A pre-walk would count all ~200+ nodes and fail with FuelExceeded.
#[test]
fn or_short_circuits_on_first_true() {
    // Build a deeply nested {"and": [...]} that requires 200+ node visits
    // if evaluated, but is never reached because {"or": [true, ...]} short-circuits.
    let mut deep: serde_json::Value = json!(true);
    for _ in 0..100 {
        deep = json!({"and": [true, deep]});
    }
    let rule = json!({"or": [true, deep]});
    let data = json!({});
    let ctx = EvalCtx::new().with_fuel(10);

    // Must return Ok(true), not FuelExceeded — short-circuit kept node count < 10.
    assert_eq!(evaluate(&rule, &data, &ctx).unwrap(), true);
}

/// {"and": [false, <deep-branch>]} with fuel:10.
///
/// Short-circuit: `and` returns false on the first falsy arg and never visits
/// the right branch.
#[test]
fn and_short_circuits_on_first_false() {
    let mut deep: serde_json::Value = json!({"==": [1, 2]});
    for _ in 0..100 {
        deep = json!({"and": [deep, {"==": [1, 2]}]});
    }
    let rule = json!({"and": [false, deep]});
    let data = json!({});
    let ctx = EvalCtx::new().with_fuel(10);

    assert_eq!(evaluate(&rule, &data, &ctx).unwrap(), false);
}

/// A deeply nested rule with fuel just high enough to complete.
///
/// Proves the fuel budget is consumed node-by-node and the exact budget
/// required matches the actual node visit count.
///
/// Rule: {"and": [{"==": [1, 1]}, {"==": [2, 2]}]}
/// Node visit trace (fuel decremented for every `apply_value` call):
///   1. {"and": ...}          ← outer and operator
///   2. {"==": [1, 1]}        ← first == operator
///   3. 1                     ← literal (first arg of first ==)
///   4. 1                     ← literal (second arg of first ==)
///   5. {"==": [2, 2]}        ← second == operator
///   6. 2                     ← literal (first arg of second ==)
///   7. 2                     ← literal (second arg of second ==)
/// Total: 7 node visits. Minimum fuel = 7.
#[test]
fn fuel_exactly_matches_node_count() {
    let rule = json!({"and": [{"==": [1, 1]}, {"==": [2, 2]}]});
    let data = json!({});

    let ctx_ok = EvalCtx::new().with_fuel(7);
    assert_eq!(evaluate(&rule, &data, &ctx_ok).unwrap(), true);

    let ctx_tight = EvalCtx::new().with_fuel(6);
    // With fuel=6 the seventh node visit triggers FuelExceeded.
    assert!(matches!(
        evaluate(&rule, &data, &ctx_tight),
        Err(GuardError::FuelExceeded { limit: 6 })
    ));
}

/// The `if` operator short-circuits: only the taken branch is evaluated.
///
/// {"if": [true, consequent, alternative]} — alternative must not be visited.
#[test]
fn if_only_evaluates_taken_branch() {
    let mut expensive: serde_json::Value = json!({"==": [1, 1]});
    for _ in 0..50 {
        expensive = json!({"and": [expensive, {"==": [1, 1]}]});
    }
    // condition=true → consequent is returned, alternative is never visited.
    // Nodes visited: if(1) + true condition(1) + true consequent(1) = 3 nodes.
    let rule = json!({"if": [true, true, expensive]});
    let data = json!({});
    let ctx = EvalCtx::new().with_fuel(5);

    assert_eq!(evaluate(&rule, &data, &ctx).unwrap(), true);
}
