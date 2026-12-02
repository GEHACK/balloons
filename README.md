# Bode

Bode (Dutch for *messenger*) delivers balloons and print jobs at the GEHACK programming contest. It replaces DOMjudge's built-in balloon tool with what that tool lacks: a **first-solve** highlight, **printed tickets** with a QR code a runner scans to mark the balloon delivered, and tracking of team **print jobs** that go through cuproxy.

## Status

Rust rewrite in progress. The previous Go server and TypeScript frontend, named *balloons*, live on `main`. Its README (`git show main:README.md`) documents the behaviour to preserve and the integration lessons learned on contest hardware (DOMjudge, cuproxy, ESC/POS printers).

## Layout

A Cargo workspace:

| Crate | Package | Purpose |
| --- | --- | --- |
| `crates/core` | `bode-core` | Shared types and pure logic. Compiles for both the server and the browser (wasm), so no IO. |
| `crates/backend` | `bode-backend` | Server-only logic: DOMjudge client, SQLite store, the tracker that turns them into snapshots, and ticket printing. |
| `crates/app` | `bode` | Dioxus fullstack app: web UI, server functions, server entry point. |

`templates/balloon.typ` is the Typst ticket template. Its barcode package (`tiaoma`, from Typst Universe) and font (Liberation Sans) are vendored next to it and compiled into the binary, so printing needs no internet and looks the same on every server. `cargo run -p bode-backend --example render_ticket` writes an example ticket to `ticket.png`.

## Development

The Nix flake provides the dev shell. With direnv, `direnv allow` once and it loads automatically. Install `dx` (the Dioxus CLI) with Cargo rather than from nixpkgs: the nixpkgs build pins a `wasm-bindgen` that has to match the project's exactly.

```sh
cd crates/app && dx serve   # run the app with hot reload
cargo test                  # run all tests
```

A local DOMjudge with a judgehost runs in Docker (`dev/domjudge/`):

```sh
just dj-up                  # start it; prints the admin password
just dj-solve hello         # submit a correct solution, which creates a balloon
just dj-restart             # restart the contest from now, without submissions
just dj-down                # stop it (just dj-reset also wipes its database)
```

It serves http://localhost:12345 with DOMjudge's demo contest (`demo`), problems `hello`, `fltcmp` and `boolfind`, and team `exteam`. It runs DOMjudge's `bleeding` images (built from DOMjudge main), the version Bode targets: release 9.0.1 still identifies teams in `/balloons` by internal number instead of the external id `/teams` uses. Undoing a delivery needs `POST /balloons/{id}/undone`, added to DOMjudge main on 2026-09-19: the published `bleeding` image predates it, so undo answers 404 locally, and the contest's DOMjudge must be built from a later commit. The images are amd64-only, so on Apple Silicon they run emulated and judging takes a few seconds.

A fake printer ([printer-mock](https://github.com/LuukBlankenstijn/printer-mock), `dev/printer-mock/`) shows what would have been printed:

```sh
just printer-up             # start it; captured jobs on http://localhost:8081
just printer-test           # send a test receipt
just printer-down           # stop it (just printer-reset also deletes the jobs)
```

It takes ESC/POS on `localhost:9100` and IPP on `ipp://localhost:6310/printers/SinkPrinter`, and renders raster images and cuts but none of a real printer's quirks: test tickets on the contest printer too.

## Open problems

### First-solve race

A team can submit first but be judged later. If team A submits at 10:00:00 and team B at 10:00:05, but B's judgement arrives first, Bode only sees B's balloon and flags it first-solve. When A's balloon appears with an earlier time, the flag moves to A, but B's ticket may already be printed and the balloon on its way.

DOMjudge has the same bug ([DOMjudge#2810](https://github.com/DOMjudge/domjudge/issues/2810)): it creates a balloon as soon as a submission is judged correct, so a fast later submission beat a slow earlier one to "first to solve". The maintainers called a correct fix non-trivial and removed first-to-solve from their balloon page (2025) rather than fix it, which is part of why Bode computes it itself.

Ideas, nothing decided:

- Hold the first-solve flag (and the ticket) until no submission for that problem with an earlier submit time is still pending, e.g. by checking DOMjudge's judging queue (`/submissions` without a final judgement). This is also the fix proposed in the DOMjudge issue.
- Also covers rejudges, which can change verdicts after the fact.
- A balloon's `time` is the submission's submit time (DOMjudge `BalloonService`, checked on main in Nov 2026), so ordering by `time` is right once every earlier submission is judged. The open question is only how to know none are still pending.

Where the pending submissions could come from:

- **REST, in the refresh:** fetch `/submissions` and `/judgements`; a submission without a final judgement is pending. Self-healing like the rest of the refresh, but `/submissions` grows over the contest (check `/api/doc` for a filter). Only problems whose first solve isn't settled yet need checking.
- **The event-feed as data:** maintain the pending set from `submissions` and `judgements` events. Fast and cheap, but a missed event leaves a submission pending forever.
- **Hybrid:** the feed for speed, an occasional REST check to correct it.

Either way, the tracker's design stays: the refresh is the source of truth, and the event-feed task only gains a second job.

## Should-haves

Not needed for a first contest, but wanted:

- **Connection self-test** on the settings page. Saving now only checks the form, so a wrong password or contest id shows up later as an error on the balloons page. The test would report, check by check: DOMjudge reachable, credentials accepted, the user has balloon access, the contest exists, and the version has `/undone`.
- **Contest id.** It's typed by hand now. DOMjudge may pick the active contest itself when none is given; look into whether Bode can rely on that, or offer `/contests` as a choice.
- **Print-job tickets.** A setting to also print a ticket for team print jobs, once those come in through cuproxy.
- **A printer per station**, instead of one for the whole server.

## Configuration

The DOMjudge connection, group filters, printers, contest timezone, scan URL and loom integration are set in the web UI and stored in SQLite. Loom is optional and off by default: when on, tickets get the team's map and print jobs without a team name are looked up by IP; when off or unreachable, tickets print without a map and print jobs fall back to the IP. Only what's needed before the database opens comes from the environment (see `.env.example`):

| Variable | Default | Purpose |
| --- | --- | --- |
| `ADDR` | `:8080` | Listen address |
| `STATE_DB` | `bode.db` | SQLite file holding ticket state, print jobs and settings |
