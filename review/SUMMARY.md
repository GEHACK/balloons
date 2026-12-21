# Review round 2026-12: result

Branch `review/2026-12`, base `af20444`. Behaviour-preserving except one change the human approved: a test print now waits for a ticket in flight (`3f94df3`, printer mutex).

## Definition of done at HEAD
fmt, workspace clippy, server-feature clippy, wasm check pass; `cargo test --workspace --locked`: 171 passed (baseline 114). Golden ticket render is byte-identical to `review/baseline/ticket-golden.png`; the webhook still answers `{"print_job_id":"P<id>"}` (checked live and by `tests/print_jobs.rs`).

## Mutation testing (cargo-mutants)
| crate | missed before | missed after |
|---|---|---|
| bode-core | 1 (+1 timeout) | 0 (+1 timeout: `MapUrl::validate` `+` to `-` loops forever) |
| bode-backend | 43 (+4 timeouts) | 6, 0 timeouts |

Still missed in bode-backend: four in `event_feed.rs` (SSE follow/read, needs a fake event stream), `Store::mark_seen` `>` vs `>=` (likely equivalent), and `ticket.rs:188` (`ticket.map.is_some()` guard). Lists in `review/final/mutants-*-{missed,timeout}.txt`.

## Verification
- Independent verifier (`agent://VerifierFinal`): no P0/P1. Per commit: behaviour preserved, no guardrail crossed (no dependency, migration, workflow, Dockerfile, flake or timing change).
- Browser walk with `dx serve` against a throwaway fake DOMjudge and printer: settings forms (valid and invalid saves with the same messages), map URL errors, template preview/test print/bad template/empty template, scan box (junk, unknown code, balloon deliver, already delivered, print job deliver), webhook, Print button, ticket text colours, held-balloon notice. No difference from expected behaviour found. Light/dark toggle and the swap-order button were not exercised.
- Not done: the `ReviewBranch` code review failed on an API rate limit and did not run; the Dioxus-specific review of `crates/app` rests on the verifier and the browser walk only.

## Open items
- V-1: the printer mutex has no test (a fake printer can't hold a connection to observe serialization). 
- V-2: the lock guard is dropped if a test-print request is cancelled while the blocking send continues; window is at most the 5 s printer timeout.
- V-3: `auto_print.rs` and `tracker_overlay.rs` keep their own fake printer and `wait_for`; could move to `tests/common`.
- Deferred from triage: F-006, F-025, F-026, F-032, H12 (CI lacks the server-feature clippy and wasm check).
