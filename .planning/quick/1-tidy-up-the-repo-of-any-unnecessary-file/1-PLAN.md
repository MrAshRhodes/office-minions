---
phase: quick
plan: 1
type: execute
wave: 1
depends_on: []
files_modified:
  - .gitignore
autonomous: true
requirements: []
must_haves:
  truths:
    - "No empty directories exist in .planning/phases/ (phases were archived to milestones/)"
    - ".gitignore covers Rust build artifacts and common temp files comprehensively"
    - "Working tree is clean with no untracked files that should not be committed"
  artifacts:
    - path: ".gitignore"
      provides: "Comprehensive ignore rules for Rust project"
      contains: "/target"
  key_links:
    - from: ".gitignore"
      to: "target/"
      via: "direct path exclusion"
      pattern: "/target"
---

<objective>
Tidy the repo after v1.0 milestone archival so it is clean and ready for `/gsd:new-milestone`.

Purpose: Prevent stale artifacts, empty directories, and missing .gitignore entries from cluttering the next development cycle.
Output: Clean working tree, empty phases/ directory removed, comprehensive .gitignore in place.
</objective>

<execution_context>
@/Users/ashley.rhodes/.claude/get-shit-done/workflows/execute-plan.md
@/Users/ashley.rhodes/.claude/get-shit-done/templates/summary.md
</execution_context>

<context>
@.planning/STATE.md
@.planning/PROJECT.md
</context>

<tasks>

<task type="auto">
  <name>Task 1: Expand .gitignore for Rust and common temp files</name>
  <files>.gitignore</files>
  <action>
The current .gitignore contains only `/target`. Expand it to cover:

- `/target` (already present — keep it)
- `Cargo.lock` should NOT be ignored for binaries (it is correctly committed — do not add it)
- `*.rs.bk` (rustfmt backup files)
- `.DS_Store` (macOS metadata)
- `*.swp`, `*.swo` (Vim swap files)
- `*.orig` (merge originals)
- `.env`, `.env.local` (secrets — precaution)
- `*.log` (log files)

Write the updated .gitignore with these additions. Keep `/target` as the first entry.
  </action>
  <verify>
    <automated>cat /Users/ashley.rhodes/proj/scripts/learning-projects/vibe-agent-office/.gitignore</automated>
  </verify>
  <done>.gitignore contains at minimum: /target, *.rs.bk, .DS_Store, *.swp entries</done>
</task>

<task type="auto">
  <name>Task 2: Remove empty .planning/phases/ directory and verify clean state</name>
  <files>.planning/phases/</files>
  <action>
The .planning/phases/ directory is empty (all phases were archived to .planning/milestones/v1.0-phases/ during v1.0 milestone completion). It should be removed to keep the planning structure clean.

Steps:
1. Confirm .planning/phases/ is empty: `find .planning/phases -type f` should return nothing
2. Remove the empty directory: `rmdir .planning/phases`
3. Verify git status is clean: `git status` should show "nothing to commit, working tree clean" after staging and committing the .gitignore change and directory removal

Stage and commit both changes (.gitignore update + phases/ removal) together:
- `git add .gitignore`
- `git rm -r --cached .planning/phases/ 2>/dev/null || true` (in case git tracks the empty dir)
- Commit with message: `chore: expand .gitignore and remove empty phases directory`

If `rmdir` fails (directory not truly empty), list the contents and do NOT delete — report what is there instead.
  </action>
  <verify>
    <automated>git -C /Users/ashley.rhodes/proj/scripts/learning-projects/vibe-agent-office status</automated>
  </verify>
  <done>
- .planning/phases/ directory no longer exists (or is confirmed non-empty and left intact with note)
- Working tree is clean (git status: "nothing to commit")
- .gitignore changes are committed
  </done>
</task>

</tasks>

<verification>
After both tasks:
- `cat .gitignore` shows comprehensive rules beyond just `/target`
- `ls .planning/phases/` returns "No such file or directory" (directory removed)
- `git status` returns "nothing to commit, working tree clean"
- `find . -name ".DS_Store" -not -path "./.git/*"` returns nothing (or is now gitignored)
</verification>

<success_criteria>
- .gitignore is comprehensive for a Rust binary project
- Empty post-archival directories are cleaned up
- Repo is in a clean state ready for `/gsd:new-milestone`
</success_criteria>

<output>
After completion, create `.planning/quick/1-tidy-up-the-repo-of-any-unnecessary-file/1-SUMMARY.md` with what was changed, what was found to be already clean, and any notes for the next milestone.
</output>
