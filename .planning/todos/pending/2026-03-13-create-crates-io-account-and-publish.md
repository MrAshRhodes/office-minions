---
created: 2026-03-13T09:30:00.000Z
title: Create crates.io account and publish office-minions
area: distribution
files: []
---

## Problem

The crate is ready for publishing (`cargo publish --dry-run` passes, all metadata complete) but needs a crates.io account to make it publicly installable via `cargo install office-minions`.

## Solution

1. Sign up at crates.io using GitHub authentication
2. Generate an API token from crates.io account settings
3. Run `cargo login` with the token
4. Run `cargo publish` to publish the crate
5. Verify installation works: `cargo install office-minions` from a clean environment
