# Vendor Manifest — SpaceAtlas

Copy / adapt / reference decisions per kernel v7 protocol.

| Artifact | Source | License | Decision | Location |
|---|---|---|---|---|
| visual-qa-ai-eyes skill | ai-project-factory-kernel | Kernel internal | **Adapt** | `skills/visual-qa-ai-eyes.md` |
| copy-adapt-reject skill | ai-project-factory-kernel | Kernel internal | Reference | — |
| stopping-criteria-authoring | ai-project-factory-kernel | Kernel internal | **Adapt** | `STOPPING_CRITERIA.md` |
| provenance-and-license-rules | ai-project-factory-kernel | Kernel internal | **Adapt** | `rules/provenance-rules.md` |
| no-mvp-default-rules | ai-project-factory-kernel | Kernel internal | **Adapt** | `rules/release-target-rules.md` |
| visual-qa-rules | ai-project-factory-kernel | Kernel internal | **Adapt** | `rules/visual-qa-rules.md` |
| Tauri v2 | tauri.app | Apache-2.0 / MIT | **Use** (dependency) | `src-tauri/` at bootstrap |
| react-i18next | i18next project | MIT | **Use** (dependency) | `src/` at bootstrap |
| squarified treemap algorithm | Academic/public domain pattern | N/A | **Implement** original | `src/components/` |
| WinDirStat MFT approach | GPL project | GPL-2 | **Reference-only** | Document in ARCHITECTURE |
| DiskClarity architecture notes | Apache-2.0 repo | Apache-2.0 | **Reference-only** | EXTERNAL_DISCOVERY |

## Not vendored (explicit)

- No GPL code copied into tree.
- No competitor icons, logos, or translation strings.
- No closed-source scanner binaries.

## Pending vendor additions (implementation phase)

| Component | Candidate | License check before copy |
|---|---|---|
| Treemap layout lib | Custom vs `@visx/hierarchy` | MIT — verify if used |
| Icons | Lucide or Phosphor | ISC/MIT |
| Fonts | Inter + JetBrains Mono | OFL |
