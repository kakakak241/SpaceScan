# compiled-ai-environment/

Merged snapshots for AI sessions with limited context window.

## Generate policy

When requested, concatenate:
1. `../AGENTS.md`
2. `../rules/*.md`
3. Relevant `../skills/*.md` for active task
4. `../context/ASSUMPTIONS.md`

Output: `COMBINED_RULES.md` (not generated until implementation starts)

## Purpose

Single-file handoff for external AI tools without full repo context.
