# PRD — SpaceScan (Release Candidate Scope)

## 1. Disk selection
- Drive picker, folder picker, quick "Scan C:"
- Permission warning before elevated MFT scan
- Cancel scan

## 2. Scan progress
- Progress bar + stats: speed, path, file count, bytes
- Access error summary (non-blocking)

## 3. Main analysis view
- Folder tree (sortable)
- Treemap (original styling)
- File types breakdown
- Top folders / top files
- Filters, search, breadcrumbs
- Open in Explorer, copy path

## 4. Recommendations (differentiator)
Risk tiers with disclaimers:
- Safe to review
- Usually safe
- Be careful
- Do not delete
- System protected
- Unknown

Each item: what / why large / can delete? / risk / suggested action

## 5. Professional mode
- System/hidden files toggle
- Junctions/symlinks visible
- NTFS details where available
- Raw path, file counts, extension stats
- Export report (CSV/JSON)
- Open terminal here
- Exclusions + scan settings
- Performance stats

## 6. Safe deletion
- Trash default
- Confirm + affected list
- System path blocks
- Local audit log
- Restore point hint for bulk

## 7. i18n
RU + EN, switcher, fallback EN, contributor doc

## 8. Accessibility
Keyboard nav, contrast, labels, empty states, reduced motion

## 9. Privacy
Local-only data, opt-in telemetry none v1, privacy policy in app

## v1 scope additions (user confirmed)
- Duplicate file detection (hash-based, cancellable, grouped results)
- Safe deletion to Recycle Bin with confirmations

## Out of scope v1 (default)
Microsoft Store, Linux/macOS GUI ship (core portability only)
