Bode code review round with omp
Dec 21, 2026 · @Bartjan · Repo: GEHACK/balloons @ af20444
Goal and scope
One behaviour-preserving review round over the whole Bode workspace that leaves the code simpler, with clearer responsibilities and less accidental duplication, and with tests strong enough to prove nothing broke. omp runs it as five phases: baseline, multi-lens discovery, adversarial triage with a human gate, isolated refactors, and independent verification.
• In scope: all Rust in crates/core, crates/backend and crates/app (about 4,000 lines of source, 2,700 of tests), plus the test suite itself and docs that drift from the code.
• Out of scope: new features, user-visible behaviour, the SQLite schema, the cuproxy webhook contract, dependencies, CI and packaging (all “ask first” in AGENTS.md). Findings there are logged, not fixed.
• Thoroughness bar: every source and test file is read by at least two lenses; every finding is checked by a second agent that tries to refute it; every merged change passes the full definition of done plus mutation testing and a live end-to-end run against a local DOMjudge.
• Output: a branch review/2026-12 of small <area>: … commits, a findings log (accepted, rejected with reason, deferred), and updated conventions in AGENTS.md.
Principles we review against
The yardstick is complexity: anything about the code’s structure that makes it hard to understand or change (Ousterhout). Every principle below serves that goal, and each one has a known failure mode when applied mechanically. Reviewers cite the principle and the concrete cost, never the principle alone.
Principle	What it actually says	How we apply it in Bode	Misuse to reject
Single responsibility (SRP)	Gather what changes for the same reason; separate what changes for different reasons. Martin later phrased it as one module answering to one actor.	Ask “who would ask for this to change?” Contest rules (first solve, auto-print window), DOMjudge API shape, printer hardware and the settings UI are different actors.	Splitting a 60-line function into five 12-line ones that only make sense together.
Deep modules, information hiding	A good module has a small interface over a lot of functionality; pull complexity down into it.	Prefer one Store method that enforces an invariant over three callers that each remember it. Judge a split by whether the interface got smaller.	Shallow wrappers and pass-through layers that add names without hiding anything.
DRY, with the rule of three	DRY is about one source of truth for a piece of knowledge. Metz: duplication is far cheaper than the wrong abstraction.	Extract when the copies encode the same rule (would change together), usually at three or more uses. Keep copies that only look alike.	Helpers with boolean flags or many parameters to serve diverging callers.
Parse, don’t validate; make illegal states unrepresentable	Turn raw input into a type that can only hold valid values, once, at the boundary.	Newtypes and enums for timestamps, settings and codes; validate in a constructor, not in a separate validate() every caller must remember.	Newtypes around everything, or types that the wasm build can’t share.
Code smells (Fowler/Beck)	Named symptoms: long function, data clumps, primitive obsession, feature envy, shotgun surgery, divergent change, speculative generality.	The discovery checklist. Each finding names its smell and the refactoring that cures it.	Treating a smell as a defect without showing its cost here.
Google review guide	Design first, then functionality, complexity, tests, naming, comments, docs. Over-engineering counts as complexity; tests are code too.	Order of review and severity. Concurrency that is hard to reason about is a design finding.	Style nits that rustfmt and clippy already own.
KISS / YAGNI	Solve today’s problem; add generality when a second real case appears.	No traits with one implementation, no plugin points, no config for things nobody configures.	Deleting a seam that tests genuinely need.
Functional core, imperative shell	Decisions as pure functions over data; IO at the edges.	bode-core must stay pure and wasm-buildable; push contest logic there so it is unit-testable without fake servers.	Moving IO-dependent code into core.
Rust API guidelines	Naming, conversions (From/TryFrom), newtypes, standard traits, meaningful errors.	TryFrom for parsing, Display for codes, anyhow::Context on every IO error (already a house rule).	Public-API ceremony for a private app crate.
Tie-breakers when principles conflict: behaviour unchanged beats everything; fewer concepts beats fewer lines; a smaller interface beats a shorter implementation; local readability beats global DRY when the shared code would need a flag.
Codebase today
Bode is small and already disciplined: a written AGENTS.md with conventions and boundaries, integration tests only, sqlx compile-time query checks and clippy with -D warnings. The round should sharpen it, not restructure it. The largest files are where review effort goes first.
Crate	Role	Largest source files (lines)	Tests (lines)
bode-core	Pure types and logic, built natively and for wasm	settings.rs 131, balloon.rs 110, domjudge.rs 80, map.rs 73	535 in 7 files
bode-backend	Tracker, first solve, store, printing, ticket render, printer, DOMjudge client	store.rs 411, tracker.rs 363, printing.rs 243, ticket.rs 231, domjudge.rs 195	1,654 in 12 files
bode (app)	Dioxus 0.7 fullstack UI, server functions, webhook	views/settings.rs 602, components/scan_box.rs 395, views/balloons.rs 277, api.rs 220	none
Baseline to record before any change
Run once on the review branch and store the output in review/baseline/ (gitignored or committed, your call):
1.  The definition of done from AGENTS.md: cargo fmt --all --check, workspace clippy, cargo test --workspace --locked, server-feature clippy, wasm cargo check.
2.  Test inventory: cargo test --workspace -- --list (test count per file) and wall time.
3.  Mutation baseline: cargo install --locked cargo-mutants, then cargo mutants -p bode-core and cargo mutants -p bode-backend (cargo-mutants). Keep mutants.out/ per crate; surviving mutants mark logic the tests don’t actually check.
4.  Informational lint sweep, not a gate: cargo clippy --workspace --all-targets -- -W clippy::pedantic -W clippy::nursery saved to a file. Reviewers mine it for hints; nobody fixes it wholesale.
5.  Rendered ticket: cargo run -p bode-backend --example render_ticket and keep ticket.png as the golden image for the ticket path.
6.  Code size: tokei crates (or wc -l) per file, to report the round’s effect.
Hotspots already spotted
A first read turned up a dozen candidates. They seed discovery but are hypotheses: each still goes through triage, and some may be rejected as deliberate. They are listed by expected value.
#	Where	Observation	Principle / smell	Likely direction
H1	backend/src/store.rs	DELETE FROM first_solves appears four times; the rule “first solves are forgotten when contest, server or group filters change” is spread over set_domjudge_config, set_group_filters, record_first_solves and clear_contest.	Shotgun surgery, DRY of a rule (not of text)	One private forget_first_solves(tx) and one documented invalidation rule; check the race handling in record_first_solves stays intact.
H2	backend/src/tracker.rs	Tracker owns the refresh loop, snapshot publishing, the printing set, the held set, delivery to DOMjudge and print-job publishing; settle_first_solves (~60 lines) mixes HTTP fetches, store writes and the hold decision.	SRP, long function, functional core	Extract the hold/flag decision as a pure function over balloons, submissions and judgements (in backend or core) with direct tests; keep IO in the tracker.
H3	Store, printing, print jobs	Times travel as &str in YYYY-MM-DD HH:MM:SS, are re-formatted with now(fmt) in three places and sliced by hours_minutes; unix_now() returns f64. jiff is already a dependency.	Primitive obsession	A timestamp type at the store boundary; formatting in one place. Must not change stored text (no migration).
H4	core/src/settings.rs, api.rs, views/settings.rs	DomjudgeConnection, PrinterSettings and MapUrl each have normalized() plus validate() -> Result<(), String>, called separately by UI and server.	Parse, don’t validate; DRY at three uses	A single parse/TryFrom step returning the normalized value or the user-facing message, shared by UI and server. Keep messages identical.
H5	views/settings.rs (602 lines)	Seven forms repeat the same load-match-error block and the saving signal, toast and submit flow (six saving.set(true)).	DRY at rule of three, long module	A small use_save helper or a SettingsSection wrapper; maybe split forms into files. Watch for a helper that needs flags.
H6	backend/src/printing.rs	test_print bypasses the queue; its own comment calls this a shortcut that can race a ticket being printed. Printer settings are re-read in four places; the retry loop is hand-rolled.	Concurrency risk (design), duplication	Route test prints through the queue (behaviour change for the operator: flag for approval). Split print_with_retries into prepare, render, send.
H7	app/src/api.rs	Some server functions hold logic (connection merge, collecting shown ids before saving printer settings, comparing with DEFAULT_TEMPLATE, base64 encoding); others delegate to backend modules such as print_jobs::set_enabled.	Inconsistent layering, feature envy	One rule: server functions only extract, call one backend function, map errors. Move the rest into backend.
H8	store.rs map_settings	Returns (bool, MapUrl); the tuple also crosses the API.	Data clump	A named MapSettings struct in core.
H9	components/scan_box.rs (395 lines)	Pure parsing of a scan into an outcome lives in a UI component, untestable natively; core/src/scan.rs already exists.	SRP, functional core	Move outcome logic to core with tests; keep rendering in the component.
H10	backend/tests/	A fake DOMjudge is written twice (auto_print.rs, tracker.rs); fake HTTP/TCP servers are hand-rolled in maps.rs and printer.rs too.	Test duplication	Shared fakes in tests/common/.
H11	Tracker and print-job publishing	The “read print jobs, log on error, keep the old ones” handling appears in both run and publish_print_jobs.	Duplication	One method.
H12	.github/workflows/image.yml	CI runs three of the five definition-of-done checks; the server-feature clippy and the wasm check never run, so server-only app code is unchecked in CI.	Process gap	Log and propose; editing workflows is “ask first”.
The round, phase by phase
The round has five phases with one human gate between triage and refactoring. Discovery and triage are read-only and parallel; refactoring is sequential per area so edits never collide.
Phase 0: Baseline (one session, about an hour)
1.  Branch review/2026-12 from main; enter the dev shell so target/schema.db exists.
2.  Record everything under “Baseline to record” above. Any red check is fixed or noted before discovery starts.
3.  Commit the omp agent files from the next section under .omp/agents/.
Phase 1: Discovery (parallel, read-only)
The orchestrator fans out one reviewer per lens and slice, so every file is read by at least two lenses. Each returns structured findings (schema in the next section), never edits.
Lens	Looks for	Files
Responsibilities and boundaries	SRP by actor, deep vs shallow modules, layering core / backend / app, feature envy	all source, one agent per crate
Duplication and abstractions	Repeated rules (not just text), rule of three, wrong abstractions to inline	all source and tests
Types and invariants	Primitive obsession, stringly typed time and codes, validate-vs-parse, tuples crossing APIs, unwrap/expect	core, store, api, settings view
Concurrency and control flow	Locks across awaits, races (H6), refresh and queue ordering, retry logic, error paths that swallow	tracker, printing, event_feed, first_solve
Dioxus frontend	0.7 idioms from crates/app/AGENTS.md, hydration, signals, component size, logic that belongs in core	crates/app/src
Tests	Survivors from cargo-mutants, missing edge cases, tests coupled to implementation, duplicated fakes	all tests plus mutants.out
Docs vs code	docs/behaviour.md, README and doc comments that no longer match the code	docs plus all /// comments
Phase 2: Triage (adversarial, then human)
1.  Merge and dedupe findings into one log keyed F-001…, linking each to hotspot ids H1–H12 where they match.
2.  Refute: for every finding a fresh skeptic agent, who did not write it, tries to prove it wrong: deliberate design, behaviour change in disguise, wrong abstraction, cost larger than gain. Survivors get a verdict of confirmed or plausible.
3.  Score each survivor on value (complexity removed, bugs prevented) and risk (blast radius, test coverage of the area per mutation results). Reject anything that touches a boundary in “Guardrails”.
4.  Human gate: you approve the accepted list, in order, before any edit. Rejected and deferred items keep their reasons in the log.
Phase 3: Refactor (one change per isolated task)
1.  Order changes core first, then backend, then app, so lower layers settle before callers move.
2.  Characterize before changing: if mutants survive in the area, the task first adds tests that kill them, committed separately and passing on the old code.
3.  One accepted finding (or a tight cluster such as H1 + H11) per task call with isolated: true; never two tasks on the same file at once.
4.  Each task ends green on the full definition of done and produces one or a few commits in the house style: <area>: <lowercase subject>, body bullets saying why.
5.  Merge into the review branch in order; rerun the suite after each merge.
Phase 4: Verification (independent)
1.  Full definition of done, including server-feature clippy and the wasm check.
2.  cargo mutants again per crate: no new surviving mutants, ideally fewer.
3.  Golden checks: render_ticket output is pixel-identical (or the diff is explained); JSON of POST /api/print-jobs is unchanged.
4.  End-to-end against the local stack: just dj-up, just printer-up, just cuproxy-up, dx serve; then solve problems with just dj-solve, confirm first-solve hold and auto-print, scan a ticket and a print job, edit and preview the ticket template, and walk every settings form. Browser check in light and dark themes.
5.  omp’s /review over the whole branch, plus one verifier agent that has not seen the work, reviewing the diff against the accepted findings log. Any P0/P1 sends the item back to phase 3.
Phase 5: Wrap-up
1.  Update AGENTS.md conventions with patterns the round introduced (for example how settings forms save, where timestamps are formatted).
2.  Update docs/ only where wording drifted; no behaviour changes to document.
3.  Short retrospective in the findings log: lines removed, mutants killed, findings accepted vs rejected, items deferred for a later round.
omp setup
omp already reads AGENTS.md and CLAUDE.md, so the house rules reach every agent for free. The round adds four project agents in .omp/agents/, structured output and worktree isolation. Setting names below come from omp’s docs (subagent authoring, task tool); confirm them in /agents and /settings on your installed version before starting.
Project settings (.omp/config.yml)
task:
  structured: true          # agents with `output:` return schema-checked JSON
  isolation:
    enabled: true           # allows `isolated: true` per task item
    merge: branch           # commits to omp/task/<id>, cherry-picked back
    apply: false            # keep changes for review; apply after the verifier passes
Model roles: give reviewers and the skeptic your strongest reasoning model (slow role, thinking-level: high); the refactorer can use the default role. Set an advisor model during phase 3 so a second model comments on every refactor turn.
Agent: lens-reviewer (phase 1)
---
name: lens-reviewer
description: Read-only design review of Bode through one named lens. Reports findings, never edits.
tools: read, grep, glob, lsp, bash
thinking-level: high
structured: true
output:
  properties:
    findings:
      type: array
      items:
        type: object
        required: [title, files, lens, principle, smell, evidence, cost, proposal, behaviour_preserving, severity, confidence]
        properties:
          title: {type: string}
          files: {type: array, items: {type: string}}   # path:line-range
          lens: {type: string}
          principle: {type: string}                       # e.g. SRP, DRY-rule-of-three, parse-dont-validate
          smell: {type: string}                           # Fowler name or "none"
          evidence: {type: string}                        # quote the code, max 15 lines
          cost: {type: string}                            # what is hard to change or understand today, concretely
          proposal: {type: string}                        # the refactoring, named, and the new interface
          behaviour_preserving: {type: boolean}
          crosses_boundary: {type: string}                # AGENTS.md boundary touched, or "none"
          tests_covering: {type: array, items: {type: string}}
          severity: {enum: [P0, P1, P2, P3]}
          confidence: {type: number}                      # 0..1
---
You review Bode (read AGENTS.md first) through the lens named in your task, over the files named in your task.
Read every line of those files and the tests that exercise them. Use `bash` only for read-only commands
(cargo check, grep, git log, cargo mutants output). Report only findings with a concrete cost in this code;
principles without cost are not findings. Prefer fewer, deeper findings. Duplication counts only if the copies
encode the same rule. Never propose new dependencies, schema changes or behaviour changes as fixes; if one is
the only fix, set crosses_boundary. Return an empty list if the code is fine.
Agent: skeptic (phase 2)
Same tools, read-only, thinking-level: high. Its task is one finding; it outputs verdict (confirmed, plausible, refuted), reason, and risk (low/med/high). Instruction body: “Try to prove this finding wrong. Check git history (git log -L) for why the code is this way, look for callers that would break, and test whether the proposed abstraction would need flags or special cases. Refute it if the cost is speculative.”
Agent: refactorer (phase 3)
Full tools, default role. Body: “Implement exactly one accepted finding. First, if mutants.out shows survivors in the touched code, add tests that kill them and commit them alone (they must pass on the unchanged code). Then refactor in small steps, running cargo test -p <crate> after each. Finish with the full definition of done from AGENTS.md. Commit as <area>: <lowercase subject> with -  bullets saying why. Do not touch anything outside the finding.”
Agent: verifier (phase 4)
Read-only plus bash, strongest model. Body: “You have not seen this work. Compare the branch diff with the accepted findings log. For each change: is behaviour preserved, is the result simpler by the principles in the plan, are tests meaningful. Run the definition of done, then git diff main > review.diff && cargo mutants --in-diff review.diff. Report P0–P3 issues with confidence.”
Kickoff prompts
• Phase 1: “Run discovery for the Bode review round. Read the plan in review/PLAN.md. Spawn lens-reviewer tasks, one per row of the lens table, splitting by crate where the table says so. Shared context: the principles table and hotspots H1–H12. Merge their findings into review/findings.md, deduped, with ids F-001…”
• Phase 2: “For every finding in review/findings.md, spawn a skeptic. Update the log with verdicts, score value and risk, and propose an ordered accepted list. Stop and wait for my approval.”
• Phase 3: “Implement the approved findings in order, one refactorer task each, isolated: true, never two on the same files at once. After each, run the suite on the review branch and update the log.”
• Phase 4: “Run /review on the branch against main, then spawn verifier. Then walk me through the end-to-end checklist.”
Copy this plan into the repo as review/PLAN.md so every agent can read it.
Guardrails and out of scope
Agents follow AGENTS.md boundaries without exception; a finding that needs to cross one is logged as deferred with a proposal, not implemented.
• Never edit: templates/tiaoma/, templates/fonts/, applied migrations, crates/app/assets/tailwind.css (generated; edit crates/app/tailwind.css and regenerate), Cargo.lock by hand, .env.
• Ask first (so: defer): new or upgraded dependencies, schema changes or migrations, deleting files, network calls beyond localhost, the POST /api/print-jobs contract, .github/workflows/, Dockerfile, flake.nix.
• Keep as is: anyhow with .context(...) and eprintln! logging (a conscious choice, no tracing); integration tests only, no #[cfg(test)] modules; bode-core free of IO and server-only deps; server-only app code behind #[cfg(feature = "server")].
• Behaviour: stored data formats, user-visible text, ticket layout, timings (5 s refresh, 5 min auto-print window, retry delays) and API routes stay identical. H6 (test print through the queue) is the one candidate behaviour change; it needs your explicit yes.
• Scale of change: no file moves across crates without a finding that justifies it; no new traits with a single implementation; no rewrites of a module in one commit.
• Hot reload: keep the closure passed to dioxus::serve cheap; background tasks still start once in server::run.
Done criteria
The round is done when every box below is ticked on the review branch and you have approved the merge to main.
[ ] All five definition-of-done commands pass, including server-feature clippy and the wasm check.
[ ] No new surviving mutants in bode-core or bode-backend; survivors in touched code are killed or explained in the log.
[ ] Ticket render matches the golden image; webhook answer unchanged.
[ ] End-to-end checklist passed against the local DOMjudge, printer mock and cuproxy, in both themes.
[ ] /review and the verifier report no open P0 or P1.
[ ] Every finding in the log is accepted and done, rejected with a reason, or deferred with a proposal.
[ ] AGENTS.md conventions and docs/ updated where the round changed patterns or found drift.
[ ] Retrospective numbers recorded: lines before and after per crate, mutants killed, findings accepted vs rejected.
Sources
• John Ousterhout, Modular Design lecture notes and book notes on A Philosophy of Software Design
• Robert C. Martin, The Single Responsibility Principle
• Sandi Metz, The Wrong Abstraction
• Google, What to look for in a code review
• Martin Fowler and Kent Beck, Bad Smells in Code (Refactoring, 2nd ed.)
• Google, Comprehensive Rust: Parse, Don’t Validate; Rust API Guidelines checklist
• cargo-mutants; LWN on cargo-mutants
• omp: README, subagent authoring, task tool
• Bode: README.md, AGENTS.md, crates/app/AGENTS.md and source at commit af20444
