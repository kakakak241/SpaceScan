# Workstream Exit Criteria — SpaceAtlas

| Workstream | Owner agent | Exit criteria | Validation |
|---|---|---|---|
| WS-01 Discovery | Factory kernel | EXTERNAL_DISCOVERY, SOURCES, stack decision | Review docs |
| WS-02 AI environment | Factory kernel | All manifest files + agents/skills/rules | File checklist |
| WS-03 Core scanner | scanner-core-agent | Tests green; MFT+fallback; cancel | `cargo test`, bench |
| WS-04 Recommendations | recommendations-agent | Rules + tiers + i18n | Unit tests |
| WS-05 UI shell | desktop-ui-agent | All main views navigable | Visual QA |
| WS-06 Safety | safety-deletion-agent | Trash default; blocks; audit log | Integration tests |
| WS-07 i18n/a11y | desktop-ui-agent | RU+EN complete; a11y checklist | Lint + manual |
| WS-08 Packaging | release-packaging-agent | Installer + portable | VM install |
| WS-09 Visual QA | visual-qa-agent | VISUAL_QA_REPORT no P0/P1 | Screenshots |
| WS-10 Release | release-packaging-agent | RELEASE_GATES all pass | Release audit |

## Workstream dependencies

```
WS-01 → WS-02 → WS-03 ─┬→ WS-04 → WS-05 → WS-09 → WS-10
                       └→ WS-06 ────────────────┘
                              WS-07 ────────────┘
                              WS-08 ────────────┘
```

## Current status (2026-05-26)

| WS | Status |
|---|---|
| WS-01 Discovery | **Complete** |
| WS-02 AI environment | **Complete** |
| WS-01.1 User clarification | **Complete** (2026-05-26) |
| WS-03–10 | **Ready** — TASK-002 bootstrap next |
