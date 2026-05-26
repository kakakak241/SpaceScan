# Project Structure Decision — SpaceAtlas

## Selected structure

```txt
space-atlas/
├── AGENTS.md
├── PROJECT_KERNEL_MANIFEST.md
├── crates/
│   ├── space-atlas-core/          # Portable scan model, aggregation, recommendations
│   └── space-atlas-platform/      # OS-specific: windows/, future linux/, macos/
├── src-tauri/                       # Tauri 2 host, commands, events, logging
├── src/                             # React UI
│   ├── app/
│   ├── components/
│   ├── features/
│   │   ├── scan/
│   │   ├── analysis/
│   │   ├── recommendations/
│   │   └── settings/
│   ├── i18n/
│   │   ├── en/
│   │   └── ru/
│   └── styles/
├── assets/                          # Original icons, illustrations
├── docs/
│   ├── user/
│   ├── developer/
│   └── VISUAL_QA_REPORT.md          # Created at visual QA gate
├── tests/
│   ├── core/
│   └── e2e/
├── scripts/
│   ├── bench-scan.ps1
│   └── check-i18n.mjs
└── [AI environment dirs per kernel]
```

## Why this structure fits

| Need | Structure answer |
|---|---|
| Portable scanner for Linux/macOS later | `space-atlas-core` + `space-atlas-platform` trait boundaries |
| Windows NTFS MFT performance | `platform/windows/mft/` isolated from UI |
| Premium React UI velocity | `src/` feature folders |
| Tauri IPC boundary | Thin `src-tauri/src/commands/` |
| Recommendation rules without recompile (optional) | `assets/rules/*.yaml` loaded by core |
| AI-assisted ongoing dev | Kernel dirs at repo root |

## Rejected alternatives

| Alternative | Why rejected |
|---|---|
| Monolithic Rust binary + egui | Faster native UI but slower premium polish + i18n layout |
| Single `src/` Tauri-only crate | No clean portable core for macOS/Linux |
| Electron monorepo | Binary size and RAM |
| WinUI single project | No SDK; weaker cross-platform story |

## AI development layer

Stays at repository root (`agents/`, `skills/`, `rules/`, `context/`, `memory/`) — not shipped in installer.

## Testing and deployment locations

| Type | Location |
|---|---|
| Rust unit/integration | `crates/*/tests/` |
| Frontend unit | `src/**/*.test.tsx` |
| E2E | `tests/e2e/` (Playwright optional) |
| Installer config | `src-tauri/tauri.conf.json` |
| Deployment docs | `docs/developer/DEPLOYMENT.md` |

## Future expansion

- `crates/space-atlas-platform/src/linux/` — readdir scanner
- `crates/space-atlas-platform/src/macos/` — APFS helpers
- Optional CLI binary: `crates/space-atlas-cli/` sharing core
