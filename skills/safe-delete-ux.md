# safe-delete-ux

## Purpose
Implement deletion UX that defaults to safety.

## Rules
- Recycle Bin default
- List all targets in confirm dialog
- Block system paths unless advanced + phrase confirm
- Log locally
- Never auto-delete

## Validation
- Integration tests on temp directory
- Manual test: blocked path shows explain dialog
