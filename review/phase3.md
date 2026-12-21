# Phase 3 log (refactor), branch review/2026-12

Approved list from `triage.md` executed in order. Agents ran in the shared worktree (the task tool has no `isolated` option here), so test-only tasks ran in parallel on disjoint files and source refactors ran one or two at a time on disjoint files. The orchestrator ran the full definition of done after each wave.

| slot | finding | commit | note |
|---|---|---|---|
| T1 | F-039, F-040 | 9715f13 | exact validator messages, merge keeps held_problems |
| B1 | F-027 | 7b9f6d7 | shared `FakeDomjudge` in tests/common |
| B6 | F-033 | 5020702 | received_at shape; printed_at only reachable as HH:MM, checked in B4 |
| B7 | F-034 | 923fc67 | ticket `sys.inputs` contract |
| B2 | F-028 | 1738b2d | overlay, held set, new contest |
| B3 | F-029 | 0c6c6f7 | delivery, trigger_refresh, groups, frozen |
| B4 | F-030 | 3f46864 | auto-print window and guard |
| B5 | F-031 | c43aa97 | printing queue; shared `FakePrinter` |
| B8 | F-035 | d13a04c | first_solve edge cases, hold rules |
| B9 | F-036 | d148481 | log-and-keep-old error paths |
| B10 | F-037 | 11b3210 | Debug redaction, boolean text |
| C1 | F-001 | d5ea430 | `parse()` for printer, connection, map url |
| C2 | F-013 | 28dc99c | `scan::lookup` in core |
| C3 | F-014 | 053d87a | `Balloon::text_color` in core |
| A2 | F-024 | 6658a50 | `peek()` in `Toasts::push` |
| B11 | F-010 | 535b7ae | `MapSettings` struct |
| B13 | F-020 | b9e9c19 | `Snapshot::apply_tickets` in core |
| B12 | F-009 | 524e4d8 | `Printing::template/save_template`, `TicketTemplate` |
| A1 | F-017 | d621df5 | `loaded` and `save_setting` helpers, 610 to 597 lines |
| D1 | F-041..F-045, F-016 | ad3a5b4 | comments and AGENTS.md only |

Deferred, to look at later (see `triage.md`): F-006, F-007 (printer send lock: discuss), F-025, F-026, F-032, H12.

## State at the end of phase 3

- Definition of done at HEAD: fmt, workspace clippy, server-feature clippy, wasm check all pass; `cargo test --workspace --locked` 171 passed, run twice with no failures (baseline: 114).
- `crates/*/src`: +334/-280 lines; `crates/*/tests`: +2092/-195 lines (baseline totals: 4,000 source, 2,700 tests).
- Not yet verified: mutation results (an interim `cargo mutants -p bode-backend` on the test-only state runs in the background, output in `review/after-tests/`), the UI in a browser (settings forms, scan box, toasts, balloon card colour), golden ticket and webhook JSON. All are phase 4.
