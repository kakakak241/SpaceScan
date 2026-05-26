export type RiskTier =
  | "safe_to_review"
  | "usually_safe"
  | "be_careful"
  | "do_not_delete"
  | "system_protected"
  | "unknown";

export interface DriveInfo {
  letter: string;
  label: string;
  total_bytes: number;
  free_bytes: number;
  filesystem: string;
  supports_mft: boolean;
}

export interface ScanProgress {
  scan_id: string;
  phase: string;
  current_path: string;
  files_seen: number;
  dirs_seen: number;
  bytes_seen: number;
  elapsed_ms: number;
  bytes_per_sec: number;
  engine: string;
  errors: number;
}

export interface ScanNode {
  id: string;
  path: string;
  name: string;
  is_dir: boolean;
  size: number;
  allocated: number;
  file_count: number;
  folder_count: number;
  children: ScanNode[];
}

export interface ScanResult {
  scan_id: string;
  root_path: string;
  engine: string;
  total_files: number;
  total_dirs: number;
  total_size: number;
  error_count: number;
  tree: ScanNode;
}

export interface ScanSummary {
  top_folders: TopEntry[];
  top_files: TopEntry[];
  extensions: ExtensionStat[];
}

export interface TopEntry {
  path: string;
  name: string;
  size: number;
  is_dir: boolean;
}

export interface ExtensionStat {
  extension: string;
  file_count: number;
  total_size: number;
}

export interface Recommendation {
  tier: RiskTier;
  title_key: string;
  body_key: string;
  action_key: string;
  can_delete: boolean;
  requires_advanced: boolean;
}

export interface DuplicateGroup {
  id: string;
  size: number;
  hash: string;
  reclaimable_bytes: number;
  files: { path: string; size: number; hash: string }[];
}

export interface DuplicateProgress {
  scanned: number;
  total: number;
  groups_found: number;
  current_path: string;
  done: boolean;
  cancelled: boolean;
}
