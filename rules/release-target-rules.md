# release-target-rules

Adapted from kernel no-mvp-default-rules.

## Scope
All implementation.

## Required
- Target release candidate, not demo
- Deferrals require user approval + docs
- RELEASE_GATES must pass for rc tag

## Forbidden
- Shipping without safe-delete guards if delete enabled
- Shipping without i18n if RU+EN promised
