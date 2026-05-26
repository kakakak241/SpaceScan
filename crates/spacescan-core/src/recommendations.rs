use crate::model::ScanNode;
use serde::{Deserialize, Serialize};

/// User-facing safety tier for storage items.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum RiskTier {
    SafeToReview,
    UsuallySafe,
    BeCareful,
    DoNotDelete,
    SystemProtected,
    Unknown,
}

impl RiskTier {
    pub fn sort_order(self) -> u8 {
        match self {
            Self::SystemProtected => 0,
            Self::DoNotDelete => 1,
            Self::BeCareful => 2,
            Self::Unknown => 3,
            Self::UsuallySafe => 4,
            Self::SafeToReview => 5,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Recommendation {
    pub tier: RiskTier,
    pub title_key: String,
    pub body_key: String,
    pub action_key: String,
    pub can_delete: bool,
    pub requires_advanced: bool,
}

struct Rule {
    id: &'static str,
    patterns: &'static [&'static str],
    tier: RiskTier,
    title_key: &'static str,
    body_key: &'static str,
    action_key: &'static str,
    can_delete: bool,
    requires_advanced: bool,
}

const RULES: &[Rule] = &[
    Rule {
        id: "windows",
        patterns: &["**/windows/**", "**/windows\\**"],
        tier: RiskTier::SystemProtected,
        title_key: "rec.windows.title",
        body_key: "rec.windows.body",
        action_key: "rec.action.do_not_touch",
        can_delete: false,
        requires_advanced: false,
    },
    Rule {
        id: "program_files",
        patterns: &[
            "**/program files/**",
            "**/program files (x86)/**",
            "**/program files\\**",
            "**/program files (x86)\\**",
        ],
        tier: RiskTier::DoNotDelete,
        title_key: "rec.program_files.title",
        body_key: "rec.program_files.body",
        action_key: "rec.action.uninstall_instead",
        can_delete: false,
        requires_advanced: false,
    },
    Rule {
        id: "system32",
        patterns: &["**/system32/**", "**/syswow64/**"],
        tier: RiskTier::SystemProtected,
        title_key: "rec.system32.title",
        body_key: "rec.system32.body",
        action_key: "rec.action.do_not_touch",
        can_delete: false,
        requires_advanced: false,
    },
    Rule {
        id: "users",
        patterns: &["**/users/**/documents/**", "**/users/**/pictures/**"],
        tier: RiskTier::BeCareful,
        title_key: "rec.personal.title",
        body_key: "rec.personal.body",
        action_key: "rec.action.review_manually",
        can_delete: false,
        requires_advanced: false,
    },
    Rule {
        id: "temp",
        patterns: &[
            "**/temp/**",
            "**/tmp/**",
            "**/appdata/local/temp/**",
        ],
        tier: RiskTier::UsuallySafe,
        title_key: "rec.temp.title",
        body_key: "rec.temp.body",
        action_key: "rec.action.review_temp",
        can_delete: true,
        requires_advanced: false,
    },
    Rule {
        id: "cache",
        patterns: &["**/cache/**", "**/caches/**", "**/.cache/**"],
        tier: RiskTier::SafeToReview,
        title_key: "rec.cache.title",
        body_key: "rec.cache.body",
        action_key: "rec.action.review_cache",
        can_delete: true,
        requires_advanced: false,
    },
    Rule {
        id: "node_modules",
        patterns: &["**/node_modules/**"],
        tier: RiskTier::UsuallySafe,
        title_key: "rec.node_modules.title",
        body_key: "rec.node_modules.body",
        action_key: "rec.action.reinstall_possible",
        can_delete: true,
        requires_advanced: false,
    },
    Rule {
        id: "installers",
        patterns: &["**/*.msi", "**/*.exe", "**/*.iso"],
        tier: RiskTier::BeCareful,
        title_key: "rec.installers.title",
        body_key: "rec.installers.body",
        action_key: "rec.action.review_manually",
        can_delete: true,
        requires_advanced: false,
    },
    Rule {
        id: "media",
        patterns: &["**/*.mp4", "**/*.mkv", "**/*.mov", "**/*.zip", "**/*.7z"],
        tier: RiskTier::BeCareful,
        title_key: "rec.media.title",
        body_key: "rec.media.body",
        action_key: "rec.action.review_manually",
        can_delete: true,
        requires_advanced: false,
    },
];

fn normalize_path(path: &str) -> String {
    path.replace('/', "\\").to_lowercase()
}

fn matches_pattern(path: &str, pattern: &str) -> bool {
    let path_norm = normalize_path(path);
    let pat = pattern.to_lowercase().replace('/', "\\");

    if let Some(suffix) = pat.strip_prefix("**/") {
        if suffix.starts_with('*') {
            let ext = suffix.trim_start_matches('*');
            return path_norm.ends_with(ext);
        }
        return path_norm.contains(suffix.trim_end_matches("/**"));
    }
    path_norm == pat.trim_end_matches("/**")
}

/// Match path against built-in conservative recommendation rules.
pub fn recommend_path(path: &str, is_dir: bool, advanced_mode: bool) -> Recommendation {
    let path_norm = normalize_path(path);

    for rule in RULES {
        if rule.patterns.iter().any(|p| matches_pattern(path, p)) {
            if rule.requires_advanced && !advanced_mode {
                continue;
            }
            return Recommendation {
                tier: rule.tier,
                title_key: rule.title_key.to_string(),
                body_key: rule.body_key.to_string(),
                action_key: rule.action_key.to_string(),
                can_delete: rule.can_delete && (!rule.requires_advanced || advanced_mode),
                requires_advanced: rule.requires_advanced,
            };
        }
    }

    if is_dir {
        Recommendation {
            tier: RiskTier::Unknown,
            title_key: "rec.folder_unknown.title".into(),
            body_key: "rec.folder_unknown.body".into(),
            action_key: "rec.action.review_manually".into(),
            can_delete: advanced_mode,
            requires_advanced: true,
        }
    } else {
        Recommendation {
            tier: RiskTier::Unknown,
            title_key: "rec.file_unknown.title".into(),
            body_key: "rec.file_unknown.body".into(),
            action_key: "rec.action.review_manually".into(),
            can_delete: advanced_mode,
            requires_advanced: true,
        }
    }
}

/// Recommendations for a tree node (uses node path).
pub fn recommend_node(node: &ScanNode, advanced_mode: bool) -> Recommendation {
    recommend_path(&node.path, node.is_dir, advanced_mode)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_is_protected() {
        let rec = recommend_path(r"C:\Windows\System32\drivers", true, false);
        assert_eq!(rec.tier, RiskTier::SystemProtected);
        assert!(!rec.can_delete);
    }

    #[test]
    fn temp_is_usually_safe() {
        let rec = recommend_path(r"C:\Users\Dan\AppData\Local\Temp\foo.tmp", false, false);
        assert_eq!(rec.tier, RiskTier::UsuallySafe);
    }
}
