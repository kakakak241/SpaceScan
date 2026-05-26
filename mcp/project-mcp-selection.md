# MCP Configuration — SpaceAtlas

Recommended MCP modules for this project (least privilege).

| MCP | Priority | Use case | Config status |
|---|---|---|---|
| Filesystem | P0 | Read/write repo | Cursor default |
| Browser/search | P1 | Docs lookup | Available |
| GitHub | P1 | Repo, releases, CI | **Needs `gh auth login`** |
| Playwright | P2 | UI screenshots/E2E | Not configured |
| Context7 | P2 | Tauri/React/Rust docs | Not configured |
| Memory | P3 | Long session continuity | Optional |

## Suggested Playwright setup (implementation phase)

```json
{
  "mcpServers": {
    "playwright": {
      "command": "npx",
      "args": ["-y", "@playwright/mcp@latest"]
    }
  }
}
```

Store secrets in env — never commit tokens.

## GitHub access blocker

Run locally:
```
gh auth login
```

Required before: automated repo creation, release assets, winget PR.
