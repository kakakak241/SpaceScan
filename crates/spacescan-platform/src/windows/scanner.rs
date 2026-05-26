use spacescan_core::model::{ScanEngineKind, ScanError, ScanNode, ScanPhase, ScanProgress, ScanResult};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::Instant;
use uuid::Uuid;

use super::mft;

pub fn run_scan(
    root: String,
    use_mft: bool,
    include_hidden: bool,
    cancel: Arc<AtomicBool>,
    on_progress: impl Fn(ScanProgress) + Send + Sync,
) -> Result<ScanResult, String> {
    let scan_id = Uuid::new_v4();
    let started = Instant::now();
    let started_at = chrono::Utc::now();

    on_progress(ScanProgress {
        scan_id,
        phase: ScanPhase::Starting,
        current_path: root.clone(),
        files_seen: 0,
        dirs_seen: 0,
        bytes_seen: 0,
        elapsed_ms: 0,
        bytes_per_sec: 0.0,
        engine: ScanEngineKind::Recursive,
        errors: 0,
    });

    let root_path = PathBuf::from(&root);
    if !root_path.exists() {
        return Err(format!("Path does not exist: {root}"));
    }

    let engine = if use_mft && mft::can_use_mft(&root) {
        ScanEngineKind::NtfsMft
    } else {
        ScanEngineKind::Recursive
    };

    let (records, errors) = if engine == ScanEngineKind::NtfsMft {
        mft::scan_mft(&root, include_hidden, &cancel, &on_progress, scan_id)
            .unwrap_or_else(|_| recursive_scan(&root, include_hidden, &cancel, &on_progress, scan_id))
    } else {
        recursive_scan(&root, include_hidden, &cancel, &on_progress, scan_id)
    };

    if cancel.load(Ordering::Relaxed) {
        on_progress(ScanProgress {
            scan_id,
            phase: ScanPhase::Cancelled,
            current_path: root.clone(),
            files_seen: records.len() as u64,
            dirs_seen: 0,
            bytes_seen: 0,
            elapsed_ms: started.elapsed().as_millis() as u64,
            bytes_per_sec: 0.0,
            engine,
            errors: errors.len() as u64,
        });
        return Err("Scan cancelled".into());
    }

    on_progress(ScanProgress {
        scan_id,
        phase: ScanPhase::Aggregating,
        current_path: root.clone(),
        files_seen: records.len() as u64,
        dirs_seen: 0,
        bytes_seen: records.iter().map(|r| r.size).sum(),
        elapsed_ms: started.elapsed().as_millis() as u64,
        bytes_per_sec: 0.0,
        engine,
        errors: errors.len() as u64,
    });

    let (tree, flat_files) = build_tree(&root, &records);
    let total_size = tree.size;
    let total_allocated = tree.allocated;
    let total_files = flat_files.iter().filter(|f| !f.is_dir).count() as u64;
    let total_dirs = flat_files.iter().filter(|f| f.is_dir).count() as u64;

    on_progress(ScanProgress {
        scan_id,
        phase: ScanPhase::Completed,
        current_path: root.clone(),
        files_seen: total_files,
        dirs_seen: total_dirs,
        bytes_seen: total_size,
        elapsed_ms: started.elapsed().as_millis() as u64,
        bytes_per_sec: 0.0,
        engine,
        errors: errors.len() as u64,
    });

    Ok(ScanResult {
        scan_id,
        root_path: root,
        engine,
        started_at,
        finished_at: chrono::Utc::now(),
        total_files,
        total_dirs,
        total_size,
        total_allocated,
        error_count: errors.len() as u64,
        errors_sample: errors.into_iter().take(50).collect(),
        tree,
        flat_files,
    })
}

pub(crate) fn recursive_scan(
    root: &str,
    include_hidden: bool,
    cancel: &Arc<AtomicBool>,
    on_progress: &impl Fn(ScanProgress),
    scan_id: Uuid,
) -> (Vec<spacescan_core::model::FileRecord>, Vec<ScanError>) {
    use jwalk::WalkDir;
    use spacescan_core::model::FileRecord;

    let started = Instant::now();
    let files_seen = AtomicU64::new(0);
    let dirs_seen = AtomicU64::new(0);
    let bytes_seen = AtomicU64::new(0);
    let errors_count = AtomicU64::new(0);

    let mut records = Vec::new();
    let mut errors = Vec::new();
    let mut id_map: HashMap<PathBuf, Uuid> = HashMap::new();

    let root_path = PathBuf::from(root);
    let root_id = Uuid::new_v4();
    id_map.insert(root_path.clone(), root_id);

    records.push(FileRecord {
        id: root_id,
        path: root.to_string(),
        name: root_path
            .file_name()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| root.to_string()),
        parent_id: None,
        is_dir: true,
        size: 0,
        allocated: 0,
        extension: String::new(),
        modified: None,
        is_symlink: false,
        is_hidden: false,
        is_system: false,
    });

    let walker = WalkDir::new(root).follow_links(false).sort(false);
    for entry in walker {
        if cancel.load(Ordering::Relaxed) {
            break;
        }
        match entry {
            Ok(d) => {
                let path = d.path();
                let std_meta = std::fs::metadata(&path).ok();
                let (hidden, system) = windows_file_attrs(path.as_path());
                if !include_hidden && (hidden || system) {
                    continue;
                }

                let is_dir = d.file_type().is_dir();
                let size = if is_dir {
                    0
                } else {
                    std_meta.as_ref().map(|m| m.len()).unwrap_or(0)
                };
                let allocated = size;

                if is_dir {
                    dirs_seen.fetch_add(1, Ordering::Relaxed);
                } else {
                    files_seen.fetch_add(1, Ordering::Relaxed);
                    bytes_seen.fetch_add(size, Ordering::Relaxed);
                }

                let parent = path.parent().map(Path::to_path_buf);
                let parent_id = parent
                    .as_ref()
                    .and_then(|p| id_map.get(p).copied())
                    .or(Some(root_id));

                let id = Uuid::new_v4();
                id_map.insert(path.to_path_buf(), id);

                let name = path
                    .file_name()
                    .map(|s| s.to_string_lossy().to_string())
                    .unwrap_or_default();
                let ext = path
                    .extension()
                    .map(|e| format!(".{}", e.to_string_lossy()))
                    .unwrap_or_default();

                records.push(FileRecord {
                    id,
                    path: path.display().to_string(),
                    name,
                    parent_id,
                    is_dir,
                    size,
                    allocated,
                    extension: ext,
                    modified: std_meta
                        .as_ref()
                        .and_then(|m| m.modified().ok())
                        .map(Into::into),
                    is_symlink: d.file_type().is_symlink(),
                    is_hidden: hidden,
                    is_system: system,
                });

                if files_seen.load(Ordering::Relaxed) % 200 == 0 {
                    let elapsed = started.elapsed().as_secs_f64().max(0.001);
                    on_progress(ScanProgress {
                        scan_id,
                        phase: ScanPhase::Scanning,
                        current_path: path.display().to_string(),
                        files_seen: files_seen.load(Ordering::Relaxed),
                        dirs_seen: dirs_seen.load(Ordering::Relaxed),
                        bytes_seen: bytes_seen.load(Ordering::Relaxed),
                        elapsed_ms: started.elapsed().as_millis() as u64,
                        bytes_per_sec: bytes_seen.load(Ordering::Relaxed) as f64 / elapsed,
                        engine: ScanEngineKind::Recursive,
                        errors: errors_count.load(Ordering::Relaxed),
                    });
                }
            }
            Err(e) => {
                errors_count.fetch_add(1, Ordering::Relaxed);
                errors.push(ScanError {
                    path: root.to_string(),
                    message: e.to_string(),
                });
            }
        }
    }

    (records, errors)
}

#[cfg(windows)]
fn windows_file_attrs(path: &Path) -> (bool, bool) {
    use std::os::windows::ffi::OsStrExt;
    use windows::core::PCWSTR;
    use windows::Win32::Storage::FileSystem::{GetFileAttributesW, FILE_ATTRIBUTE_HIDDEN, FILE_ATTRIBUTE_SYSTEM};

    let wide: Vec<u16> = path.as_os_str().encode_wide().chain(Some(0)).collect();
    unsafe {
        let attrs = GetFileAttributesW(PCWSTR(wide.as_ptr()));
        if attrs == u32::MAX {
            return (false, false);
        }
        (
            attrs & FILE_ATTRIBUTE_HIDDEN.0 != 0,
            attrs & FILE_ATTRIBUTE_SYSTEM.0 != 0,
        )
    }
}

#[cfg(not(windows))]
fn windows_file_attrs(_path: &Path) -> (bool, bool) {
    (false, false)
}

fn build_tree(
    root: &str,
    records: &[spacescan_core::model::FileRecord],
) -> (ScanNode, Vec<spacescan_core::model::FileRecord>) {
    use spacescan_core::model::FileRecord;

    let mut nodes: HashMap<Uuid, ScanNode> = HashMap::new();
    let mut children_map: HashMap<Uuid, Vec<Uuid>> = HashMap::new();
    let root_id = records
        .iter()
        .find(|r| r.path.eq_ignore_ascii_case(root))
        .map(|r| r.id)
        .unwrap_or_else(Uuid::new_v4);

    for r in records {
        nodes.insert(
            r.id,
            ScanNode {
                id: r.id,
                path: r.path.clone(),
                name: r.name.clone(),
                is_dir: r.is_dir,
                size: if r.is_dir { 0 } else { r.size },
                allocated: if r.is_dir { 0 } else { r.allocated },
                file_count: if r.is_dir { 0 } else { 1 },
                folder_count: if r.is_dir { 1 } else { 0 },
                children: Vec::new(),
            },
        );
        if let Some(pid) = r.parent_id {
            children_map.entry(pid).or_default().push(r.id);
        }
    }

    fn attach(id: Uuid, nodes: &mut HashMap<Uuid, ScanNode>, cmap: &HashMap<Uuid, Vec<Uuid>>) -> ScanNode {
        let mut node = nodes.remove(&id).unwrap_or(ScanNode {
            id,
            path: String::new(),
            name: String::new(),
            is_dir: true,
            size: 0,
            allocated: 0,
            file_count: 0,
            folder_count: 0,
            children: Vec::new(),
        });
        if let Some(kids) = cmap.get(&id) {
            for kid in kids {
                let child = attach(*kid, nodes, cmap);
                if child.is_dir {
                    node.folder_count += child.folder_count;
                    node.file_count += child.file_count;
                } else {
                    node.file_count += 1;
                }
                node.size += child.size;
                node.allocated += child.allocated;
                node.children.push(child);
            }
            node.children.sort_by(|a, b| b.size.cmp(&a.size));
        }
        node
    }

    let tree = attach(root_id, &mut nodes, &children_map);
    let flat_files: Vec<FileRecord> = records.to_vec();
    (tree, flat_files)
}
