# TASK-002 — Bootstrap Tauri project

**Status:** blocked by TASK-001  
**Agent:** scanner-core-agent + desktop-ui-agent

## Steps
1. `npm create tauri-app` or manual scaffold per PROJECT_STRUCTURE_DECISION
2. Add workspace crates `space-atlas-core`, `space-atlas-platform`
3. Wire minimal scan command + empty UI shell
4. Verify `cargo tauri dev` runs

## Exit
App window opens with placeholder UI.
