# Code Comment Coverage — SpaceAtlas

Targets for release candidate. Updated during implementation.

## Coverage targets

| Area | Target | Rationale |
|---|---|---|
| Public Rust APIs (`space-atlas-core`) | 100% module-level + function doc comments | Portable core reused on other OSes |
| Windows MFT parser | Comment non-obvious record layouts | Safety-critical, easy to get wrong |
| Recommendation rule engine | Comment matching precedence | User safety |
| Tauri command handlers | Comment IPC contract + error codes | Frontend integration |
| React feature hooks | Comment side effects + Tauri events | Async scan lifecycle |
| UI presentational components | Minimal — only non-obvious a11y | Avoid noise |

## Required comment topics

- **Safety:** Why a path is blocked from deletion
- **Performance:** Why MFT vs recursive chosen
- **Security:** What data never leaves machine
- **i18n:** No user-facing strings in Rust/TS logic without keys

## Verification (implementation phase)

```bash
# Placeholder — add to CI when crates exist
cargo doc --no-deps --document-private-items  # review gaps
```

## Anti-patterns

- Comments restating obvious code (`// increment i`)
- Outdated comments after refactor — treat as bug
- Russian/English in code comments mixed without reason — use English in code, RU in i18n files

## Status

| Module | Status |
|---|---|
| All application code | **Not started** |
