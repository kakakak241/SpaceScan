# Release Gates — SpaceAtlas

All gates must pass for v1.0.0-rc.1 tag.

## Gate G1 — Functional completeness

- [ ] Scan C: drive and arbitrary folder
- [ ] Cancel scan mid-flight
- [ ] Tree + treemap + types + top lists
- [ ] Search and filters
- [ ] Open in Explorer / copy path
- [ ] Recommendation panel with 6 tiers
- [ ] Simple / Professional toggle
- [ ] Duplicate detection scan (grouped, cancellable)

## Gate G2 — Performance

- [ ] MFT scan on 500GB+ NTFS volume completes faster than recursive fallback (same machine, admin)
- [ ] UI remains responsive during scan (progress updates ≥ 4 Hz)
- [ ] Memory bounded — no OOM on 1M file test set (document limit)

## Gate G3 — Safety

- [ ] Default delete → Recycle Bin
- [ ] System path blocks enforced
- [ ] Confirmation dialog lists targets
- [ ] Local deletion audit log written
- [ ] No automatic deletion

## Gate G4 — i18n & locales

- [ ] Russian UI complete
- [ ] English UI complete
- [ ] No missing translation keys in CI
- [ ] RU long strings do not clip primary CTAs (visual QA)

## Gate G5 — Accessibility

- [ ] Keyboard path: start scan → navigate tree → open Explorer
- [ ] Focus indicators visible dark/light
- [ ] Reduced motion honored

## Gate G6 — Privacy

- [ ] Zero telemetry by default
- [ ] Privacy policy accessible in app
- [ ] No file paths in logs unless debug flag

## Gate G7 — Packaging

- [ ] Signed build **or** documented unsigned exception approved by user
- [ ] NSIS installer tested clean install/uninstall
- [ ] Portable zip runs without installer
- [ ] Version/about box correct

## Gate G8 — Documentation

- [ ] User quick start RU+EN
- [ ] `DOCUMENTATION_MATRIX.md` baseline complete
- [ ] `CODE_COMMENT_COVERAGE.md` meets targets

## Gate G9 — Visual QA (v7)

- [ ] `docs/VISUAL_QA_REPORT.md` exists
- [ ] No open P0/P1 visual issues
- [ ] Dark and light themes reviewed
- [ ] Does not look like legacy 2000s admin tool

## Gate G10 — Legal & provenance

- [ ] `LICENSE_NOTICES.md` matches dependencies
- [ ] No GPL competitor code
- [ ] Original icon/name confirmed

## RC sign-off

| Role | Name | Date | Pass |
|---|---|---|---|
| Product owner | User | | |
| Engineering | AI + user | | |
| Visual QA | visual-qa-agent | | |
