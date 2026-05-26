use spacescan_core::model::{ScanProgress, ScanResult};
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering;

pub struct ScanSession {
    cancel: Arc<AtomicBool>,
}

impl ScanSession {
    pub fn new() -> Self {
        Self {
            cancel: Arc::new(AtomicBool::new(false)),
        }
    }

    pub fn cancel_flag(&self) -> Arc<AtomicBool> {
        Arc::clone(&self.cancel)
    }

    pub fn cancel(&self) {
        self.cancel.store(true, Ordering::Relaxed);
    }

    pub fn reset(&self) {
        self.cancel.store(false, Ordering::Relaxed);
    }

    pub fn run(
        &self,
        root: String,
        use_mft: bool,
        include_hidden: bool,
        on_progress: impl Fn(ScanProgress) + Send + Sync + 'static,
    ) -> Result<ScanResult, String> {
        self.reset();
        #[cfg(windows)]
        {
            return crate::windows::run_scan(
                root,
                use_mft,
                include_hidden,
                self.cancel_flag(),
                on_progress,
            );
        }
        #[cfg(not(windows))]
        {
            let _ = (root, use_mft, include_hidden, on_progress);
            Err("SpaceScan v1 targets Windows only".into())
        }
    }
}

impl Clone for ScanSession {
    fn clone(&self) -> Self {
        Self {
            cancel: Arc::clone(&self.cancel),
        }
    }
}

impl Default for ScanSession {
    fn default() -> Self {
        Self::new()
    }
}
