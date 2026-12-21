# Baseline at af20444 (branch review/2026-12, taken before any change)

| Check | Result |
|---|---|
| `cargo fmt --all --check` | pass (`dod-fmt.log`) |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | pass (`dod-clippy.log`) |
| `cargo test --workspace --locked` | pass, 114 tests, ~27 s warm (`dod-test.log`, `test-inventory.txt`) |
| `cargo clippy -p bode --no-default-features --features server -- -D warnings` | pass (`dod-clippy-server.log`) |
| `cargo check -p bode --target wasm32-unknown-unknown` | pass (`dod-wasm.log`) |
| `cargo mutants -p bode-core` | 83 mutants: 72 caught, 1 missed, 1 timeout, 9 unviable (2 min) |
| `cargo mutants -p bode-backend` | 254 mutants: 175 caught, 43 missed, 4 timeouts, 32 unviable (75 min) |

- Mutant lists: `mutants-{core,backend}-{missed,timeout}.txt`. Full `mutants-*/mutants.out/` is gitignored (local only).
- `clippy-pedantic.txt`: informational sweep, 305 warning lines, not a gate.
- `ticket-golden.png`: output of `cargo run -p bode-backend --example render_ticket`.
- `loc.txt`: `wc -l` per Rust file (tokei not installed); 6776 lines in total, tests included.
- `crates/app` has no tests, so `cargo mutants` was not run for it.
