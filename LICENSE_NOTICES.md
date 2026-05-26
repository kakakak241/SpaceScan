# License Notices — SpaceAtlas

## SpaceAtlas application (planned)

- **License:** MIT (assumption until user specifies otherwise)
- **Copyright:** TBD — assign to project owner on first release

## Third-party dependencies (planned at bootstrap)

| Dependency | License | Notes |
|---|---|---|
| Tauri 2 | Apache-2.0 / MIT dual | Desktop shell |
| React | MIT | UI |
| TypeScript | Apache-2.0 | UI |
| react-i18next / i18next | MIT | Localization |
| Lucide React (if used) | ISC | Icons |

## Reference projects (not shipped)

| Project | License | Relationship |
|---|---|---|
| WinDirStat | GPL-2.0 | Reference-only; no code included |
| QDirStat | GPL-2.0 | Reference-only |
| DiskClarity | Apache-2.0 | Pattern reference only |

## User obligations

- Installers may bundle WebView2 bootstrap on older Windows 10 — Microsoft license applies.
- NTFS access requires administrator elevation for MFT fast path — documented in app, not a license issue.

## Update policy

Regenerate this file when `Cargo.lock` and `package-lock.json` exist.
