//! Platform-specific scanning and file operations.

#[cfg(windows)]
pub mod windows;

pub use scan_session::ScanSession;

mod scan_session;
