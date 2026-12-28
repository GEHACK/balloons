# Behaviour in detail

The rules behind what the [README](../README.md) summarizes: logging in, tickets, print jobs and the first solve.

## Logging in

Bode has two passwords, set when it starts (`ADMIN_PASSWORD` and `RUNNER_PASSWORD`, which must differ). The **runner** password opens the balloons page: scanning, delivering and printing. The **admin** password opens everything, the settings too. Runners see no link to the settings, and the settings pages and their data answer them "not found". To get in, log out and log in again with the admin password.

A login lasts a week from the moment of logging in, survives a Bode restart and ends at **Log out**. Changing a password doesn't end logins already made: to end them all, stop Bode and run `sqlite3 bode.db 'delete from tower_sessions'`. Wrong passwords aren't throttled, so use long random ones. Only the print job webhook needs no login (see [Print jobs](#print-jobs)).

## Tickets

A ticket can show where the team sits. Bode doesn't know a seating service: the settings take a map image URL with placeholders, `{team_id}` (DOMjudge's team id) and `{location}`, such as `https://loom.example.org/api/map-image?team_id={team_id}` ([loom](https://github.com/LuukBlankenstijn/loom), a seating service, has that endpoint), and the image that URL returns (PNG, JPEG or SVG) goes on the ticket. Each map is fetched once and kept until Bode restarts. If the URL fails, takes over three seconds or returns no image, the ticket prints without a map. With the "Print a map on tickets" switch off, or without a URL (the default), tickets have no map; turning the switch off keeps the URL.

The template is `templates/balloon.typ` unless the settings hold another: the text box on the settings page is stored in SQLite and applies to the next ticket, reprints included. Bode passes the ticket's data in `sys.inputs` (the box lists the keys); Liberation Sans and `tiaoma/lib.typ` (barcodes) are available, but no uploaded images or fonts. Save compiles an example ticket (a first solve, so its banner shows in Preview and Test print) and a second one without first solve or location but with a map, and refuses a template that doesn't compile. Preview and Test print use the text as typed, saved or not. Test print waits for a ticket that is printing: the printer takes one job at a time. A saved template can still fail on a real ticket (it reads an input the example doesn't have, say): that ticket prints with the built-in template and the error goes to the server log. Saving the built-in text stores no custom template, so a newer Bode's template applies.

Automatic printing prints a ticket for a balloon Bode hasn't seen before, but only if its submission is at most five minutes old. A balloon can show up late without being a new solve: a DOMjudge setting changed (post-freeze balloons), another contest was configured, or a hidden group was shown again. Those, and solves whose judging took longer than five minutes, wait for Print on their card. Balloons held for the first solve (see below) are the exception: they print when released. So is the first solve itself, however old: judging that takes long is how a hold comes about, and the highlighted ticket shouldn't be the one that waits. The check compares DOMjudge's submit time with the Bode server's clock, so both need the right time (NTP). If Bode restarts while tickets are waiting or printing, they show as failed: check the printer, then reprint them. Bode never prints them again by itself. **Reprint all failed** on the balloons page queues every failed ticket whose balloon isn't delivered yet.

## Print jobs

Bode tracks team prints through a webhook, `POST /api/print-jobs`. It's made for cuproxy, which calls it for every print, but anything that can POST JSON can use it.

- **Request:** a flat JSON object. Bode reads the team from `name` and the machine from `requesting_ip`, falling back to the first address in `X-Forwarded-For`. Every field is optional and other fields are ignored. An invalid body still registers a job, without a team name: a print is happening either way.
- **Answer:** `{"print_job_id": "P<id>"}`. cuproxy adds the fields of the answer to its cover data, and the cover template prints this one as a barcode. Scanning it marks the job delivered.
- **No login**, unlike the rest of Bode: cuproxy sends no credentials, so anyone who can reach Bode can post a print job. Bode does refuse writes that another website sends through an admin's browser, so a page the admin visits can't change settings or wipe the contest.
- **Can be turned off** in the settings (on by default). Bode then registers nothing and answers with an empty code, so the cover gets no barcode rather than the machine's previous one, and the print job list is hidden. Jobs registered earlier come back when it's turned on again.

With cuproxy, Bode gets its own `&&` group in `WEBHOOKS_TO_CALL`, not chained after a team-lookup hook such as `info` with `|`: cuproxy drops the rest of a chain when a hook fails, and a lookup fails for machines without a seated team:

```
info;GET;https://seating.example.org/team-info/{{requesting_ip}}&&printjob;POST;http://127.0.0.1:8090/api/print-jobs
```

cuproxy keeps cover data per machine. If Bode doesn't answer, the cover prints that machine's previous code, and the new job is missing from Bode: deliver it by hand.

**Team names can be missing.** cuproxy runs `&&` groups at the same time and posts its data for the machine as the body, so Bode sees the `name` that a team-lookup hook such as `info` gave that machine on an earlier print. The first print from a machine, or any print from a machine the lookup doesn't know, registers a job without a team name: the card shows only the machine's address. The Go version looked the team up in the seating service itself; Bode doesn't.

## First solve

Bode flags the first solve of each problem: the earliest correct submission of a team that counts. Teams in a hidden or "no first solve" group don't count.

A team can submit first but be judged later, so the first balloon to show up isn't always the first solve ([DOMjudge#2810](https://github.com/DOMjudge/domjudge/issues/2810), which DOMjudge removed its first-to-solve for rather than fix). Bode therefore waits. While a counting submission for a problem is still without a final verdict and earlier than every counting correct one, all undelivered balloons of that problem from counting teams are held: they stay out of the list, so they can't be printed or scanned, and a banner on the balloon page names those problems. When nothing earlier is pending, the first solve is certain: it's stored in SQLite, flagged, and the held balloons appear together. A balloon released after the five-minute window still prints automatically, because it is a new solve that was only held. Bode remembers which balloons it held until it restarts.

A stored first solve never moves, not even after a rejudge. It's forgotten with "new contest", when the group filters change, when the server or contest id changes, or when Bode notices DOMjudge has been reset. A judging that fails without a verdict keeps its problem held until it's judged. Bode can only notice a reset through balloons it has printed or marked as seen (with automatic printing on, or because their group is hidden): it knows them by id and submit time, and a known id with another time is a new contest's balloon, which prints like any new one. With no such balloons there is nothing to compare and the first solves stay, so still click "Start a new contest" after a reset.

Each refresh, for a problem without a stored first solve, Bode reads `/submissions` and `/judgements`. The contest's account therefore needs the API reader (or jury) role, not only balloon access: with less, the refresh fails like any DOMjudge error. The correct verdict is assumed to be `AC`.
