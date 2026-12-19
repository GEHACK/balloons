# Bode

Bode (Dutch for *messenger*) delivers balloons and print jobs at the GEHACK programming contest. It replaces DOMjudge's built-in balloon tool with what that tool lacks: a **first-solve** highlight, **printed tickets** with a barcode a runner scans to mark the balloon delivered, and tracking of team **print jobs** that go through cuproxy.

## Status

Bode replaces *balloons*, the Go server and TypeScript frontend, whose last version is tagged `go-final`. Its README (`git show go-final:README.md`) documents the behaviour Bode preserves and the integration lessons learned on contest hardware (DOMjudge, cuproxy, ESC/POS printers).

## Layout

A Cargo workspace:

| Crate | Package | Purpose |
| --- | --- | --- |
| `crates/core` | `bode-core` | Shared types and pure logic. Compiles for both the server and the browser (wasm), so no IO. |
| `crates/backend` | `bode-backend` | Server-only logic: DOMjudge client, SQLite store, the tracker that turns them into snapshots, ticket printing and print jobs. |
| `crates/app` | `bode` | Dioxus fullstack app: web UI, server functions, server entry point. |

`templates/balloon.typ` is the Typst ticket template. Its barcode package (`tiaoma`, from Typst Universe) and font (Liberation Sans) are vendored next to it and compiled into the binary, so printing needs no internet and looks the same on every server. `cargo run -p bode-backend --example render_ticket` writes an example ticket to `ticket.png`.

A ticket can show where the team sits. Bode doesn't know a seating service: the settings take a map image URL with placeholders, `{team_id}` (DOMjudge's team id) and `{location}`, such as `https://loom.gehack.nl/api/map-image?team_id={team_id}`, and the image that URL returns (PNG, JPEG or SVG) goes on the ticket. Each map is fetched once and kept until Bode restarts. If the URL fails, takes over three seconds or returns no image, the ticket prints without a map. With the "Print a map on tickets" switch off, or without a URL (the default), tickets have no map; turning the switch off keeps the URL.

Automatic printing prints a ticket for a balloon Bode hasn't seen before, but only if its submission is at most five minutes old. A balloon can show up late without being a new solve: a DOMjudge setting changed (post-freeze balloons), another contest was configured, or a hidden group was shown again. Those, and solves whose judging took longer than five minutes, wait for Print on their card. Balloons held for the first solve (see below) are the exception: they print when released. So is the first solve itself, however old: judging that takes long is how a hold comes about, and the highlighted ticket shouldn't be the one that waits. The check compares DOMjudge's submit time with the Bode server's clock, so both need the right time (NTP).

## Development

The Nix flake provides the dev shell. With direnv, `direnv allow` once and it loads automatically. The dev shell builds `target/schema.db` from the migrations and points `DATABASE_URL` at it: sqlx checks queries at compile time against it. Outside the dev shell, set `DATABASE_URL` yourself. Install `dx` (the Dioxus CLI) with Cargo rather than from nixpkgs: the nixpkgs build pins a `wasm-bindgen` that has to match the project's exactly.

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

It serves http://localhost:12345 with DOMjudge's demo contest (`demo`), problems `hello`, `fltcmp` and `boolfind`, and team `exteam`. It runs DOMjudge's `bleeding` images (built from DOMjudge main), the version Bode targets: release 9.0.1 still identifies teams in `/balloons` by internal number instead of the external id `/teams` uses. Undoing a delivery needs `POST /balloons/{id}/undone`, added to DOMjudge main on 2026-09-19: the `bleeding` image has it, and the contest's DOMjudge must be built from a later commit. The images are amd64-only, so on Apple Silicon they run emulated and judging takes a few seconds.

A fake printer ([printer-mock](https://github.com/LuukBlankenstijn/printer-mock), `dev/printer-mock/`) shows what would have been printed:

```sh
just printer-up             # start it; captured jobs on http://localhost:8081
just printer-test           # send a test receipt
just printer-down           # stop it (just printer-reset also deletes the jobs)
```

It takes ESC/POS on `localhost:9100` and IPP on `ipp://localhost:6310/printers/SinkPrinter`, and renders raster images and cuts but none of a real printer's quirks: test tickets on the contest printer too.

cuproxy (`dev/cuproxy/`), at the commit genix deploys and with genix's cover sheet, prints to printer-mock's IPP queue and calls Bode's webhook:

```sh
just cuproxy-up             # start it, after just printer-up; calls Bode on BODE_PORT (default 8080)
just cuproxy-print          # print a test page through it, like a team machine
just cuproxy-down           # stop it
```

The dev setup has no loom, so covers say "Not found" instead of a team name, and every print comes from Docker's gateway address.

## Print jobs

Bode tracks team prints through a webhook, `POST /api/print-jobs`. It's made for cuproxy, which calls it for every print, but anything that can POST JSON can use it.

- **Request:** a flat JSON object. Bode reads the team from `name` and the machine from `requesting_ip`, falling back to the first address in `X-Forwarded-For`. Every field is optional and other fields are ignored. An invalid body still registers a job, without a team name: a print is happening either way.
- **Answer:** `{"print_job_id": "P<id>"}`. cuproxy adds the fields of the answer to its cover data, and the cover template prints this one as a barcode. Scanning it marks the job delivered.
- **No authentication**, like the rest of Bode: it only runs on the admin network. Bode does refuse writes that another website sends through an admin's browser, so a page the admin visits can't change settings or wipe the contest.
- **Can be turned off** in the settings (on by default). Bode then registers nothing and answers with an empty code, so the cover gets no barcode rather than the machine's previous one, and the print job list is hidden. Jobs registered earlier come back when it's turned on again.

On the contest, cuproxy gets Bode as its own `&&` group in `WEBHOOKS_TO_CALL`, not chained after loom's `info` with `|`: cuproxy drops the rest of a chain when a hook fails, and `info` fails for machines without a seated team:

```
info;GET;https://loom…/api/team-info/{{requesting_ip}}&&printjob;POST;http://127.0.0.1:8090/api/print-jobs
```

cuproxy keeps cover data per machine. If Bode doesn't answer, the cover prints that machine's previous code, and the new job is missing from Bode: deliver it by hand.

**Team names can be missing.** cuproxy runs `&&` groups at the same time and posts its data for the machine as the body, so Bode sees the `name` that loom's `info` hook gave that machine on an earlier print. The first print from a machine, or any print from a machine loom doesn't know, registers a job without a team name: the card shows only the machine's address. The Go version looked the team up in loom itself; Bode doesn't.

## First solve

Bode flags the first solve of each problem: the earliest correct submission of a team that counts. Teams in a hidden or "no first solve" group don't count.

A team can submit first but be judged later, so the first balloon to show up isn't always the first solve ([DOMjudge#2810](https://github.com/DOMjudge/domjudge/issues/2810), which DOMjudge removed its first-to-solve for rather than fix). Bode therefore waits. While a counting submission for a problem is still without a final verdict and earlier than every counting correct one, all undelivered balloons of that problem from counting teams are held: they stay out of the list, so they can't be printed or scanned, and a banner on the balloon page names those problems. When nothing earlier is pending, the first solve is certain: it's stored in SQLite, flagged, and the held balloons appear together. A balloon released after the five-minute window still prints automatically, because it is a new solve that was only held. Bode remembers which balloons it held until it restarts.

A stored first solve never moves, not even after a rejudge. It's forgotten with "new contest", when the group filters change and when the server or contest id changes. A judging that fails without a verdict keeps its problem held until it's judged.

Each refresh, for a problem without a stored first solve, Bode reads `/submissions` and `/judgements`. The contest's account therefore needs the API reader (or jury) role, not only balloon access: with less, the refresh fails like any DOMjudge error. The correct verdict is assumed to be `AC`.

## Should-haves

Not needed for a first contest, but wanted:

- **Connection self-test** on the settings page. Saving now only checks the form, so a wrong password or contest id shows up later as an error on the balloons page. The test would report, check by check: DOMjudge reachable, credentials accepted, the user has balloon and API reader access, the contest exists, and the version has `/undone`.
- **Contest id.** It's typed by hand now. DOMjudge may pick the active contest itself when none is given; look into whether Bode can rely on that, or offer `/contests` as a choice.
- **Print-job tickets.** A setting to also print a ticket for team print jobs, once those come in through cuproxy.
- **A printer per station**, instead of one for the whole server.
- **Team names for every print job.** Look the team up in loom (`/api/team-info/{requesting_ip}`) when cuproxy's body has no `name`, as the Go version did, so a machine's first print isn't anonymous. See "Team names can be missing" under Print jobs.

## Configuration

The DOMjudge connection, group filters, printer, ticket map and print jobs are set in the web UI and stored in SQLite. Only what's needed before the database opens comes from the environment (see `.env.example`):

| Variable | Default | Purpose |
| --- | --- | --- |
| `IP` | `127.0.0.1` | Listen address |
| `PORT` | `8080` | Listen port |
| `STATE_DB` | `bode.db` | SQLite file holding ticket state, print jobs and settings |

## Running

Bode ships as a Docker image, holding the server and the web app it serves. CI (`.github/workflows/image.yml`) runs the tests, then builds it for amd64 on every push to `main` and publishes it as `ghcr.io/gehack/bode`, tagged with the branch, the commit (`sha-<short>`) and `latest`:

```sh
docker run -d -p 127.0.0.1:8090:8080 -v bode:/data -e TZ=Europe/Amsterdam ghcr.io/gehack/bode:latest
docker build -t bode .      # or build it locally
```

The image listens on all interfaces (`IP=0.0.0.0`), runs as an unprivileged user and keeps its database in the `/data` volume. Without `TZ`, times on tickets and print jobs are UTC. A local `docker build` compiles everything, `dx` included, so the first one takes a while. CI instead bundles on the runner, where its Rust cache keeps the compiled dependencies between runs, and only packages the result (the Dockerfile's `prebuilt` target). Outside Docker, `dx bundle --web --release` in `crates/app` produces the same: a `server` binary that serves the `public` directory next to it.

`nix build` builds the same as a Nix package (`packages.default`, program `bode`). CI pushes it to the `gehack` Cachix cache on every push to `main`. genix deploys it from there.
