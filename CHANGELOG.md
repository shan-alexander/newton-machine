# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Changed

- Docs: `And::configuration` says that it always writes nothing and returns `0`, and points to `in_state` with `AndNode::Left` or `AndNode::Right`. The behaviour is unchanged.
- `Sub::and` appends into the `Vec` that one side already holds instead of copying both sides into a new one. Building a bag one listener at a time, as `Sub::diff` does, no longer copies every listener on each step: 16 listeners went from about 580 ns to 290 ns, and `diff` starting 16 from about 670 ns to 390 ns (`benches/compose.rs`, `sub_and`). Results and listener order are unchanged.

### Fixed

- `rtc_n` rejects a drain cap `N` above `u16::MAX` (65535) at compile time. `N` was cast to `u16`, so `N = 65536` wrapped to cap 0 and the first message already returned `Storm`, and other large values got a smaller wrapped cap.
- CI builds on Rust 1.80 again: `Cargo.lock` is now committed and holds dependency versions that support the stated MSRV. Newer releases of criterion's dependencies need edition 2024.
- `#[derive(Topology)]`, `#[derive(IntoNode)]` and `#[machine]` reject repeated settings at compile time, with the error on the repeated attribute or key. A repeated topology `root` or `parent`, a repeated `#[into_node(…)]`, or a repeated `#[machine(…)]` key used to be accepted silently, and the last value won even when the values differed. Identical repetitions are also refused.
- `And::project` returns the union of both regions. It used to return `Bits::EMPTY` even when both regions implemented `project`, so a host table keyed on it saw no flags. Regions must use disjoint bits.
- `#[machine]` puts `try_update`, `subscriptions`, `project`, `in_state` and `configuration` into the `Machine` impl when the block contains them. They used to become inherent methods that `Runtime` never called: `project()` was empty, `subscriptions()` had no listeners, and `try_apply` panicked on a `Storm`. These five names now need the trait's signatures, and callers need `Machine` in scope.
- `#[into_node(ids::Node)]` works without importing `Node`. The derive kept only the last path segment in its match arms, so a qualified path failed to compile.
- `Sub::diff` lists each listener once. A listener requested twice, such as by both regions of an `And`, came back twice in `start` or `stop`, so a host started two timers for it.
- `#[machine]` accepts `init`, `update` and `view` written with a visibility, such as `pub fn update`. The block is an inherent impl, so that is allowed there, but the macro moved the methods into the `Machine` impl unchanged and the build failed with E0449 (visibility qualifiers are not permitted here). The five optional methods already dropped their visibility.

## [0.2.1] - 2026-08-29

### Changed

- Docs for authors and AI agents: crate-root [`macros`](https://docs.rs/newton-machine/latest/newton_machine/macros/index.html) module (recipe, generated vs handwritten, pitfalls). README “For AI agents” + `cargo add --features macros`. Clarifies the git **workspace** vs one public crate.

## [0.2.0] - 2026-08-29

### Added

- Feature `macros`: `#[derive(Topology)]`, `#[derive(IntoNode)]`, `#[machine]` (impl-block attribute). Hidden crate `newton-machine-macros` — depend on `newton-machine` with the feature, do not `cargo add` the macros crate.
- `IntoNode` trait and `perform!(chart, dest, ctx, hist)` sugar (available without the feature if you impl `IntoNode` by hand).
- Derived `in_state` / `configuration` walk ancestors (`node()` up to root).

### Changed

- Workspace includes `macros/`. MSRV still 1.80.

## [0.1.1] - 2026-08-29

### Changed

- Docs: [`ChordTable`] / [`Bits`] / [`Fleet`] described as generic host policy (pool of flags, authored chords). Trading desk remains one host example, not the crate’s focus.

## [0.1.0] - 2026-08-29

First crates.io engine. API is **not** SemVer-stable.

### Added

- Harel kinematics: `Topology`, `lca` / `paths` / `exit_path` / `enter_path`, `Transitional`, `perform`.
- Run-to-completion: `Inbox`, `rtc` / `rtc_n`, `Storm` (drain cap 32).
- `Runtime` owning `{config, context, history}`: `boot`, `apply`, `snapshot`, `restore`, `persist`, `load`.
- `Boot` from `Machine::init`; `update` takes `&mut History`.
- `Combine` for concatenating commands; `Cmd` / `Sub` iterators; `Tape` host recorder.
- History helpers: `record_shallow` / `record_deep` / `restore_shallow` / `restore_deep`.
- `Outcome::{or_else, into_parts, map_target, map_cmd}`.
- GitHub `examples/` (counter, connection, orthogonal, replay, storm, aapl_1m). Not in the crates.io package.
- Engine-backed `tests/connection.rs`.
- `Boot::new` constructor.
- ADR 0017: engine is Topology + RTC + Runtime, not an interpreter.
- `And<L, R>` first-class Harel AND (document order, split model/history, `AndNode`).
- `Machine::try_update`, `Runtime::try_apply`, `unwrap_storm`. Storm is panic-by-default.
- `Cmd::try_and` / `CmdOverflow`. Stack cap 4; heap with `alloc`.
- `Sub::diff` / `Diff { start, stop }` (Elm host start/stop).
- `Sub::{len, is_empty}`; `Cmd::Iter` is `ExactSizeIterator`; `Hash` on `Storm` / `HistoryKind`; `Debug`/`Clone` on `Inbox`; `PartialEq` on `Chain`.
- `Bits` configuration projection (`u128`); `Machine::project` / `Runtime::project`.
- `ChordTable` host sleeve lookup: exact or longest-subset, `Tie::Refuse` or `AuthorOrder` (`alloc`).
- `Fleet<K, M>`: N runtimes, one `Msg` vocabulary (`alloc`).
- `changed` / `Runtime::apply_if`: category-change (lift) gate.
- Criterion wall-clock benches (`encodings`, `apply`, `harel`, `compose`). GitHub-only.
- CI: rustdoc `-D warnings`, serde without `std`, MSRV 1.80 lib tests.
- `Cargo.toml` `repository` / `homepage` → `shan-alexander/newton-machine`.

### Changed

- Breaking relative to 0.0.0: `init` returns `Boot`; `update` / `step` / `apply` take history.
- `Cmd` representation is private. `and` never silently drops atoms.
- `orthogonal` example uses `And<AuthM, SyncM>`.
- Connection chart uses `try_update` + `unwrap_storm`.
- `examples/aapl_1m` HOST incremental EMA + stochastic (const packs / `push` state).

### Removed

- `Runtime::model_mut` / `history_mut`. Inject facts as `Msg`.

### Fixed

- Ancestor walks deeper than `MAX_DEPTH` now panic instead of silently computing a wrong LCA in release builds.
- `Tape::last` is available without `alloc` (the tape previously recorded into an unreadable field).

## [0.0.0] - 2026-08-27

### Added

- Initial design crate. Family laws as types (`Machine`, `Cmd`, `Sub`, `Outcome`, `Snapshot`, `HistoryStore`).
- Architecture notes under `docs/` (goals, ADRs, concepts, edge cases).

[Unreleased]: https://github.com/shan-alexander/newton-machine/compare/v0.2.1...HEAD
[0.2.1]: https://github.com/shan-alexander/newton-machine/releases/tag/v0.2.1
[0.2.0]: https://github.com/shan-alexander/newton-machine/releases/tag/v0.2.0
[0.1.1]: https://github.com/shan-alexander/newton-machine/releases/tag/v0.1.1
[0.1.0]: https://github.com/shan-alexander/newton-machine/releases/tag/v0.1.0
[0.0.0]: https://github.com/shan-alexander/newton-machine/releases/tag/v0.0.0
