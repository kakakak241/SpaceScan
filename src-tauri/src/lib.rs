mod state;

use spacescan_core::{
    build_summary, recommend_path, DuplicateGroup, DuplicateScanProgress, DuplicateScanner,
    DriveInfo, Recommendation, ScanProgress, ScanResult, ScanSummary,
};
use spacescan_platform::ScanSession;
use state::AppState;
use std::sync::Arc;
use tauri::{AppHandle, Emitter, Manager, State};

#[derive(serde::Serialize, serde::Deserialize)]
pub struct ScanOptions {
    pub root: String,
    pub use_mft: bool,
    pub include_hidden: bool,
}

#[derive(serde::Serialize, serde::Deserialize)]
pub struct DeleteRequest {
    pub paths: Vec<String>,
    pub advanced_override: bool,
    pub permanent: bool,
}

#[tauri::command]
fn list_drives() -> Vec<DriveInfo> {
    #[cfg(windows)]
    {
        spacescan_platform::windows::list_drives()
    }
    #[cfg(not(windows))]
    {
        vec![]
    }
}

#[tauri::command]
fn start_scan(app: AppHandle, options: ScanOptions) -> Result<String, String> {
    let session = ScanSession::new();
    {
        let state = app.state::<AppState>();
        *state.scan_session.lock() = Some(session.clone());
        state.duplicate_groups.lock().clear();
    }

    let app_thread = app.clone();
    let app_progress = app.clone();

    std::thread::spawn(move || {
        let state = app_thread.state::<AppState>();
        let result = session.run(
            options.root,
            options.use_mft,
            options.include_hidden,
            move |progress: ScanProgress| {
                let _ = app_progress.emit("scan-progress", &progress);
            },
        );

        match result {
            Ok(scan) => {
                let summary = build_summary(&scan.tree, &scan.flat_files, 100);
                *state.last_scan.lock() = Some(scan.clone());
                *state.last_summary.lock() = Some(summary);
                let _ = app_thread.emit("scan-complete", &scan);
            }
            Err(e) => {
                let _ = app_thread.emit("scan-error", e);
            }
        }
    });

    Ok("started".into())
}

#[tauri::command]
fn cancel_scan(state: State<'_, AppState>) {
    if let Some(session) = state.scan_session.lock().as_ref() {
        session.cancel();
    }
    state.duplicate_cancel.store(true, std::sync::atomic::Ordering::Relaxed);
}

#[tauri::command]
fn get_last_scan(state: State<'_, AppState>) -> Option<ScanResult> {
    state.last_scan.lock().clone()
}

#[tauri::command]
fn get_summary(state: State<'_, AppState>) -> Option<ScanSummary> {
    state.last_summary.lock().clone()
}

#[tauri::command]
fn get_recommendation(path: String, is_dir: bool, advanced_mode: bool) -> Recommendation {
    recommend_path(&path, is_dir, advanced_mode)
}

#[tauri::command]
fn start_duplicate_scan(app: AppHandle, min_size_mb: u64) -> Result<(), String> {
    let state = app.state::<AppState>();
    let scan = state.last_scan.lock().clone().ok_or("No scan loaded")?;
    state.duplicate_cancel.store(false, std::sync::atomic::Ordering::Relaxed);
    state.duplicate_groups.lock().clear();

    let cancel = Arc::clone(&state.duplicate_cancel);
    let app_clone = app.clone();
    let app_progress = app.clone();

    std::thread::spawn(move || {
        let state = app_clone.state::<AppState>();
        let min_size = min_size_mb * 1024 * 1024;
        let groups = DuplicateScanner::find_duplicates(
            &scan.flat_files,
            min_size,
            cancel,
            move |p: DuplicateScanProgress| {
                let _ = app_progress.emit("duplicate-progress", &p);
            },
        );
        *state.duplicate_groups.lock() = groups;
        let _ = app_clone.emit("duplicate-complete", ());
    });

    Ok(())
}

#[tauri::command]
fn get_duplicate_groups(state: State<'_, AppState>) -> Vec<DuplicateGroup> {
    state.duplicate_groups.lock().clone()
}

#[tauri::command]
fn delete_paths(state: State<'_, AppState>, request: DeleteRequest) -> Result<(), String> {
    if request.permanent && !request.advanced_override {
        return Err("Permanent delete requires advanced mode".into());
    }

    for path in &request.paths {
        if spacescan_platform::windows::is_blocked_path(path, request.advanced_override) {
            return Err(format!("Blocked path: {path}"));
        }
    }

    if request.permanent {
        for path in &request.paths {
            if std::path::Path::new(path).is_dir() {
                std::fs::remove_dir_all(path).map_err(|e| e.to_string())?;
            } else {
                std::fs::remove_file(path).map_err(|e| e.to_string())?;
            }
        }
    } else {
        spacescan_platform::windows::delete_to_recycle(&request.paths)?;
    }

    spacescan_platform::windows::append_audit_log(&request.paths, request.permanent)?;
    Ok(())
}

#[tauri::command]
fn reveal_in_explorer(path: String) -> Result<(), String> {
    #[cfg(windows)]
    {
        use std::ffi::OsStr;
        use std::os::windows::ffi::OsStrExt;
        use windows::core::PCWSTR;
        use windows::Win32::UI::Shell::ShellExecuteW;
        use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

        let target = std::path::Path::new(&path);
        let arg = if target.is_file() {
            format!("/select,\"{}\"", target.display())
        } else {
            format!("\"{}\"", target.display())
        };
        let wide: Vec<u16> = OsStr::new(&arg).encode_wide().chain(Some(0)).collect();
        unsafe {
            let _ = ShellExecuteW(
                None,
                PCWSTR::null(),
                PCWSTR(
                    OsStr::new("explorer.exe")
                        .encode_wide()
                        .chain(Some(0))
                        .collect::<Vec<_>>()
                        .as_ptr(),
                ),
                PCWSTR(wide.as_ptr()),
                PCWSTR::null(),
                SW_SHOWNORMAL,
            );
        }
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let _ = path;
        Err("Windows only".into())
    }
}

#[tauri::command]
fn open_terminal_here(path: String) -> Result<(), String> {
    #[cfg(windows)]
    {
        std::process::Command::new("cmd")
            .args(["/C", "start", "cmd", "/K", &format!("cd /d \"{path}\"")])
            .spawn()
            .map_err(|e| e.to_string())?;
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let _ = path;
        Err("Windows only".into())
    }
}

#[tauri::command]
fn export_report(state: State<'_, AppState>, format: String, dest: String) -> Result<(), String> {
    let scan = state.last_scan.lock().clone().ok_or("No scan")?;
    let summary = state.last_summary.lock().clone().ok_or("No summary")?;
    match format.as_str() {
        "json" => {
            let payload = serde_json::json!({ "scan": scan, "summary": summary });
            std::fs::write(&dest, serde_json::to_string_pretty(&payload).unwrap())
                .map_err(|e| e.to_string())?;
        }
        "csv" => {
            let mut csv = String::from("type,path,size\n");
            for f in &summary.top_folders {
                csv.push_str(&format!("folder,\"{}\",{}\n", f.path, f.size));
            }
            for f in &summary.top_files {
                csv.push_str(&format!("file,\"{}\",{}\n", f.path, f.size));
            }
            std::fs::write(&dest, csv).map_err(|e| e.to_string())?;
        }
        _ => return Err("Unsupported format".into()),
    }
    Ok(())
}

#[tauri::command]
fn pick_folder(app: AppHandle) -> Result<Option<String>, String> {
    use tauri_plugin_dialog::DialogExt;
    let path = app.dialog().file().blocking_pick_folder();
    Ok(path.map(|p| p.to_string()))
}

#[tauri::command]
fn pick_save_file(app: AppHandle, default_name: String) -> Result<Option<String>, String> {
    use tauri_plugin_dialog::DialogExt;
    let path = app
        .dialog()
        .file()
        .set_file_name(&default_name)
        .blocking_save_file();
    Ok(path.map(|p| p.to_string()))
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tracing_subscriber::fmt::init();

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .manage(AppState::default())
        .invoke_handler(tauri::generate_handler![
            list_drives,
            start_scan,
            cancel_scan,
            get_last_scan,
            get_summary,
            get_recommendation,
            start_duplicate_scan,
            get_duplicate_groups,
            delete_paths,
            reveal_in_explorer,
            open_terminal_here,
            export_report,
            pick_folder,
            pick_save_file,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
