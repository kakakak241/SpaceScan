use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Single filesystem entry collected during scan.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileRecord {
    pub id: Uuid,
    pub path: String,
    pub name: String,
    pub parent_id: Option<Uuid>,
    pub is_dir: bool,
    pub size: u64,
    pub allocated: u64,
    pub extension: String,
    pub modified: Option<DateTime<Utc>>,
    pub is_symlink: bool,
    pub is_hidden: bool,
    pub is_system: bool,
}

/// Aggregated directory node for tree UI.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanNode {
    pub id: Uuid,
    pub path: String,
    pub name: String,
    pub is_dir: bool,
    pub size: u64,
    pub allocated: u64,
    pub file_count: u64,
    pub folder_count: u64,
    pub children: Vec<ScanNode>,
}

/// Progress payload streamed to UI during scan.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanProgress {
    pub scan_id: Uuid,
    pub phase: ScanPhase,
    pub current_path: String,
    pub files_seen: u64,
    pub dirs_seen: u64,
    pub bytes_seen: u64,
    pub elapsed_ms: u64,
    pub bytes_per_sec: f64,
    pub engine: ScanEngineKind,
    pub errors: u64,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ScanPhase {
    Starting,
    Scanning,
    Aggregating,
    Completed,
    Cancelled,
    Failed,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ScanEngineKind {
    Recursive,
    NtfsMft,
}

/// Completed scan snapshot sent to frontend.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanResult {
    pub scan_id: Uuid,
    pub root_path: String,
    pub engine: ScanEngineKind,
    pub started_at: DateTime<Utc>,
    pub finished_at: DateTime<Utc>,
    pub total_files: u64,
    pub total_dirs: u64,
    pub total_size: u64,
    pub total_allocated: u64,
    pub error_count: u64,
    pub errors_sample: Vec<ScanError>,
    pub tree: ScanNode,
    pub flat_files: Vec<FileRecord>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanError {
    pub path: String,
    pub message: String,
}

/// Drive info for picker UI.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DriveInfo {
    pub letter: String,
    pub label: String,
    pub total_bytes: u64,
    pub free_bytes: u64,
    pub filesystem: String,
    pub supports_mft: bool,
}
