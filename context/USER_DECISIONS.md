# User Decisions — SpaceScan

**Date:** 2026-05-26

## Confirmed by user

| Topic | Decision |
|---|---|
| Product name | **SpaceScan** |
| GitHub public repo | **Yes** — create public repository |
| Deletion in v1 | **Yes** — with safe-delete guardrails (Recycle Bin default) |
| Duplicate detection | **Yes in v1** — include in release scope |
| Code signing certificate | **User does not have one yet** — unsigned dev builds; sign before wide public release |
| License | **MIT** (recommended and accepted after explanation) — see below |

## License explanation (MIT)

MIT — простая **открытая лицензия** для исходного кода:

- Код можно **смотреть, копировать, изменять, распространять бесплатно**, в том числе в коммерческих продуктах.
- Нужно **сохранить copyright и текст лицензии** в копии проекта.
- **Нет гарантий** — автор не отвечает за ущерб от использования (стандарт для OSS).

**Почему MIT для SpaceScan:** публичный GitHub + desktop utility — MIT самый распространённый и понятный вариант (как у многих Tauri/React проектов).

**Альтернативы (не выбраны):**
- **Proprietary / closed source** — код закрыт; не совместимо с «public repo» без оговорок.
- **GPL** — производные проекты тоже должны быть открыты; жёстче для бизнеса.
- **Apache-2.0** — похожа на MIT + явная патентная оговорка.

## Code signing explanation

**Цифровая подпись (Authenticode)** — это сертификат издателя (~$200–400/год у DigiCert, Sectigo и др.), которым подписывается `.exe` / installer.

| Без подписи | С подписью |
|---|---|
| Windows SmartScreen: «Неизвестный издатель» | «Verified publisher: Your Name» |
| Пользователи чаще боятся установить | Меньше трения при установке |
| OK для dev / closed beta | Рекомендуется для публичного RC |

**План для SpaceScan:** разработка и closed beta **без подписи**; перед массовым релизом — купить OV code signing cert и подписать NSIS/portable.

## Still on defaults (user did not override)

See `ASSUMPTIONS.md` rows 2, 5–23, 25–28.
