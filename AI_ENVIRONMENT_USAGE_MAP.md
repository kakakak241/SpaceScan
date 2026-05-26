# AI Environment Usage Map — SpaceAtlas

How to use this AI development environment during implementation.

## Quick start for AI sessions

1. Read `context/PROJECT_BRIEF.md` + `context/ASSUMPTIONS.md`
2. Read `PROJECT_KERNEL_MANIFEST.md` for active agents/skills
3. Check `memory/decisions-log.md` for prior choices
4. Execute task from `tasks/` or user message
5. Update docs when behavior changes

## File map

| Path | When to read | When to update |
|---|---|---|
| `AGENTS.md` | Starting any specialized work | New agent added |
| `STOPPING_CRITERIA.md` | Before claiming layer "done" | Scope change |
| `RELEASE_GATES.md` | Pre-release | Gate completed |
| `EXTERNAL_DISCOVERY_REPORT.md` | UX/perf decisions | New competitor research |
| `REJECTED_DISCOVERIES.md` | Before importing external code | New rejection |
| `context/STACK_DECISION.md` | Architecture questions | Stack change (rare) |
| `context/ASSUMPTIONS.md` | Ambiguous product question | User answer received |
| `memory/decisions-log.md` | Every session | Any architectural decision |
| `skills/*.md` | Domain task | Skill refined |
| `rules/*.md` | Before writing code | New constraint |
| `docs/VISUAL_QA_REPORT.md` | UI release | After visual QA pass |

## Session types

### Implementation session
```
Load: AGENTS + relevant skill + rules + STOPPING_CRITERIA layer
Do: code in crates/ src/ src-tauri/
Validate: tests + visual if UI
Log: memory/decisions-log.md
```

### Product clarification session
```
Load: ASSUMPTIONS + EXTERNAL_DISCOVERY
Do: update ASSUMPTIONS, tasks/backlog
Do NOT: bootstrap app until confirmed
```

### Release session
```
Load: RELEASE_GATES + WORKSTREAM_EXIT_CRITERIA
Do: packaging, docs, VISUAL_QA_REPORT
```

## MCP usage (recommended)

| Task | MCP | Fallback |
|---|---|---|
| Read/write repo | Filesystem | Shell |
| Library docs | Context7 (if configured) | Web search |
| Create GitHub repo | GitHub (**needs auth**) | User manual |
| UI screenshots | Playwright (if configured) | Manual Screenshot |

## compiled-ai-environment/

Merged view of kernel + project overrides for agents that need single-file context. Regenerate when overrides change:

```txt
compiled-ai-environment/README.md  # merge policy
compiled-ai-environment/COMBINED_RULES.md  # generated later
```

## Anti-patterns

- Skipping visual QA for UI tasks
- Copying WinDirStat strings/layout
- Adding telemetry without updating privacy docs and gates
- Implementing before user confirms critical assumptions (name, license, deletion scope)
