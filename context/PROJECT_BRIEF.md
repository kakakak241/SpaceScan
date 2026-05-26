# Project Brief — SpaceAtlas

## Vision

Оригинальное Windows desktop-приложение для анализа занятого места на диске. Не клон WinDirStat: другой бренд, UI, информационная архитектура и система рекомендаций.

## Target users

1. **Обычный пользователь** — хочет понять «куда делось место» и что можно безопасно почистить.
2. **Power user** — нужны MFT details, symlinks, exports, exclusions, raw paths.

## Non-goals (v1)

- Не заменять BleachBit / CCleaner (нет массовой «чистки мусора» по шаблонам).
- Не обещать абсолютную безопасность удаления.
- Не отправлять списки файлов на сервер по умолчанию.

## Mandatory product areas

1. Disk/folder selection + cancel scan
2. Rich progress state
3. Main analysis (tree + visual map + types + tops + filters + search)
4. Recommendation engine with risk tiers
5. Professional mode
6. Safe deletion UX (if enabled)
7. RU + EN i18n
8. Accessibility baseline
9. Privacy-first defaults

## Release target

Release candidate suitable for real user installation — not MVP skeleton.
