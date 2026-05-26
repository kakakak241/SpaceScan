# Stopping Criteria — SpaceAtlas

Concrete "done" conditions per layer. Implementation must not start until user confirms questionnaire or accepts `context/ASSUMPTIONS.md`.

## Global release stop condition

SpaceAtlas v1 RC is done when **all** release gates in `RELEASE_GATES.md` pass and `docs/VISUAL_QA_REPORT.md` exists with no P0/P1 visual defects open.

---

## Layer: Product & requirements

**Done when:**
- PRD sections 1–9 mapped to implemented features or explicit deferrals with user approval
- All 6 recommendation risk tiers visible in UI with disclaimer copy RU+EN
- Simple vs Professional mode behaviors documented and implemented

**Evidence:** `docs/PRD.md`, manual walkthrough checklist

**Stop (do not ship):** Missing recommendation disclaimers; auto-delete without confirmation

---

## Layer: Scanner core (Rust)

**Done when:**
- Disk + folder selection works on local NTFS volumes
- MFT fast path when elevated; graceful fallback when not
- Progress events: speed, current path, file count, bytes, cancel
- Access denied errors collected, not fatal
- Hardlink dedup on Windows
- Scan stoppable within 2s on large trees

**Evidence:** `cargo test` in core crate; benchmark script output in `docs/PERF_NOTES.md`

**Stop:** MFT-only mode with no fallback; silent failure on permission errors

---

## Layer: Recommendations engine

**Done when:**
- Rule catalog covers: Windows, Program Files, Users, AppData, Temp, node_modules, installers, media, unknown
- Each item shows: what it is, why large, suggested action, risk tier
- No "safe to delete" without disclaimer
- Rules data-driven (JSON/TOML), not hardcoded strings only

**Evidence:** Unit tests per rule; snapshot tests RU+EN

---

## Layer: Desktop UI (Tauri + React)

**Done when:**
- Views: tree, treemap, file types, top folders, top files
- Filters, search, sort, breadcrumbs, open in Explorer
- Dark + light themes; system default
- Keyboard navigation for main flows
- Empty/loading/error/cancel states designed

**Evidence:** Visual QA report; manual keyboard pass

**Stop:** WinDirStat 3-pane clone; untranslated strings

---

## Layer: Safe deletion

**Done when:**
- Default = Recycle Bin via shell API
- Confirmation shows affected paths + total size
- Blocked paths without advanced override: `Windows`, `Program Files`, `Program Files (x86)`, `System32`, `$Recycle.Bin`, etc.
- Local audit log JSONL in app data
- Restore point warning before bulk delete (>N files or >X GB)

**Evidence:** Integration tests with temp dirs; blocked path tests

**Stop:** Permanent delete as default; delete without list review

---

## Layer: i18n

**Done when:**
- 100% UI strings in locale files
- Language switcher persists
- Fallback: EN
- `docs/i18n.md` explains adding a language

**Evidence:** Missing-key lint script; RU layout screenshots

---

## Layer: Accessibility

**Done when:**
- Focus visible on interactive controls
- ARIA labels on primary actions
- Contrast ≥ WCAG AA for text/UI chrome
- Reduced motion respects `prefers-reduced-motion`
- Screen reader smoke test on welcome + scan + results

**Evidence:** Checklist in `docs/A11Y_CHECKLIST.md`

---

## Layer: Privacy

**Done when:**
- No network calls except optional updater (off by default)
- Privacy policy markdown in app
- Crash reports off by default

**Evidence:** Network audit in test build

---

## Layer: Packaging & deployment

**Done when:**
- NSIS installer + portable zip build on Windows
- Versioning semver in app
- Uninstall works
- `DEPLOYMENT.md` complete with signing instructions

**Evidence:** Clean VM install test notes

---

## Layer: Documentation (v7)

**Done when:**
- `DOCUMENTATION_MATRIX.md` all baseline items checked
- User quick start RU+EN
- Developer architecture doc
- `CODE_COMMENT_COVERAGE.md` targets met for public APIs

---

## Layer: Visual QA (v7 mandatory)

**Done when:**
- App run locally; screenshots of: welcome, scan progress, results simple, results pro, recommendations, delete confirm, settings, empty state
- Dark + light × EN + RU key screens
- `docs/VISUAL_QA_REPORT.md` published

**Stop if:** No screenshot capability — escalate to user for permission/tooling

---

## Explicit non-goals (v1)

- Microsoft Store submission
- Duplicate finder full implementation (unless user elevates priority)
- Linux/macOS GUI shipping (core portability only)
