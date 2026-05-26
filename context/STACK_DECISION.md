# Stack Decision — SpaceAtlas

## Decision

**Rust core library + Tauri v2 desktop shell + React/TypeScript UI**

## Stack comparison (summary)

| Option | Windows fit | Linux/macOS future | Performance | App size | Security | UX/modern UI | Verdict |
|---|---|---|---|---|---|---|---|
| **Rust + Tauri** | Excellent (WebView2 on Win10/11) | Strong — same core | Excellent for scanner | Small (~5–15 MB) | Strong capability model | Modern web UI | **Selected** |
| C# / WinUI 3 | Native Windows feel | Weak without rewrite | Good native; packaged I/O overhead reported | Medium | Good | Best native Win11 | Rejected: no .NET SDK in env; cross-platform cost |
| Qt (C++/QML) | Good | Excellent | Excellent | Medium-large | Good | Custom work for premium feel | Runner-up for v2 native ports |
| Electron | Good | Good | UI ok, scanner ok in Node/native addon | Large (80–120+ MB) | Moderate | Modern | Rejected: size/RAM |
| Native C++ Win32 | Best Windows integration | Requires separate UI per OS | Best raw speed | Small | Good if careful | Hard to reach premium UX fast | Rejected for RC timeline |
| Hybrid Rust UI + C++ NTFS | Best peak perf on Windows | Complex | Maximum on NTFS | Medium | Good | Same as Tauri UI | Deferred optimization path |

## Why Rust + Tauri

1. **Scanner-first product** — Rust ideal for parallel directory walks, MFT parsing, memory-safe aggregation; ecosystem examples: DiskClarity, omni-search, cutest-disk-tree.
2. **Portable core** — `space-atlas-core` crate can ship CLI/tests on Linux/macOS before GUI ports.
3. **Environment match** — Rust 1.93.1 + Node 22 available; .NET SDK absent.
4. **Distribution** — Tauri bundles NSIS/MSI/WiX; smaller downloads than Electron.
5. **Security** — Scoped IPC; no bundled Chromium; important for tool touching filesystem.
6. **i18n/a11y** — React + react-i18next + established a11y patterns faster than raw Win32.

## Tradeoffs accepted

| Tradeoff | Mitigation |
|---|---|
| WebView2 dependency | Preinstalled on Win11; documented install link for Win10 |
| NTFS MFT is Windows-specific | Trait-based `VolumeScanner` with `NtfsMftScanner` + `RecursiveScanner` fallback |
| Rust+TS hiring curve | Clear module boundaries, docs, comments per v7 |
| Not 100% native WinUI look | WinUI-inspired design tokens, Mica/acrylic where feasible via CSS |

## Architecture sketch

```
space-atlas-core/     # portable: scan, aggregate, recommend, export
space-atlas-platform/ # windows: MFT, SHFileOperation trash, elevation
src-tauri/            # Tauri commands, events, logging
src/                  # React UI: views, i18n, themes, a11y
```

## Future Linux/macOS path

- Reuse `space-atlas-core` with platform scanners (`stat`, `readdir`, APFS hints later).
- Tauri already supports Linux/macOS builds.
- Recommendation rules largely path-pattern based with OS-specific overrides.
