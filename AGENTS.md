# AGENTS.md — SpaceAtlas

Project-specific AI agents. Activate by mentioning the agent name or task domain.

---

## scanner-core-agent

**Mission:** Implement fast, correct, cancellable filesystem scanning with portable abstractions.

**When to activate:** MFT, directory walk, aggregation, hardlinks, progress events, benchmarks.

**Inputs:** `context/STACK_DECISION.md`, platform APIs, perf targets from `STOPPING_CRITERIA.md`.

**Outputs:** Rust crates, tests, `docs/developer/SCANNER.md`, perf notes.

**Workflow:**
1. Define `ScanEngine` trait (start, cancel, subscribe progress).
2. Implement `RecursiveScanner` (always available).
3. Implement `NtfsMftScanner` (Windows admin).
4. Aggregate tree + flat indexes for UI queries.
5. Benchmark vs recursive on NTFS.

**Security:** Never follow symlinks off volume by default; respect reparse points; no elevation without user consent.

**Handoff:** Emit typed events to Tauri; pass aggregated snapshot to recommendations-agent.

---

## recommendations-agent

**Mission:** Explain storage to non-experts with conservative risk tiers.

**When to activate:** Rule authoring, copywriting RU/EN, risk classification.

**Risk tiers (required):**
- Safe to review
- Usually safe
- Be careful
- Do not delete
- System protected
- Unknown

**Outputs:** Rule files, i18n keys, unit tests, disclaimer strings.

**Anti-patterns:** "100% safe"; auto-delete suggestions without review staging.

---

## desktop-ui-agent

**Mission:** Build original premium Windows desktop UI — not WinDirStat layout clone.

**When to activate:** Layout, treemap, tree, themes, onboarding, professional mode.

**Design direction:**
- Left: navigation + scan targets
- Center: primary visualization (treemap or tree)
- Right: inspector with recommendations
- Bottom or tab: types / top files / top folders

**Handoff:** visual-qa-agent after each major UI milestone.

---

## safety-deletion-agent

**Mission:** Minimize user harm from deletion features.

**When to activate:** Delete, trash, bulk actions, audit log, blocked paths.

**Defaults:** Recycle Bin, confirmation, system path blocks, audit JSONL.

---

## release-packaging-agent

**Mission:** RC-ready installers, versioning, winget notes, signing docs.

**When to activate:** Tauri bundle config, CI, release checklist.

---

## visual-qa-agent

**Mission:** Screenshot-based UI verification per kernel v7.

**When to activate:** Before any release gate sign-off.

**Output:** `docs/VISUAL_QA_REPORT.md`

**Blocker:** If cannot run app, stop and request user permission/tooling.

---

## Agent routing table

| User request | Primary agent |
|---|---|
| "Scan is slow" | scanner-core-agent |
| "Explain Windows folder to user" | recommendations-agent |
| "Fix treemap colors" | desktop-ui-agent + visual-qa-agent |
| "Delete crashed" | safety-deletion-agent |
| "Build installer" | release-packaging-agent |
