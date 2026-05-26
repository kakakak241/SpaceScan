# Project Kernel Manifest — SpaceScan

> **Product name:** SpaceScan — оригинальный анализатор занятого места на диске для Windows 10/11.

## Project

| Field | Value |
|---|---|
| **Goal** | Release-candidate desktop utility: быстрый анализ диска, понятные рекомендации, безопасные действия, RU+EN |
| **Platform v1** | Windows 10, Windows 11 |
| **Platform future** | Linux, macOS (portable core) |
| **Classification** | Desktop utility · Filesystem analyzer · Privacy-first · Dual-mode UX (consumer + pro) |
| **Security level** | Standard-high — приложение работает с ФС, может удалять в корзину; требует guardrails |
| **Kernel** | AI Project Factory Kernel v7 |

## Active AI agents

| Agent | Purpose | Why needed |
|---|---|---|
| `scanner-core-agent` | Rust scanner, MFT/fallback, aggregation, perf | Критический путь производительности |
| `recommendations-agent` | Rule engine, risk tiers, copy/i18n | Ключевая дифференциация продукта |
| `desktop-ui-agent` | Tauri UI, treemap, a11y, themes | Premium UX, не клон WinDirStat |
| `safety-deletion-agent` | Trash-only defaults, path guards, audit log | Снижение риска для обычных пользователей |
| `release-packaging-agent` | Installer, signing, winget, docs | RC-ready distribution |
| `visual-qa-agent` | Screenshots, RU/EN layout, dark/light | Обязательный v7 visual gate |

## Generated skills

| Skill | Purpose | Trigger |
|---|---|---|
| `ntfs-mft-scanning` | MFT fast path + elevation + fallback | Любая работа со scanner core |
| `recommendation-authoring` | Добавление/изменение risk rules | Новые категории файлов/папок |
| `safe-delete-ux` | Confirm dialogs, blocked paths | Delete/trash features |
| `i18n-desktop` | RU/EN strings, layout QA | Любой UI copy |
| `treemap-visualization` | Squarified treemap, legends, drill-down | Main analysis view |
| `visual-qa-ai-eyes` | Screenshot review | Перед release gate |

## Rules

| Rule set | Scope | Enforcement |
|---|---|---|
| `product-originality-rules` | No WinDirStat clone | Block copy of name/UI/icons |
| `privacy-first-rules` | No file list telemetry | Opt-in only |
| `scanner-performance-rules` | MFT when possible | Benchmark on large NTFS |
| `safe-deletion-rules` | Trash default, system path blocks | Code review + tests |
| `i18n-rules` | All strings externalized | Lint/check in CI |
| `visual-qa-rules` | UI changes need screenshots | Release gate |

## MCP

| MCP | Purpose | Status | Fallback |
|---|---|---|---|
| Filesystem | Read project, logs, exports | Available (Cursor) | Local shell |
| Browser/search | Research, competitor checks | Available | WebFetch |
| GitHub | Issues, releases, CI | **Not authenticated** | Manual git + user login |
| Playwright | Optional UI automation | Not configured | Manual screenshots |
| Context7 | Library docs lookup | Not configured | Official docs |

## Context and memory

| File | Policy |
|---|---|
| `context/PROJECT_BRIEF.md` | Source of truth for scope; update on user answers |
| `context/ASSUMPTIONS.md` | Defaults when user says "не знаю" |
| `context/STACK_DECISION.md` | Locked after user confirms or silent accept |
| `memory/decisions-log.md` | Append-only architectural decisions |
| `memory/competitor-notes.md` | Research snapshots |

## Project structure

See `PROJECT_STRUCTURE_DECISION.md`.

## Quality gates

1. Scanner: NTFS MFT scan ≥10× faster than recursive fallback on test volume (cached).
2. UI: All mandatory views functional (tree, map, types, tops, filters, search).
3. Recommendations: All 6 risk tiers rendered with disclaimers.
4. i18n: RU + EN complete for UI strings; no layout breaks on long RU strings.
5. Privacy: Zero outbound file metadata by default.
6. Visual QA: `docs/VISUAL_QA_REPORT.md` with dark/light + both locales.
7. Packaging: Installable artifact + uninstall path documented.

## Blockers before implementation

- [ ] User answers to clarification questionnaire (or explicit accept of defaults)
- [ ] Product name finalized
- [ ] Distribution/signing decisions confirmed
- [ ] GitHub auth if remote repo required
