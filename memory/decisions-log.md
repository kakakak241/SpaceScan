# Decisions Log — SpaceScan

Append-only. Format: `YYYY-MM-DD | decision | rationale`

2026-05-26 | Working title SpaceAtlas | Neutral, original, descriptive
2026-05-26 | Stack: Rust core + Tauri v2 + React | Perf, portable core, env has Rust not .NET
2026-05-26 | MFT fast path + recursive fallback | Industry best practice; WizTree/WinDirStat/TreeSize pattern
2026-05-26 | Recommendations as core differentiator | User request; gap in WizTree
2026-05-26 | Default assumptions in ASSUMPTIONS.md | User questionnaire pending
2026-05-26 | Defer Microsoft Store v1 | RC scope control
2026-05-26 | GPL competitor code reference-only | License + originality policy
2026-05-26 | **Product name SpaceScan** | User choice (over SpaceAtlas)
2026-05-26 | **License MIT** | User confirmed after explanation; public GitHub
2026-05-26 | **Public GitHub repo yes** | User confirmed
2026-05-26 | **No code signing cert yet** | User unaware; unsigned dev OK for now
2026-05-26 | **Deletion in v1 yes** | User confirmed; safe-delete rules apply
2026-05-26 | **Duplicate detection in v1 yes** | User confirmed; elevates RC scope
