# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.4] - 2026-12-22

### Fixed

- **LICENSE** — includes the copyright notice of jsonlogic-rs (Copyright (c) 2019 Matthew Planchard), which this crate is forked from. Earlier versions left it out. The license is still MIT. No code change.

## [0.1.3] - 2026-12-17

### Changed

- **README** — notes that FastYoke's free form builder uses this crate for conditional page routing, with a link. No code change.
- **CI** — runs on pushes to `master`, the default branch; it previously listened for `main`, so pushes to `master` were never checked.

## [0.1.2] - 2026-12-17

### Fixed

- **README production budgets** — the Fuel accounting section said FastYoke runs trigger predicates at 50 nodes; both transition guards and trigger predicates run at 200 (the default).

### Changed

- **Formatting and lints** — the crate now passes `cargo fmt --check` and `cargo clippy --all-targets -- -D warnings` on current stable. `var_get` uses `try_fold` in place of a `fold` over `Option`, with the same short-circuit. No behaviour change: the JSONLogic suite still passes 273 of 278 cases, and the 5 known failures are unchanged.

## [0.1.1] - 2026-07-20

### Added

- **Crate-level rustdoc** — comprehensive `//!` module documentation with six runnable examples covering quick start, `MissingVar` pre-walk, raw `apply` tier, custom operators, fuel short-circuit, and thread safety via `Arc`.
- **Method doctests** — `# Example` doc blocks on `EvalCtx::new()`, `with_fuel()`, `with_op()`, and `evaluate()`.
- **Runnable examples** — `examples/basic_guard.rs`, `examples/custom_operators.rs`, `examples/fuel_limits.rs`.

## [0.1.0] - 2026-07-20

### Added

- **`evaluate(rule, data, ctx) -> Result<bool, GuardError>`** — boolean guard evaluation with pre-walk `MissingVar` detection, in-loop fuel metering, typed error classification, and per-evaluation custom operator dispatch.
- **`apply(rule, data) -> Result<Value, ApplyError>`** — raw JSONLogic evaluator with no fuel limit, suitable for non-boolean result extraction.
- **`EvalCtx`** — per-evaluation context carrying a `fuel: usize` node budget and a `HashMap<String, Arc<CustomOp>>` custom operator map. `Send + Sync`; wrap in `Arc` to share across threads.
- **`GuardError`** — five-variant typed error: `Malformed`, `MissingVar`, `TypeError`, `FuelExceeded { limit }`, `CustomOpFailed { op, source }`.
- **In-loop fuel metering** — node budget decremented as each node is visited; short-circuit operators (`or`, `and`, `if`) do not charge for unvisited branches.
- **JSONLogic spec compliance** — 273/278 canonical test cases pass; 5 failures are inherited jsonlogic-rs v0.5 limitations.
- **MSRV 1.75**, single dependency (`serde_json = "1"`).

[Unreleased]: https://github.com/fastyoke/fsm-guards/compare/v0.1.3...HEAD
[0.1.3]: https://github.com/fastyoke/fsm-guards/compare/v0.1.2...v0.1.3
[0.1.2]: https://github.com/fastyoke/fsm-guards/compare/v0.1.1...v0.1.2
[0.1.1]: https://github.com/fastyoke/fsm-guards/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/fastyoke/fsm-guards/releases/tag/v0.1.0
