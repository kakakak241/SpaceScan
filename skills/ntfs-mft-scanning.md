# ntfs-mft-scanning

## Purpose
Implement Windows NTFS fast scan via MFT with safe fallback.

## When to use
Any scanner work on Windows.

## Rules
- Require admin for MFT; explain in UI why
- Fallback to recursive scan without admin
- Handle 4K native sectors (WinDirStat lesson)
- Never crash on malformed records — skip + log

## Validation
- Bench vs recursive on same volume
- Test non-NTFS volume uses fallback only
