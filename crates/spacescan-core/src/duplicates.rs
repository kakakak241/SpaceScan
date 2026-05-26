use crate::model::FileRecord;
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::fs::File;
use std::io::{BufReader, Read};
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use uuid::Uuid;

const HASH_CHUNK: usize = 1024 * 1024;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DuplicateFile {
    pub path: String,
    pub size: u64,
    pub hash: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DuplicateGroup {
    pub id: Uuid,
    pub size: u64,
    pub hash: String,
    pub files: Vec<DuplicateFile>,
    pub reclaimable_bytes: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DuplicateScanProgress {
    pub scanned: u64,
    pub total: u64,
    pub groups_found: u64,
    pub current_path: String,
    pub done: bool,
    pub cancelled: bool,
}

pub struct DuplicateScanner;

impl DuplicateScanner {
    /// Hash candidate files (same size buckets) and return duplicate groups.
    pub fn find_duplicates(
        files: &[FileRecord],
        min_size: u64,
        cancel: Arc<AtomicBool>,
        progress: impl Fn(DuplicateScanProgress) + Send + Sync,
    ) -> Vec<DuplicateGroup> {
        let candidates: Vec<&FileRecord> = files
            .iter()
            .filter(|f| !f.is_dir && f.size >= min_size)
            .collect();

        let total = candidates.len() as u64;
        let scanned = AtomicU64::new(0);

        let mut by_size: HashMap<u64, Vec<&FileRecord>> = HashMap::new();
        for f in &candidates {
            by_size.entry(f.size).or_default().push(*f);
        }

        let mut size_groups: Vec<(u64, Vec<&FileRecord>)> = by_size
            .into_iter()
            .filter(|(_, v)| v.len() > 1)
            .collect();

        let mut all_groups = Vec::new();

        for (size, group) in size_groups.drain(..) {
            if cancel.load(Ordering::Relaxed) {
                progress(DuplicateScanProgress {
                    scanned: scanned.load(Ordering::Relaxed),
                    total,
                    groups_found: all_groups.len() as u64,
                    current_path: String::new(),
                    done: true,
                    cancelled: true,
                });
                return all_groups;
            }

            let mut hash_map: HashMap<String, Vec<DuplicateFile>> = HashMap::new();

            let hashed: Vec<(String, DuplicateFile)> = group
                .par_iter()
                .filter_map(|file| {
                    if cancel.load(Ordering::Relaxed) {
                        return None;
                    }
                    progress(DuplicateScanProgress {
                        scanned: scanned.load(Ordering::Relaxed),
                        total,
                        groups_found: all_groups.len() as u64,
                        current_path: file.path.clone(),
                        done: false,
                        cancelled: false,
                    });
                    let hash = hash_file(&file.path).ok()?;
                    scanned.fetch_add(1, Ordering::Relaxed);
                    Some((
                        hash.clone(),
                        DuplicateFile {
                            path: file.path.clone(),
                            size: file.size,
                            hash,
                        },
                    ))
                })
                .collect();

            for (hash, dup_file) in hashed {
                hash_map.entry(hash).or_default().push(dup_file);
            }

            for (hash, dup_files) in hash_map {
                if dup_files.len() > 1 {
                    let reclaimable = size.saturating_mul(dup_files.len() as u64 - 1);
                    all_groups.push(DuplicateGroup {
                        id: Uuid::new_v4(),
                        size,
                        hash,
                        reclaimable_bytes: reclaimable,
                        files: dup_files,
                    });
                }
            }
        }

        all_groups.sort_by(|a, b| b.reclaimable_bytes.cmp(&a.reclaimable_bytes));

        progress(DuplicateScanProgress {
            scanned: total,
            total,
            groups_found: all_groups.len() as u64,
            current_path: String::new(),
            done: true,
            cancelled: false,
        });

        all_groups
    }
}

fn hash_file(path: &str) -> Result<String, std::io::Error> {
    let file = File::open(Path::new(path))?;
    let mut reader = BufReader::new(file);
    let mut hasher = Sha256::new();
    let mut buffer = vec![0u8; HASH_CHUNK];
    loop {
        let n = reader.read(&mut buffer)?;
        if n == 0 {
            break;
        }
        hasher.update(&buffer[..n]);
    }
    Ok(hex::encode(hasher.finalize()))
}
