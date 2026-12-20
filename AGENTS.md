# AGENTS.md

Bode (Dutch for *messenger*) is a Rust/Dioxus fullstack web app that replaces DOMjudge's balloon tool at ICPC-style contests. It polls DOMjudge for balloons and holds them until each problem's first solve is certain. It prints ESC/POS tickets rendered from a Typst template and tracks team print jobs posted by cuproxy. Runners scan a ticket's barcode to mark the balloon delivered in DOMjudge. Read `README.md` for the operator's view, `docs/behaviour.md` for the rules (tickets, print jobs, first solve) and `docs/development.md` for the local DOMjudge, fake printer and cuproxy.

## Setup
- Toolchain: stable Rust plus `wasm32-unknown-unknown` (`rust-toolchain.toml`). Dev shell: `nix develop` or `direnv allow`. It provides `just`, `typst`, `sqlx-cli`, `sqlite3` and builds `target/schema.db`.
- Install dx with Cargo, at the exact dioxus version in `Cargo.lock` (now 0.7.10): `cargo install dioxus-cli --version 0.7.10 --locked`. nixpkgs' dx pins a mismatched wasm-bindgen.
- `DATABASE_URL` must name a SQLite DB with every migration applied: sqlx checks queries at compile time. `.envrc` loads `.env` first and the flake second, so the flake's `target/schema.db` wins over any `DATABASE_URL` in `.env`. Keep `DATABASE_URL` out of `.env`.
- Runtime env: `IP`, `PORT`, `STATE_DB` (see `.env.example`). Everything else is set in the web UI and stored in SQLite.

## Commands
```sh
cd crates/app && dx serve                                   # run with hot reload (http://localhost:8080)
cargo test --workspace --locked                             # all tests (~20 s warm)
cargo test -p bode-backend --test tracker                   # one test file (crates/backend/tests/tracker.rs)
cargo test -p bode-core --test balloon converts_all_fields  # one test
cargo fmt --all
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo clippy -p bode --no-default-features --features server -- -D warnings  # server-only app code
cargo check -p bode --target wasm32-unknown-unknown         # browser build
cargo run -p bode-backend --example render_ticket           # writes ticket.png to cwd; delete it after
cd crates/app && dx bundle --web --release --out-dir <dir>  # release: <dir>/server serves <dir>/public
just --list                                                 # local DOMjudge, fake printer, cuproxy
```

## Architecture
- `crates/core` (`bode-core`): shared types and pure logic (balloon, snapshot, settings, scan, map, print_job, domjudge DTOs). Compiled natively and to wasm.
- `crates/backend` (`bode-backend`): server-only logic.
  - `tracker.rs` refreshes from DOMjudge (every 5 s, or on a trigger from `event_feed.rs`, deliveries and print jobs) and publishes a `Snapshot` on a `watch` channel.
  - `first_solve.rs` decides holds.
  - `store.rs` is the SQLite store (sqlx). `Store::open` applies `migrations/` via `sqlx::migrate!()`.
  - `printing.rs` is the print queue, `ticket.rs` the Typst render, `printer.rs` the ESC/POS over TCP.
  - `print_jobs.rs`, `maps.rs`, `domjudge.rs` (HTTP client), `csrf.rs`.
- `crates/app` (`bode`): Dioxus 0.7 fullstack.
  - `main.rs` holds the `Route` enum (`/` Balloons, `/settings` Settings). With the `server` feature, `main` calls `server::run`.
  - `server.rs` starts Store, Tracker, Printing and the event feed once, then builds the axum router with the CSRF middleware.
  - `api.rs` holds all server functions: the UI's only way to the backend.
  - `webhook.rs` serves `POST /api/print-jobs`, a plain axum route.
  - `live.rs` streams snapshots to the page. `views/` holds the pages, `components/` the widgets, `prefs.rs` the theme.
- `templates/`: `balloon.typ` (default ticket), vendored `tiaoma/` (barcodes) and `fonts/` (Liberation Sans). All are embedded via `include_str!`/`include_bytes!` in `crates/backend/src/ticket.rs`.
- `dev/`: Docker Compose for a local DOMjudge, printer-mock and cuproxy (driven by `justfile`).
- Deploy: `.github/workflows/image.yml` (test, then push `ghcr.io/gehack/bode`), `cachix.yml` + `flake.nix` (Nix package for genix), `Dockerfile`.

## Conventions
- The Go version (tag `go-final`) is only a feature list: it says what Bode must do, not how. Don't carry over its design or naming. Read it with `git show go-final:<path>`; never restore its files.
- Keep `bode-core` free of IO and server-only dependencies: it must build for wasm.
- In `crates/app`, make server-only deps `optional`, enable them in the `server` feature, and put code using them behind `#[cfg(feature = "server")]`.
- Dioxus 0.7 changed most APIs. Use `crates/app/AGENTS.md` for 0.7 idioms. `crates/app/clippy.toml` forbids holding a signal read/write across `.await`.
- Backend errors: `anyhow` with `.context(...)`. Format them with `{e:#}`. Server functions convert them with `server_error` in `api.rs`. Background loops log with `eprintln!` and carry on; there is no `tracing`/`log` on the server.
- Tests are integration tests only, in `crates/<crate>/tests/*.rs`; there are no `#[cfg(test)]` modules. For a temp SQLite store, use `common::fresh_store()` (`crates/backend/tests/common/mod.rs`). Fake DOMjudge and printers bind `127.0.0.1:0`; tests never touch the real network.
- User-visible behaviour changes go in `README.md` (short operator summary) and `docs/behaviour.md` (the rules), in plain operator language. Dev workflow changes go in `docs/development.md`.
- Commits: `<area>: <lowercase subject>`, where the area is the module or topic touched (`tracker`, `settings`, `ticket`, `readme`, `docs`, `ci`, `nix`, `dev`). No `feat:`/`fix:` type prefixes and no unprefixed subjects, though older history has both. The body is `- ` bullets saying why.

## Gotchas
- A new migration means a new file `crates/backend/migrations/<YYYYMMDDHHMMSS>_<name>.sql`. Then re-enter the dev shell (`direnv reload`) so `target/schema.db` gets it. Otherwise the `sqlx::query!` macros fail to compile (`no such column: ...`). Outside the dev shell, apply it to the DB your `DATABASE_URL` names.
- Workspace clippy/test builds `bode` with only `web`, so server-only app code is unchecked there. Run the `--features server` clippy line too.
- `crates/app/assets/tailwind.css` is generated from `crates/app/tailwind.css` (Tailwind v4, theme tokens such as `bg-panel`; how: see Open questions) but is tracked. Edit the latter and commit both.
- The dx version is pinned to dioxus in `Cargo.lock` in four places: `image.yml`, `Dockerfile`, `flake.nix` (with wasm-bindgen 0.2.130 and its hashes), and your local install. Bump them together.
- The ticket font is Liberation Sans only. Glyphs it lacks (e.g. ★) print as empty boxes. Check template changes with the `render_ticket` example.
- `server::run` starts background tasks once. The closure passed to `dioxus::serve` reruns on every hot reload, so keep it cheap.
- The `POST /api/print-jobs` answer `{"print_job_id": "P<id>"}` is a contract with cuproxy's cover sheet (`dev/cuproxy/cover.typ`).
- `*.db` files (`dev.db`, `crates/app/bode.db`, `bode.db`) are local state and gitignored. Deleting one resets print dedupe and settings.

## Boundaries
- Never edit: `templates/tiaoma/`, `templates/fonts/` (vendored), applied migrations (sqlx checksums break startup on deployed DBs), `crates/app/assets/tailwind.css` (generated), `Cargo.lock` by hand, `.env` (local secrets; never print or commit it).
- Ask first: adding or upgrading dependencies, any schema change or new migration, deleting files, network calls beyond localhost, changing the webhook contract, editing `.github/workflows/`, `Dockerfile` or `flake.nix` (they publish to ghcr and Cachix, which genix deploys).

## Definition of done
All of these pass (CI runs the first three on push to `main`):
```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo clippy -p bode --no-default-features --features server -- -D warnings
cargo check -p bode --target wasm32-unknown-unknown
```
User-visible behaviour is documented as described under Conventions. UI changes are checked in a browser via `dx serve`.

## Open questions
- `crates/app/AGENTS.md` (264 lines) is the generic Dioxus 0.7 guide that `dx new` generates. Agents load it whenever they work in `crates/app`, so it costs context, and it knows nothing about Bode (CSRF, the `server` feature, `api.rs`). Its topics (components, state, routing, server functions, assets) all apply to Bode. Keep it as is, or trim it to what Bode uses?
- Does `dx serve` regenerate `crates/app/assets/tailwind.css`? The file is tracked, has a `tailwindcss v4.1.5` header and changed by 16 lines in `86fe5f4` together with `crates/app/tailwind.css`, so something generates it. `dx bundle --web --release` only copied it unchanged and logged no tailwind step. `flake.nix`, `Dockerfile`, CI and the docs don't mention tailwind. Until someone edits `tailwind.css`, runs `dx serve` and checks `git diff`, the "generated, edit the source" advice above is a best guess. If a manual tailwind command turns out to be needed, add it to Commands.
