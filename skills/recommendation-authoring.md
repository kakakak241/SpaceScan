# recommendation-authoring

## Purpose
Author conservative, explainable storage recommendations.

## When to use
New folder categories, copy changes, risk tier updates.

## Rules
- Every recommendation includes disclaimer
- Prefer "review" over "delete"
- System paths → system protected
- Unknown → unknown tier, not silent

## Risk tiers
Safe to review | Usually safe | Be careful | Do not delete | System protected | Unknown

## Validation
- Unit test per rule id
- RU+EN snapshot tests
