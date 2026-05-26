# visual-qa-ai-eyes (SpaceAtlas adaptation)

Adapted from ai-project-factory-kernel v7.

## Purpose
Make frontend/design quality visible through screenshots and structured review.

## When to use
Every UI milestone; mandatory before release.

## Required checks
- Run Tauri dev or release build
- Capture: welcome, scan, results, recommendations, delete confirm, settings
- Dark + light; EN + RU
- Document in `docs/VISUAL_QA_REPORT.md`

## SpaceAtlas-specific checks
- Recommendation disclaimer visible without scrolling on 1280×800
- Professional mode density acceptable
- Does not resemble WinDirStat 3-pane layout
- Safety colors distinct for risk tiers

## Anti-patterns
- Declaring UI done after `npm run build` only
- Skipping Russian layout review
