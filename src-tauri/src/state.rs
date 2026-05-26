use parking_lot::Mutex;
use spacescan_core::{DuplicateGroup, ScanResult, ScanSummary};
use spacescan_platform::ScanSession;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;

pub struct AppState {
    pub scan_session: Mutex<Option<ScanSession>>,
    pub last_scan: Mutex<Option<ScanResult>>,
    pub last_summary: Mutex<Option<ScanSummary>>,
    pub duplicate_groups: Mutex<Vec<DuplicateGroup>>,
    pub duplicate_cancel: Arc<AtomicBool>,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            scan_session: Mutex::new(None),
            last_scan: Mutex::new(None),
            last_summary: Mutex::new(None),
            duplicate_groups: Mutex::new(Vec::new()),
            duplicate_cancel: Arc::new(AtomicBool::new(false)),
        }
    }
}
