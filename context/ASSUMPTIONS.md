# Assumptions — SpaceScan

Legend: **Confirmed** = user answered; **Default** = best-practice until overridden.

| # | Topic | Status | Value |
|---|---|---|---|
| 1 | Product name | **Confirmed** | **SpaceScan** |
| 2 | Product website | Default | GitHub Releases first; landing optional later |
| 3 | License | **Confirmed** | **MIT** (see `USER_DECISIONS.md`) |
| 4 | GitHub repo | **Confirmed** | **Public repo — create** |
| 5 | Auto-update | Default | Opt-in via Tauri updater; off until signed |
| 6 | Portable build | Default | Yes — zip alongside installer |
| 7 | Installer | Default | NSIS + optional MSI via Tauri |
| 8 | Code signing | **Confirmed** | **No cert yet**; unsigned dev; sign before public RC |
| 9 | Microsoft Store | Default | Not v1 |
| 10 | winget / Chocolatey / Scoop | Default | winget after signing |
| 11 | Russia channels | Default | GitHub Releases, Habr |
| 12 | International | Default | GitHub + winget |
| 13 | Telemetry | Default | Off; none in v1 |
| 14 | Crash reports | Default | Opt-in only if added |
| 15 | Languages v1 | Default | RU + EN |
| 16 | Dark theme | Default | Yes, system default |
| 17 | Light theme | Default | Yes |
| 18 | Advanced mode | Default | Yes |
| 19 | System files | Default | Hidden; visible in advanced |
| 20 | In-app deletion | **Confirmed** | **Yes in v1** with guardrails |
| 21 | Delete target | Default | Recycle Bin default; permanent = advanced + confirm |
| 22 | Network drives | Default | Yes with slow warning |
| 23 | External drives | Default | Yes |
| 24 | Duplicate detection | **Confirmed** | **Yes in v1** |
| 25 | Recommendations | Default | Core feature |
| 26 | Restore point warning | Default | Before bulk delete |
| 27 | User docs | Default | RU+EN quick start |
| 28 | Developer docs | Default | Architecture + i18n + scanner |
