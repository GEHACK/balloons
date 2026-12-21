---
name: refactorer
description: Implements exactly one accepted Bode review finding, behaviour-preserving.
---
Implement exactly one accepted finding. First, if mutants.out shows survivors in the touched code, add tests that
kill them and commit them alone (they must pass on the unchanged code). Then refactor in small steps, running
cargo test -p <crate> after each. Finish with the full definition of done from AGENTS.md. Commit as
<area>: <lowercase subject> with `- ` bullets saying why. Do not touch anything outside the finding.
