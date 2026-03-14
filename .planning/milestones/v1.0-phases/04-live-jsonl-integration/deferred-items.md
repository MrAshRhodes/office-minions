# Deferred Items — Phase 04

## Pre-existing Issues (out of scope for current task)

### tests/jsonl_tests.rs references missing `jsonl` module

**Found during:** Plan 04-02, Task 1
**Status:** OUT OF SCOPE — pre-existing file, not caused by 04-02 changes
**Detail:** `tests/jsonl_tests.rs` was added as a test scaffold (untracked in git at plan 04-02 start)
and imports `office_minions::jsonl::{...}` which does not yet exist.
This causes `cargo test` (full suite) to fail to compile the `jsonl_tests` binary.
**Resolution:** Plan 04-03 will create `src/jsonl.rs` with the required exports,
at which point `cargo test` will compile fully. This file is part of the
Plan 04-03 TDD RED phase.
**Impact:** `cargo test --test watcher_tests` and `cargo test --test app_tests`
and `cargo test --test render_tests` all pass cleanly (66 tests). Only the
not-yet-implemented `jsonl_tests` binary fails to compile.
