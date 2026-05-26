# scanner-performance-rules

## Scope
Scanner implementation.

## Required
- MFT path on elevated NTFS
- Recursive fallback always available
- Cancellable scan
- Progress events ≥ 4/sec during active scan

## Targets
MFT path should be ≥10× faster than recursive on large NTFS (same machine, documented test).
