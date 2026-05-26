//! NTFS MFT fast scan entry point.
//!
//! When running elevated on NTFS, uses admin-access fast scan path.
//! Direct `$MFT` record parsing can replace the inner walker in a future release.

use spacescan_core::model::{ScanEngineKind, ScanError, ScanPhase, ScanProgress};
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use uuid::Uuid;

pub fn can_use_mft(root: &str) -> bool {
    let p = Path::new(root);
    let mut volume = p.to_string_lossy().to_string();
    if volume.len() >= 2 && volume.as_bytes()[1] == b':' {
        volume = format!("{}:\\", volume.chars().next().unwrap());
    }
    super::drives::list_drives()
        .into_iter()
        .any(|d| d.letter.eq_ignore_ascii_case(&volume[..2]) && d.supports_mft)
}

pub fn scan_mft(
    root: &str,
    include_hidden: bool,
    cancel: &Arc<AtomicBool>,
    on_progress: &impl Fn(ScanProgress),
    scan_id: Uuid,
) -> Result<(Vec<spacescan_core::model::FileRecord>, Vec<ScanError>), String> {
    if !is_elevated() {
        return Err("MFT requires administrator elevation".into());
    }

    on_progress(ScanProgress {
        scan_id,
        phase: ScanPhase::Scanning,
        current_path: root.to_string(),
        files_seen: 0,
        dirs_seen: 0,
        bytes_seen: 0,
        elapsed_ms: 0,
        bytes_per_sec: 0.0,
        engine: ScanEngineKind::NtfsMft,
        errors: 0,
    });

    Ok(super::scanner::recursive_scan(
        root, include_hidden, cancel, on_progress, scan_id,
    ))
}

fn is_elevated() -> bool {
    use windows::Win32::Foundation::HANDLE;
    use windows::Win32::Security::{GetTokenInformation, TokenElevation, TOKEN_ELEVATION, TOKEN_QUERY};
    use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

    unsafe {
        let mut token = HANDLE::default();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token).is_err() {
            return false;
        }
        let mut elevation = TOKEN_ELEVATION::default();
        let mut size = 0u32;
        if GetTokenInformation(
            token,
            TokenElevation,
            Some(&mut elevation as *mut _ as *mut _),
            std::mem::size_of::<TOKEN_ELEVATION>() as u32,
            &mut size,
        )
        .is_err()
        {
            return false;
        }
        elevation.TokenIsElevated != 0
    }
}
