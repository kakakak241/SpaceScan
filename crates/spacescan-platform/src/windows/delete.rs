use std::path::Path;

const BLOCKED: &[&str] = &[
    r"C:\Windows",
    r"C:\Program Files",
    r"C:\Program Files (x86)",
    r"C:\$Recycle.Bin",
];

/// Paths that must not be deleted without advanced override + extra confirmation.
pub fn is_blocked_path(path: &str, advanced_override: bool) -> bool {
    if advanced_override {
        return false;
    }
    let norm = path.replace('/', "\\").to_lowercase();
    BLOCKED.iter().any(|b| norm.starts_with(&b.to_lowercase()))
}

/// Move files/folders to Recycle Bin using shell API.
pub fn delete_to_recycle(paths: &[String]) -> Result<(), String> {
    if paths.is_empty() {
        return Ok(());
    }
    for p in paths {
        if is_blocked_path(p, false) {
            return Err(format!("Blocked system path: {p}"));
        }
    }

    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use windows::core::PCWSTR;
    use windows::Win32::UI::Shell::{FO_DELETE, FOF_ALLOWUNDO, FOF_NOCONFIRMATION, SHFILEOPSTRUCTW, SHFileOperationW};

    fn to_wide_nul(paths: &[String]) -> Vec<u16> {
        let mut buf = Vec::new();
        for p in paths {
            buf.extend(OsStr::new(p).encode_wide());
            buf.push(0);
        }
        buf.push(0);
        buf
    }

    let wide = to_wide_nul(paths);
    unsafe {
        let mut op = SHFILEOPSTRUCTW {
            wFunc: FO_DELETE,
            pFrom: PCWSTR(wide.as_ptr()),
            fFlags: (FOF_ALLOWUNDO | FOF_NOCONFIRMATION).0 as u16,
            ..Default::default()
        };
        let result = SHFileOperationW(&mut op);
        if result != 0 {
            return Err(format!("Recycle Bin operation failed: {result}"));
        }
        if op.fAnyOperationsAborted.as_bool() {
            return Err("Delete operation aborted".into());
        }
    }
    Ok(())
}

/// Append deletion audit entry to local JSONL log.
pub fn append_audit_log(paths: &[String], permanent: bool) -> Result<(), String> {
    use std::fs::OpenOptions;
    use std::io::Write;

    let base = dirs::data_local_dir()
        .unwrap_or_else(|| Path::new(".").to_path_buf())
        .join("SpaceScan")
        .join("logs");
    std::fs::create_dir_all(&base).map_err(|e| e.to_string())?;
    let file = base.join("deletions.jsonl");
    let mut f = OpenOptions::new()
        .create(true)
        .append(true)
        .open(&file)
        .map_err(|e| e.to_string())?;
    let line = serde_json::json!({
        "ts": chrono::Utc::now().to_rfc3339(),
        "paths": paths,
        "permanent": permanent,
    });
    writeln!(f, "{line}").map_err(|e| e.to_string())?;
    Ok(())
}
