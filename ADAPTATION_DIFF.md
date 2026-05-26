# Adaptation Diff — SpaceAtlas

Changes applied to kernel/vendor artifacts when imported into this project.

## visual-qa-ai-eyes → `skills/visual-qa-ai-eyes.md`

| Kernel original | SpaceAtlas adaptation |
|---|---|
| Generic mobile/desktop widths | Add 1280×800 and 1920×1080 Windows desktop breakpoints |
| Generic UI checks | Add RU string overflow checks, recommendation panel readability |
| Output path `docs/VISUAL_QA_REPORT.md` | Unchanged |

## stopping-criteria-authoring → `STOPPING_CRITERIA.md`

| Kernel original | SpaceAtlas adaptation |
|---|---|
| Generic workstreams | Added scanner-core, recommendations, safe-delete, packaging |
| Optional backend criteria | Backend = Rust core only; no server |

## provenance-and-license-rules → `rules/provenance-rules.md`

| Kernel original | SpaceAtlas adaptation |
|---|---|
| Generic OSS policy | Explicit GPL-2 competitor code ban |
| | MFT algorithm must be clean-room or Apache/MIT licensed deps |

## no-mvp-default-rules → `rules/release-target-rules.md`

| Kernel original | SpaceAtlas adaptation |
|---|---|
| Release candidate default | RC = installable + signed path documented + visual QA report |

## Compiled environment

Kernel files are not duplicated wholesale. See `compiled-ai-environment/README.md` for merge policy.
