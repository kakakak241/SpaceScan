# SpaceScan

Original disk usage analyzer for Windows 10/11 — not a WinDirStat clone.

## Features

- Fast parallel disk/folder scanning (NTFS fast path when elevated)
- Tree view, treemap, file types, largest folders/files
- Duplicate detection (SHA-256, cancellable)
- Safety recommendations with risk tiers (RU + EN)
- Simple and Professional modes
- Delete to Recycle Bin with confirmations and path guards
- Dark / light / system themes
- Privacy-first: all analysis stays local

## Stack

- Rust (`spacescan-core`, `spacescan-platform`)
- Tauri 2 + React + TypeScript
- MIT License

## Development

Requirements: Node.js 20+, Rust stable, Visual Studio C++ Build Tools (Windows).

```powershell
cd space-scan
npm install
npm run tauri dev
```

## Build

```powershell
npm run tauri build
```

Installers output to `src-tauri/target/release/bundle/`.

## AI development environment

This repo includes a project-specific AI kernel under `agents/`, `skills/`, `rules/`, and related docs from AI Project Factory v7.

## Disclaimer

SpaceScan provides guidance only. Always review files before deletion. Recommendations are not a guarantee of safety.
