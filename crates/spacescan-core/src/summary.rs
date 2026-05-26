use crate::model::{FileRecord, ScanNode};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TopEntry {
    pub path: String,
    pub name: String,
    pub size: u64,
    pub is_dir: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtensionStat {
    pub extension: String,
    pub file_count: u64,
    pub total_size: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanSummary {
    pub top_folders: Vec<TopEntry>,
    pub top_files: Vec<TopEntry>,
    pub extensions: Vec<ExtensionStat>,
}

pub fn build_top_entries(tree: &ScanNode, top_n: usize) -> (Vec<TopEntry>, Vec<TopEntry>) {
    let mut folders = Vec::new();
    let mut files = Vec::new();
    collect_tops(tree, &mut folders, &mut files);
    folders.sort_by(|a, b| b.size.cmp(&a.size));
    files.sort_by(|a, b| b.size.cmp(&a.size));
    folders.truncate(top_n);
    files.truncate(top_n);
    (folders, files)
}

fn collect_tops(node: &ScanNode, folders: &mut Vec<TopEntry>, files: &mut Vec<TopEntry>) {
    if node.is_dir && !node.path.is_empty() {
        folders.push(TopEntry {
            path: node.path.clone(),
            name: node.name.clone(),
            size: node.size,
            is_dir: true,
        });
    }
    for child in &node.children {
        if child.is_dir {
            collect_tops(child, folders, files);
        } else {
            files.push(TopEntry {
                path: child.path.clone(),
                name: child.name.clone(),
                size: child.size,
                is_dir: false,
            });
        }
    }
}

pub fn build_extension_stats(files: &[FileRecord]) -> Vec<ExtensionStat> {
    use std::collections::HashMap;
    let mut map: HashMap<String, (u64, u64)> = HashMap::new();
    for f in files {
        if f.is_dir {
            continue;
        }
        let ext = if f.extension.is_empty() {
            "(none)".to_string()
        } else {
            f.extension.clone()
        };
        let entry = map.entry(ext).or_insert((0, 0));
        entry.0 += 1;
        entry.1 += f.size;
    }
    let mut stats: Vec<ExtensionStat> = map
        .into_iter()
        .map(|(extension, (file_count, total_size))| ExtensionStat {
            extension,
            file_count,
            total_size,
        })
        .collect();
    stats.sort_by(|a, b| b.total_size.cmp(&a.total_size));
    stats
}

pub fn build_summary(tree: &ScanNode, files: &[FileRecord], top_n: usize) -> ScanSummary {
    let (top_folders, top_files) = build_top_entries(tree, top_n);
    ScanSummary {
        top_folders,
        top_files,
        extensions: build_extension_stats(files),
    }
}
