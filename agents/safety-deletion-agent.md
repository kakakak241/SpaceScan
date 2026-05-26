# safety-deletion-agent

See `../AGENTS.md` § safety-deletion-agent.

## Blocked path prefixes (Windows)

- `C:\Windows`
- `C:\Program Files`
- `C:\Program Files (x86)`
- `**\System32\**`
- `$Recycle.Bin`

Advanced override requires typed confirmation phrase.

## Audit log

`%LOCALAPPDATA%/SpaceAtlas/logs/deletions.jsonl`
