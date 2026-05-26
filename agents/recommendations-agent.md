# recommendations-agent

See `../AGENTS.md` § recommendations-agent.

## Rule file format (planned)

```yaml
id: windows-temp
match:
  path_glob: "**/Windows/Temp/**"
risk: usually_safe
action_key: recommend.review_temp
requires_advanced: false
```

## Checklist

- [ ] All 6 tiers represented in UI legend
- [ ] Disclaimer string on every recommendation view
- [ ] RU+EN for action_key strings
