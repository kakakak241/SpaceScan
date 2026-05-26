# External Discovery Report — SpaceAtlas

**Date:** 2026-05-26  
**Method:** Internet-first discovery + kernel vendor scan + environment tool check

## 1. Project classification

| Dimension | Classification |
|---|---|
| Product type | Desktop utility / system tool |
| Domain | Filesystem analysis, storage visualization, safe cleanup guidance |
| Risk | Medium-high (filesystem access, optional deletion) |
| Complexity | High (perf-critical scanner + rich UI + recommendation engine) |
| Release bar | Release candidate, not MVP |
| Primary platform | Windows 10/11 |
| Future platforms | Linux, macOS via portable core |

## 2. Environment & access check

| Check | Result |
|---|---|
| Git | 2.43.0 — OK |
| Rust | 1.93.1 — OK |
| Node | 22.22.0 — OK |
| .NET SDK | **Not installed** — WinUI path blocked |
| GitHub CLI | **Not authenticated** — run `gh auth login` before repo/PR automation |
| winget | 1.28.240 — OK for future publishing |
| Tauri CLI | Not verified globally — install during bootstrap |
| Code signing cert | **Not detected** — assume unsigned dev builds |
| Screenshot/visual QA | Cursor shell available; Playwright MCP not configured |

## 3. Code signing assessment

**Needed for RC public distribution:** Yes, strongly recommended.

| Without signing | With signing |
|---|---|
| SmartScreen warnings | Smoother install trust |
| Harder enterprise adoption | winget/Store-ready path |
| User friction on first run | Brand trust |

**Default plan:** Ship unsigned alpha internally; RC public builds require Authenticode cert (user-provided or CI secret).

## 4. Distribution channels assessment

| Channel | v1 recommendation |
|---|---|
| GitHub Releases | Primary |
| Portable ZIP | Yes |
| NSIS installer | Yes (Tauri default) |
| MSI | Optional second artifact |
| Microsoft Store | Defer |
| winget | Post-signing manifest |
| Chocolatey / Scoop | Community packages later |
| Russia | GitHub + direct download; document mirror if needed |
| International | GitHub + winget |

## 5. Product website

**v1:** GitHub project README + Releases sufficient.  
**Optional:** Single-page landing (`spaceatlas.app` TBD) when name finalized — not blocking scanner/UI work.

## 6. Telemetry / analytics

**Recommendation:** None by default. Optional anonymous crash reports later with explicit opt-in, no filenames/paths.

## 7. Competitor analysis (mandatory sources)

### WinDirStat
- **Good:** Treemap + tree + extension list; OSS GPL-2; MFT fast scan; duplicates; dark mode; portable ini.
- **Bad:** Dated UX; treemap-centric IA; MFT edge cases (4K native sectors, elevation bugs historically); GPL limits direct code reuse.
- **Adapt:** Multi-view analysis, extension stats, cancel/progress, elevation prompt pattern.
- **Performance:** MFT direct read for NTFS; fallback recursive scan.
- **Dangerous:** Built-in delete/move; duplicate hash scans on whole disk.
- **Avoid copying:** Pacman branding, cushion treemap styling, name, layout 1:1.
- **Do better:** Plain-language recommendations, risk tiers, modern onboarding.

### WizTree
- **Good:** Extremely fast MFT; simple UI; read-only positioning.
- **Bad:** Closed source; less hand-holding for novices; limited “why safe” guidance.
- **Adapt:** MFT-first scan strategy, instant results expectation.
- **Avoid:** Closed-source dependency; marketing claims without safety context.

### SpaceSniffer
- **Good:** Live navigation during scan; filters; color tags; portable.
- **Bad:** Dated UI; accuracy complaints; weak reporting.
- **Adapt:** Scan-while-browse, filter syntax, multi-view on same scan.
- **Avoid:** Over-reliance on treemap-only IA.

### TreeSize Free
- **Good:** Explorer-like UX; ribbon; treemap; context menu integration; MFT; RU market presence.
- **Bad:** Freemium upsell; deletion pushes pro features.
- **Adapt:** Bar background in tree, context menu launch, column details in advanced.
- **Avoid:** Aggressive commercial patterns.

### QDirStat
- **Good:** Cleanup actions with error output; MIME categories; package manager views (Linux).
- **Bad:** No native Windows focus; X11-centric.
- **Adapt:** Configurable categories/colors; cleanup action logging.
- **Future Linux:** Package-aware recommendations.

### GrandPerspective / Filelight / Baobab
- **Good:** Sunburst/radial maps; approachable GNOME/KDE integration; remote scan (Baobab).
- **Bad:** Sunburst less familiar to Windows users; Baobab delete-selection bug class.
- **Adapt:** Optional radial view later; ring chart as secondary viz.
- **Avoid:** Copying KDE/GNOME visual language verbatim.

### DaisyDisk
- **Good:** Premium UX; collector drag-to-stage delete; Quick Look; breadcrumbs.
- **Bad:** macOS-only; paid.
- **Adapt:** Staging area before delete; breadcrumb navigation; premium typography/spacing.
- **Avoid:** Sunburst-as-only metaphor on Windows without user choice.

### ncdu
- **Good:** Fast TUI; export/import scans; confirm delete; low resource.
- **Bad:** Not for mainstream Windows users.
- **Adapt:** Export scan snapshot; confirm-delete pattern; apparent vs allocated size toggle.

### BleachBit (cleaning tools class)
- **Good:** Privacy-focused cleaner; secure wipe; OSS.
- **Bad:** Not a disk map; blind cleaner risk.
- **Positioning:** Complementary tool, not competitor — SpaceAtlas analyzes first; optional link to OS cleanup, no auto BleachBit integration v1.

## 8. GitHub / OSS reference projects (patterns only)

| Project | License | Use |
|---|---|---|
| windirstat/windirstat | GPL-2 | Reference-only architecture; no code copy |
| shundhammer/qdirstat | GPL-2 | Reference-only cleanup UX |
| Odin94/cutest-disk-tree | Check repo | Pattern: Rust core + Tauri + SQLite |
| Ezeny1337/DiskClarity | Apache-2.0 | Pattern: MFT + Tauri + i18n |
| mhkasif/DiskPilot | Check repo | Pattern: treemap + trash delete + themes |

## 9. Best kernel artifacts for this project

| Artifact | Action |
|---|---|
| `skills/visual-qa-ai-eyes.md` | Copy → `project-overrides/` |
| `skills/copy-adapt-reject.md` | Reference |
| `skills/stopping-criteria-authoring.md` | Adapt |
| `skills/security-engineering.md` | Adapt for filesystem tool |
| `rules/visual-qa-rules.md` | Copy/adapt |
| `rules/provenance-and-license-rules.md` | Copy |
| `rules/no-mvp-default-rules.md` | Enforce |
| `skills/release-candidate-generation.md` | Active |

## 10. Recommended product differentiation

1. **Recommendation panel** with 6 risk tiers + disclaimers (unique vs WizTree/WinDirStat).
2. **Dual-mode UX** — Simple vs Professional without two apps.
3. **Safety staging** — review list before trash (inspired by DaisyDisk collector, original UI).
4. **Privacy manifest** in-app — no cloud scan.
5. **Original visual language** — panel-based layout, not WinDirStat 3-pane clone.

## 11. Internet-first gaps

- GrandPerspective: limited live fetch; documented as macOS sunburst reference via Wikipedia/KDE docs.
- WinDirStat wiki: use GitHub README/issues as primary source.
- Playwright MCP: not configured — visual QA will use manual screenshots until configured.

## 12. Checkpoint before code

**Status:** AI environment + decisions documented.  
**Next:** User answers questionnaire (or accept defaults) → bootstrap Tauri project → implement layers per stopping criteria.
