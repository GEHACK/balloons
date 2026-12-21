# Findings log, Bode review round 2026-12

Phase 1 output (discovery), merged from 11 lens reviews (75 raw findings, raw JSON in `findings/raw.json`) into 45 findings (F-001..F-045). H12 (CI gap) was not in any lens slice: log it as deferred in phase 2. Phase 2 added the skeptic verdict and the proposed decision (accepted list in triage.md, awaiting your approval). Raw ids like `RespCore.0` are `<agent>.<index>` into raw.json.

| id | hotspot | sev | conf | behaviour-preserving | boundary | lenses | title | skeptic | decision |
|---|---|---|---|---|---|---|---|---|---|
| F-001 | H4 | P2 | 0.76 | yes | none | 4 | Settings types: normalize-then-validate is a two-step every caller repeats | plausible | accept |
| F-002 | H2 | P2 | 0.7 | yes | none | 3 | First-solve hold/flag decision is a pure rule buried in IO (settle_first_solves) | refuted | reject |
| F-003 | H2 | P3 | 0.5 | yes | none | 1 | tracker.rs hosts a second module (DOMjudge sync pipeline) beside publishing | refuted | reject |
| F-004 | H1 | P2 | 0.62 | yes | none | 3 | First-solve invalidation rule spread over four DELETEs in store.rs | refuted | reject |
| F-005 | H11 | P3 | 0.7 | yes | none | 2 | 'Keep old print jobs on read error' written twice in Tracker | refuted | reject |
| F-006 | H11 | P2 | 0.75 | yes | none | 1 | refresh overwrites tickets/print jobs read before concurrent publishers (possible stale publish) | plausible | defer |
| F-007 | H6 | P2 | 0.6 | **NO** | none (H6 behaviour change needs explicit yes) | 3 | Printing: test_print bypasses the queue; printer settings re-read; retry loop hand-rolled | plausible | defer |
| F-008 | H7 | P2 | 0.6 | yes | none | 4 | Server functions carry settings rules that backend modules carry elsewhere (inconsistent layering) | refuted | reject |
| F-009 | H7 | P2 | 0.7 | yes | none | 1 | Ticket-template 'None means built-in' rule split over api, store and printing | plausible | accept |
| F-010 | H8 | P3 | 0.67 | yes | none | 3 | Anonymous tuples cross module and API boundaries ((bool, MapUrl), (String,String), ...) | plausible | accept |
| F-011 | H3 | P2 | 0.7 | yes | none (no schema change, stored text identical) | 2 | Stored/printed timestamp format owned by three places, read back by byte slice | refuted | reject |
| F-012 | H3 | P3 | 0.55 | yes | none | 1 | unix_now returns bare f64 and fails open; (now, window) interchangeable | refuted | reject |
| F-013 | H9 | P1 | 0.79 | yes | none | 4 | Scan lookup/outcome rules live in the ScanBox UI component; untestable | confirmed | accept |
| F-014 | H9 | P3 | 0.6 | yes | none | 1 | Other pure rules stuck in app components (text colour, failed-toast diff, view kinds) | plausible | accept |
| F-015 | none | P3 | 0.56 | yes | none (the cuproxy contract P<id> is unchanged); none (webhoo | 4 | Barcode code format: decoder in core, encoders scattered, no round trip | refuted | reject |
| F-016 | none | P2 | 0.6 | yes | none | 2 | 'Which teams a group filter affects' implemented twice (core balloon, backend first_solve) | refuted | reject |
| F-017 | H5 | P2 | 0.71 | yes | none | 4 | Seven settings forms repeat load-match-error block and save flow in one 602-line file | plausible | accept |
| F-018 | none | P3 | 0.55 | yes | none | 2 | 'At least one list stays visible' invariant enforced by hand in three files | refuted | reject |
| F-019 | none | P3 | 0.5 | yes | dependency: serde as a direct dependency of crates/app (ask  | 1 | prefs.rs hand-rolls a JS/Rust wire format | refuted | reject |
| F-020 | none | P3 | 0.55 | yes | none | 1 | Snapshot: only one of three update paths lives in core | plausible | accept |
| F-021 | none | P3 | 0.5 | yes | none | 1 | PrintJob 'show the machine once' rule split between core and two UI sites | refuted | reject |
| F-022 | none | P3 | 0.35 | yes | none | 1 | server.rs knows backend start-up choreography | refuted | reject |
| F-023 | none | P3 | 0.5 | yes | none | 2 | Balloon/print-job delivery dispatch and 270-line Balloons component | refuted | reject |
| F-024 | none | P3 | 0.6 | yes | none | 1 | Toasts::push subscribes the calling effect to every toast | confirmed | accept |
| F-025 | none | P3 | 0.7 | yes | none | 1 | Refresh interval bursts after a slow refresh (MissedTickBehavior::Burst) | plausible | defer |
| F-026 | none | P3 | 0.5 | yes | none | 1 | start_new_contest does not drain the print queue | refuted | defer |
| F-027 | H10 | P2 | 0.9 | yes | none | 1 | TEST: shared fakes in tests/common (fake DOMjudge/printer/HTTP duplicated) | plausible | accept |
| F-028 | H2 | P1 | 0.85 | yes | none | 2 | TEST: tracker ticket overlay, held set and start_new_contest untested | confirmed | accept |
| F-029 | none | P1 | 0.85 | yes | none | 1 | TEST: DOMjudge-facing Tracker/Client behaviour untested (delivery, trigger_refresh, groups, frozen) | confirmed | accept |
| F-030 | H3 | P1 | 0.9 | yes | none | 1 | TEST: auto-print window and auto_print guard only unit-tested; unix_now survives | confirmed | accept |
| F-031 | H6 | P1 | 0.8 | yes | none | 1 | TEST: printing characterization missing (check_template, test_print, failures, no-retry) | confirmed | accept |
| F-032 | none | P2 | 0.8 | yes | none | 1 | TEST: event_feed has no test | plausible | defer |
| F-033 | H3 | P2 | 0.85 | yes | none | 1 | TEST: stored time text and HH:MM never asserted (clock survivors) | confirmed | accept |
| F-034 | none | P2 | 0.75 | yes | none (a new binary test fixture, if the golden route is chos | 1 | TEST: ticket template contract and rendered pixels untested | confirmed | accept |
| F-035 | H2 | P2 | 0.8 | yes | none | 1 | TEST: first_solve decision edge cases untested | confirmed | accept |
| F-036 | H11 | P2 | 0.7 | yes | none | 1 | TEST: error paths 'log and keep old' untested | confirmed | accept |
| F-037 | none | P3 | 0.8 | yes | none | 1 | TEST: surviving-mutant triage (small real gaps vs equivalent) | plausible | accept |
| F-038 | H1 | P3 | 0.6 | yes | none | 1 | TEST: wording-coupled tests and 40-line omnibus store test guarding H1 | refuted | reject |
| F-039 | H4 | P2 | 0.85 | yes | none | 1 | TEST: core validators assert substrings, messages not pinned; MapUrl survivors | confirmed | accept |
| F-040 | none | P3 | 0.68 | yes | none | 2 | TEST: core snapshot merge/from_domjudge state and wire-type fixtures thin | plausible | accept |
| F-041 | none | P3 | 0.9 | yes | none | 1 | DOCS: print jobs named as refresh trigger; real triggers omitted | confirmed | accept |
| F-042 | none | P3 | 0.7 | yes | none | 1 | DOCS: to_print 'at most one per problem' and auto-print rule stated inconsistently | plausible | accept |
| F-043 | none | P3 | 0.75 | yes | none | 1 | DOCS: 'New contest' clears more than documented | plausible | accept |
| F-044 | none | P3 | 0.7 | yes | none | 1 | DOCS: AGENTS.md module map (first_solve 'decides holds', no clock.rs) and server.rs header | confirmed | accept |
| F-045 | none | P3 | 0.6 | yes | applied migrations are never edited (sqlx checksum); fix onl | 1 | DOCS: 'seen' rule for tickets stated narrowly (migration comment is frozen) | plausible | accept |

## Details

### F-001 Settings types: normalize-then-validate is a two-step every caller repeats

- Hotspot: H4. Severity P2, confidence 0.76. Lens members: RespCore.0, DupSrc.1, DupApp.0, Types.0. Status: **accept** (skeptic: plausible, value 3, risk low; see triage.md).
- Behaviour preserving: yes. Boundary: none.
- Files: crates/app/src/api.rs:119-145, crates/app/src/api.rs:120-146, crates/app/src/api.rs:121-146, crates/app/src/api.rs:94-145, crates/app/src/views/settings.rs:112-122, crates/app/src/views/settings.rs:114-120, crates/app/src/views/settings.rs:114-121, crates/app/src/views/settings.rs:208-218, crates/app/src/views/settings.rs:210-216, crates/app/src/views/settings.rs:210-217, crates/app/src/views/settings.rs:449-456, crates/app/src/views/settings.rs:450-455, crates/app/src/views/settings.rs:450-456, crates/backend/src/domjudge.rs:28-36, crates/backend/src/domjudge.rs:28-60, crates/backend/src/domjudge.rs:29-36, crates/backend/src/domjudge.rs:33-36, crates/core/src/map.rs:14-40, crates/core/src/map.rs:14-45, crates/core/src/map.rs:15-45, crates/core/src/settings.rs:100-132, crates/core/src/settings.rs:15-44, crates/core/src/settings.rs:16-40, crates/core/src/settings.rs:16-41, crates/core/src/settings.rs:85-124, crates/core/src/settings.rs:91-113, crates/core/src/settings.rs:92-128
- Tests covering: crates/backend/tests/domjudge_config.rs, crates/core/tests/map.rs, crates/core/tests/settings.rs

**[RespCore.0] Settings types expose a normalize-then-validate protocol that three layers each re-assemble** (responsibilities, parse-dont-validate; deep-modules (interface should hide the ordering rule); smell: Shotgun surgery / temporal coupling; P2 0.8)

- Evidence:
```
core: `PrinterSettings::validate` checks `if self.auto_print && self.address.is_empty()` (untrimmed) and `host_port()` accepts "  " as host.
ui:   `let settings = PrinterSettings{..}.normalized(); if let Err(p) = settings.validate() {..}`
api:  `let settings = settings.normalized(); settings.validate().map_err(ServerFnError::new)?;`
api:  `let url = url.normalized(); url.validate()...`   (map)
backend: `let connection = connection.normalized(); connection.validate().map_err(anyhow::Error::msg)?;`
api:  `store.set_group_filters(&filters.normalized())` (normalize only)
```
- Cost: Correctness of `validate()` silently depends on `normalized()` having run first (a blank address "  " with auto_print passes `validate()` unnormalized). Seven call sites in three layers (browser form x3, server fn x2, backend Config::from_settings) each have to remember both steps and their order; adding a fourth settings form or rule means touching all of them. Core owns the rule but not the protocol.
- Proposal: Replace the pair with one core step per type: `PrinterSettings::parse(self) -> Result<Self, String>` (and same for DomjudgeConnection, MapUrl; GroupFilters keeps infallible `normalized`), which trims then validates and returns the clean value with the identical messages. Make `normalized` private. UI and server both call `parse` once; `Config::from_settings` calls `connection.parse()`.

**[DupSrc.1] Normalize-then-validate is a protocol every caller repeats, for three settings types (H4)** (duplication, parse-dont-validate; DRY-rule-of-three; smell: Duplicated Code / Data that must be processed in a fixed order; P2 0.65)

- Evidence:
```
api.rs:123  let settings = settings.normalized();
        settings.validate().map_err(ServerFnError::new)?;
api.rs:140  let url = url.normalized(); url.validate().map_err(ServerFnError::new)?;
domjudge.rs:34  let connection = connection.normalized();
        connection.validate().map_err(anyhow::Error::msg)?;
views/settings.rs:118/214/452 (same pair again, client side)
settings.rs:29  value.trim().is_empty()   // validate() re-trims what normalized() already trimmed
```
- Cost: Three types x two sites (UI and server) = six copies of 'normalize, then validate, else show the message'. Order matters (validate on a non-normalized value accepts/rejects differently) and nothing enforces it: `Store::set_printer_settings` and `set_map_settings` accept un-normalized, un-validated values. `DomjudgeConnection::validate` carries a `.trim()` only needed because it can be called on un-normalized data, which no production caller does.
- Proposal: Introduce Parameter Object-style constructor on each type: `fn checked(self) -> Result<Self, String>` (normalize + validate, same messages) in bode-core, and have the 6 call sites call it; keep `validate`/`normalized` private. The server still enforces what the UI pre-checks (trust boundary stays). Do not add a newtype per type unless a later round wants Store to demand the checked form. Existing core tests move from `.validate()` to `.checked()` with identical message assertions.

**[DupApp.0] [H4 confirmed, refined] Settings validation is a forgettable two-step (normalized then validate), run in UI, server fn and backend, with order dependence** (duplication, parse-dont-validate, DRY-of-a-rule (rule of three: 3 types x 3 call sites); smell: Temporal coupling / shotgun surgery; P2 0.8)

- Evidence:
```
// UI (views/settings.rs)
let connection = DomjudgeConnection {..}.normalized();
if let Err(problem) = connection.validate() { toasts.error(problem); return; }
// api.rs
let settings = settings.normalized();
settings.validate().map_err(ServerFnError::new)?;
// api.rs map
let url = url.normalized(); url.validate().map_err(ServerFnError::new)?;
// backend/domjudge.rs
let connection = connection.normalized();
connection.validate().map_err(anyhow::Error::msg)?;
// core: validate() relies on normalized() having run first:
if !self.base_url.starts_with("http://") ...  // untrimmed, while the empty check uses .trim()
if self.auto_print && self.address.is_empty()   // untrimmed
```
- Cost: DomjudgeConnection, PrinterSettings and MapUrl each need the caller to remember normalized() then validate() in that order; 8 call sites (3 in UI, 3 in api.rs, 1 in Config::from_settings, plus tests) repeat the pair, and validate() gives wrong answers on un-normalized input (a URL with leading space passes the empty check but fails the scheme check). The server re-runs the same check the UI just ran (the UI step only saves a round trip; the message shown is identical). Backend Store::set_printer_settings/set_map_settings accept unvalidated values, so the invariant lives only in api.rs. PrinterSettings::validate calls host_port() to check the address, and printer.rs/printing.rs parse it again at print time. Git history (6cbde97, 9ebdfbf) shows the pair was copied per type as each setting was added, not a design choice.
- Proposal: Introduce one entry point per type in bode-core, e.g. `DomjudgeConnection::parse(self) -> Result<Self, String>`, `PrinterSettings::parse`, `MapUrl::parse` (normalize then validate, same messages) and make `normalized`/`validate` private. UI and server fn each make one call (UI keeps instant feedback, wasm shares core); Config::from_settings calls DomjudgeConnection::parse. Tests in core/tests/settings.rs and map.rs switch to parse; keep every message string unchanged. Optional follow-up: GroupFilters::normalized is only applied server-side while GroupPicker::add re-implements trim/skip-empty (group_picker.rs:34), the same rule.

**[Types.0] [H4] normalized()+validate() pair is order-dependent and repeated at six call sites; validation is not tied to the value** (types, parse-dont-validate (illegal states representable; protocol every caller must remember); smell: Temporal coupling / primitive obsession; P2 0.8)

- Evidence:
```
api.rs: `let settings = settings.normalized(); settings.validate().map_err(ServerFnError::new)?;` (same two lines for MapUrl at :140-141, in Config::from_settings at domjudge.rs:34-35, and in the three forms in views/settings.rs).
settings.rs DomjudgeConnection::validate: emptiness is checked on `value.trim()` but the scheme on the raw `self.base_url.starts_with("http://")`, so an un-normalized " https://x" is rejected while its normalized form passes. PrinterSettings::validate checks `self.address.is_empty()` on the raw string.
Store::set_printer_settings(&PrinterSettings, ..) accepts auto_print=true with an empty address: the rule lives only in api.rs.
Baseline mutant survivor: `MapUrl::normalized -> Self with Default::default()` (tests/map.rs only normalizes "  ").
```
- Cost: Every new entry point (server fn, UI form, backend helper) must remember to call normalized() before validate(); validate() is only correct on normalized input but takes any value and half-trims. The six sites are the same rule, and normalized() is so loosely coupled that a mutant replacing it with Default survives. The server functions repeat what Config::from_settings already does inside the backend (H7 layering) so settings are handled three different ways (inline in api.rs, inside backend Config, normalize-only for GroupFilters).
- Proposal: Replace the public pair by one consuming step per type: `fn into_valid(self) -> Result<Self, String>` (or TryFrom<Raw>) on DomjudgeConnection, PrinterSettings and MapUrl that trims, then validates the trimmed value, returning the normalized value or the identical user-facing message. UI forms call it for instant feedback, api.rs/Config::from_settings call it as the server-side check; make `normalized` private. Tests in core/tests/settings.rs and map.rs change from `.validate()` on raw values to `.into_valid()`; add one case with surrounding whitespace to kill the surviving mutant. Do not add a validated-wrapper type for the store (not needed).


### F-002 First-solve hold/flag decision is a pure rule buried in IO (settle_first_solves)

- Hotspot: H2. Severity P2, confidence 0.7. Lens members: RespBackend.0, RespCore.5, Concurrency.4. Status: **reject** (skeptic: refuted, value 2, risk med; see triage.md).
- Behaviour preserving: yes. Boundary: none.
- Files: crates/backend/src/first_solve.rs:1-70, crates/backend/src/first_solve.rs:35-70, crates/backend/src/first_solve.rs:43-74, crates/backend/src/printing.rs:222-243, crates/backend/src/tracker.rs:222-285, crates/backend/src/tracker.rs:254-318, crates/core/src/balloon.rs:28-36
- Tests covering: crates/backend/tests/first_solve.rs, crates/backend/tests/printing.rs, crates/backend/tests/tracker.rs, tests/auto_print.rs, tests/first_solve.rs, tests/tracker.rs (refresh, held tests ~213-309)

**[RespBackend.0] settle_first_solves mixes HTTP fetches, store writes and the hold/flag decision** (responsibilities, SRP (contest-rules actor vs DOMjudge/SQLite IO), functional core / imperative shell; smell: Long Function; P2 0.75)

- Evidence:
```
let excluded = excluded_teams(teams, filters);
if balloons.iter().any(|b| !settled.contains_key(&b.problem_id) && !excluded.contains(b.team_id.as_str())) {
    let submissions = client.fetch_submissions().await...;
    let standings = first_solves(&submissions, &judgements, &excluded)...;
    for (problem, standing) in standings { if settled.contains_key(&problem) { continue; } match standing { FirstSolve::Team(team) => { found.push(..); settled.insert(problem, team); } FirstSolve::Waiting => { waiting.insert(problem); } } }
    if !found.is_empty() { store.record_first_solves(&found, filters, client.config()).await...; }
    balloons.retain(|b| { let hold = !b.done && waiting.contains(&b.problem_id) && !excluded.contains(b.team_id.as_str()); ... });
}
for b in balloons.iter_mut() { b.first_solve = settled.get(&b.problem_id) == Some(&b.team_id); }
```
- Cost: The contest rules (a settled first solve never moves; delivered or excluded-team balloons are never held; only balloons of teams that can be first trigger the submission fetch) are rule code buried between three awaits in the tracker. They are only testable through the fake DOMjudge HTTP server in tests/tracker.rs, while tests/first_solve.rs covers only the half of the rule that already lives in first_solve.rs. The "is this team excluded" rule is applied in three places (fetch predicate, hold predicate, first_solves filter).
- Proposal: Extract Function into first_solve.rs, pure: `settle(settled: &HashMap<String,String>, standings: HashMap<String,FirstSolve>) -> Settlement { found: Vec<(String,String)>, waiting: HashSet<String> }`, plus `is_held(&Balloon, &waiting, &excluded)` and `flag_first_solves(&mut [Balloon], &settled)`, and a `needs_standings(balloons, settled, excluded)` predicate. The tracker keeps only fetch / record_first_solves / retain and calls these. Add direct pure tests in tests/first_solve.rs; keep the tracker tests as end-to-end.

**[RespCore.5] The hold/flag decision is a pure rule inside an IO function, apart from the other contest rules in first_solve.rs** (responsibilities, functional core, imperative shell; SRP by actor (contest rules vs DOMjudge IO vs store); smell: Long function / divergent change; P2 0.65)

- Evidence:
```
settle_first_solves: fetches submissions+judgements (HTTP), calls `first_solves`, then:
    balloons.retain(|b| { let hold = !b.done && waiting.contains(&b.problem_id) && !excluded.contains(b.team_id.as_str()); if hold { held.push((b.id, b.problem_label.clone())); } !hold });
  ... `store.record_first_solves(&found, filters, client.config())` ... `b.first_solve = settled.get(&b.problem_id) == Some(&b.team_id)`
```
- Cost: Contest rules are split three ways: first-solve standing in backend/first_solve.rs (tested directly), the hold/delivered/excluded rule and `Balloon.first_solve` flagging inside tracker.rs (only reachable through a fake DOMjudge), and the auto-print window half in core (`submitted_within`, unknown time = recent) and half in backend (`AUTO_PRINT_WINDOW`, `to_print`). Everything depends only on core types; first_solve.rs needs jiff, which is why it is not in core, but that does not require the decision to stay inside the HTTP function. Also `to_print`'s doc says 'At most one per problem' while the code has no such dedupe (stale since bd35152).
- Proposal: Extract Function in backend/first_solve.rs: `settle(balloons: &mut Vec<Balloon>, settled: &HashMap<String,String>, standings: HashMap<String,FirstSolve>, excluded: &HashSet<&str>) -> Settlement { found: Vec<(String,String)>, held: Vec<(u32,String)> }`, applying the first_solve flag and hold filter; `settle_first_solves` keeps only fetch/record. Fix the `to_print` doc. Do not move jiff-dependent code to core (new dependency, crosses boundary).

**[Concurrency.4] H2: settle_first_solves decides holds with a side-effecting retain after store writes; the decision can't be tested without HTTP** (concurrency, functional core, imperative shell; SRP; smell: Long function / side effects in a predicate; P2 0.7)

- Evidence:
```
let standings = first_solves(&submissions, &judgements, &excluded)?;
let mut waiting = HashSet::new(); let mut found = Vec::new();
for (problem, standing) in standings { if settled.contains_key(&problem) { continue; } match standing { Team(team) => { found.push(..); settled.insert(problem, team); } Waiting => { waiting.insert(problem); } } }
if !found.is_empty() { store.record_first_solves(&found, filters, client.config()).await?; }
balloons.retain(|b| { let hold = !b.done && waiting.contains(..) && !excluded.contains(..); if hold { held.push((b.id, b.problem_label.clone())); } !hold });
for b in balloons.iter_mut() { b.first_solve = settled.get(..) == Some(&b.team_id); }
```
- Cost: One function does a store read, up to two HTTP fetches, the first-solve decision, a store write and the hold partition, whose `retain` closure mutates `held` as a side effect. Ordering matters (record before flag; settled is mutated locally and used after record_first_solves may have wiped the rows because of a concurrent save, so that one refresh publishes flags the store has already forgotten and print_new_balloons can print a balloon of a just-hidden group from the stale filters, until the next triggered refresh). The decision logic (settled never moves, delivered/excluded never held, flag only the first solving team) is only reachable through fake DOMjudge integration tests, which is why it is the most intricate untestable-in-isolation code on the refresh path.
- Proposal: Extract Method into a pure `fn settle(balloons: Vec<Balloon>, settled: &mut HashMap<String,String>, standings: HashMap<String,FirstSolve>, excluded: &HashSet<&str>) -> Settled { shown, held: Vec<(u32,String)>, found: Vec<(String,String)> }` next to first_solve.rs (or in core) with direct unit-style integration tests; keep fetch and record_first_solves in the tracker shell. Partition with an explicit `partition`/loop instead of a mutating `retain`.


### F-003 tracker.rs hosts a second module (DOMjudge sync pipeline) beside publishing

- Hotspot: H2. Severity P3, confidence 0.5. Lens members: RespBackend.1. Status: **reject** (skeptic: refuted, value 1, risk low; see triage.md).
- Behaviour preserving: yes. Boundary: none.
- Files: crates/app/src/api.rs:105-111, crates/backend/src/tracker.rs:111-130, crates/backend/src/tracker.rs:211-363
- Tests covering: tests/auto_print.rs, tests/tracker.rs

**[RespBackend.1] tracker.rs holds a second module: the DOMjudge-to-Snapshot pipeline plus DOMjudge calls that don't use Tracker** (responsibilities, SRP (publishing state vs DOMjudge sync), feature envy; smell: Divergent Change / Feature Envy; P3 0.5)

- Evidence:
```
pub async fn refresh(store: &Store) -> (Snapshot, Vec<u32>)   // free fn
pub async fn groups(store: &Store) -> anyhow::Result<Option<Vec<Group>>>   // called by app as bode_backend::tracker::groups
pub(crate) async fn client(store: &Store) -> anyhow::Result<Option<Client>>
async fn fetch(store: &Store) -> ...   // also does store.mark_seen(&hidden) for print policy
async fn settle_first_solves(...)
// and Tracker::set_delivered builds its own client and talks to DOMjudge
```
- Cost: One file answers to two actors: the DOMjudge API shape/contest rules (refresh, fetch, settle, groups, client, set_delivered) and the in-memory publication state (watch channel, `printing` set, `held` set, print-job publishing). `groups` and `refresh` take only a Store and have nothing to do with Tracker, yet are reached as `tracker::groups`. `fetch` also owns the printing policy "hidden balloons count as seen" (a third place besides Printing::print_new_balloons and Store::set_printer_settings that decides what is `seen`). The in-flight `printing` set lives in Tracker though Printing is its only writer. Mutation survivors (Tracker::held, finish_printing, tickets, start_new_contest -> Ok(()), groups, apply_tickets) show the publisher half is weakly pinned, so any restructuring there needs characterization tests first.
- Proposal: Move Module: new `sync.rs` (name by taste) with `refresh`, `fetch`, `settle_first_solves`, `groups`, `client` and a `set_balloon_delivered(store, id, delivered)`; Tracker keeps publishing, `held`, `printing`, `start_new_contest` and delegates. Return a small `Fetched { snapshot, held_ids }` instead of the `(Snapshot, Vec<u32>)` tuple. Update tests/tracker.rs imports and api.rs. Do it after the pure-decision extraction above.


### F-004 First-solve invalidation rule spread over four DELETEs in store.rs

- Hotspot: H1. Severity P2, confidence 0.62. Lens members: RespBackend.2, DupSrc.3, Concurrency.1. Status: **reject** (skeptic: refuted, value 2, risk med; see triage.md).
- Behaviour preserving: yes. Boundary: none.
- Files: crates/backend/src/store.rs:166-203, crates/backend/src/store.rs:175-203, crates/backend/src/store.rs:204-215, crates/backend/src/store.rs:206-218, crates/backend/src/store.rs:372-385, crates/backend/src/store.rs:374-390, crates/backend/src/store.rs:374-405, crates/backend/src/store.rs:44-70, crates/backend/src/store.rs:44-72
- Tests covering: crates/backend/tests/domjudge_config.rs, crates/backend/tests/store.rs, crates/backend/tests/store.rs (a_first_solve_never_moves_and_is_forgotten_with_the_contest_or_filters, first_solves_found_before_a_save_are_not_kept, clear_contest_forgets_tickets_and_print_jobs_but_not_job_ids), crates/backend/tests/tracker.rs, tests/domjudge_config.rs, tests/store.rs (record_first_solves*, clear_contest*)

**[RespBackend.2] Rule "first solves are only valid for one (contest, filters) pair" is spread over four DELETEs in store.rs** (responsibilities, Deep modules / one owner for an invariant; DRY of a rule; smell: Shotgun Surgery; P2 0.65)

- Evidence:
```
// set_domjudge_config
let same_contest = self.domjudge_config().await?.is_some_and(|old| old.same_contest(config));
...if !same_contest { sqlx::query!("DELETE FROM first_solves")...}
// record_first_solves
let same_contest = self.domjudge_config().await?.is_some_and(|now| now.same_contest(config));
if !same_contest || self.group_filters().await? != *filters { sqlx::query!("DELETE FROM first_solves").execute(&self.pool)...}
// clear_contest: DELETE FROM first_solves, tickets, print_jobs
// set_group_filters: if changed { DELETE FROM first_solves }
```
- Cost: The invalidation key (server+contest, group filters) is encoded three times: on save of the connection, on save of the filters, and again as a stale-write check in record_first_solves. The `same_contest` lookup is copied verbatim twice. If a new input ever changes who can be a first solve, three methods must be found and edited, and forgetting record_first_solves reintroduces the already-fixed race (commit 2103891). set_domjudge_config and set_group_filters also read the old value outside their transaction.
- Proposal: Extract Method: private `forget_first_solves(conn: &mut SqliteConnection)` used by all four sites, and private `async fn stored_contest_is(&self, config) -> bool` for the duplicated `is_some_and(same_contest)`. Document once, on the Store, the invalidation rule and that record_first_solves re-validates. Optionally read the old config/filters inside the transaction. Do not change the commit-then-recheck ordering of record_first_solves (tests/store.rs 240-275 pin it).

**[DupSrc.3] 'Forget first solves' (H1): the DELETE is four copies, but the real duplicated rule is the invalidation decision, made three different ways** (duplication, DRY of a rule (not of text); smell: Shotgun Surgery; P3 0.6)

- Evidence:
```
set_domjudge_config:  let same_contest = self.domjudge_config().await?.is_some_and(|old| old.same_contest(config)); ... if !same_contest { DELETE FROM first_solves }
set_group_filters:   let changed = self.group_filters().await? != *new_filters; ... if changed { DELETE FROM first_solves }
record_first_solves: if !same_contest || self.group_filters().await? != *filters { DELETE FROM first_solves }   // pool, after commit
clear_contest:       DELETE FROM first_solves   // unconditional, in tx
```
- Cost: Confirmed but smaller than the hotspot suggests: the `DELETE` statement itself is one line each and git history (2103891) shows record_first_solves was added later as the race guard on purpose. The cost is that 'first solves are valid for (contest, group filters)' is only stated in doc comments; a new input to first-solve decisions (e.g. a third filter, a time zone) must be remembered in three conditionals. record_first_solves' 'same contest and same filters' check mirrors the two writers' 'did it change' checks in inverse.
- Proposal: Extract Method: private `async fn forget_first_solves(db: impl SqliteExecutor<'_>)` for the statement (works for pool and tx), and a private `fn first_solves_valid_for(old: Option<&Config>, old_filters: &GroupFilters, config: &Config, filters: &GroupFilters) -> bool` used by record_first_solves and by the two setters, so the (contest, filters) key lives once. Keep record_first_solves' post-commit check and tx structure as is.

**[Concurrency.1] H1: record_first_solves repairs a stale write after committing it; a failed repair leaves wrong first solves** (concurrency, make the check and the write atomic; one source of truth for the invalidation rule; smell: Shotgun surgery / non-atomic compensation; P3 0.6)

- Evidence:
```
record_first_solves:
  let mut tx = self.pool.begin().await?;
  for .. { INSERT INTO first_solves .. ON CONFLICT DO NOTHING }
  tx.commit().await?;
  let same_contest = self.domjudge_config().await?.is_some_and(|now| now.same_contest(config));
  if !same_contest || self.group_filters().await? != *filters {
      sqlx::query!("DELETE FROM first_solves").execute(&self.pool).await?;
  }
set_group_filters: let changed = self.group_filters().await? != *new_filters;  // read before begin()
set_domjudge_config: let same_contest = self.domjudge_config().await?...      // read before begin()
```
- Cost: I traced the interleavings and the current logic is correct against saves, because refreshes are serialized and a save either lands before the check (then it deletes) or after (its own tx deletes). So H1 holds only partly: the race handling is sound, but it is a commit-then-verify-then-compensate dance: for the window between commit and DELETE the wrong-contest/old-filter solves are durable, and if the DELETE (or either re-read) fails, record_first_solves returns Err with the stale rows committed. The next refresh reads them as `settled`, and 'a settled first solve never moves' (settle_first_solves) makes them permanent: wrong first_solve flags/hold decisions for the new contest until the operator clears. The same 'read old state outside the tx, decide, then write' appears in set_domjudge_config and set_group_filters, so the invalidation rule lives in four places with three different shapes and the invariant is only in a doc comment. No test covers the compensation path (store.rs/tracker.rs tests save then refresh sequentially).
- Proposal: Do the check inside the insert transaction: the first statement (INSERT) takes SQLite's write lock, so config and filters read afterwards in the same tx are stable; on mismatch `DELETE FROM first_solves` in that tx (or skip the inserts) and commit once. Add a private `forget_first_solves(&mut tx)` used by the four sites (the H1 refactor) and move the `changed`/`same_contest` reads of the two save methods after their first write or use `begin_with("BEGIN IMMEDIATE")` if sqlx's version supports it (verify before relying on it). No schema or dependency change.


### F-005 'Keep old print jobs on read error' written twice in Tracker

- Hotspot: H11. Severity P3, confidence 0.7. Lens members: RespBackend.3, DupSrc.5. Status: **reject** (skeptic: refuted, value 1, risk low; see triage.md).
- Behaviour preserving: yes. Boundary: none.
- Files: crates/backend/src/tracker.rs:160-173, crates/backend/src/tracker.rs:162-182, crates/backend/src/tracker.rs:85-92, crates/backend/src/tracker.rs:86-97
- Tests covering: crates/backend/tests/print_jobs.rs, crates/backend/tests/tracker.rs, tests/print_jobs.rs, tests/tracker.rs

**[RespBackend.3] "Keep the published print jobs when the read fails" is written twice in Tracker** (responsibilities, DRY of a rule, deep module (one error policy for print-job reads); smell: Duplicated Code; P3 0.8)

- Evidence:
```
// run
new.print_jobs = match self.print_jobs().await {
    Ok(jobs) => jobs,
    Err(e) => { eprintln!("reading print jobs: {e:#}"); self.sender.borrow().print_jobs.clone() }
};
// publish_print_jobs
match self.print_jobs().await {
    Ok(jobs) => { self.sender.send_if_modified(|current| { let changed = current.print_jobs != jobs; current.print_jobs = jobs; changed }); }
    Err(e) => eprintln!("reading print jobs: {e:#}"),
}
```
- Cost: Same rule (on a read error keep what is published, log with the same text) in two shapes; changing the log or fallback means two edits. `tickets()` next to it has a different policy (empty map, `{e}` not `{e:#}`), so a reader cannot tell which is intentional.
- Proposal: Extract Method: `async fn print_jobs_or_published(&self) -> Option<Vec<PrintJob>>` that logs and falls back to `self.sender.borrow().print_jobs.clone()`. `run` assigns it; `publish_print_jobs` becomes a send_if_modified that sets it (falling back yields changed == false, same as today).

**[DupSrc.5] Print-job read/log/keep-old handling written twice in Tracker (H11)** (duplication, DRY of a rule; smell: Duplicated Code; P3 0.6)

- Evidence:
```
run():  new.print_jobs = match self.print_jobs().await { Ok(jobs) => jobs, Err(e) => { eprintln!("reading print jobs: {e:#}"); self.sender.borrow().print_jobs.clone() } };
publish_print_jobs():  match self.print_jobs().await { Ok(jobs) => { send_if_modified(|c| { let changed = c.print_jobs != jobs; c.print_jobs = jobs; changed }) } Err(e) => eprintln!("reading print jobs: {e:#}") }
```
- Cost: Confirmed, with the nuance that the two keep the old jobs by different mechanisms (run copies the published jobs into `new`; publish does nothing). Same message and same intent ('a DB error must not blank the print jobs'), so a change to either (e.g. surfacing the error in the snapshot) must be made twice. Baseline survivor `publish_print_jobs != -> ==` shows the publish path is weakly tested.
- Proposal: Extract Method `async fn current_print_jobs(&self) -> Option<Vec<PrintJob>>` that reads the store, logs on error and falls back to the already published jobs. run() assigns it; publish_print_jobs() uses `send_if_modified(|c| { let changed = c.print_jobs != jobs; c.print_jobs = jobs; changed })` (a fallback value compares equal, so it is a no-op as today). Add a test for publish_print_jobs reporting no change when nothing changed to kill the survivor.


### F-006 refresh overwrites tickets/print jobs read before concurrent publishers (possible stale publish)

- Hotspot: H11. Severity P2, confidence 0.75. Lens members: Concurrency.0. Status: **defer** (skeptic: plausible, value 2, risk med; see triage.md).
- Behaviour preserving: yes. Boundary: none.
- Files: crates/backend/src/print_jobs.rs:68-120, crates/backend/src/tracker.rs:154-195, crates/backend/src/tracker.rs:78-100
- Tests covering: crates/backend/tests/print_jobs.rs, crates/backend/tests/printing.rs, crates/backend/tests/tracker.rs

**[Concurrency.0] H11: refresh overwrites tickets and print jobs with values read before concurrent publishers; the two 'keep previous on error' rules differ** (concurrency, single writer / atomic read-modify-publish; DRY of one rule (store state overlaid on the snapshot, previous value kept on error); smell: Duplicated code + lost update; P2 0.75)

- Evidence:
```
run():
  let (mut new, held) = refresh(&self.store).await;
  apply_tickets(&mut new.balloons, &self.tickets().await);
  new.print_jobs = match self.print_jobs().await {
      Ok(jobs) => jobs,
      Err(e) => { eprintln!(..); self.sender.borrow().print_jobs.clone() } };
  self.sender.send_if_modified(|current| current.merge(new));
publish_print_jobs():
  match self.print_jobs().await { Ok(jobs) => send_if_modified(.. current.print_jobs = jobs ..), Err(e) => eprintln!(..) }
tickets(): store.tickets().await.unwrap_or_else(|e| { eprintln!(..); HashMap::new() })
```
- Cost: Three publishers (run, publish_print_jobs from the webhook/toggle/deliver, finish_printing/start_printing) each do 'async read from SQLite, then publish', with no ordering between them; the refresh holds `refreshing`, the others don't. Interleaving 1: run reads print_jobs (no job J) -> webhook add_print_job(J) + publish_print_jobs sends [J] -> run's merge sets print_jobs back to the list without J; J is invisible until the next tick (publish does not trigger a refresh), so a runner can't scan a cover sheet for ~5 s. Same with set_enabled(false) followed by a stale Some(jobs). Interleaving 2 (tickets): run's store.tickets() read happens before record_printed, then finish_printing removes the id from `printing` and publishes Printed, then run reads the `printing` set (id gone) and merges the stale NotPrinted over it; or start_printing publishes Printing after run's read and the merge erases it. Error paths also disagree: print_jobs keeps the previous value, but a tickets() error substitutes an empty map, and because new.balloons are fresh that flips every printed ticket to NotPrinted in the UI (Print buttons reappear). The tickets and print_jobs mutants (tracker.rs:155,186,166) all survive, so none of this is pinned.
- Proposal: Extract one `Tracker::overlay_store_state(&self)` used by run, finish_printing and publish_print_jobs: under a new short `publish: tokio::sync::Mutex<()>` (not `refreshing`, which is held across network calls) read tickets and print jobs, keep the previous value of each on error, and overlay the in-memory `printing` set inside the send_if_modified closure (sync std lock, taken after the watch lock, never held while sending). run then only builds the DOMjudge part of the snapshot. Pure interface change: methods keep their signatures.


### F-007 Printing: test_print bypasses the queue; printer settings re-read; retry loop hand-rolled

- Hotspot: H6. Severity P2, confidence 0.6. Lens members: RespBackend.4, Concurrency.2, DupSrc.4. Status: **defer** (skeptic: plausible, value 2, risk low; see triage.md).
- Behaviour preserving: NO, needs approval. Boundary: none (H6 behaviour change needs explicit yes).
- Files: crates/backend/src/printing.rs:155-190, crates/backend/src/printing.rs:155-193, crates/backend/src/printing.rs:168-190, crates/backend/src/printing.rs:195-222, crates/backend/src/printing.rs:196-212, crates/backend/src/printing.rs:92-130, crates/backend/src/printing.rs:92-131, crates/backend/src/printing.rs:96-132
- Tests covering: crates/backend/tests/auto_print.rs, crates/backend/tests/printer.rs, crates/backend/tests/printing.rs, tests/auto_print.rs, tests/printer.rs, tests/printing.rs

**[RespBackend.4] Printing: test_print races the queue, and the printer settings read / send-with-retry are spread over the module** (responsibilities, SRP (queue policy vs printer IO), deep modules; smell: Long Function / Duplicated Code; P2 0.6)

- Evidence:
```
// shortcut: bypasses the queue, so it can race a ticket being printed; ...
pub async fn test_print(&self, template: String) -> anyhow::Result<()> {
    let png = self.check_template(template).await?;          // reads printer_settings (width)
    let settings = self.store.printer_settings().await.context("reading the printer settings")?;  // reads again
    self.send(&settings, &Arc::new(png)).await
}
// print_with_retries also reads settings + host_port check + prepares ticket + map + template + render + retry loop; print_new_balloons reads them a 4th time with its own eprintln
```
- Cost: H6 confirmed: `run` is the only serialiser (one ticket at a time) but `send` is also called directly by test_print, so an operator test print can open a second connection to the printer mid-ticket. `print_with_retries` (~40 lines) interleaves preparing (snapshot lookup, settings, map, template), rendering and the hand-rolled retry loop, and printer_settings is fetched with three different error contexts. Mutants test_print -> Ok(()), check_template, Printing::map survive: this area has no direct tests. Refinement: routing test prints through the queue is not a small change, because the queue item is a balloon id gated by tracker.start_printing (balloon must be in the snapshot); a sample ticket has neither.
- Proposal: Behaviour-preserving part: Extract Method `printer_settings(&self)` (one context string) for the three read sites, and split print_with_retries into `render_ticket(balloon_id) -> (PrinterSettings, Arc<Vec<u8>>)` and a generic `retry(delays, || send)` helper, keeping test_print single-shot. Behaviour-changing part (needs operator approval): serialise all printer access with one `tokio::sync::Mutex<()>` taken inside `send` (smaller than a queue item enum for samples), so a test print waits for the current ticket instead of racing it. Add tests that kill the test_print/check_template survivors first.

**[Concurrency.2] H6: test_print opens a second printer connection while the queue may be printing; serialise with a send lock instead of a queue change** (concurrency, serialise access to a single-connection resource; deep module owning the printer; smell: Known shortcut / bypassed queue; P2 0.65)

- Evidence:
```
// shortcut: bypasses the queue, so it can race a ticket being printed; route it through the queue if printers garble concurrent jobs.
pub async fn test_print(&self, template: String) -> anyhow::Result<()> {
    let png = self.check_template(template).await?;
    let settings = self.store.printer_settings().await...;
    self.send(&settings, &Arc::new(png)).await
}
async fn send(&self, settings, png) { spawn_blocking(move || print_png(&settings, &png)).await? }
```
- Cost: Interleaving: the worker is in `send` for a balloon ticket (a TCP connection to the ESC/POS printer, which usually accepts one client) while the operator presses Test print in settings: the second connect blocks or fails within the 5 s TIMEOUT (test shows an error, or the ticket's attempt fails and burns one of its 3 retries), or both byte streams reach the printer and garble. The `send` call site is also the only place that touches the printer, so the invariant 'one connection at a time' is not stated anywhere.
- Proposal: Add a `printer: tokio::sync::Mutex<()>` field to Printing and hold it inside `send` (around the spawn_blocking). Both the queue worker and test_print then take turns without moving test prints through the queue, so no operator-visible queue behaviour changes (a test print may wait for the ticket in flight). This avoids the H6 behaviour change that needs approval; the retry sleeps stay outside the lock. Update the shortcut comment.

**[DupSrc.4] Printer settings read four times in printing.rs, and test_print reads them twice (H6 duplication part)** (duplication, DRY of a rule; shallow wrapper; smell: Duplicated Code / Middle Man; P3 0.55)

- Evidence:
```
printing.rs:100  .printer_settings().await.context("reading the printer settings")?;   // print_with_retries
printing.rs:160  .printer_settings().await.context("reading the printer settings")?.width_dots;   // check_template
printing.rs:175  .printer_settings().await.context("reading the printer settings")?;   // test_print, after check_template already read it
printing.rs:204  Err(e) => eprintln!("reading the printer settings: {e}");   // print_new_balloons
async fn send(&self, settings: &bode_core::settings::PrinterSettings, png: &Arc<Vec<u8>>) { let (settings, png) = (settings.clone(), png.clone()); spawn_blocking(move || print_png(&settings, &png)).await? }
```
- Cost: `test_print` = `check_template` (read settings, render) + read settings again + send, so a settings save between the two renders for one width and prints with another address. The same context string is spelled three times, and `send` is a pass-through whose only job is clone-into-spawn_blocking (and which names `bode_core::settings::PrinterSettings` by full path). The retry loop's only caller is print_with_retries, so there is no second copy to unify, just an inlined three-step function.
- Proposal: Extract a private `Printing::printer_settings(&self)` carrying the context once, and make test_print render via a private `render_sample(template, &settings)` so it reads settings once; check_template becomes read-settings + render_sample. Leave `send` and the retry loop alone unless the queue refactor (behaviour change, needs approval) lands. Do not split print_with_retries for the sake of it.


### F-008 Server functions carry settings rules that backend modules carry elsewhere (inconsistent layering)

- Hotspot: H7. Severity P2, confidence 0.6. Lens members: RespApp.0, DupApp.1, RespBackend.5, RespBackend.7. Status: **reject** (skeptic: refuted, value 2, risk med; see triage.md).
- Behaviour preserving: yes. Boundary: none.
- Files: crates/app/src/api.rs:100-190, crates/app/src/api.rs:117-136, crates/app/src/api.rs:131-146, crates/app/src/api.rs:149-195, crates/app/src/api.rs:57-128, crates/app/src/api.rs:69-92, crates/app/src/api.rs:94-103, crates/backend/src/domjudge.rs:19-85, crates/backend/src/domjudge.rs:26-54, crates/backend/src/print_jobs.rs:100-125, crates/backend/src/printing.rs:155-181, crates/backend/src/store.rs:111-130, crates/backend/src/store.rs:3
- Tests covering: crates/backend/tests/domjudge_config.rs, crates/backend/tests/print_jobs.rs, crates/backend/tests/store.rs, tests/domjudge_config.rs, tests/store.rs, tests/store.rs (printer settings, mark_seen), tests/ticket.rs

**[RespApp.0] [H7] Server functions hold settings rules (normalize/validate/trigger/merge) that backend modules hold for other settings** (responsibilities, layering / SRP by actor (transport vs. contest rules), deep-modules; smell: Feature Envy + Inconsistent layering (Shotgun Surgery risk); P2 0.8)

- Evidence:
```
api.rs, set_printer_settings:
    let settings = settings.normalized();
    settings.validate().map_err(ServerFnError::new)?;
    let ids: Vec<u32> = tracker.snapshot().balloons.iter().map(|b| b.id).collect();
    store.set_printer_settings(&settings, &ids).await.map_err(server_error)
set_map_settings: url.normalized(); url.validate()...; store.set_map_settings(enabled, &url)
set_group_filters: store.set_group_filters(&filters.normalized())...; tracker.trigger_refresh();
set_domjudge_connection: store.domjudge_config() -> Config::from_settings(..) -> store.set_domjudge_config(&config) -> tracker.trigger_refresh();
vs. set_print_jobs_enabled / set_print_job_delivered: one call, bode_backend::print_jobs::set_enabled(&store,&tracker,..)
```
- Cost: The rule "normalize and validate before the Store sees it, then tell the tracker" is enforced by hand in four server functions (validate in api for printer/map, inside backend Config::from_settings for DOMjudge, not at all for filters, trigger_refresh only for two of them). api.rs is the only caller, but a webhook, test or second UI would have to copy it; and none of it is reachable from backend tests (backend/tests/domjudge_config.rs covers only Config::from_settings), the app crate has no tests, so printer/map/filter boundary behaviour is unprotected. printer settings also reach into the tracker snapshot in the transport layer to pass `shown` ids to the store.
- Proposal: Extract Function into a backend module mirroring print_jobs.rs (e.g. `settings.rs`): `save_domjudge_connection(store, tracker, connection, password)`, `save_group_filters(store, tracker, filters)`, `save_printer(store, tracker, settings)` (reads the shown ids itself), `save_map(store, enabled, url)`. Each normalizes, validates (messages unchanged: Error::msg then `{:#}` yields the same text as ServerFnError::new(String)), stores, notifies. Server functions shrink to extract -> call -> `map_err(server_error)`, exactly like set_print_jobs_enabled. Add backend integration tests via common::fresh_store().

**[DupApp.1] [H7 confirmed, refined] api.rs server functions hold backend rules that no test can reach** (duplication, consistent layering, deep modules; smell: Feature envy / inconsistent abstraction level; P2 0.7)

- Evidence:
```
// delegates in one call:
bode_backend::print_jobs::set_enabled(&store, &tracker, enabled).await.map_err(server_error)
// holds rules inline:
let ids: Vec<u32> = tracker.snapshot().balloons.iter().map(|b| b.id).collect();
store.set_printer_settings(&settings, &ids)
...
if template.trim().is_empty() { return Err(ServerFnError::new("The template is empty. ...")); }
printing.check_template(template.clone()).await.map_err(server_error)?;
store.set_ticket_template((template != DEFAULT_TEMPLATE).then_some(template.as_str()))
...
store.set_domjudge_config(&config)...; tracker.trigger_refresh();  // same pair again in set_group_filters
```
- Cost: Of ~20 server functions, 8 are one-line delegations (print_jobs::set_delivered/set_enabled, tracker.*) and 6 contain domain rules: 'built-in template is stored as NULL', 'empty template refused', 'printer settings validated then stored together with the shown balloon ids', 'store config then trigger_refresh' (twice), base64 data URL. The app crate has no tests and backend tests only drive Store directly, so these rules are unexercised (backend/tests/store.rs only checks set_ticket_template(Some("x"))). Error mapping is also inconsistent: validate() errors use ServerFnError::new, everything else server_error. The only thing that stops invalid PrinterSettings reaching the DB is api.rs, a layer above the store.
- Proposal: Extract Function into `bode_backend::settings` (mirroring print_jobs.rs): `save_printer(&Store,&Tracker,PrinterSettings)`, `save_map(&Store,MapUrl,enabled)`, `save_group_filters(&Store,&Tracker,..)`, `save_domjudge(&Store,&Tracker,conn,password)`, `save_ticket_template(&Store,&Printing,String)`, `ticket_template(&Store) -> (String,String)`; each returns anyhow::Result and calls the core parse step from the H4 finding. Server fns become extract, one call, `.map_err(server_error)`. Keeps messages identical; backend tests can then pin the NULL-when-default and empty-template rules. Do after the H4 parse step.

**[RespBackend.5] Settings rules live in api.rs (untested, UI crate) while print_jobs.rs and Config::from_settings show the backend pattern** (responsibilities, Layering / feature envy; deep modules; smell: Feature Envy / Inconsistent layering; P2 0.55)

- Evidence:
```
// api.rs set_ticket_template
if template.trim().is_empty() { return Err(.."The template is empty. Use Restore default...") }
printing.check_template(template.clone()).await...;
store.set_ticket_template((template != DEFAULT_TEMPLATE).then_some(template.as_str()))...
// api.rs set_printer_settings
let ids: Vec<u32> = tracker.snapshot().balloons.iter().map(|b| b.id).collect();
store.set_printer_settings(&settings, &ids)...
// store.rs
pub async fn set_printer_settings(&self, settings: &PrinterSettings, shown: &[u32])
```
- Cost: Rules about the ticket template (empty refused, must compile, built-in text stored as None, unset shown as DEFAULT_TEMPLATE) sit in a crate with no tests, next to Printing which already owns check_template and the Renderer. Store::set_printer_settings only works if the caller remembers to pass the snapshot's ids; forget and turning auto-print on prints the whole backlog. Meanwhile print_jobs::set_enabled and Config::from_settings (tests/domjudge_config.rs) show the backend-owned pattern, so there are two conventions.
- Proposal: Move Method: `Printing::set_ticket_template(template)` and `Printing::ticket_template() -> (current, default)` in backend; `Tracker`/`Printing::set_printer_settings(settings)` that takes the shown ids from its own tracker snapshot, then call `store.set_printer_settings`. api.rs functions shrink to extract, call, map_error. Cover with backend tests using fresh_store. (Frontend lens owns the api.rs side of H7.)

**[RespBackend.7] domjudge::Config serves two actors: the HTTP client and the settings-page save rules, and Store depends on the client module** (responsibilities, SRP / layering; smell: Divergent Change; P3 0.35)

- Evidence:
```
// domjudge.rs
pub struct Config { base_url, user, password, contest_id }
impl Config { pub fn from_settings(connection, password, current) ... "Enter the password again when you change the URL or username." ; pub fn same_contest(..); pub fn connection(&self) -> DomjudgeConnection }
// store.rs
use crate::domjudge::Config;
```
- Cost: The persisted-connection type, the password-merge rule from the settings UI and the DOMjudge REST client all change for different reasons but share one file; the storage layer imports from the client module. Cost is small today (195-line file), so this is only worth doing together with a Store-invalidation cleanup.
- Proposal: Move Module: put `Config` (+ from_settings, same_contest, connection, Debug) into `config.rs` and `use` it from domjudge.rs and store.rs; callers (app api.rs, tests) change import path. No logic change.


### F-009 Ticket-template 'None means built-in' rule split over api, store and printing

- Hotspot: H7. Severity P2, confidence 0.7. Lens members: RespApp.1. Status: **accept** (skeptic: plausible, value 2, risk low; see triage.md).
- Behaviour preserving: yes. Boundary: none.
- Files: crates/app/src/api.rs:148-190, crates/backend/src/printing.rs:105-167, crates/backend/src/store.rs:89-101
- Tests covering: crates/backend/tests/printer.rs (indirect, render only)

**[RespApp.1] [H7] The ticket-template 'None means built-in' rule is split between two server functions and Printing** (responsibilities, information hiding / deep modules, one actor per rule; smell: Feature Envy, Data Clump ((String, String) crossing the API); P2 0.7)

- Evidence:
```
ticket_template(): Ok((current.unwrap_or_else(|| DEFAULT_TEMPLATE.to_string()), DEFAULT_TEMPLATE.to_string()))
set_ticket_template(): if template.trim().is_empty() { return Err(ServerFnError::new("The template is empty. ...")) }
    printing.check_template(template.clone()).await.map_err(server_error)?;
    store.set_ticket_template((template != DEFAULT_TEMPLATE).then_some(template.as_str()))
printing.rs print_with_retries: renderer.render(&ticket, width, template.as_deref())  // None -> builtin
```
- Cost: Who knows what 'no custom template' means: Store stores NULL, api.rs getter substitutes DEFAULT_TEMPLATE, api.rs setter maps DEFAULT_TEMPLATE back to NULL, and Printing renders `None` as built-in. A change (e.g. normalising line endings before comparing with the default, or a second built-in) touches api, store and printing. The empty check, compile check and default-collapse are never tested because they live in the transport layer.
- Proposal: Move Method to Printing (it already owns check_template, test_print, the renderer and the store): `Printing::template() -> TicketTemplate { current, default }` (named struct instead of the tuple) and `Printing::save_template(text)` (empty check, compile check, default-to-None). api.rs keeps only base64/data-URL encoding in preview_ticket, which is a legitimate transport concern. Test in backend/tests with a fake printer-free renderer path (check_template needs no printer).


### F-010 Anonymous tuples cross module and API boundaries ((bool, MapUrl), (String,String), ...)

- Hotspot: H8. Severity P3, confidence 0.67. Lens members: Types.3, RespBackend.6, Frontend.6. Status: **accept** (skeptic: plausible, value 2, risk low; see triage.md).
- Behaviour preserving: yes. Boundary: none.
- Files: crates/app/src/api.rs:131-146, crates/app/src/api.rs:149-157, crates/app/src/api.rs:151-176, crates/app/src/views/settings.rs:48-61, crates/app/src/views/settings.rs:55-60, crates/backend/src/printing.rs:133-147, crates/backend/src/printing.rs:134-143, crates/backend/src/store.rs:176-184, crates/backend/src/store.rs:190-217, crates/backend/src/store.rs:73-87, crates/backend/src/store.rs:73-88, crates/backend/src/tracker.rs:254-262, crates/backend/src/tracker.rs:292-298, crates/core/src/settings.rs:114-128
- Tests covering: crates/backend/tests/maps.rs, crates/backend/tests/store.rs (maps_start_on_without_a_url_and_round_trip), crates/backend/tests/tracker.rs, crates/core/tests/map.rs, crates/core/tests/settings.rs (printer_address_gets_the_default_port), tests/maps.rs, tests/store.rs:55-72

**[Types.3] [H8] Anonymous tuples cross module and API boundaries: (bool, MapUrl), (String, u16), (String, String), (u32, String)** (types, data clump / name the concept; make positional ambiguity impossible; smell: Data clump, primitive obsession; P3 0.7)

- Evidence:
```
store.rs: `pub async fn map_settings(&self) -> Result<(bool, MapUrl), sqlx::Error>` and `set_map_settings(&self, enabled: bool, url: &MapUrl)`; api.rs `map_settings() -> Result<(bool, MapUrl), ServerFnError>` and `set_map_settings(enabled: bool, url: MapUrl)`; printing.rs `match self.store.map_settings().await { Ok((true, template)) => template, Ok((false, _)) => return None, ..}` then `template.for_team(..)?`.
api.rs `ticket_template() -> Result<(String, String), ServerFnError>` (current, default); store.rs `record_first_solves(&self, solves: &[(String, String)], ..)` doc: `(problem id, team id)`; core `host_port(&self) -> Result<(String, u16), String>` (re-parsed in validate, printing.rs:105 and printer.rs:17).
```
- Cost: Two `String`s in a tuple (template current/default; problem id/team id) can be swapped without a compile error, and both ends of each boundary have to know the order from a doc comment. The map `enabled && !url.is_empty()` rule is split: `enabled` is checked in printing.rs via a tuple pattern, emptiness inside MapUrl::for_team; a third state (enabled with empty URL) is only meaningful because of that split. printing.rs:`map` also has surviving mutants (`Printing::map -> None/Some(vec![])`).
- Proposal: Introduce `bode_core::map::MapSettings { enabled: bool, url: MapUrl }` with `fn url_for_team(&self, team_id, location) -> Option<String>` returning None when disabled or empty; use it in Store::{map_settings,set_map_settings(&MapSettings)}, the server fns, MapForm (props are already `enabled`, `url`) and printing.rs, deleting the tuple match. Likewise `struct TicketTemplate { current, default }` for the server fn result (core, wasm-safe), `struct PrinterAddress { host, port }` from `host_port()` (the stored `address` text stays as typed, only the parse result gets a type), and pass `record_first_solves` a `HashMap<String,String>` (same type `first_solves()` returns) instead of a slice of pairs. Do the MapSettings part first; the others are optional.

**[RespBackend.6] map_settings returns an anonymous (bool, MapUrl) tuple that crosses Store, Printing and the API** (responsibilities, Rust API guidelines / named concepts; smell: Data Clump; P3 0.7)

- Evidence:
```
pub async fn map_settings(&self) -> Result<(bool, MapUrl), sqlx::Error>
pub async fn set_map_settings(&self, enabled: bool, url: &MapUrl)
// printing.rs
let template = match self.store.map_settings().await { Ok((true, template)) => template, Ok((false, _)) => return None, ...
```
- Cost: H8 confirmed: the pair is positional in a Store getter, a setter taking two loose args, a server fn and tests (`(false, url)`), so `(true, template)` reads as a match on a bool. A struct would also give H4's normalized/validate step a home.
- Proposal: Introduce Parameter Object `MapSettings { enabled: bool, url: MapUrl }` in bode-core (serde, wasm-safe); change `Store::map_settings/set_map_settings`, `api::map_settings/set_map_settings`, Printing::map, views and tests/store.rs to it. Wire format of the server function changes shape internally only.

**[Frontend.6] Positional tuples cross the server-function boundary and are destructured in forms** (dioxus-frontend, data clump, parse-dont-validate; smell: Data Clump / primitive obsession; P3 0.6)

- Evidence:
```
pub async fn ticket_template() -> Result<(String, String), ServerFnError>  // (current, default)
pub async fn map_settings() -> Result<(bool, MapUrl), ServerFnError>
...
Some(Ok((current, default))) => rsx! { TicketTemplateForm { current, default } },
Some(Ok((enabled, url))) => rsx! { MapForm { enabled, url } },
```
- Cost: `(String, String)` has two same-typed fields, so swapping current and default type-checks and would make Restore default restore the wrong text. The tuple meaning is documented only in a doc comment. This is the app-side half of H8 (the map tuple).
- Proposal: Introduce Parameter Object: `TicketTemplate { current, default }` and `MapSettings { enabled, url }` structs in bode-core (the latter is H8). The forms take the struct as props. Wire format changes only between this app's own client and server, which are built together.


### F-011 Stored/printed timestamp format owned by three places, read back by byte slice

- Hotspot: H3. Severity P2, confidence 0.7. Lens members: DupSrc.0, Types.1. Status: **reject** (skeptic: refuted, value 1, risk low; see triage.md).
- Behaviour preserving: yes. Boundary: none (no schema change, stored text identical).
- Files: crates/backend/src/clock.rs:1-6, crates/backend/src/print_jobs.rs:84-90, crates/backend/src/print_jobs.rs:84-92, crates/backend/src/printing.rs:106-106, crates/backend/src/printing.rs:112-114, crates/backend/src/printing.rs:63-78, crates/backend/src/printing.rs:70-80, crates/backend/src/store.rs:148-152, crates/backend/src/store.rs:249-262, crates/backend/src/store.rs:294-300, crates/backend/src/store.rs:325-331, crates/backend/src/store.rs:405-411, crates/backend/src/store.rs:407-410, crates/core/src/balloon.rs:38-44, crates/core/src/print_job.rs:11-12
- Tests covering: crates/backend/tests/auto_print.rs, crates/backend/tests/print_jobs.rs, crates/backend/tests/printing.rs, crates/backend/tests/store.rs (record_printed, add_print_job, print_jobs), crates/backend/tests/store.rs (tickets_record_prints_and_failures)

**[DupSrc.0] Stored-timestamp format is written in two modules and read by a slice in a third (H3)** (duplication, one source of truth for a rule (DRY of knowledge); primitive obsession; smell: Primitive Obsession / Shotgun Surgery; P2 0.7)

- Evidence:
```
printing.rs:76  .record_printed(balloon_id, &now("%Y-%m-%d %H:%M:%S"))
print_jobs.rs:89  &now("%Y-%m-%d %H:%M:%S"),
store.rs:409  /// "YYYY-MM-DD HH:MM:SS" as "HH:MM".
             fn hours_minutes(at: &str) -> String { at.get(11..16).unwrap_or(at).to_string() }
(plus doc comments on record_printed and add_print_job repeating the format; printing.rs:106 now("%d-%m-%Y %H:%M") for the ticket)
```
- Cost: The rule 'times are stored as local `YYYY-MM-DD HH:MM:SS` and shown as `HH:MM`' has a writer (strftime literal x2, in two modules), a reader (byte-index slice 11..16 in store) and three prose copies. Changing the stored format (or fixing the silent `unwrap_or(at)` fallback) means editing all of them, and nothing fails if they drift: the baseline mutants `clock::now -> String::new()/"xyzzy"` both survive, so no test pins the format or the HH:MM slice end to end.
- Proposal: Introduce Replace Magic Literal with named functions in clock.rs: `stored_now()` (the stored format), `ticket_time()` (the %d-%m-%Y %H:%M one) and move `hours_minutes` next to them as the one reader of the stored format; make `now(format)` private. Callers keep passing `&str` to the Store so stored text and test call sites (`record_printed(id, "2026-...")`) are unchanged. Move `unix_now` (printing.rs:31) into the same module. Add one test that `hours_minutes(&stored_now())` has the HH:MM shape to kill the clock survivors.

**[Types.1] [H3] The stored timestamp text format is owned by three places and read back by byte offset** (types, primitive obsession / single source of truth for a format; smell: Primitive obsession (stringly-typed time), shotgun surgery; P2 0.7)

- Evidence:
```
printing.rs:76 `.record_printed(balloon_id, &now("%Y-%m-%d %H:%M:%S"))`; print_jobs.rs:89 `&now("%Y-%m-%d %H:%M:%S")`; printing.rs ticket: `now("%d-%m-%Y %H:%M")`; store.rs:
`/// "YYYY-MM-DD HH:MM:SS" as "HH:MM".
fn hours_minutes(at: &str) -> String { at.get(11..16).unwrap_or(at).to_string() }`
clock.rs: `pub fn now(format: &str) -> String { jiff::ZonedDateTime::now().strftime(format).to_string() }`
Store::record_printed(&self, id, printed_at: &str); add_print_job(.., received_at: &str).
```
- Cost: The writer format (two string literals in two modules) and the reader (byte slice 11..16 in store.rs) must agree by convention: change one literal and `Ticket::Printed`/`received_at` silently show the whole string or wrong chars, because `unwrap_or(at)` hides a malformed value. Any `&str` is accepted by record_printed/add_print_job (tests pass literals; nothing is parsed). `Ticket::Printed(String)` and `PrintJob.received_at: String` in bode-core are pre-formatted display text, so the store (data layer) also decides the presentation. Baseline survivors: `clock::now` -> String::new()/"xyzzy" (the format is never asserted anywhere).
- Proposal: Introduce the format once, in the store: `record_printed(id, at: jiff::civil::DateTime)` and `add_print_job(.., at: jiff::civil::DateTime)` format with a private `STORED = "%Y-%m-%d %H:%M:%S"` constant, and the read side parses with `civil::DateTime::strptime(STORED, s)` and formats `%H:%M` (falling back to the raw text exactly as today). clock.rs gets `local_now() -> civil::DateTime` (jiff is already a backend dependency, no core change; core keeps its String display fields). Callers in printing.rs/print_jobs.rs stop knowing the format; the ticket's own `%d-%m-%Y %H:%M` is formatted from the same value. Stored text identical, no migration. tests/store.rs literals (`"2026-12-01 14:02:33"`) become `.parse::<civil::DateTime>()` (jiff accepts the space separator) or the store tests use a fixed `DateTime` and also assert the raw column text.


### F-012 unix_now returns bare f64 and fails open; (now, window) interchangeable

- Hotspot: H3. Severity P3, confidence 0.55. Lens members: Types.2. Status: **reject** (skeptic: refuted, value 1, risk med; see triage.md).
- Behaviour preserving: yes. Boundary: none.
- Files: crates/backend/src/printing.rs:222-243, crates/backend/src/printing.rs:26-35, crates/core/src/balloon.rs:23-36, crates/core/src/balloon.rs:97, crates/core/src/domjudge.rs:11-12
- Tests covering: crates/backend/tests/auto_print.rs, crates/backend/tests/printing.rs (to_print), crates/core/tests/balloon.rs (submitted_within_the_window)

**[Types.2] [H3] Unix-seconds as bare f64: unix_now fails open and (now, window) are interchangeable floats** (types, primitive obsession (units in the type); smell: Primitive obsession; P3 0.55)

- Evidence:
```
printing.rs: `const AUTO_PRINT_WINDOW: f64 = 5.0 * 60.0; fn unix_now() -> f64 { ...duration_since(UNIX_EPOCH).map_or(0.0, |d| d.as_secs_f64()) }`
balloon.rs: `pub fn submitted_within(&self, now: f64, window: f64) -> bool { self.submitted_at.is_none_or(|at| now - at <= window) }`; `submitted_at: balloon.time.parse().ok()` (domjudge time is text `"1731500107.5"`).
Baseline survivors: `unix_now -> f64 with 0.0 / 1.0 / -1.0`.
```
- Cost: Seconds, window and timestamp are all `f64`, so swapped arguments compile (`submitted_within(window, now)`), and `f64::MAX`/NaN are valid inputs. An unreadable clock turns into 0.0, which makes every balloon count as recent, so every new balloon prints regardless of age (fails open); the mutants show no test pins unix_now to the real clock. A parse failure of DOMjudge's text time also silently becomes `None` = recent, deliberately but only documented in one doc comment.
- Proposal: Change `Balloon.submitted_at` to `Option<Duration>` (since epoch; serde supports it, wasm builds) and `submitted_within(now: Duration, window: Duration)`; `AUTO_PRINT_WINDOW: Duration`; `unix_now() -> Duration` using `unwrap_or_default()` (same fail-open, now explicit). Parse domjudge's decimal text with `Duration::try_from_secs_f64`. Test in core/tests/balloon.rs keeps the same boundaries (300 s inclusive); add one test that to_print uses the real clock (a balloon submitted 10 minutes ago is not auto-printed) to kill the unix_now mutants. Fixing the clock failure itself (fail closed) would be a behaviour change and is out of scope.


### F-013 Scan lookup/outcome rules live in the ScanBox UI component; untestable

- Hotspot: H9. Severity P1, confidence 0.79. Lens members: TestsCore.0, RespCore.2, RespApp.2, Frontend.1. Status: **accept** (skeptic: confirmed, value 4, risk low; see triage.md).
- Behaviour preserving: yes. Boundary: none.
- Files: crates/app/src/components/scan_box.rs:136-200, crates/app/src/components/scan_box.rs:244-281, crates/app/src/components/scan_box.rs:259-300, crates/app/src/components/scan_box.rs:261-305, crates/app/src/components/scan_box.rs:54-105, crates/app/src/components/scan_box.rs:55-90, crates/app/src/components/scan_box.rs:56-85, crates/core/src/scan.rs:1-26, crates/core/src/scan.rs:1-27, crates/core/src/scan.rs:1-30, crates/core/tests/scan.rs:1-33
- Tests covering: crates/core/tests/scan.rs (parse only)

**[TestsCore.0] Scan-box lookup logic (outcome, dedupe, item text) is untested and invisible to the mutation gate** (tests, functional-core/imperative-shell; SRP; smell: Mixed UI and decision logic (untestable logic in a component); P1 0.85)

- Evidence:
```
fn outcome(text: &str, balloons: &[Balloon], print_jobs: Option<&[PrintJob]>) -> Outcome {
    let found = match scan::parse(text) {
        None => return Outcome::Problem(format!("\"{text}\" is not a Bode code. Scan it again.")),
        Some(Code::Balloon(id)) => balloons.iter().find(|b| b.id == id).map(|b| (Item::Balloon(b.clone()), b.done)).ok_or(format!("There's no balloon B{id}. ...")),
        Some(Code::PrintJob(id)) => { let Some(print_jobs) = print_jobs else { return Outcome::Problem(format!("P{id} is a print job, and print jobs are turned off ...")); }; ... }
    };
    match found { Err(m) => Outcome::Problem(m), Ok((item, true)) => Outcome::AlreadyDelivered(item), Ok((item, false)) => Outcome::Delivery { item, state: Delivery::Countdown(COUNTDOWN) } }
}
// plus Item::name()/detail() and in_progress(&[Scan], Code)
```
- Cost: This is the path runners use to mark balloons delivered at contest time. It has six branches (not a code, unknown balloon, unknown print job, print jobs off, already delivered, deliverable) and about six operator-facing messages. None of it can be tested: crates/app has no tests, and the mutation baseline only covers bode-core and bode-backend. A change to the lookup (for example H8, a data clump in map settings, or a snapshot reshape) is therefore not covered by any automated check, and `cargo mutants` can never flag a weak test there. The lookup depends only on core types (Balloon, PrintJob, scan::Code), so nothing in it needs Dioxus.
- Proposal: Extract Method into core: `scan::lookup(text:&str, balloons:&[Balloon], print_jobs:Option<&[PrintJob]>) -> Lookup` where `enum Lookup { Problem(String), AlreadyDelivered(Item), Deliver(Item) }`. Move `Item` (code/name/detail) to core with it. The component keeps COUNTDOWN, `Delivery` state, `Scan`, and rendering, and maps Lookup to Outcome. Add core/tests/scan.rs cases: unknown id, print jobs off (None) versus `Some(&[])`, done balloon gives AlreadyDelivered, case-insensitive lookup, exact messages, `detail()` for a print job with team and ip versus no team. `in_progress` could follow, taking a list of (Code, is_failed).

**[RespCore.2] Scan resolution (code -> deliver / already done / problem) lives in a wasm-only UI component, next to a pure parser in core** (responsibilities, functional core / imperative shell; SRP by actor; smell: Misplaced logic (logic that belongs in core); P2 0.75)

- Evidence:
```
fn outcome(text, balloons: &[Balloon], print_jobs: Option<&[PrintJob]>) -> Outcome {
    let found = match scan::parse(text) {
        None => return Outcome::Problem(format!("\"{text}\" is not a Bode code. Scan it again.")),
        Some(Code::Balloon(id)) => balloons.iter().find(|b| b.id == id).map(|b| (Item::Balloon(b.clone()), b.done))...
        Some(Code::PrintJob(id)) => { let Some(print_jobs) = print_jobs else { return Outcome::Problem(format!("P{id} is a print job, and print jobs are turned off ...")) }; ...
```
- Cost: The operator-facing rules of a scan (unknown code, missing balloon, print jobs off, already delivered) depend only on core types (Balloon, PrintJob, Code) but sit in a component that has no tests (crates/app has none) and cannot be exercised natively. core/scan.rs owns half of the rule (parsing) and the app owns the other half. Only the countdown state (`Delivery::Countdown`) is genuinely UI.
- Proposal: Extract Function into core: `scan::resolve<'a>(text, &'a [Balloon], Option<&'a [PrintJob]>) -> Resolved<'a>` with `enum Resolved<'a> { Deliver(Scanned<'a>), AlreadyDelivered(Scanned<'a>), Problem(String) }` and `enum Scanned<'a> { Balloon(&'a Balloon), PrintJob(&'a PrintJob) }`, messages unchanged. `scan_box::outcome` becomes a 5-line mapping that clones into `Item` and adds `Delivery::Countdown(COUNTDOWN)`. Add core tests for the four problem branches.

**[RespApp.2] [H9] Scan lookup rules live untestably inside the ScanBox component** (responsibilities, functional core / imperative shell, SRP (domain decision vs. rendering and timers); smell: Divergent Change, misplaced logic; P2 0.7)

- Evidence:
```
fn outcome(text: &str, balloons: &[Balloon], print_jobs: Option<&[PrintJob]>) -> Outcome {
    let found = match scan::parse(text) {
        None => return Outcome::Problem(format!("\"{text}\" is not a Bode code. Scan it again.")),
        Some(Code::Balloon(id)) => balloons.iter().find(|b| b.id == id).map(|b| (Item::Balloon(b.clone()), b.done)).ok_or(...),
        Some(Code::PrintJob(id)) => { let Some(print_jobs) = print_jobs else { return Outcome::Problem(format!("P{id} is a print job, and print jobs are turned off ...")) }; ... }
    };
    match found { Err(m) => Problem(m), Ok((item, true)) => AlreadyDelivered(item), Ok((item,false)) => Delivery{item, state: Countdown(COUNTDOWN)} }
```
- Cost: Decision table (unreadable code / unknown id / print jobs off / already delivered / deliverable) is core logic next to Dioxus signals, `spawn_forever` and a 30-line JS string. `crates/core/src/scan.rs` already owns `parse` and has direct tests, but this half cannot be tested: app is a binary crate with no tests and `outcome` is private, so no mutation run can see it. ScanBox (395 lines) answers to three actors: scanner-focus hardware (KEEP_FOCUS JS), the delivery workflow (outcome/in_progress), and layout.
- Proposal: Extract Function to core: `scan::resolve(text, &[Balloon], Option<&[PrintJob]>) -> Resolved<'a>` with variants `Unreadable`, `NoBalloon(id)`, `NoPrintJob(id)`, `PrintJobsOff(id)`, `Found { item: Scanned<'a>, done: bool }` (Scanned = Balloon(&Balloon) | PrintJob(&PrintJob)). The component keeps the message wording and the Countdown/Item rendering and maps Resolved to Outcome. Add tests next to core/tests/scan.rs. Keep message text identical.

**[Frontend.1] Scan outcome rules live in a UI component, where nothing can test them** (dioxus-frontend, functional-core-imperative-shell, SRP; smell: Long Function / logic in view layer; P2 0.85)

- Evidence:
```
fn outcome(text: &str, balloons: &[Balloon], print_jobs: Option<&[PrintJob]>) -> Outcome {
    let found = match scan::parse(text) {
        None => return Outcome::Problem(format!("\"{text}\" is not a Bode code. Scan it again.")),
        Some(Code::Balloon(id)) => balloons.iter().find(|b| b.id == id)
            .map(|b| (Item::Balloon(b.clone()), b.done)).ok_or(format!("There's no balloon B{id}...")),
        Some(Code::PrintJob(id)) => { let Some(print_jobs) = print_jobs else { return Outcome::Problem(...) }; ... }
    };
    ...
}
fn in_progress(scans: &[Scan], code: Code) -> bool { ... }
```
- Cost: The `bode` crate is a binary with no tests, so these rules have no native test: which text is a code, balloon vs print job lookup, print jobs turned off, already delivered vs deliver, and the double-scan guard. Only core's `scan::parse` is tested. The `ScanBox` component is about 130 lines. Its `submit` closure mixes lookup, dedupe, list replacement and task spawning.
- Proposal: Move Item (using core Balloon/PrintJob, with `code`, `name`, `detail`) and a pure `resolve(text, &[Balloon], Option<&[PrintJob]>) -> Resolution { Deliver(Item) | AlreadyDelivered(Item) | Problem(ScanProblem) }` into `bode_core::scan`. Keep the message strings identical, as `Display` on `ScanProblem`. Add tests in `crates/core/tests/scan.rs`. `Delivery`, countdown and panels stay in the component, which then maps Resolution to Outcome. `in_progress` could take an iterator of (Code, bool) so it also moves.


### F-014 Other pure rules stuck in app components (text colour, failed-toast diff, view kinds)

- Hotspot: H9. Severity P3, confidence 0.6. Lens members: TestsCore.1. Status: **accept** (skeptic: plausible, value 2, risk low; see triage.md).
- Behaviour preserving: yes. Boundary: none.
- Files: crates/app/src/api.rs:212-220, crates/app/src/components/balloon_card.rs:84-93, crates/app/src/views/balloons.rs:100-111, crates/app/src/views/balloons.rs:46-62
- Tests covering: none

**[TestsCore.1] Other pure rules stuck in app components: ticket text colour, newly-failed toast diff, view-kind selection** (tests, functional core / testability; smell: Logic in the UI layer (feature envy on Balloon data); P3 0.6)

- Evidence:
```
fn text_color(rgb: &str) -> &'static str {
    let channel = |i: usize| rgb.get(i..i + 2).and_then(|hex| u8::from_str_radix(hex, 16).ok()).map_or(0.0, f32::from);
    let luminance = 0.299 * channel(1) + 0.587 * channel(3) + 0.114 * channel(5);
    if luminance > 150.0 { "black" } else { "white" }
}
// balloons.rs: `now` = ids with Ticket::Failed; toast for each balloon not in `before` whose ticket is Failed; `None` before first snapshot
// balloons.rs: kinds = match (prints_on, view.prints_first) {..}.filter(..)
```
- Cost: Each of these is a small rule with edge cases and no test. For text_color the edge cases are the 150 threshold, malformed or short `rgb`, and missing '#'. For the toast diff they are the `None` first-snapshot rule and a ticket that is still Failed on the next snapshot not toasting twice. For the kinds selection they are the interaction of `prints_on`, `prints_first` and the `balloons`/`prints` toggles. They run only in the browser, so a regression shows up only in a manual dx serve check. `Balloon` already carries `problem_rgb` and `ticket` in core, so the rules belong next to the data.
- Proposal: Move the pure parts to core: `Balloon::text_color()` (or `rgb::text_color`), `Snapshot::newly_failed(before:&HashSet<u32>) -> Vec<&Balloon>` (or a free fn), and an enum-returning `view::kinds(prints_on, view)` only if Prefs/View moves too (otherwise leave it). Keep the rsx and toast calls in the app. Add one core test file per rule. Lower priority than the scan-box finding; do text_color and the toast diff, skip kinds unless View moves.


### F-015 Barcode code format: decoder in core, encoders scattered, no round trip

- Hotspot: none. Severity P3, confidence 0.56. Lens members: RespCore.3, DupSrc.6, DupApp.4, TestsCore.5. Status: **reject** (skeptic: refuted, value 1, risk low; see triage.md).
- Behaviour preserving: yes. Boundary: none (the cuproxy contract P<id> is unchanged); none (webhook answer text unchanged).
- Files: crates/app/src/components/scan_box.rs:262-296, crates/app/src/components/scan_box.rs:268-298, crates/app/src/components/scan_box.rs:279, crates/backend/src/print_jobs.rs:115-119, crates/backend/src/print_jobs.rs:54-62, crates/backend/src/print_jobs.rs:96-120, crates/core/src/print_job.rs:18-21, crates/core/src/print_job.rs:18-25, crates/core/src/print_job.rs:18-26, crates/core/src/print_job.rs:18-27, crates/core/src/scan.rs:1-28, crates/core/src/scan.rs:12-30, crates/core/src/scan.rs:13-27, crates/core/src/scan.rs:5-30, templates/balloon.typ:153, templates/balloon.typ:153-153
- Tests covering: crates/backend/tests/print_jobs.rs, crates/core/tests/print_job.rs, crates/core/tests/scan.rs

**[RespCore.3] Barcode code format: parsing in core::scan, formatting scattered over four places (and absent for B)** (responsibilities, single source of truth (one module owns a wire format); smell: Shotgun surgery; P3 0.6)

- Evidence:
```
core print_job.rs: `pub fn code(id: u32) -> String { format!("P{id}") }`
core scan.rs: `'B' => Some(Code::Balloon(id)), 'P' => Some(Code::PrintJob(id))`
backend print_jobs.rs: `format!("updating print job P{id}")`, `"there is no print job P{id}"`
app scan_box.rs: `"P{id} is a print job..."`, `"There's no balloon B{id}..."`
templates/balloon.typ: `#code128("B" + ticket-id)`
```
- Cost: The `P`/`B` prefix is the contract between printed barcodes and the scanner. Only the P half has a formatter in core and even that is bypassed by literals in backend and app; B has none (typst template owns it). Round-trip consistency of parse vs format is untested.
- Proposal: Add `impl Display for scan::Code` ("B12" / "P3"), make `PrintJob::code` and `print_job::code` delegate to it, and use `Code::PrintJob(id)`/`Code::Balloon(id)` in the message sites. Add a core test that `parse(&code.to_string()) == Some(code)`. The typst literal stays (template is operator-editable) but is documented as the second owner.

**[DupSrc.6] The barcode prefix rule ('P<id>' / 'B<id>') is encoded in three places and has no encoder next to its decoder** (duplication, one source of truth; rule of three; smell: Duplicated Code (knowledge); P3 0.45)

- Evidence:
```
scan.rs:23   match prefix { 'B' => Some(Code::Balloon(id)), 'P' => Some(Code::PrintJob(id)), _ => None }
print_job.rs:19  pub fn code(id: u32) -> String { format!("P{id}") }
balloon.typ:153  #code128("B" + ticket-id)
```
- Cost: The decoder (scan::parse) and the print-job encoder (`print_job::code`, used by the webhook answer and the UI) live in different modules, so renaming the prefix means touching both plus cuproxy's cover.typ contract; the balloon side has no Rust encoder at all (the typst template hard-codes `B`). The app also keeps a parallel `Item::code() -> Code` that rebuilds `Code::PrintJob(j.id)` next to `PrintJob::code() -> String`.
- Proposal: Add `impl Display for Code` in scan.rs (`B41`, `P3`) as the single encoder next to `parse`; `print_job::code(id)` and `PrintJob::code()` become `Code::PrintJob(id).to_string()` (or are deleted in favour of it), with a round-trip test `parse(&c.to_string()) == Some(c)`. The `B` in balloon.typ stays (vendored-template contract) but gets a comment pointing at scan.rs. The webhook JSON answer stays `{"print_job_id":"P<id>"}`.

**[DupApp.4] The scan-code syntax (B<id> / P<id>) is defined in four places** (duplication, single source of truth for a protocol; smell: Shotgun surgery / primitive obsession; P3 0.6)

- Evidence:
```
// core/scan.rs: parse() accepts 'B'|'P' + digits
// core/print_job.rs
pub fn code(id: u32) -> String { format!("P{id}") }
// scan_box.rs (literals, not code(id)):
"There's no balloon B{id}. ..."  "P{id} is a print job, ..."  "There's no print job P{id}. ..."
// backend/print_jobs.rs:
format!("updating print job P{id}")  anyhow::ensure!(found, "there is no print job P{id}")
// balloon.typ: code128("B" + ticket-id)
```
- Cost: Parsing lives in core::scan, formatting of P in core::print_job, formatting of B only in the Typst template, and error messages re-spell both prefixes by hand (3 literal 'P{id}' next to an existing `code(id)` helper). Changing a prefix or id format, which is a contract with printed cover sheets, needs edits in all of them and nothing ties parse to format (no round-trip test).
- Proposal: Make `scan::Code` the one owner: `impl Display for Code` (B<id>/P<id>), keep `parse` as its inverse, define `print_job::code(id)` as `Code::PrintJob(id).to_string()` (or drop it) and use `Code` formatting in scan_box and print_jobs.rs messages. Add a parse(display(code)) round-trip test in core/tests/scan.rs. The Typst 'B' prefix cannot be shared; add a comment pointing at Code. Output strings stay byte-identical.

**[TestsCore.5] Scan code format is spread over three places with no round-trip test** (tests, single source of truth for a rule; contract test; smell: Shotgun surgery (implicit format contract); P3 0.6)

- Evidence:
```
// print_job.rs
pub fn code(id: u32) -> String { format!("P{id}") }
// scan.rs: 'B' => Code::Balloon(id), 'P' => Code::PrintJob(id)
// balloon.typ:153:  #code128("B" + ticket-id)
// scan_box.rs messages hardcode "B{id}" and "P{id}"
```
- Cost: The `P` prefix is produced by `print_job::code` and consumed by `scan::parse`. The `B` prefix is produced only in a user-editable Typst template and consumed by `scan::parse`; core has no `balloon` code function. A change to the prefix or format in one place leaves the others silently out of step, and no test ties them together: tests/scan.rs checks parse on literals, tests/print_job.rs checks code on a literal. Boundary cases are also missing: leading zeros (`B007` accepted as 7), `u32::MAX` accepted and `u32::MAX + 1` rejected (the test only tries an 11-digit number).
- Proposal: Add a core test `parse(&code(id)) == Some(Code::PrintJob(id))` for a few ids including u32::MAX, and tests for `B007` and the u32 boundary. If H9 moves lookup into core, give `scan` a `Code::to_string`/`Display` so the messages and PrintJob::code use one formatter. The template's `B` prefix stays documented in the doc comment (the template is an operator input, so core cannot own it).


### F-016 'Which teams a group filter affects' implemented twice (core balloon, backend first_solve)

- Hotspot: none. Severity P2, confidence 0.6. Lens members: RespCore.1, DupSrc.2. Status: **reject** (skeptic: refuted, value 1, risk low; see triage.md).
- Behaviour preserving: yes. Boundary: none.
- Files: crates/backend/src/first_solve.rs:18-33, crates/backend/src/first_solve.rs:19-31, crates/backend/src/store.rs:14-17, crates/backend/src/store.rs:337-393, crates/backend/src/tracker.rs:325-340, crates/core/src/balloon.rs:112-114, crates/core/src/balloon.rs:46-96, crates/core/src/balloon.rs:62-110, crates/core/src/settings.rs:46-70, crates/core/src/settings.rs:46-72
- Tests covering: crates/backend/tests/first_solve.rs, crates/backend/tests/first_solve.rs (excluded_teams_neither_hold_nor_win), crates/backend/tests/store.rs (group_filters_round_trip), crates/core/tests/balloon.rs

**[RespCore.1] "Which teams are filtered by group" is implemented twice, in core and in backend** (responsibilities, single source of truth for a rule; SRP (GroupFilters owns the meaning of its sets); smell: Feature envy / divergent change; P2 0.7)

- Evidence:
```
core balloon.rs: `any_in(groups, &filters.hidden)` over a `team_groups` map built from `teams`, a missing team is visible.
backend first_solve.rs: `t.group_ids.iter().any(|g| filters.hidden.contains(g) || filters.no_first_solve.contains(g))` over `teams`, a missing team counts.
core GroupFilters docs: hidden = "aren't shown at all, nor printed"; no_first_solve = "never count as first solve".
```
- Cost: The implicit rule `hidden => also excluded from first solve` and the rule `team unknown => not filtered` are encoded in two crates by two different traversals of Team.group_ids; GroupFilters, which defines the two sets, says nothing about the implication. Changing filter semantics (a third set, or group-intersection logic) means two edits that must stay in sync; the first_solve.rs copy is the one that decides holds and so is the costlier to get wrong.
- Proposal: Move the predicate to the type that owns the sets: `GroupFilters::hides(&self, groups: &[String]) -> bool` and `GroupFilters::excludes_from_first_solve(&self, groups: &[String]) -> bool` (hidden implies excluded, documented once). `from_domjudge` and `excluded_teams` call them; delete the private `any_in`.

**[DupSrc.2] The 'which teams a group filter affects' rule is spread over four places (core balloon, first_solve, store)** (duplication, DRY of a rule; deep modules; smell: Shotgun Surgery / Feature Envy (GroupFilters is a bag of sets); P3 0.5)

- Evidence:
```
balloon.rs:82   any_in(groups, &filters.hidden)
first_solve.rs:24  t.group_ids.iter().any(|g| filters.hidden.contains(g) || filters.no_first_solve.contains(g))
tracker.rs:327  let hidden: Vec<u32> = all_ids.into_iter().filter(|id| !shown.contains(id)).collect();  // hidden-ness inferred by set difference after from_domjudge
store.rs:362   HIDDEN => filters.hidden.insert(..), NO_FIRST_SOLVE => ..  (read)  /  store.rs:386 sets = [(HIDDEN,..),(NO_FIRST_SOLVE,..)] (write)
```
- Cost: The semantics of the two filters ('hidden also never counts for first solve', 'no_first_solve keeps the balloon visible') are encoded as ad-hoc set lookups in two crates, plus the tracker re-derives 'which balloons were hidden' by diffing against from_domjudge's output, plus the filter<->column mapping is written twice in store.rs. Adding or changing a filter kind touches core, first_solve, tracker and both store directions, and `any_in`, `is_hidden` and `team_groups` exist only to serve one of them (each has a single caller).
- Proposal: Move the predicate onto the type: `GroupFilters::hides(&self, group_ids: &[String]) -> bool` and `GroupFilters::excludes_first_solve(&self, group_ids: &[String]) -> bool` (the latter = hides || no_first_solve, documenting the implication once). Inline `any_in`/`is_hidden`/`team_groups` into `from_domjudge`/`excluded_teams`. Leave the store mapping alone unless a third filter appears (rule of two). Keep tracker's diff-based hidden set unless the balloons stay a single pass.


### F-017 Seven settings forms repeat load-match-error block and save flow in one 602-line file

- Hotspot: H5. Severity P2, confidence 0.71. Lens members: Frontend.0, RespApp.3, DupApp.2, DupApp.3. Status: **accept** (skeptic: plausible, value 3, risk low; see triage.md).
- Behaviour preserving: yes. Boundary: none.
- Files: crates/app/src/views/balloons.rs:27-50, crates/app/src/views/balloons.rs:78-86, crates/app/src/views/settings.rs:107-139, crates/app/src/views/settings.rs:110-138, crates/app/src/views/settings.rs:111-137, crates/app/src/views/settings.rs:13-72, crates/app/src/views/settings.rs:14-75, crates/app/src/views/settings.rs:141-300, crates/app/src/views/settings.rs:207-225, crates/app/src/views/settings.rs:208-224, crates/app/src/views/settings.rs:215-229, crates/app/src/views/settings.rs:272-283, crates/app/src/views/settings.rs:276-284, crates/app/src/views/settings.rs:310-325, crates/app/src/views/settings.rs:339-402, crates/app/src/views/settings.rs:352-366, crates/app/src/views/settings.rs:366-381, crates/app/src/views/settings.rs:370-382, crates/app/src/views/settings.rs:420-480, crates/app/src/views/settings.rs:434-449, crates/app/src/views/settings.rs:450-462, crates/app/src/views/settings.rs:450-463, crates/app/src/views/settings.rs:8-73
- Tests covering: none (crates/app has no tests; verify in browser via dx serve), none (verify in browser, both themes)

**[Frontend.0] Settings page: one load-match-error block and one save flow, each copied six times** (dioxus-frontend, DRY-rule-of-three (same rule: a settings form saves by prevent_default, optional client validation, busy flag, one server call, toast the result); smell: Duplicated Code / Long Module; P2 0.8)

- Evidence:
```
Some(Ok(current)) => rsx! { PrinterForm { current } },
Some(Err(e)) => load_error("printer settings", &e),
None => rsx! {},
// x6 in Settings, and in every form:
saving.set(true);
match api::set_printer_settings(settings).await {
    Ok(()) => toasts.info("Printer settings saved."),
    Err(e) => toasts.error(api::error_message(&e)),
};
saving.set(false);
// DomjudgeForm, PrintJobsForm, GroupFiltersForm, MapForm repeat it; NewContest and TicketTemplateForm::finish do a variant.
```
- Cost: Changing how a save reports (e.g. keep the button disabled until the toast shows, or log failures) means editing six handlers. The `None => rsx!{}` arms are dead code: `use_server_future(..)?` suspends until each future resolves, so they only exist to satisfy the match. The 602-line file mixes the page, seven forms and two layout helpers.
- Proposal: Extract Function, no flags: `async fn save(saving: Signal<bool>, toasts: Toasts, done: &str, call: impl Future<Output = Result<(), ServerFnError>>) -> bool` (sets saving, awaits, toasts info or error, clears saving, returns ok so DomjudgeForm can do its extra work). Add `fn loaded<T>(what: &str, r: Option<Result<T, ServerFnError>>, render: impl FnOnce(T) -> Element) -> Element` for the six page blocks. Client-side validation stays in the forms (it differs per form). Optionally move the forms to views/settings/*.rs once the helpers exist. TicketTemplateForm keeps its own inline-error flow: it is a different rule, so don't fold it in.

**[RespApp.3] [H5] Seven settings forms repeat the load-match and save-with-toast flow in one 602-line file** (responsibilities, DRY-rule-of-three (same rule: how a settings form talks to the server), SRP (page vs. forms vs. shared widgets); smell: Duplicated Code, Large File; P2 0.75)

- Evidence:
```
Settings(): six times `match x() { Some(Ok(v)) => rsx!{ Form{v} }, Some(Err(e)) => load_error("..", &e), None => rsx!{} }`.
PrinterForm / PrintJobsForm / GroupFiltersForm / MapForm / DomjudgeForm:
    saving.set(true);
    match api::set_xxx(..).await {
        Ok(()) => toasts.info("Xxx saved."),
        Err(e) => toasts.error(api::error_message(&e)),
    };
    saving.set(false);
```
- Cost: Five forms carry the identical busy/toast/error sequence and the page repeats the load block six times; adding an eighth section means copying ~25 lines, and changing the failure handling (e.g. keep inputs on error, log) means five edits. The file also mixes the page, shared widgets (Field, PickerField, SaveButton, load_error) and every form, so 600 lines must be read to touch one.
Not every form is alike: DomjudgeForm needs success side effects, TicketTemplateForm shows errors inline, NewContest has a confirm step; those must stay out of the helper.
- Proposal: Extract Function without flags: `fn loaded<T>(what: &str, r: Option<Result<T, ServerFnError>>, form: impl FnOnce(T) -> Element) -> Element` and `async fn save(mut saving: Signal<bool>, toasts: Toasts, saved: &str, call: impl Future<Output = Result<(), ServerFnError>>) -> bool` (true on success, so DomjudgeForm adds its side effects after it). Then turn views/settings.rs into views/settings/{mod,domjudge,printer,map,template,...}.rs. If H4's single parse step lands first, the per-form `normalized()+validate()+toasts.error` prelude also disappears. Verify in a browser (no tests exist for app).

**[DupApp.2] [H5 confirmed] Settings forms repeat one save flow (saving flag, call, toast) in six places, and the error-to-toast rule in twelve** (duplication, DRY-rule-of-three; smell: Duplicated code (same rule: 'a server call's result becomes an info or error toast'); P3 0.7)

- Evidence:
```
saving.set(true);
match api::set_printer_settings(settings).await {
    Ok(()) => toasts.info("Printer settings saved."),
    Err(e) => toasts.error(api::error_message(&e)),
};
saving.set(false);
// identical shape in PrintJobsForm, GroupFiltersForm, MapForm, NewContest (working flag); DomjudgeForm adds success side effects; balloons.rs has `if let Err(e) = ... { toasts.error(api::error_message(&e)); }` x3
```
- Cost: `toasts.error(api::error_message(&e))` appears 9 times in views/settings.rs and balloons.rs, plus 3 more as `api::error_message(&e)` elsewhere; a change such as logging errors, or adding the missing 'saving' guard to a form, means editing every form. Wording of the Ok message is the only varying part. A flag-free helper exists: forms differ only in the future they await and the success text.
- Proposal: Extract Function: `Toasts::report(self, result: Result<(), ServerFnError>, done: &str) -> bool` in components/toast.rs (info on Ok, error on Err, returns success; use it in balloons.rs too), and a small `async fn saving(mut flag: Signal<bool>, fut: impl Future<Output = T>) -> T` that sets the flag around the call (Signal is Copy, no guard held across await so clippy.toml stays happy). DomjudgeForm uses the returned bool for its extra success steps. TicketTemplateForm keeps its own inline-problem flow (different rule, do not force it into the helper).

**[DupApp.3] [H5, scaffolding] Settings panels repeat the same markup: panel+h2 header x7, checkbox row x3, load-match block x6** (duplication, DRY-rule-of-three; smell: Duplicated code; P3 0.6)

- Evidence:
```
form { class: "flex flex-col gap-3 p-4 {ui::PANEL}", onsubmit: save, h2 { class: "text-lg font-semibold", "Printer" } ...  // x6 forms; NewContest uses div with the same class
label { class: "flex items-center gap-2", input { r#type: "checkbox", checked: enabled(), onchange: move |e| enabled.set(e.checked()) } span { class: "font-medium", "..." } }  // Printer, PrintJobs, Map
match map() { Some(Ok((enabled, url))) => rsx!{ MapForm {..} }, Some(Err(e)) => load_error("map setting", &e), None => rsx!{} }  // x6 in Settings
```
- Cost: Seven copies of the panel class pair and three of the checkbox row mean a visual change (spacing, heading size, dark-mode tweak) touches each one; the six load blocks are 4 lines each of pure ceremony that hides which forms exist. Field/PickerField already show the house pattern for such components.
- Proposal: Extract Component `Section { title, onsubmit: Option<..>, children }` (or `ui::SECTION`/`ui::H2` consts if a component is too heavy for NewContest), `CheckboxField { label, checked: Signal<bool> }`, and `fn loaded<T>(res: Option<Result<T,ServerFnError>>, what: &str, render: impl FnOnce(T) -> Element) -> Element` next to load_error. No flags needed, no behaviour or class-string change. Optionally split the 600-line file by form afterwards.


### F-018 'At least one list stays visible' invariant enforced by hand in three files

- Hotspot: none. Severity P3, confidence 0.55. Lens members: Frontend.2, RespApp.4. Status: **reject** (skeptic: refuted, value 1, risk low; see triage.md).
- Behaviour preserving: yes. Boundary: none.
- Files: crates/app/src/components/header.rs:52-100, crates/app/src/components/header.rs:52-90, crates/app/src/prefs.rs:44-62, crates/app/src/prefs.rs:5-23, crates/app/src/prefs.rs:55-70, crates/app/src/views/balloons.rs:101-111, crates/app/src/views/balloons.rs:96-110
- Tests covering: none

**[Frontend.2] The "at least one list stays visible" invariant is enforced in three places and View allows the illegal state** (dioxus-frontend, make-illegal-states-unrepresentable, DRY of a rule; smell: Shotgun Surgery / Primitive Obsession; P3 0.6)

- Evidence:
```
// prefs.rs load
let both = !prints && !balloons;  // Never come back to a blank page.
View { prints: prints || both, balloons: balloons || both, prints_first }
// header.rs
disabled: view.prints && !view.balloons,  // One list always stays.
disabled: view.balloons && !view.prints,
// balloons.rs
Kind::Balloons => view.balloons || !prints_on,
```
- Cost: Whoever changes the view model, for example by adding a third list, must update the toggle disabling, the stored-value repair and the render filter in step. `View` is a plain struct of bools, so `View { prints: false, balloons: false, .. }` compiles and is only prevented by convention.
- Proposal: Encapsulate in `impl View`: `fn normalized(self) -> Self` (the repair, also applied in `set_view`), `fn can_hide_prints(self)` and `fn can_hide_balloons(self)` for the toggles, and `fn shows(self, kind, prints_on)` (or equivalent) for the Balloons page. This is Extract Method onto the type. Header and Balloons then call methods instead of repeating the boolean logic.

**[RespApp.4] Station view 'one list always shows' invariant is enforced in three files by hand** (responsibilities, make illegal states unrepresentable / one place per rule; smell: Shotgun Surgery, Primitive Obsession (three bools); P3 0.5)

- Evidence:
```
prefs.rs: // Never come back to a blank page.
    let both = !prints && !balloons; View { prints: prints || both, balloons: balloons || both, prints_first }
header.rs: disabled: view.prints && !view.balloons,  ...  disabled: view.balloons && !view.prints,
balloons.rs: Kind::Prints => view.prints, Kind::Balloons => view.balloons || !prints_on,   // plus the (prints_on, prints_first) ordering match
```
- Cost: `View { prints, balloons, prints_first }` can hold the blank state; the guarantee comes from the stored-value repair in prefs, from disabling two buttons in Header and from a `|| !prints_on` special case in Balloons. Changing a rule (e.g. a third list) needs all three plus the hand-built JSON in `set_view` and LOAD to agree. The ordering/filtering `Vec<Kind>` is pure logic inside a 250-line component, untestable.
- Proposal: Encapsulate in prefs.rs: `impl View { fn toggle_prints(self) -> View; fn toggle_balloons(self) -> View; fn lists(self, prints_on: bool) -> Vec<List> }` that keep at least one list and own the ordering. Header calls the toggles, Balloons calls `lists`, load uses the same constructor. Interface gets smaller for callers; no new types needed beyond the `List` enum already named `Kind` in balloons.rs.


### F-019 prefs.rs hand-rolls a JS/Rust wire format

- Hotspot: none. Severity P3, confidence 0.5. Lens members: Frontend.3. Status: **reject** (skeptic: refuted, value 1, risk low; see triage.md).
- Behaviour preserving: yes. Boundary: dependency: serde as a direct dependency of crates/app (ask first).
- Files: crates/app/src/prefs.rs:33-88
- Tests covering: none

**[Frontend.3] prefs.rs hand-rolls a JS/Rust wire format: positional tuple of bools, format!-built JSON, key names repeated in four strings** (dioxus-frontend, parse-dont-validate, single source of truth; smell: Primitive Obsession / Stringly typed; P3 0.5)

- Evidence:
```
return [view.prints !== false, view.balloons !== false, view.printsFirst !== false, light];
...
let loaded: Result<(bool, bool, bool, bool), _> = document::eval(LOAD).join().await;
if let Ok((prints, balloons, prints_first, is_light)) = loaded { ... }
...
r#"try {{ localStorage.setItem("view", JSON.stringify({{prints: {}, balloons: {}, printsFirst: {}}})); }} ..."#
```
- Cost: Adding a preference means editing LOAD, the tuple type, the destructuring, `set_view`'s format string and possibly THEME_SCRIPT, all in agreement. The compiler cannot catch a swapped bool order. The localStorage keys "theme" and "view" and the camelCase field names are duplicated strings.
- Proposal: Derive `Serialize`/`Deserialize` on `View` with `#[serde(default, rename_all = "camelCase")]`. `set_view` evals `localStorage.setItem("view", JSON.stringify(<json>))`. LOAD returns the raw stored JSON and Rust deserializes it into `View` (missing field means true, as today). Serde is already available transitively via dioxus; if it is not a direct dep of `bode` that is a Cargo.toml change, so treat it as crosses_boundary (adding a dependency). Without serde, at least return a JS object and name the keys once.


### F-020 Snapshot: only one of three update paths lives in core

- Hotspot: none. Severity P3, confidence 0.55. Lens members: RespCore.4. Status: **accept** (skeptic: plausible, value 2, risk low; see triage.md).
- Behaviour preserving: yes. Boundary: none.
- Files: crates/backend/src/tracker.rs:128-166, crates/backend/src/tracker.rs:196-212, crates/backend/src/tracker.rs:76-98, crates/core/src/snapshot.rs:34-52
- Tests covering: crates/backend/tests/tracker.rs, crates/core/tests/snapshot.rs

**[RespCore.4] Snapshot is a core type but only one of its three update paths lives in core** (responsibilities, information hiding / cohesion (type owns the invariants of its mutation); smell: Feature envy; P3 0.55)

- Evidence:
```
core: `Snapshot::merge(&mut self, new) -> bool` (keeps balloons+frozen on error, always takes print_jobs)
tracker.rs: `fn apply_tickets(balloons: &mut [Balloon], tickets) -> bool` writes `balloon.ticket`
tracker.rs publish_print_jobs: `self.sender.send_if_modified(|current| { let changed = current.print_jobs != jobs; current.print_jobs = jobs; changed })`
tracker.rs run: `self.sender.send_if_modified(|current| current.merge(new))`
```
- Cost: The snapshot has three independently triggered writers (DOMjudge refresh, ticket state, print jobs), but the rule 'what a partial update may overwrite' is only written down for one. Two of the closures hand-roll the "return whether it changed" contract that `send_if_modified` needs, and `apply_tickets` is a private function of the tracker that mutates a core `Balloon` field it does not own. A new field on Snapshot means working out which path owns it by reading all of tracker.rs.
- Proposal: Move Method into core next to `merge`: `Snapshot::apply_tickets(&mut self, &HashMap<u32, Ticket>) -> bool` and `Snapshot::set_print_jobs(&mut self, Option<Vec<PrintJob>>) -> bool`. Tracker closures become `|s| s.apply_tickets(&t)` / `|s| s.set_print_jobs(jobs)`. Core tests then cover each mutation without a Tracker.


### F-021 PrintJob 'show the machine once' rule split between core and two UI sites

- Hotspot: none. Severity P3, confidence 0.5. Lens members: RespCore.6. Status: **reject** (skeptic: refuted, value 1, risk low; see triage.md).
- Behaviour preserving: yes. Boundary: none.
- Files: crates/app/src/components/print_job_card.rs:8-12, crates/app/src/components/scan_box.rs:76-84, crates/core/src/print_job.rs:27-36
- Tests covering: crates/core/tests/print_job.rs

**[RespCore.6] PrintJob display rule 'show the machine once' is split between core and two UI sites** (responsibilities, single source of truth for a presentation rule next to its data; smell: Duplicate code (same rule, complement form); P3 0.5)

- Evidence:
```
core recipient: `(None, Some(ip)) => format!("machine {ip}")`
card:  `match (&job.team_name, &job.ip) { (Some(_), Some(ip)) => format!("machine {ip} · "), _ => String::new() }`
scan:  `Some(ip) if j.team_name.is_some() => format!("machine {ip}"), _ => format!("received {}", j.received_at)`
```
- Cost: Core already decides how to name a job's recipient; the rule that the machine appears in the title when the team is unknown and in the detail line when it is known is only visible by reading three files. Changing the wording ("machine" -> "PC") means three edits, one in another crate.
- Proposal: Add `PrintJob::machine_detail(&self) -> Option<String>` in core (the ip phrase when a team name is known) and use it in both UI sites; `recipient` stays. Small and only worth doing together with the scan-resolution extraction.


### F-022 server.rs knows backend start-up choreography

- Hotspot: none. Severity P3, confidence 0.35. Lens members: RespApp.5. Status: **reject** (skeptic: refuted, value 1, risk low; see triage.md).
- Behaviour preserving: yes. Boundary: none.
- Files: crates/app/src/server.rs:55-70
- Tests covering: none

**[RespApp.5] server.rs knows the backend's start-up choreography (construction order, three spawns, queue receiver)** (responsibilities, deep modules / information hiding; smell: Inappropriate Intimacy (low); P3 0.35)

- Evidence:
```
let tracker = Arc::new(Tracker::new(store.clone()));
let runner = Arc::clone(&tracker);
tokio::spawn(async move { runner.run().await });
let (follower, feed_store) = (Arc::clone(&tracker), store.clone());
tokio::spawn(async move { event_feed::follow(&feed_store, &follower).await });
let (printing, queue) = Printing::new(store.clone(), Arc::clone(&tracker));
let printing = Arc::new(printing);
tokio::spawn(Arc::clone(&printing).run(queue));
```
- Cost: The app crate has to know that the tracker, the event feed and the print queue are three never-returning tasks, that Printing::new hands back an mpsc receiver that must be given to `run`, and that Printing::run itself spawns print_new_balloons. A fourth background task means editing the UI crate; the start-up wiring can't be exercised from backend tests. Small cost today, so only worth doing if H2/H6 reshape these types anyway.
- Proposal: Extract a backend entry point, e.g. `bode_backend::start(path) -> anyhow::Result<(Store, Arc<Tracker>, Arc<Printing>)>` containing exactly the current `start()` body; server.rs keeps only the axum router, extensions and CSRF layer. Pure move, no new types.


### F-023 Balloon/print-job delivery dispatch and 270-line Balloons component

- Hotspot: none. Severity P3, confidence 0.5. Lens members: DupApp.5, Frontend.5. Status: **reject** (skeptic: refuted, value 1, risk low; see triage.md).
- Behaviour preserving: yes. Boundary: none.
- Files: crates/app/src/components/scan_box.rs:244-249, crates/app/src/live.rs:23-31, crates/app/src/views/balloons.rs:20-210, crates/app/src/views/balloons.rs:24-50, crates/app/src/views/balloons.rs:78-92
- Tests covering: none (verify in browser)

**[DupApp.5] Delivery of a balloon vs print job is dispatched in three places with a duplicated 'deliver now, undo after a cancelable toast' rule** (duplication, DRY of a rule, avoid parallel hierarchies; smell: Parallel inheritance / duplicated code; P3 0.5)

- Evidence:
```
// balloons.rs: set_delivered and set_print_job_delivered closures are the same 14 lines
let request = async move { if let Err(e) = api::set_delivered(balloon.id, delivered).await { toasts.error(api::error_message(&e)); } };
if delivered { spawn(request); } else { toasts.cancelable(format!("Undoing balloon {} for {}.", ..), request); }
// ... same with api::set_print_job_delivered / "Undoing print job {} for {}."
// scan_box.rs
async fn send(code: Code) -> Result<(), ServerFnError> { match code { Code::Balloon(id) => api::set_delivered(id, true).await, Code::PrintJob(id) => api::set_print_job_delivered(id, true).await } }
```
- Cost: Two closures encode one rule (a delivery is immediate, an undo waits for the cancel window and reports failures as a toast); changing the undo window or error handling means editing both, and a third kind of item would add a third copy. The Code -> server function mapping exists separately in scan_box.rs. Only two copies of the closures, so this is a small, not urgent, cost.
- Proposal: Extract Function `async fn set_delivered(code: Code, delivered: bool) -> Result<(), ServerFnError>` (client-side helper in api.rs next to the server functions, used by scan_box::send too) and one closure in balloons.rs `set_item_delivered(code, undo_label: String, delivered)`; the two callers pass the Code and the label. Do not merge the server functions themselves (routes must stay).

**[Frontend.5] Balloons page: 270-line component clones the full snapshot several times per update, and the deliver-or-undo rule is written twice** (dioxus-frontend, SRP, avoid needless copies; smell: Long Function, Duplicated Code; P3 0.5)

- Evidence:
```
let snapshot = use_memo(move || live().or_else(|| initial().and_then(Result::ok)));   // clones Snapshot
...
let Some(snapshot) = snapshot() else { ... };      // clones again (and once more inside the failed-toast effect)
let mut balloons = snapshot.balloons.clone();      // and again, then per-section `.cloned()` filters,
ScanBox { balloons: snapshot.balloons.clone(), print_jobs: snapshot.print_jobs.clone() }
// set_delivered and set_print_job_delivered:
if delivered { spawn(request); } else { toasts.cancelable(message, request); }
```
- Cost: Every live snapshot (all balloons and print jobs) is deep-cloned about five times per update, and ScanBox props are compared by value. That is fine for tens of rows, but it is avoidable and grows with contest size. The "deliver at once, undo after a cancelable delay" rule is copied for balloons and print jobs, so changing the undo behaviour means editing both closures. The page also holds handlers, the failure-toast diff, section ordering and rendering in one function.
- Proposal: Read the memo by reference (`let snapshot = snapshot.read(); let Some(snapshot) = &*snapshot`) and sort references instead of cloning vectors. Add one small `deliver_or_undo(toasts, delivered, undo_message, request)` helper (or a method on `Toasts`) for the rule. Optionally extract the "newly failed tickets" diff as a pure function in core::snapshot. Rank low: two copies only, and the performance cost is unmeasured.


### F-024 Toasts::push subscribes the calling effect to every toast

- Hotspot: none. Severity P3, confidence 0.6. Lens members: Frontend.4. Status: **accept** (skeptic: confirmed, value 2, risk low; see triage.md).
- Behaviour preserving: yes. Boundary: none.
- Files: crates/app/src/components/toast.rs:85-92, crates/app/src/views/balloons.rs:53-77
- Tests covering: none

**[Frontend.4] Toasts::push reads next_id with a subscribing read, so an effect that raises a toast subscribes to every toast** (dioxus-frontend, signals: peek vs read in non-rendering code; smell: Hidden coupling; P3 0.6)

- Evidence:
```
fn push(self, kind: Kind, message: String) -> u64 {
    let (mut list, mut next_id) = (self.list, self.next_id);
    let id = next_id();   // subscribing read
    next_id += 1;
    ...
// balloons.rs: use_effect(move || { ... toasts.error(format!("Ticket ... not printed")) ...; failed.set(Some(now)); })
```
- Cost: [INFERENCE from Dioxus reactive-context semantics, not run] The effect in Balloons subscribes to `next_id` through `toasts.error` and writes it in the same run. It therefore reruns once after each ticket-failure toast, and again after any later toast anywhere. The rerun is currently a no-op only because `failed` already holds the new set. `dismiss` already uses `peek` on purpose, so this is an oversight in one of the two methods.
- Proposal: In `push`, use `let id = *next_id.peek(); *next_id.write() += 1;` (or `next_id.with_mut`), so Toasts never subscribes callers. No behaviour change.


### F-025 Refresh interval bursts after a slow refresh (MissedTickBehavior::Burst)

- Hotspot: none. Severity P3, confidence 0.7. Lens members: Concurrency.5. Status: **defer** (skeptic: plausible, value 2, risk low; see triage.md).
- Behaviour preserving: yes. Boundary: none.
- Files: crates/backend/src/tracker.rs:78-97
- Tests covering: crates/backend/tests/tracker.rs

**[Concurrency.5] Refresh interval bursts after a slow refresh (default MissedTickBehavior::Burst)** (concurrency, timer semantics should match the documented intent ('a safety net', one refresh per pause); smell: none; P3 0.7)

- Evidence:
```
let mut interval = tokio::time::interval(REFRESH_INTERVAL);
loop {
    tokio::select! { _ = interval.tick() => {} _ = self.refresh_requested.notified() => {} };
    let refreshing = self.refreshing.lock().await;
    ... refresh ... drop(refreshing);
    tokio::time::sleep(REFRESH_PAUSE).await;
}
```
- Cost: Tokio's default is Burst: if a refresh takes longer than 5 s (DOMjudge slow, submissions/judgements fetches have BULK_TIMEOUT), every missed tick is delivered immediately afterwards, so N missed ticks cause N back-to-back refreshes separated only by the 500 ms pause, each re-fetching balloons, teams, submissions and judgements from the server that was already struggling. This contradicts REFRESH_PAUSE's stated purpose and the 'safety net' doc; no test pins it.
- Proposal: Call `interval.set_missed_tick_behavior(MissedTickBehavior::Delay)` after creating the interval; the steady-state 5 s cadence and trigger handling are unchanged.


### F-026 start_new_contest does not drain the print queue

- Hotspot: none. Severity P3, confidence 0.5. Lens members: Concurrency.3. Status: **defer** (skeptic: refuted, value 2, risk med; see triage.md).
- Behaviour preserving: yes. Boundary: none.
- Files: crates/backend/src/printing.rs:68-90, crates/backend/src/printing.rs:92-100, crates/backend/src/tracker.rs:104-111
- Tests covering: crates/backend/tests/printing.rs, crates/backend/tests/tracker.rs

**[Concurrency.3] start_new_contest does not drain the print queue: a ticket in flight or queued is recorded or printed against the new contest** (concurrency, lifecycle ordering; a reset must cover every piece of state it resets; smell: Temporal coupling; P3 0.5)

- Evidence:
```
start_new_contest:
  let _refreshing = self.refreshing.lock().await;
  self.store.clear_contest().await?;   // tickets, print_jobs, first_solves
  self.held.lock().unwrap().clear();
Printing::run: after print_with_retries -> store.record_printed(balloon_id, ..) / record_failed(..)
print_with_retries: let snapshot = self.tracker.snapshot(); snapshot.balloons.iter().find(|b| b.id == balloon_id)
```
- Cost: The doc says DOMjudge may reuse balloon ids. Interleaving: balloon 7 is mid-print (retries can last 7 s) -> operator starts a new contest -> clear_contest deletes tickets -> the worker finishes and runs record_printed(7), recreating a tickets row. In the new contest balloon 7 is then already 'seen' (mark_seen skips it, so it never auto-prints) and shows Printed with the old time. A ticket still queued (not yet started) for old id N is rendered from whatever balloon N the new snapshot holds: a ticket nobody asked for. `refreshing` only protects against refreshes, and `printing` is neither cleared nor consulted. Rare in practice (reset happens between contests), so low severity.
- Proposal: Make the reset a joint Tracker/Printing operation: hold a printing-side lock (or generation counter incremented by start_new_contest and captured by `print`) so the worker drops results and queued ids from an older generation. Keep it inside backend; no API change beyond what the app calls today.


### F-027 TEST: shared fakes in tests/common (fake DOMjudge/printer/HTTP duplicated)

- Hotspot: H10. Severity P2, confidence 0.9. Lens members: TestsBackend.0. Status: **accept** (skeptic: plausible, value 3, risk low; see triage.md).
- Behaviour preserving: yes. Boundary: none.
- Files: crates/backend/tests/auto_print.rs:16-114, crates/backend/tests/common/mod.rs:1-12, crates/backend/tests/maps.rs:7-28, crates/backend/tests/printer.rs:29-61, crates/backend/tests/tracker.rs:138-207
- Tests covering: auto_print.rs, maps.rs, printer.rs, tracker.rs

**[TestsBackend.0] H10 confirmed: the fake DOMjudge, fake printer and HTTP/TCP plumbing are copy-pasted across 4 test files, and the copies are why the high-value tests are missing** (tests, DRY-rule-of-three (same rule: 'what a DOMjudge/printer/HTTP peer looks like'), tests are code too; smell: Duplicated Code / Divergent Change in test support; P2 0.9)

- Evidence:
```
tracker.rs:151 `async fn fake_domjudge(submissions, judgements: Judgements) -> String` and auto_print.rs:25 `async fn fake_domjudge(done, age, submissions, judgements)` both do: `TcpListener::bind("127.0.0.1:0")`, `socket.read(&mut [0;4096])`, `head.split_whitespace().nth(1)`, `match path.rsplit('/').next()`, the same `"balloons"/"teams"/"state"/"submissions"/"judgements"` arms and the same `format!("HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}...` response. Also duplicated: `type Judgements = Arc<Mutex<&'static str>>` + `fn judgements()`, the `T1_AFTER_T3` const, the `Config{base_url,user:"balloon",password:"secret",contest_id:"demo"}` literal (x3), maps.rs `server()` (a third HTTP writer), auto_print `fake_printer` (tokio) vs printer.rs (std thread listener). 'Nothing listens on port 1' (tracker.rs:19, maps.rs:56) vs 'bind and drop' (printer.rs:54) are two conventions for an unreachable peer.
```
- Cost: Each fake is fixed to one scenario (tracker: 2 balloons/teams, `state` always `{"frozen":null}`, POSTs answered `{}` and never recorded; auto_print: 1 balloon, no groups). So nothing can test delivery success, `/groups`, frozen, a second balloon, a changing balloon list, a downed server after a good refresh, or an event feed. 15+ of the 43 surviving mutants are in exactly those untested paths (see the other findings). The H2 refactor will also need richer scenarios and would have to edit two fakes in lockstep.
- Proposal: Extract Method into `tests/common/`: (1) `FakeDomjudge` builder: `balloons: Vec<FakeBalloon{id,team,done,age_secs}>`, `teams` with groups, mutable `submissions`/`judgements`/`state`/`groups` behind a `Mutex`, records every request as `(method,path)`, answers POST `balloons/{id}/done|undone` by flipping `done`, optional event-feed route that streams lines; one `fn respond(status, content_type, body)`. (2) `FakePrinter { address, received }`. (3) `common::http_server(handler)` reused by maps.rs. (4) `common::closed_port()` (bind and drop) replacing port 1. (5) `common::config(url) -> Config`. Add `#![allow(dead_code)]` in common, as each test crate compiles it alone. Keep tests' existing assertions unchanged; do this first, then add the tests proposed in the other findings.


### F-028 TEST: tracker ticket overlay, held set and start_new_contest untested

- Hotspot: H2. Severity P1, confidence 0.85. Lens members: TestsBackend.1, TestsBackend.2. Status: **accept** (skeptic: confirmed, value 4, risk low; see triage.md).
- Behaviour preserving: yes. Boundary: none.
- Files: crates/backend/src/tracker.rs:102-111, crates/backend/src/tracker.rs:132-210, crates/backend/src/tracker.rs:55-58, crates/backend/tests/auto_print.rs:135-151, crates/backend/tests/auto_print.rs:157-179, crates/backend/tests/store.rs:279-298, crates/backend/tests/tracker.rs:108-114
- Tests covering: auto_print.rs::a_balloon_held_for_the_first_solve_prints_when_released_however_old, auto_print.rs::a_new_recent_balloon_prints_once, printing.rs::a_held_balloon_prints_however_old, store.rs::clear_contest_forgets_tickets_and_print_jobs_but_not_job_ids, tracker.rs::a_balloon_that_is_not_listed_is_not_queued_for_printing

**[TestsBackend.1] Tracker's ticket overlay is untested: printing/finished state shown to subscribers (survivors: finish_printing, tickets, apply_tickets x3)** (tests, tests must pin consumer-visible behaviour before a refactor (H2 touches this class); smell: none; P1 0.85)

- Evidence:
```
Missed: `replace Tracker::finish_printing with ()`, `Tracker::tickets -> HashMap with HashMap::new()/from_iter([(0|1,Default)])`, `apply_tickets -> bool with true/false`, `apply_tickets: != with ==`.
```
pub fn start_printing(&self, balloon_id: u32) -> bool { ... self.printing.lock().unwrap().insert(balloon_id) ... send_if_modified(|current| apply_tickets(&mut current.balloons, &tickets)); true }
pub async fn finish_printing(&self, balloon_id: u32) { self.printing.lock().unwrap().remove(&balloon_id); ... }
```
The only start_printing test is the negative `!tracker.start_printing(7)`; auto_print tests read `store.tickets()`, never `tracker.snapshot()`.
```
- Cost: If finish_printing stopped removing the id, the UI would show 'Printing' forever and the balloon could never be reprinted (start_printing returns false), yet every test passes. The same holds for Printed/Failed shown on the snapshot. Any change to the printing set or to H11/H2 restructuring of `run` is unguarded.
- Proposal: With the FakeDomjudge from the H10 finding (1 balloon) add to tracker.rs/auto_print.rs: (a) `start_printing_shows_printing_then_finish_shows_the_stored_outcome`: run tracker until the balloon is listed; assert `start_printing(1)` is true, `snapshot().balloons[0].ticket == Ticket::Printing` and a second `start_printing(1)` is false; `store.record_printed(1,"2026-12-01 14:02:33")` + `finish_printing(1)` -> snapshot ticket `Printed("14:02")`; and start_printing(1) is true again (kills finish_printing, apply_tickets, tickets). (b) the same with `record_failed` -> `Failed(msg)`. (c) a subscriber via `tracker.updates()` gets an update on start_printing and none when nothing changed. (d) in auto_print `a_new_recent_balloon_prints_once` additionally wait for `tracker.snapshot()` to show Printed, then call `Printing::print(1)` again and expect `received.len()==2` (reprint).

**[TestsBackend.2] Held-set wiring and Tracker::start_new_contest are untested (survivors: held x3, start_new_contest)** (tests, behaviour must be pinned where the rule lives (H2: hold decision; contest reset); smell: none; P1 0.85)

- Evidence:
```
Missed: `Tracker::held -> HashSet with HashSet::new()/from_iter([0])/from_iter([1])`, `Tracker::start_new_contest with Ok(())`.
```
pub async fn start_new_contest(&self) -> anyhow::Result<()> {
    let _refreshing = self.refreshing.lock().await;
    self.store.clear_contest().await?;
    self.held.lock().unwrap().clear();
    self.publish_print_jobs().await;
    self.trigger_refresh();
```
The auto_print 'held ... prints when released however old' test passes even with held()==empty because its only balloon (id 1, team t1) becomes the first solve and prints via `b.first_solve` in `to_print`, not via `held`. Store::clear_contest is tested directly; Tracker::start_new_contest never is.
```
- Cost: The documented rule 'a held balloon prints when released however late' is only checked at the pure `to_print` level; the wiring (`refresh` -> `held.extend` -> `tracker.held()` -> `to_print`) can break silently, and so can a refactor that extracts the hold decision (H2). A start_new_contest that forgot to clear `held` or to republish print jobs passes.
- Proposal: Add to auto_print.rs, with the extended FakeDomjudge: (a) `a_released_balloon_that_is_not_the_first_solve_still_prints`: two balloons of problem p (t1 first, t2 second), both `age` 3600, t3 pending ahead of t1; once t3 is judged WA, wait for balloon 2 to be Printed (kills all three held mutants: id 1 is a first solve, id 2 only prints via `held`). (b) tracker.rs `start_new_contest_clears_jobs_republishes_and_forgets_holds`: register a print job via `print_jobs::register`, run a refresh with a held balloon, call `tracker.start_new_contest()`; assert `store.print_jobs()` empty, `tracker.snapshot().print_jobs == Some(vec![])`, `tracker.held().is_empty()`.


### F-029 TEST: DOMjudge-facing Tracker/Client behaviour untested (delivery, trigger_refresh, groups, frozen)

- Hotspot: none. Severity P1, confidence 0.85. Lens members: TestsBackend.3. Status: **accept** (skeptic: confirmed, value 3, risk low; see triage.md).
- Behaviour preserving: yes. Boundary: none.
- Files: crates/backend/src/domjudge.rs:162-185, crates/backend/src/tracker.rs:113-130, crates/backend/src/tracker.rs:161-173, crates/backend/src/tracker.rs:230-237, crates/backend/src/tracker.rs:350-360, crates/backend/src/tracker.rs:71-74, crates/backend/tests/tracker.rs:61-97
- Tests covering: print_jobs.rs::register_publishes_the_job, tracker.rs::set_delivered_*, tracker.rs::updates_follow_the_running_tracker

**[TestsBackend.3] DOMjudge-facing Tracker/Client behaviour with no test: delivery success path, trigger_refresh, groups, frozen, publish_print_jobs notifications (survivors: trigger_refresh, groups x2, fetch_groups, frozen, publish_print_jobs !=)** (tests, tests must cover the success path, not only 'fails when unreachable'; smell: none; P1 0.85)

- Evidence:
```
Missed: `trigger_refresh with ()`, `groups -> Ok(None)/Ok(Some(vec![]))`, `Client::fetch_groups -> Ok(vec![])`, `delete field frozen from Snapshot in fetch`, `publish_print_jobs: != with ==`.
Tests for `set_delivered` are `..._without_connection_fails`, `..._on_unreachable_domjudge_fails`, `set_undelivered_on_unreachable...`: only error paths and only the error message. The fake in tracker.rs answers `"state" => {"frozen":null,"thawed":null}` and `_ => "{}"` for every POST.
```
- Cost: `/done` vs `/undone` URL choice, the POST method, the follow-up refresh, the groups endpoint used by the filters page and the frozen banner could all regress unseen. trigger_refresh is invisible because the 5 s interval and `wait_for(20 s)` mask it, so the 'fast path' promise (event feed, deliveries, print jobs trigger a refresh within REFRESH_PAUSE) has no test. `send_if_modified` semantics (subscribers wake only on change) are untested; the existing print-job tests read `snapshot()`, which updates even when no notification is sent.
- Proposal: With the H10 FakeDomjudge (records requests, mutable state, `done` flips on POST): (1) `set_delivered_posts_done_then_undone` asserting the recorded `(POST, /api/v4/contests/demo/balloons/1/done)` and `/undone`, with a basic-auth header check; (2) `a_trigger_refreshes_before_the_next_tick`: after the first snapshot, flip the fake's balloon to `done` and `trigger_refresh()`; assert the snapshot shows it within 3 s (tick is 5 s; kills trigger_refresh); (3) `groups_lists_the_contest_groups` + `groups_without_connection_is_none`; (4) `a_frozen_contest_sets_the_flag` with state `{"frozen":"2026-12-19T12:00:00Z","thawed":null}`; (5) `publish_print_jobs_wakes_subscribers_only_on_a_change`: consume `updates()`, register a job -> an update arrives within 1 s; `publish_print_jobs()` again -> `timeout(300ms, updates.next())` elapses.


### F-030 TEST: auto-print window and auto_print guard only unit-tested; unix_now survives

- Hotspot: H3. Severity P1, confidence 0.9. Lens members: TestsBackend.4. Status: **accept** (skeptic: confirmed, value 4, risk low; see triage.md).
- Behaviour preserving: yes. Boundary: none.
- Files: crates/backend/src/printing.rs:195-221, crates/backend/src/printing.rs:26-35, crates/backend/tests/auto_print.rs:135-193, crates/backend/tests/auto_print.rs:84-114
- Tests covering: auto_print.rs::a_new_recent_balloon_prints_once, printing.rs (to_print unit tests)

**[TestsBackend.4] Auto-print window and 'auto print off' are only unit-tested; unix_now and the auto_print guard survive (unix_now x3, print_new_balloons guard)** (tests, integration test for the wiring of a pure function; smell: none; P1 0.9)

- Evidence:
```
Missed: `unix_now -> f64 with 0.0/1.0/-1.0`, `replace match guard settings.auto_print with true in print_new_balloons`.
```
match self.store.printer_settings().await {
    Ok(settings) if settings.auto_print => {}
    Ok(_) => continue,
...
to_print(&snapshot.balloons, &new, unix_now(), &self.tracker.held())
```
`run_bode` hardcodes `auto_print: true` and every integration test uses age 0, 3600-with-hold, or delivered; no integration test has an old, non-held, non-first-solve balloon, nor auto print off. With unix_now()=0 `now - at <= window` is negative, so every balloon looks recent and nothing notices.
```
- Cost: A wrong clock (units, f64 vs u64 secs, H3 timestamp type) makes every old balloon print on startup, or none, and a missing guard would print with auto print off and mark balloons seen; neither is caught. The H3/H6 refactors will touch this function.
- Proposal: Parametrise `run_bode` by `auto_print` and add: (a) `an_old_balloon_is_seen_but_not_printed`: `run_bode(done=false, age=3600, "[]", ...)`; wait until `store.tickets()` contains id 1, `refresh_a_few_times`, assert printer received nothing (kills the three unix_now mutants); (b) `with_auto_print_off_nothing_prints_and_nothing_is_marked_seen`: auto_print false, assert printer empty and `store.tickets()` empty (kills the guard).


### F-031 TEST: printing characterization missing (check_template, test_print, failures, no-retry)

- Hotspot: H6. Severity P1, confidence 0.8. Lens members: TestsBackend.5. Status: **accept** (skeptic: confirmed, value 3, risk low; see triage.md).
- Behaviour preserving: yes. Boundary: none.
- Files: crates/backend/src/printing.rs:92-189, crates/backend/tests/auto_print.rs, crates/backend/tests/printer.rs
- Tests covering: maps.rs, printer.rs, ticket.rs

**[TestsBackend.5] H6 characterization missing: Printing::check_template, test_print, map fetching, failure recording and no-retry-on-bad-address have no test (survivors: map x4, check_template x3, test_print)** (tests, characterize before changing (the plan asks for survivors in touched code to be killed first; H6 = route test prints through the queue, split print_with_retries); smell: none; P1 0.8)

- Evidence:
```
Missed: `Printing::map -> None/Some(vec![])/Some(vec![0])/Some(vec![1])`, `check_template -> Ok(vec![]/[0]/[1])`, `test_print -> Ok(())`.
```
// A missing or malformed address won't get better with a retry.
settings.host_port().map_err(anyhow::Error::msg)?;
...
let mut result = self.send(&settings, &png).await;
for delay in RETRY_DELAYS { if result.is_ok() { break; } tokio::time::sleep(delay).await; ...
```
printing.rs tests only cover the pure `to_print`; `Printing` is exercised only by the happy auto-print path with maps off. The retry loop, `record_failed` from `run`, and the map toggle/URL template are not exercised at all.
```
- Cost: The 'ticket without a map beats no ticket', 'bad address fails at once', 'failures are recorded on the ticket and shown' and 'test print does reach the printer' rules can all regress; the H6 refactor (queue routing, splitting print_with_retries into prepare/render/send) has no safety net.
- Proposal: New tests/printing_queue.rs on the H10 fakes: (1) `check_template_renders_at_the_printers_paper_width`: store width 384, `Printing::new(store, tracker).check_template("...")` returns a PNG of width 384 (+-1), and `"#nope"` errors (kills check_template). (2) `test_print_sends_the_sample_to_the_printer` with FakePrinter: received contains `\x1dv0` and cut; with `closed_port()` address it errors (kills test_print). (3) `a_ticket_carries_its_team_map`: map on, `map_url` = fake map server serving a real PNG (render one with `Renderer`), assert the map server got 1 request and the printed bytes are longer than without map (kills map -> None and the Some(garbage) variants, which fall back to a map-less ticket). (4) `a_map_server_error_still_prints`. (5) `an_empty_printer_address_fails_the_ticket_without_retrying`: `printing.print(1)`; within 2 s `store.tickets()[1]` is `Failed(..)` (a retry would take 7 s). (6) optional, slow (~3 s): printer that only starts listening after ~1.5 s, ticket still ends `Printed` (retry loop).


### F-032 TEST: event_feed has no test

- Hotspot: none. Severity P2, confidence 0.8. Lens members: TestsBackend.6. Status: **defer** (skeptic: plausible, value 2, risk low; see triage.md).
- Behaviour preserving: yes. Boundary: none.
- Files: crates/backend/src/event_feed.rs:15-40, crates/backend/tests/
- Tests covering: none

**[TestsBackend.6] event_feed.rs has no test at all (survivors: follow backoff *->/, read replaced, delete !, != -> ==)** (tests, untested module with its own control flow; smell: none; P2 0.8)

- Evidence:
```
Missed: `event_feed.rs:25:28 replace * with / in follow`, `:32 replace read with ()`, `:33 delete ! in read`, `:35 replace != with == in read`.
```
while let Ok(Some(chunk)) = response.chunk().await {
    if !chunk.trim_ascii().is_empty() { tracker.trigger_refresh(); }
    else if store.domjudge_config().await.ok().flatten().as_ref() != Some(config) { return; }
}
...
backoff = (backoff * 2).min(MAX_BACKOFF);
```
```
- Cost: Two behaviours the docs promise are unpinned: an event (non-blank line) triggers a refresh immediately, and a keep-alive after the connection was changed drops the stale feed (otherwise a feed of the old contest keeps refreshing/leaks). The reconnect backoff arithmetic is also unchecked (`/` gives 0 s: a busy loop against a dead server).
- Proposal: With the FakeDomjudge gaining an `event-feed` route that writes chunked body parts on demand: (1) `an_event_triggers_a_refresh`: `tokio::spawn(follow(&store,&tracker))` (needs `Arc`/leak or a `'static` store clone), start the fake feed, push one JSON line, assert the fake's `/balloons` hit count rises within 2 s without any tick (tracker not `run`: only `trigger_refresh` -> assert via `refresh_requested` is private, so run the tracker and count requests); (2) `a_keep_alive_after_a_config_change_closes_the_feed`: push `\n`, change the stored contest, push `\n`, assert the fake sees the connection closed and a new feed request. (3) `a_dead_server_is_retried_with_growing_backoff` is only testable with a pure `next_backoff(Duration)->Duration` (Extract Method, one-line); then assert 1,2,4,...,60 s. Items (1)-(2) are real logic; (3) is optional.


### F-033 TEST: stored time text and HH:MM never asserted (clock survivors)

- Hotspot: H3. Severity P2, confidence 0.85. Lens members: TestsBackend.7. Status: **accept** (skeptic: confirmed, value 3, risk low; see triage.md).
- Behaviour preserving: yes. Boundary: none.
- Files: crates/backend/src/clock.rs:1-6, crates/backend/src/print_jobs.rs:85-95, crates/backend/src/printing.rs:73-78, crates/backend/src/store.rs:407-411, crates/backend/tests/print_jobs.rs:64-84, crates/backend/tests/store.rs:164-190
- Tests covering: print_jobs.rs::register_publishes_the_job, store.rs::tickets_record_prints_and_failures

**[TestsBackend.7] H3 characterization: the time text the store records and shows (YYYY-MM-DD HH:MM:SS, HH:MM) is never asserted (survivors: clock::now x2; also unix_now, hours_minutes)** (tests, characterize before changing (H3 replaces strings by a timestamp type; the plan forbids changing stored text); smell: Primitive Obsession (as the cause); P2 0.85)

- Evidence:
```
Missed: `clock.rs:5 replace now -> String with String::new()` and `with "xyzzy".into()`.
```
pub fn now(format: &str) -> String { jiff::ZonedDateTime::now().strftime(format).to_string() }
...
fn hours_minutes(at: &str) -> String { at.get(11..16).unwrap_or(at).to_string() }
```
store.rs tests feed hand-written `"2026-12-01 14:02:33"`; print_jobs tests check `team_name`/`ip`/`done` but never `received_at`; auto_print tests match `Printed(_)`. With `now()="xyzzy"`, `hours_minutes` returns `"xyzzy"` and everything is green.
```
- Cost: Nothing proves the format passed by `register`/`run` matches what `hours_minutes` slices, nor that the stored column is the documented text. An H3 refactor (new timestamp type, one formatting place) could change the stored text (breaking deployed DBs, no migration) and no test would fail.
- Proposal: Add (1) in print_jobs.rs `register_records_the_local_time_as_hh_mm`: after `register`, `tracker.snapshot().print_jobs.unwrap()[0].received_at` matches `^\d\d:\d\d$` (hand check by chars; no regex dep) and equals `jiff` local `%H:%M` within a minute; (2) a raw-text check through the crate's own `sqlx` dependency (usable from integration tests): open `SqlitePool` on `dir.path().join("db.db")` and `SELECT received_at FROM print_jobs` / `printed_at FROM tickets` after an auto print, asserting the `YYYY-MM-DD HH:MM:SS` shape (10 digits+dashes, space, 8 chars); (3) in auto_print, `Ticket::Printed(t)` with `t` shaped `HH:MM`. These pass on today's code and survive the H3 refactor only if the stored text is unchanged.


### F-034 TEST: ticket template contract and rendered pixels untested

- Hotspot: none. Severity P2, confidence 0.75. Lens members: TestsBackend.8. Status: **accept** (skeptic: confirmed, value 3, risk low; see triage.md).
- Behaviour preserving: yes. Boundary: none (a new binary test fixture, if the golden route is chosen).
- Files: crates/backend/src/ticket.rs:163-178, crates/backend/src/ticket.rs:203-231, crates/backend/src/ticket.rs:75-105, crates/backend/tests/ticket.rs:1-127
- Tests covering: ticket.rs::check_* (5 tests), ticket.rs::renders_as_wide_as_the_print_head

**[TestsBackend.8] Ticket template contract and rendered pixels are untested (survivors: TicketData::inputs ==, check location field, render_as_is += x2; timeouts on page_width_mm and DPI math)** (tests, tests must pin what users of custom templates depend on (the `sys.inputs` keys are a public contract documented on the settings page); smell: none; P2 0.75)

- Evidence:
```
Missed: `ticket.rs:79 replace == with != in TicketData::inputs`, `:172 delete field location in check`, `:226 replace += with -= / *= in render_as_is`. Timeout (caught only by running forever): `:84 / with % / *` (page_width_mm), `:218 / with % / *` (pixel_per_pt).
```
.filter(|(_, done)| delivered.is_none_or(|d| d == *done))   // delivered vs in_delivery lists
...
let plain = TicketData { location: None, map: Some(png.clone()), ..TicketData::sample() };
...
for channel in &mut pixel[..3] { *channel += paper; }
```
Tests only look at PNG width/height and at `check` erroring. The `delivered`/`in_delivery`/`balloons`/`datetime`/`ticket_id`/`team_name` inputs are never read by a test template; the pixels are never inspected. `typst_render` already fills the page white, so `paper` is 0 and `-= 0` is equivalent, but `*= paper` turns the whole ticket black and still passes.
```
- Cost: Swapping the delivered and in-delivery lists, dropping a key, or printing a black ticket stays green. The 4 timeouts mean a wrong page width or DPI is only 'detected' after minutes of rendering a huge page; a unit-level assertion would fail instantly.
- Proposal: (1) Contract test via `Renderer::check` (no fallback, sample data A,B delivered, C not; compiles before layout so it is fast): a template with `#assert.eq(sys.inputs.delivered, "A,B")`, `in_delivery == "C"`, `balloons == "A,B,C"`, `problem == "C"`, `ticket_id == "41"`, `first_solve == "true"`, `datetime`, `team_name`, `location`, and `calc.abs(float(sys.inputs.page_width_mm) - 576/203*25.4) < 0.01` for 576 dots (kills inputs, page_width_mm mutants fast). (2) `check` second-variant: `#if "map" in sys.inputs { assert.eq(sys.inputs.location, "") }` (kills the location field deletion). (3) Pixel test: either a golden byte-compare of `Renderer::new().render(&TicketData::sample(), 576, None)` against a checked-in PNG (a new file in tests/; the plan already keeps `review/baseline/ticket-golden.png`), or, without a binary file, assert the PNG is neither tiny nor all black (e.g. encoded length > 4 KiB for the default template). Decide whether the white-fill loop is dead code (typst fills white) before keeping it.


### F-035 TEST: first_solve decision edge cases untested

- Hotspot: H2. Severity P2, confidence 0.8. Lens members: TestsBackend.9. Status: **accept** (skeptic: confirmed, value 3, risk low; see triage.md).
- Behaviour preserving: yes. Boundary: none.
- Files: crates/backend/src/first_solve.rs:33-70, crates/backend/src/tracker.rs:251-318, crates/backend/tests/first_solve.rs:1-113, crates/backend/tests/tracker.rs:209-309
- Tests covering: first_solve.rs (8 tests), tracker.rs::a_released_first_solve_stays_with_its_team_after_a_rejudge, tracker.rs::refresh_holds_balloons_until_the_first_solve_is_certain

**[TestsBackend.9] H2 characterization: first-solve decision has edge cases nobody tests (later judgement wins, equal times, per-problem independence, delivered balloon of a waiting problem)** (tests, characterize before extracting a pure hold/flag function (H2); logic stated in comments but not asserted; smell: none; P2 0.8)

- Evidence:
```
```
// DOMjudge lists judgements by id, so a later one for a submission wins.
let verdicts: HashMap<&str,..> = judgements.iter().map(..).collect();
// Stable, so equal times keep DOMjudge's order.
counting.sort_by_key(|(at, _)| *at);
...
let hold = !b.done && waiting.contains(&b.problem_id) && !excluded.contains(b.team_id.as_str());
```
`sub()` in first_solve.rs hard-codes `problem_id: "p"`, so every test is a single problem. No mutant survives here only because cargo-mutants has no mutant for a deleted `&& !b.done` or for `collect()` order semantics.
```
- Cost: The H2 extraction will move the `retain`/`settled` logic and the `first_solves()` rules; nothing asserts: a rejudged submission (WA then AC in the list) uses the last verdict; two submissions with equal time resolve in listed order; a waiting problem does not hold another problem's balloons; a delivered balloon of a waiting problem stays visible (not held) but is not flagged; the settled-problem shortcut skips fetching (only the all-excluded variant is tested); an excluded team's unparsable time doesn't fail (filter happens before parse).
- Proposal: Add to tests/first_solve.rs (pure, ms): `a_later_judgement_of_a_submission_wins` ([s1 WA, s1 AC] -> team; [s1 AC, s1 None] -> Waiting), `equal_times_keep_the_listed_order`, `problems_are_independent` (make `sub` take the problem id; p waiting, q has a winner), `an_excluded_team_with_an_unreadable_time_is_ignored`. Add to tests/tracker.rs: `a_delivered_balloon_of_a_waiting_problem_is_not_held` (fake with `done:true` balloon), and `a_settled_problem_is_not_fetched_again` (record first solve in the store, then serve `"not json"` submissions for a balloon of that problem: refresh stays Ok and `first_solve` is true).


### F-036 TEST: error paths 'log and keep old' untested

- Hotspot: H11. Severity P2, confidence 0.7. Lens members: TestsBackend.10. Status: **accept** (skeptic: confirmed, value 3, risk low; see triage.md).
- Behaviour preserving: yes. Boundary: none.
- Files: crates/backend/src/tracker.rs:161-181, crates/backend/src/tracker.rs:85-100, crates/backend/tests/common/mod.rs:6-12, crates/backend/tests/tracker.rs
- Tests covering: none

**[TestsBackend.10] H11 error paths ('log and keep the old print jobs / balloons') have no test, and a technique exists that needs no new seam** (tests, tests before de-duplicating error handling; smell: Duplicated Code (as the subject); P2 0.7)

- Evidence:
```
```
new.print_jobs = match self.print_jobs().await { Ok(jobs) => jobs, Err(e) => { eprintln!("reading print jobs: {e:#}"); self.sender.borrow().print_jobs.clone() } };
...
Err(e) => eprintln!("reading print jobs: {e:#}"),   // publish_print_jobs: keeps current, no change
```
Neither branch, nor `tickets()`'s `unwrap_or_else` (everything shows as not printed) is executed by any test. Likewise Tracker::run's `Snapshot::merge` on `Error` status (keep the last balloons when DOMjudge goes down) is only unit-tested in core, not through the tracker with a server that goes away.
```
- Cost: H11 wants one method for both sites; whether it keeps the old jobs on error and doesn't clear them can't be verified today. `Store` hides its pool, which may look like it blocks the tests, but integration tests may use the crate's own `sqlx` dependency.
- Proposal: In tests: second `SqlitePool::connect` to `dir.path().join("db.db")`, `DROP TABLE print_jobs` after one job was registered; then assert `tracker.publish_print_jobs()` leaves `snapshot().print_jobs` unchanged (Some, 1 job), and that a running refresh does too (kill: neither clears). Add a `fresh_store_with_path()` or let `fresh_store` return the path via the `TempDir`. Plus `balloons_stay_when_domjudge_goes_down`: FakeDomjudge with a `shutdown()` after the first good refresh; the snapshot keeps its balloons with `status Error(_)`.


### F-037 TEST: surviving-mutant triage (small real gaps vs equivalent)

- Hotspot: none. Severity P3, confidence 0.8. Lens members: TestsBackend.11. Status: **accept** (skeptic: plausible, value 2, risk low; see triage.md).
- Behaviour preserving: yes. Boundary: none.
- Files: crates/backend/src/domjudge.rs:71-81, crates/backend/src/print_jobs.rs:40-49, crates/backend/src/store.rs:220-249, crates/backend/src/ticket.rs:181-201
- Tests covering: domjudge_config.rs, print_jobs.rs::takes_numbers_as_text, store.rs::mark_seen_returns_only_new_balloons

**[TestsBackend.11] Survivors triage: small real gaps (Config Debug redaction, boolean text) vs equivalent/irrelevant mutants, and the one concurrency invariant (mark_seen race)** (tests, use mutation results to separate gaps from noise; smell: none; P3 0.8)

- Evidence:
```
Real but cheap: `domjudge.rs:74 replace <Config as Debug>::fmt with Ok(Default::default())` (the 'password never in logs' guarantee; the derive would also pass) and `print_jobs.rs:46 delete match arm Value::Bool(b)` (documented 'a string, number or boolean as trimmed text'). Race-only: `store.rs:243 replace > with >= in mark_seen` (`inserted > 0`, the comment 'The insert still decides what is new: another task may have won the race'): equal behaviour unless two tasks mark the same id concurrently. Equivalent: `ticket.rs:188 replace match guard ticket.map.is_some() with true in render_with` (without a map the retry renders the same ticket and returns the same error, one extra render and log line); `ticket.rs:226 += -> -=` (paper is 0 since typst fills white).
```
- Cost: Without sorting these out the 43-survivor list looks like 43 gaps; most real ones are covered by the other findings. The redaction guarantee is a security property with no test.
- Proposal: (1) `config_debug_hides_the_password`: `format!("{:?}", cfg)` contains `"***"` and not the password (domjudge_config.rs). (2) extend `takes_numbers_as_text` with `{"name":true}` -> `"true"`. (3) mark_seen: `tokio::join!` two `mark_seen(&[1,2,3])` on a multi-thread runtime, repeated ~20 times on fresh stores; assert the two returned sets are disjoint and their union is `[1,2,3]` (can only fail when the interleaving occurs, so it kills the mutant probabilistically; SQLite serialises the writes so it won't flake red on correct code). Otherwise accept as equivalent. (4) Record `render_with` guard and `-=` as equivalent/not worth a test; the four `ticket.rs` timeouts are covered by the contract test in the ticket finding.


### F-038 TEST: wording-coupled tests and 40-line omnibus store test guarding H1

- Hotspot: H1. Severity P3, confidence 0.6. Lens members: TestsBackend.12. Status: **reject** (skeptic: refuted, value 1, risk low; see triage.md).
- Behaviour preserving: yes. Boundary: none.
- Files: crates/backend/tests/auto_print.rs:127-133, crates/backend/tests/store.rs:192-232, crates/backend/tests/ticket.rs:98-122, crates/backend/tests/tracker.rs:19-30, crates/backend/tests/tracker.rs:61-97
- Tests covering: store.rs::a_first_solve_never_moves_and_is_forgotten_with_the_contest_or_filters, ticket.rs::check_*

**[TestsBackend.12] Tests coupled to wording/environment, and one 40-line omnibus store test that guards H1** (tests, tests assert behaviour, not incidental text or environment; failures should name one cause; smell: Obscure Test / Assertion Roulette; P3 0.6)

- Evidence:
```
`assert!(format!("{err:#}").contains("unknown variable"))` and `contains("unexpected argument")` (ticket.rs) depend on Typst's wording; `contains("marking balloon 1 delivered")` on anyhow context text; 'Nothing listens on port 1' relies on the host; `refresh_a_few_times` sleeps 3x600 ms to prove a negative (so each such test costs 1.8 s and passes if the system is merely slow); `a_first_solve_never_moves_and_is_forgotten_with_the_contest_or_filters` makes 9 assertions over 6 settings changes in one test.
```
- Cost: A Typst upgrade or a context rename breaks tests with no behaviour change; a failure in the middle of the omnibus test hides the later rules (this is the main safety net for H1's four `DELETE FROM first_solves` sites, which will be restructured). Slow negative assertions make the auto_print suite the longest in the crate.
- Proposal: Split the store omnibus into one test per rule (contest change clears, same contest keeps on password change, filter change clears, unchanged filters keep, clear_contest clears, stale refresh dropped) using the `record` helper: pure reorganisation, same assertions. Assert on `err.is_err()` plus the mutated line's own marker where possible (e.g. check unknown-variable by compile success of a good template instead of error text) or keep and accept the Typst coupling consciously. Replace port 1 with `common::closed_port()`. For negative assertions, wait on a positive marker (`store.tickets()` contains the id, as `a_delivered_balloon_prints_nothing` already does) instead of fixed sleeps.


### F-039 TEST: core validators assert substrings, messages not pinned; MapUrl survivors

- Hotspot: H4. Severity P2, confidence 0.85. Lens members: TestsCore.2. Status: **accept** (skeptic: confirmed, value 3, risk low; see triage.md).
- Behaviour preserving: yes. Boundary: none.
- Files: crates/core/src/map.rs:14-46, crates/core/src/settings.rs:16-130, crates/core/tests/map.rs:37-66, crates/core/tests/settings.rs:11-98
- Tests covering: crates/core/tests/map.rs, crates/core/tests/settings.rs

**[TestsCore.2] Settings and map validators: tests assert substrings or is_err, so messages are not pinned, and one mutant survives plus one times out** (tests, characterization tests before refactor; parse-dont-validate; smell: Weak assertions (substring / is_err) over user-facing contract; P2 0.85)

- Evidence:
```
// tests/settings.rs
assert!(printer("host:abc", 576, false).validate().is_err());
assert!(printer(":9100", 576, false).validate().is_err());
assert!(printer("host", 500, false).validate().is_err());
assert!(printer("", 576, true).validate().is_err());
// tests/map.rs
assert_eq!(url("  ").normalized(), MapUrl::default());   // survives `normalized -> Default::default()`
// mutants-core-missed: map.rs:16:9 replace MapUrl::normalized -> Self with Default::default()
// mutants-core-timeout: map.rs:43:32 replace + with - in MapUrl::validate
```
- Cost: H4 plans to merge normalized()+validate() into one parse step and says 'keep messages identical'. Today nothing can prove it. The PrinterSettings tests never look at the message, so `Err("No printer address set.")` could replace 'Set the printer address before turning on automatic printing.' unnoticed, or the width message could swap with the port message. The map test for `normalized` uses an input where the mutant `Default::default()` is indistinguishable from the correct result, because only whitespace-only input is tried. The `+ -> -` mutant is detected only by an infinite loop (timeout), so a real regression in placeholder scanning would hang CI rather than fail an assertion; no test validates a URL with two placeholders, or one placeholder after a '}' . Missing edge cases that characterize current behaviour: `host_port("::1")` returns host ":" and port 1, `host:99999`, width 8, 1024, 0, 1032 (a multiple of 8 above the limit), DomjudgeConnection with `http://` only, `validate()` on un-normalized input (the scheme check does not trim, the empty check does).
- Proposal: Before H4, add tests that pin exact messages (assert_eq on the Err string) for every branch of the three validators, and a non-trivial `normalized` case for MapUrl (`"  https://m/{team_id}  "` -> trimmed). Also add a two-placeholder validate case with `assert_eq!(Ok)` and `{team_id}{location}` back to back. Add IPv6/overflow-port cases as characterization of today's behaviour, not as a fix. These tests kill the surviving mutant and make the timeout a normal failure. When H4 lands, update only the call shape (parse/TryFrom), not the expected strings.


### F-040 TEST: core snapshot merge/from_domjudge state and wire-type fixtures thin

- Hotspot: none. Severity P3, confidence 0.68. Lens members: TestsCore.3, TestsCore.4. Status: **accept** (skeptic: plausible, value 1, risk low; see triage.md).
- Behaviour preserving: yes. Boundary: none.
- Files: crates/core/src/balloon.rs:33-35, crates/core/src/balloon.rs:97, crates/core/src/domjudge.rs:38-56, crates/core/src/snapshot.rs:36-50, crates/core/tests/balloon.rs:30-35, crates/core/tests/domjudge.rs:3-27, crates/core/tests/snapshot.rs:64-96
- Tests covering: crates/core/tests/balloon.rs, crates/core/tests/domjudge.rs, crates/core/tests/snapshot.rs

**[TestsCore.3] Core tests miss state that merge() and from_domjudge() carry but never assert** (tests, missing edge cases; smell: Incomplete assertions; P3 0.7)

- Evidence:
```
// snapshot.rs: on error, `..self.clone()` keeps balloons, frozen AND held_problems
let wanted = match new.status { DomjudgeStatus::Error(e) => Snapshot { status: Error(e), print_jobs: new.print_jobs, ..self.clone() }, _ => new };
// tests/snapshot.rs error_keeps_balloons_and_frozen asserts only balloons, frozen, status
// tests/balloon.rs
fn filters(hidden: &[&str]) -> GroupFilters { GroupFilters { hidden: ..., no_first_solve: HashSet::new() } }
// balloon.rs: submitted_at: balloon.time.parse().ok()   // f64::from_str also accepts "NaN" and "inf"
```
- Cost: `held_problems` is never set in any snapshot test, so a rewrite of merge() (for example listing kept fields explicitly, which is the natural cleanup for a struct-update) could drop the held banner on a DOMjudge hiccup and still pass. The balloon tests never put anything in `no_first_solve`, so nothing checks that this set does not hide balloons (hidden and no_first_solve are separate rules in GroupFilters). `"NaN".parse::<f64>()` is Ok, and `now - NaN <= window` is false, so an unreadable-looking time is treated as old, which contradicts the 'unknown counts as recent' rule that auto-print relies on. This is exotic input, so the finding on it is low confidence; the test would only record the current behaviour.
- Proposal: Add `held_problems: vec!["A".into()]` to the fixture in error_keeps_balloons_and_frozen and assert it survives. Add a balloon test with `no_first_solve` containing the team's group that expects the balloon visible. Optionally pin `time: "NaN"` and report the result to the owner as a possible bug (fix would be a behaviour change, so out of scope here).

**[TestsCore.4] Wire-type tests in core use thin fixtures and skip Submission and Judgement entirely** (tests, contract tests against the real shape; smell: Weak assertions (partial field checks); P3 0.65)

- Evidence:
```
let b: Balloon = serde_json::from_str(json).unwrap();
assert_eq!(b.balloon_id, 41);
assert_eq!(b.location.as_deref(), Some("Room 2, seat 14"))
// no test for domjudge::Submission or domjudge::Judgement (judgement_type_id: Option<String>)
```
- Cost: The Balloon fixture is a realistic DOMjudge payload, but only 2 of 9 fields are asserted. Renamed or mistyped fields (`teamid`, `contestproblem`, `time`, `done`) are not checked. Missing keys on Option fields (`location`, `judgement_type_id`) silently deserialize to None, so a wrong `#[serde(rename)]` on them passes any test that uses hand-written JSON. The first-solve rule (backend) rests on Submission and Judgement. Backend tests feed it JSON written by the test author, not a payload captured from DOMjudge, so the shape the rule depends on (RFC 3339 `time` with milliseconds, `judgement_type_id: null` while judging, `"AC"`) is checked against nothing real.
- Proposal: Extend `balloon_deserializes` to assert every field. Add `submission_deserializes` and `judgement_deserializes` with captured DOMjudge payloads (extra fields included, like the existing ones), covering `judgement_type_id: null` and `"AC"`. Pure core tests, no new dependencies.


### F-041 DOCS: print jobs named as refresh trigger; real triggers omitted

- Hotspot: none. Severity P3, confidence 0.9. Lens members: Docs.0. Status: **accept** (skeptic: confirmed, value 2, risk low; see triage.md).
- Behaviour preserving: yes. Boundary: none.
- Files: AGENTS.md:29-29, crates/backend/src/print_jobs.rs:84-119, crates/backend/src/tracker.rs:159-172, crates/backend/src/tracker.rs:17-19
- Tests covering: none

**[Docs.0] Docs name print jobs as a refresh trigger; they publish directly instead, and settings saves are missing from the list** (docs, docs-match-code; smell: Comments (stale comment); P3 0.9)

- Evidence:
```
tracker.rs:17: `/// How often to refresh without a trigger. Only a safety net: the triggers\n/// (event feed, deliveries, print jobs) are the fast path.`
AGENTS.md:29: `tracker.rs refreshes from DOMjudge (every 5 s, or on a trigger from event_feed.rs, deliveries and print jobs)`
print_jobs.rs:93: `tracker.publish_print_jobs().await;` (register, set_enabled and set_delivered never call trigger_refresh)
actual trigger_refresh callers: event_feed.rs:34, tracker.rs set_delivered and start_new_contest, api.rs set_domjudge_connection and set_group_filters
```
- Cost: A contributor reading these lines believes a print job causes a DOMjudge refresh. It does not. It re-reads only SQLite and publishes the print job list. Anyone changing the print-job path, or debugging why the balloon list lags after a webhook call, starts from a wrong model. The real triggers (saving the connection, saving group filters, new contest) are not listed.
- Proposal: Edit the two comments. They should read: triggers are the event feed, deliveries, saving the connection or group filters, and starting a new contest. Print jobs publish their own list through `publish_print_jobs` and do not refresh. Docs only.


### F-042 DOCS: to_print 'at most one per problem' and auto-print rule stated inconsistently

- Hotspot: none. Severity P3, confidence 0.7. Lens members: Docs.1. Status: **accept** (skeptic: plausible, value 1, risk low; see triage.md).
- Behaviour preserving: yes. Boundary: none.
- Files: README.md:69-69, crates/backend/src/printing.rs:192-217, crates/backend/src/printing.rs:196-199
- Tests covering: crates/backend/tests/auto_print.rs, crates/backend/tests/tracker.rs

**[Docs.1] `to_print` doc promises "at most one per problem"; the code has no per-problem limit, and the other statements of the auto-print rule are incomplete** (docs, docs-match-code; smell: Comments (misleading comment); duplicated rule statement; P3 0.7)

- Evidence:
```
/// ... or are that first solve, however\n/// long ago: judging that takes long is how a hold comes about ... At most one per problem.
pub fn to_print(...) {
  ... .filter(|b| !b.done && new.contains(&b.id)
      && (held.contains(&b.id) || b.first_solve || b.submitted_within(now, AUTO_PRINT_WINDOW)))
  .map(|b| b.id).collect() }
// print_new_balloons doc: `queues every balloon Bode hasn't seen yet and that was submitted recently`
// README:69: `Older ones ... wait for Print on their card.`
```
- Cost: The "at most one per problem" sentence follows the whole-rule description, so it reads as a guarantee of the function. Nothing enforces it. When a hold ends, every held balloon of the problem passes the `held` clause and prints, which is the intended behaviour. The sentence only fits the first-solve clause, as the commit message of bd35152 shows ("The first solve now prints too, at most one ticket per problem"). The rule is also stated in three places that disagree: `to_print` has three clauses, `print_new_balloons` and README list only the recency clause, and docs/behaviour.md lists all three. A reader of README or `print_new_balloons` expects a late first solve to wait for Print, but it prints.
- Proposal: Move "at most one per problem" into the first-solve clause: "(the first-solve clause adds at most one balloon per problem)". Have `print_new_balloons` say "the balloons `to_print` picks" instead of a partial rule. Add "a held balloon or the first solve prints however old" to the README sentence, with a link to behaviour.md#tickets. Docs and comments only.


### F-043 DOCS: 'New contest' clears more than documented

- Hotspot: none. Severity P3, confidence 0.75. Lens members: Docs.2. Status: **accept** (skeptic: plausible, value 1, risk low; see triage.md).
- Behaviour preserving: yes. Boundary: none.
- Files: crates/app/src/api.rs:186-190, crates/app/src/views/settings.rs:307-337, crates/backend/src/store.rs:189-201, crates/backend/src/tracker.rs:101-111, docs/behaviour.md:38-38
- Tests covering: crates/backend/tests/store.rs, crates/backend/tests/tracker.rs

**[Docs.2] "New contest" is described as clearing tickets and print jobs; it also clears first solves and the in-memory held set, and the operator docs never describe the button** (docs, docs-match-code; smell: Comments (incomplete comment); documentation gap; P3 0.75)

- Evidence:
```
tracker.rs:101: `/// Forgets every ticket and print job, for a new contest on a DOMjudge that reuses balloon ids.`
api.rs: `/// Empties the ticket and print job records, for a new contest.`
settings.rs: `/// Forgets tickets and print jobs. Asks twice, because it can't be undone.`
store.rs clear_contest (accurate): `/// Deletes every ticket, print job and first solve.` -> `DELETE FROM first_solves; DELETE FROM tickets; DELETE FROM print_jobs`
tracker.rs: `self.held.lock().unwrap().clear();`
```
- Cost: `Store::clear_contest` documents the full rule: three tables plus the held set. Three callers' docs repeat a smaller rule. Stored first solves decide the "first solve" flag on tickets. Someone adding another table, such as a cached map or a new record, has three comments to update and no operator doc to check against. docs/behaviour.md mentions "new contest" only in passing in the first-solve section. The button's effect (balloons seen so far, print jobs, first solves, held set) is not described in plain operator terms anywhere except the UI copy, which also omits first solves.
- Proposal: Make the three doc comments say "tickets, print jobs and first solves (and what was held)", or point at `Store::clear_contest`. Add a short "New contest" paragraph to docs/behaviour.md listing everything it forgets. Changing the UI copy is user-visible text, so leave that to the maintainer.


### F-044 DOCS: AGENTS.md module map (first_solve 'decides holds', no clock.rs) and server.rs header

- Hotspot: none. Severity P3, confidence 0.7. Lens members: Docs.3. Status: **accept** (skeptic: confirmed, value 2, risk low; see triage.md).
- Behaviour preserving: yes. Boundary: none.
- Files: AGENTS.md:29-36, crates/app/src/server.rs:1-2, crates/backend/src/clock.rs:1-6, crates/backend/src/first_solve.rs:1-1, crates/backend/src/tracker.rs:252-318
- Tests covering: crates/backend/tests/first_solve.rs, crates/backend/tests/tracker.rs

**[Docs.3] AGENTS.md module map and `server.rs` header disagree with the code: `first_solve.rs` "decides holds", no `clock.rs`, event feed missing from the module doc** (docs, docs-match-code; smell: Comments (stale/incomplete comment); P3 0.7)

- Evidence:
```
AGENTS.md:30: `first_solve.rs decides holds.`
first_solve.rs returns only `FirstSolve::{Team, Waiting}` per problem. The hold is applied in tracker.rs `settle_first_solves`: `balloons.retain(|b| { let hold = !b.done && waiting.contains(&b.problem_id) && !excluded.contains(...); if hold { held.push(...) } !hold })`
server.rs:1: `//! Server entry point: starts the tracker and the print queue, then serves the app.` (start() also spawns event_feed::follow; AGENTS.md:36 says so)
AGENTS.md backend list names no `clock.rs`, which formats every stored and printed time.
```
- Cost: A reader sent to `first_solve.rs` to change the hold rule finds only the standing computation. The hold decision (not done, problem waiting, team counts) is inside the ~60-line `settle_first_solves`. This is the H2 area, and the map should be right before that refactor. `clock.rs` is where the time zone behaviour (TZ) in README and development.md comes from, and the architecture list does not name it. Neither `server.rs` header nor AGENTS.md carries the whole startup list.
- Proposal: Reword AGENTS.md:30 to "`first_solve.rs` computes each problem's first solve or `Waiting`; `tracker.rs` turns that into holds". Add `clock.rs` (local time for stored and printed timestamps) to the backend list. Add "the event feed" to the `server.rs` module doc. If the H2 refactor moves the hold decision, update the bullet then.


### F-045 DOCS: 'seen' rule for tickets stated narrowly (migration comment is frozen)

- Hotspot: none. Severity P3, confidence 0.6. Lens members: Docs.4. Status: **accept** (skeptic: plausible, value 1, risk low; see triage.md).
- Behaviour preserving: yes. Boundary: applied migrations are never edited (sqlx checksum); fix only the store.rs doc.
- Files: crates/backend/migrations/20261201220000_printing.sql:9-17, crates/backend/src/store.rs:211-215, crates/backend/src/tracker.rs:332-343
- Tests covering: crates/backend/tests/auto_print.rs, crates/backend/tests/store.rs, crates/backend/tests/tracker.rs

**[Docs.4] Migration and store comments say a ticket row means "seen while automatic printing was on"; hidden balloons are marked seen on every refresh regardless** (docs, docs-match-code; smell: Comments (stale comment); P3 0.6)

- Evidence:
```
migration: `-- A row per balloon Bode has seen while automatic printing was on, or has printed. Automatic printing only prints balloons without a row.`
tracker.rs fetch (runs on every refresh, no auto_print check): `// Hidden balloons count as seen, so automatic printing skips them after their group is shown again.\n ... store.mark_seen(&hidden)`
store.rs mark_seen: `/// Gives these balloons a row, and returns the ones that had none.`
```
- Cost: The `tickets` table is the one record of "seen", and its schema comment gives a narrower rule than the code applies. A contributor trusting it would think a row appears only through the auto-print path and `set_printer_settings`. Hidden balloons also get a row with auto-print off. The correct rule (seen = auto-printer decided, hidden, or already shown when auto-print was switched on) is spread over three sites: `print_new_balloons`, `fetch` and `set_printer_settings`.
- Proposal: State the full rule once, in `Store::mark_seen`'s doc, listing the three callers. The migration comment is applied-migration text, and sqlx checksums the file, so edit nothing there. Leave the migration comment as is and log it as a known stale comment.

