# i18n-desktop

## Purpose
Keep all UI translatable with RU+EN quality.

## Rules
- No literal strings in JSX except debug
- Use keys like `scan.progress.files`
- Test longest RU strings on narrow widths
- Fallback locale: en

## Validation
- check-i18n script finds missing keys
- Visual QA includes RU screenshots
