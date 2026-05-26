//! Portable core for SpaceScan: scan results, recommendations, duplicates, export.

pub mod duplicates;
pub mod model;
pub mod recommendations;
pub mod summary;

pub use duplicates::{DuplicateGroup, DuplicateScanProgress, DuplicateScanner};
pub use model::*;
pub use summary::{build_extension_stats, build_summary, build_top_entries, ScanSummary};
pub use recommendations::{recommend_node, recommend_path, Recommendation, RiskTier};
