# Developing Bode

What a contributor needs. What an operator needs is in the [README](../README.md).

## Background

Bode replaces *balloons*, the Go server and TypeScript frontend, whose last version is tagged `go-final`. Its README (`git show go-final:README.md`) documents the behaviour Bode preserves and the integration lessons learned on contest hardware (DOMjudge, cuproxy, ESC/POS printers).

## Layout

A Cargo workspace:

| Crate | Package | Purpose |
| --- | --- | --- |
| `crates/core` | `bode-core` | Shared types and pure logic. Compiles for both the server and the browser (wasm), so no IO. |
| `crates/backend` | `bode-backend` | Server-only logic: DOMjudge client, SQLite store, the tracker that turns them into snapshots, ticket printing and print jobs. |
| `crates/app` | `bode` | Dioxus fullstack app: web UI, server functions, server entry point. |

`templates/balloon.typ` is the Typst ticket template. Its barcode package (`tiaoma`, from Typst Universe) and font (Liberation Sans) are vendored next to it and compiled into the binary, so printing needs no internet and looks the same on every server. `cargo run -p bode-backend --example render_ticket` writes an example ticket to `ticket.png`.

## Development

The Nix flake provides the dev shell. With direnv, `direnv allow` once and it loads automatically. The dev shell builds `target/schema.db` from the migrations and points `DATABASE_URL` at it: sqlx checks queries at compile time against it. Outside the dev shell, set `DATABASE_URL` yourself. Install `dx` (the Dioxus CLI) with Cargo rather than from nixpkgs: the nixpkgs build pins a `wasm-bindgen` that has to match the project's exactly.

```sh
cd crates/app && dx serve   # run the app with hot reload; needs ADMIN_PASSWORD and RUNNER_PASSWORD in .env
cargo test                  # run all tests
```

`dx serve` proxies :8080 to the server on another port and rewrites `Host`, so Bode's cross-site check refuses the login form posted there (403). Log in on the server's own port instead: `lsof -nP -iTCP -sTCP:LISTEN | grep server-`.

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

cuproxy (`dev/cuproxy/`), at the commit GEHACK deploys (in its NixOS configuration, genix) and with that cover sheet, prints to printer-mock's IPP queue and calls Bode's webhook:

```sh
just cuproxy-up             # start it, after just printer-up; calls Bode on BODE_PORT (default 8080)
just cuproxy-print          # print a test page through it, like a team machine
just cuproxy-down           # stop it
```

The dev setup has no team-lookup service, so covers say "Not found" instead of a team name, and every print comes from Docker's gateway address.

## Building and shipping

Bode ships as a Docker image, holding the server and the web app it serves. CI (`.github/workflows/image.yml`) runs the tests, then builds it for amd64 on every push to `main` and publishes it as `ghcr.io/gehack/bode`, tagged with the branch, the commit (`sha-<short>`) and `latest`:

```sh
docker build -t bode .      # build the image locally
```

The image listens on all interfaces (`IP=0.0.0.0`), runs as an unprivileged user and keeps its database in the `/data` volume. Without `TZ`, times on tickets and print jobs are UTC. A local `docker build` compiles everything, `dx` included, so the first one takes a while. CI instead bundles on the runner, where its Rust cache keeps the compiled dependencies between runs, and only packages the result (the Dockerfile's `prebuilt` target). Outside Docker, `dx bundle --web --release` in `crates/app` produces the same: a `server` binary that serves the `public` directory next to it.

`nix build` builds the same as a Nix package (`packages.default`, program `bode`). CI pushes it to the `gehack` Cachix cache on every push to `main`. GEHACK's NixOS configuration (genix) deploys it from there.

## Wanted

Not needed for a first contest, but wanted:

- **Connection self-test** on the settings page. Saving now only checks the form, so a wrong password or contest id shows up later as an error on the balloons page. The test would report, check by check: DOMjudge reachable, credentials accepted, the user has balloon and API reader access, the contest exists, and the version has `/undone`.
- **Authenticated print-job webhook.** `POST /api/print-jobs` needs no login so cuproxy can call it; anyone who can reach Bode (a contestant, if the network allows) can post fake print jobs. Options: a shared token in the URL or a header that cuproxy's `WEBHOOKS_TO_CALL` can carry (check what cuproxy supports), or accepting only cuproxy's address.
- **HTTPS and login throttling.** Bode serves plain HTTP, so session cookies and the password at login cross the network readable (put a TLS reverse proxy in front where the network is shared), and wrong passwords aren't throttled, so use long random passwords.
- **Contest id.** It's typed by hand now. DOMjudge may pick the active contest itself when none is given; look into whether Bode can rely on that, or offer `/contests` as a choice.
- **Print-job tickets.** A setting to also print a ticket for team print jobs, once those come in through cuproxy.
- **A printer per station**, instead of one for the whole server.
- **Team names for every print job.** Look the team up in a seating service such as loom (`/api/team-info/{requesting_ip}`) when cuproxy's body has no `name`, as the Go version did, so a machine's first print isn't anonymous. See "Team names can be missing" under Print jobs in [behaviour.md](behaviour.md#print-jobs).
