<h1 align="center">🎈 Bode</h1>

<p align="center">
  <em>Balloons and print jobs, delivered. The messenger for ICPC-style programming events.</em>
</p>

<p align="center">
  <a href="https://github.com/GEHACK/balloons/actions/workflows/image.yml"><img alt="Docker image" src="https://github.com/GEHACK/balloons/actions/workflows/image.yml/badge.svg"></a>
  <a href="https://github.com/GEHACK/balloons/actions/workflows/cachix.yml"><img alt="Nix package" src="https://github.com/GEHACK/balloons/actions/workflows/cachix.yml/badge.svg"></a>
  <img alt="Rust" src="https://img.shields.io/badge/rust-stable-orange?logo=rust">
  <img alt="Nix flake" src="https://img.shields.io/badge/nix-flake-5277C3?logo=nixos&logoColor=white">
</p>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/screenshot-dark.png">
  <img alt="Bode's balloon page: print jobs and balloons waiting for a runner, first solves highlighted" src="docs/screenshot-light.png">
</picture>

Bode (Dutch for *messenger*) delivers balloons and print jobs at ICPC-style programming events. It replaces DOMjudge's built-in balloon tool with what that tool lacks: a **first-solve** highlight, **printed tickets** with a barcode a runner scans to mark the balloon delivered, and tracking of team **print jobs**.

## How it works

```mermaid
flowchart LR
    DJ[DOMjudge] -->|balloons, submissions, judgements| Bode
    CP[Print proxy, e.g. cuproxy] -->|POST /api/print-jobs| Bode
    Bode -->|ESC/POS ticket| Printer[Ticket printer]
    Bode <-->|live web UI| Runner[Runner's browser]
    Runner -.->|scans the barcode| Bode
    Bode -->|marks delivered| DJ
```

1. A team solves a problem. Bode sees the balloon, waits until the first solve is certain and prints a ticket.
2. A runner takes the ticket and a balloon to the team.
3. The runner scans the ticket's barcode with a barcode scanner in the scan field (or types the code). The balloon is marked delivered in DOMjudge. Print jobs work the same way, with the barcode on the cover sheet.

<img align="right" width="220" alt="An example balloon ticket: problem letter, team, location, solved problems and a barcode" src="docs/ticket.png">

A ticket shows the problem letter in large type, the team and where it sits, the problems it has solved and the barcode to scan. The first solve of a problem is printed highlighted. The picture is a ticket as printed on an 80 mm roll.

<br clear="right">

## Quick start

```sh
docker run -d -p 127.0.0.1:8090:8080 -v bode:/data -e TZ=Europe/Amsterdam \
  -e ADMIN_PASSWORD=<long random> -e RUNNER_PASSWORD=<another one> ghcr.io/gehack/bode:latest
```

Open http://localhost:8090/settings, log in with the admin password and enter the DOMjudge connection, the groups to hide and the printer. Everything is stored in the database in the `/data` volume. Without `TZ`, times on tickets and print jobs are UTC. To try it without a contest, see [docs/development.md](docs/development.md) for a local DOMjudge and a fake printer.

## Configuration

The DOMjudge connection, group filters, printer, ticket map and print jobs are set in the web UI and stored in SQLite. Only what's needed before the database opens comes from the environment (see `.env.example`):

| Variable | Default | Purpose |
| --- | --- | --- |
| `IP` | `127.0.0.1` | Listen address |
| `PORT` | `8080` | Listen port |
| `ADMIN_PASSWORD` | required | Password for everything, settings included |
| `RUNNER_PASSWORD` | required | Password for the balloons page only. Must differ from the admin password |
| `STATE_DB` | `bode.db` | SQLite file holding ticket state, print jobs and settings |

Bode refuses to start without both passwords. Runners and admins log in on a page of their own and stay logged in for a week; **Log out** in the header ends it. Bode serves plain HTTP, so on a shared network put a TLS reverse proxy in front, and have it pass the original `Host` header on (nginx: `proxy_set_header Host $http_host;`): Bode refuses the login form when `Host` and the browser's origin differ.

## Tickets

A ticket can show where the team sits: give the settings a map image URL with `{team_id}` and `{location}` placeholders, such as `https://loom.example.org/api/map-image?team_id={team_id}`. Without one, tickets have no map.

The map can come from anywhere that serves an image (PNG, JPEG or SVG) for a team. We recommend [loom](https://github.com/LuukBlankenstijn/loom), the seating service we use, which has the endpoint above.

The ticket's layout is a [Typst](https://typst.app) template you can edit on the settings page during a contest: **Preview** shows an example ticket, **Test print** sends it to the printer, **Save** makes the template live (and refuses one that doesn't compile) and **Restore default** brings back the built-in one. More in [docs/behaviour.md](docs/behaviour.md#tickets).

A new balloon prints automatically if its submission is at most five minutes old. Older ones (a changed DOMjudge setting, another contest, a hidden group shown again) wait for **Print** on their card. The check compares DOMjudge's clock with Bode's, so both need the right time (NTP).

## Print jobs

Bode can also track the prints teams send to the printer. Each print is reported to `POST /api/print-jobs` and shows up beside the balloons. The cover sheet carries a barcode; scanning it marks the print delivered.

You don't need cuproxy for this: anything that can POST JSON to that endpoint works. cuproxy is what it was made for, and we recommend it: [GEHACK/cuproxy](https://github.com/GEHACK/cuproxy), a fork of [tuupke/cuproxy](https://github.com/tuupke/cuproxy). With cuproxy, give Bode its own `&&` group in `WEBHOOKS_TO_CALL`, not chained after another hook such as `info` with `|`, which would drop it whenever that hook fails:

```
info;GET;https://seating.example.org/team-info/{{requesting_ip}}&&printjob;POST;http://127.0.0.1:8090/api/print-jobs
```

If Bode doesn't answer, the cover prints that machine's previous code and the job is missing: deliver it by hand. A machine's first print has no team name, only its address: Bode takes the name from what an earlier hook, such as `info`, gave that machine. Print jobs can be switched off in the settings. More in [docs/behaviour.md](docs/behaviour.md#print-jobs).

## First solve

Bode highlights the first solve of each problem. A team can submit first but be judged later, so while an earlier submission is still unjudged Bode holds the problem's balloons: a banner names the problem, and they appear together once the first solve is certain. Hidden and "no first solve" groups don't count. The contest's DOMjudge account needs the API reader (or jury) role besides balloon access. More in [docs/behaviour.md](docs/behaviour.md#first-solve).

## Developing

See [docs/development.md](docs/development.md): layout, dev shell, a local DOMjudge, fake printer and cuproxy, and how the image and Nix package are built.
