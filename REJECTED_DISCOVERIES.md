# Rejected Discoveries — SpaceAtlas

Artifacts evaluated and rejected for direct use in SpaceAtlas.

| Artifact | Reason rejected | Alternative |
|---|---|---|
| windirstat/windirstat source code | GPL-2; would infect derivative; explicit no-clone policy | Original Rust implementation; reference-only |
| shundhammer/qdirstat code | GPL-2; Linux-centric | Adapt UX ideas in original code |
| WizTree binaries/engine | Proprietary; closed source | Own MFT reader in Rust |
| SpaceSniffer source | Not available (freeware, no source) | Original treemap component |
| CCleaner / registry cleaner patterns | Out of scope; risky for users | Analysis-only + trash delete |
| Electron + full Chromium shell | 80–120 MB+ footprint | Tauri + system WebView2 |
| WinUI 3 packaged default | Reported ~50% I/O hit; no .NET SDK in dev env | Tauri; revisit native later |
| GrandPerspective codebase | macOS-specific; not fetched for vendoring | Optional future radial view |
| BleachBit cleaner XML rules | Different product class; cleaner != analyzer | Separate docs link only |
| Copying WinDirStat treemap cushion shading | Visual clone risk | Flat/modern treemap with legend panel |
| Copying DaisyDisk sunburst as primary | Windows users expect tree+tiles; trademark/brand feel | Treemap primary + optional radial v2 |
| Microsoft Store MSIX v1 | Signing + policy overhead | GitHub + NSIS first |
| Mandatory telemetry SDKs | Violates privacy-first requirement | Local logs only |
| npm `windirstat` typosquat packages | Unverified | No npm deps named after competitors |

## Rejected naming (until user confirms)

- WinDirStat*, *DirStat*, *WizTree*, *SpaceSniffer* — too close to existing brands.
