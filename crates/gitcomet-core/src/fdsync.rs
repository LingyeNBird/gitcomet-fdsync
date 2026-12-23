//! Read-only integration with `fdsync` managed Git repositories.
//!
//! `fdsync` keeps a taken-over project's `.git` directory outside the project
//! worktree (under `$XDG_DATA_HOME/fdsync/git/repos`) and tracks the mapping in
//! `$XDG_DATA_HOME/fdsync/git/registry.json`.
//!
//! This module ONLY reads non-sensitive repository registry metadata and
//! non-credential git config entries (such as `user.name` / `user.email`). It
//! never reads or touches `fdsync`'s credential files (`hosts.yml`, tokens,
//! etc.) and never mutates the registry.

use crate::path_utils::canonicalize_or_original;
use serde::Deserialize;
use std::collections::HashMap;
use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::SystemTime;

const FDSYNC_ENABLE_ENV: &str = "GITCOMET_FDSYNC";
const FDSYNC_REGISTRY_ENV: &str = "GITCOMET_FDSYNC_REGISTRY";
const FDSYNC_GIT_CONFIG_ENV: &str = "GITCOMET_FDSYNC_GIT_CONFIG";
const FDSYNC_AUTO_FETCH_ENV: &str = "GITCOMET_FDSYNC_ALLOW_AUTO_FETCH";

/// One entry in `fdsync`'s `registry.json`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FdsyncRepoEntry {
    pub worktree: PathBuf,
    pub gitdir: Option<PathBuf>,
    pub since: Option<String>,
    pub dropped: bool,
}

impl FdsyncRepoEntry {
    /// Whether the project directory currently exists on disk.
    pub fn worktree_exists(&self) -> bool {
        self.worktree.is_dir()
    }

    /// Whether this entry has an active external Git directory on disk.
    pub fn is_active(&self) -> bool {
        !self.dropped && self.gitdir.as_ref().is_some_and(|dir| dir.is_dir())
    }
}

/// Resolution result for a path against `fdsync`'s registry.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum FdsyncRepoState {
    /// The project is managed by `fdsync` and has an active external `.git`.
    Active { worktree: PathBuf, gitdir: PathBuf },
    /// The project is tracked by `fdsync` without a repository (`fdsync repo drop`).
    Dropped { worktree: PathBuf },
}

#[derive(Deserialize)]
struct RawRegistry {
    #[serde(default)]
    repos: Vec<RawRegistryEntry>,
}

#[derive(Deserialize)]
struct RawRegistryEntry {
    worktree: String,
    #[serde(default)]
    gitdir: Option<String>,
    #[serde(default)]
    since: Option<String>,
    #[serde(default)]
    dropped: Option<bool>,
}

struct RegistryCache {
    path: PathBuf,
    stamp: Option<(Option<SystemTime>, u64)>,
    entries: Vec<FdsyncRepoEntry>,
}

fn registry_cache() -> &'static Mutex<Option<RegistryCache>> {
    static CACHE: OnceLock<Mutex<Option<RegistryCache>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(None))
}

/// Locate the `fdsync` executable on `PATH` or at `~/.local/bin/fdsync`.
pub fn fdsync_executable() -> Option<PathBuf> {
    if let Some(path_var) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&path_var) {
            let candidate = dir.join("fdsync");
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    if let Some(home) = std::env::var_os("HOME") {
        let candidate = PathBuf::from(home).join(".local/bin/fdsync");
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

fn parse_bool_env(name: &str) -> Option<bool> {
    let raw = std::env::var(name).ok()?;
    match raw.trim().to_ascii_lowercase().as_str() {
        "1" | "true" | "yes" | "on" => Some(true),
        "0" | "false" | "no" | "off" => Some(false),
        _ => None,
    }
}

/// Whether `fdsync` registry integration is enabled.
///
/// Controlled by `GITCOMET_FDSYNC` (`1`/`0`), defaulting to enabled whenever
/// `fdsync` is installed (or a custom registry path is provided via env).
pub fn is_enabled() -> bool {
    if let Some(explicit) = parse_bool_env(FDSYNC_ENABLE_ENV) {
        return explicit;
    }
    if std::env::var_os(FDSYNC_REGISTRY_ENV).is_some() {
        return true;
    }
    fdsync_executable().is_some()
}

/// Whether `git_command()` should route through `fdsync git`.
///
/// Disabled under isolated unit-test environments unless explicitly enabled
/// via `GITCOMET_FDSYNC=1`, so existing test suites that inject custom
/// `GIT_CONFIG_PARAMETERS` or `credential.*` flags remain unaffected.
pub fn should_use_fdsync_git() -> bool {
    if let Some(explicit) = parse_bool_env(FDSYNC_ENABLE_ENV) {
        return explicit && fdsync_executable().is_some();
    }
    if cfg!(test) {
        return false;
    }
    // Respect isolated test harnesses running integration tests against plain git.
    if std::env::var_os("GIT_CONFIG_NOSYSTEM").is_some()
        && std::env::var_os("GIT_CONFIG_GLOBAL").is_some()
    {
        return false;
    }
    fdsync_executable().is_some()
}

/// Whether automatic background fetch is allowed for `fdsync`-managed repos.
///
/// Disabled by default so background polling does not queue behind
/// `fdsync.ghInterval` (default 3s) or trigger GitHub rate limits.
pub fn allow_auto_fetch_for_managed_repos() -> bool {
    parse_bool_env(FDSYNC_AUTO_FETCH_ENV).unwrap_or(false)
}

/// Path to `fdsync`'s repository registry file (`registry.json`).
pub fn registry_path() -> Option<PathBuf> {
    if let Some(explicit) = std::env::var_os(FDSYNC_REGISTRY_ENV)
        && !explicit.is_empty()
    {
        return Some(PathBuf::from(explicit));
    }
    if let Some(xdg) = std::env::var_os("XDG_DATA_HOME")
        && !xdg.is_empty()
    {
        return Some(PathBuf::from(xdg).join("fdsync/git/registry.json"));
    }
    std::env::var_os("HOME").map(|home| {
        PathBuf::from(home).join(".local/share/fdsync/git/registry.json")
    })
}

/// Path to `fdsync`'s isolated global git config (`~/.config/fdsync/git/config`),
/// if it exists on disk.
pub fn fdsync_git_config_path() -> Option<PathBuf> {
    let path = if let Some(explicit) = std::env::var_os(FDSYNC_GIT_CONFIG_ENV)
        && !explicit.is_empty()
    {
        PathBuf::from(explicit)
    } else if let Some(xdg) = std::env::var_os("XDG_CONFIG_HOME")
        && !xdg.is_empty()
    {
        PathBuf::from(xdg).join("fdsync/git/config")
    } else {
        PathBuf::from(std::env::var_os("HOME")?).join(".config/fdsync/git/config")
    };
    path.is_file().then_some(path)
}

fn read_registry_from_disk(path: &Path) -> Vec<FdsyncRepoEntry> {
    let Ok(raw) = fs::read_to_string(path) else {
        return Vec::new();
    };
    let Ok(parsed) = serde_json::from_str::<RawRegistry>(&raw) else {
        return Vec::new();
    };
    parsed
        .repos
        .into_iter()
        .filter(|entry| !entry.worktree.trim().is_empty())
        .map(|entry| {
            let worktree = canonicalize_or_original(PathBuf::from(entry.worktree.trim()));
            let gitdir = entry
                .gitdir
                .as_deref()
                .map(str::trim)
                .filter(|dir| !dir.is_empty())
                .map(|dir| canonicalize_or_original(PathBuf::from(dir)));
            let explicit_dropped = entry.dropped.unwrap_or(false);
            let missing_gitdir = gitdir.as_ref().is_none_or(|dir| !dir.is_dir());
            FdsyncRepoEntry {
                worktree,
                gitdir,
                since: entry.since,
                dropped: explicit_dropped || missing_gitdir,
            }
        })
        .collect()
}

/// Return all entries recorded in `fdsync`'s `registry.json` (cached by mtime + size).
pub fn list_repos() -> Vec<FdsyncRepoEntry> {
    if !is_enabled() {
        return Vec::new();
    }
    let Some(path) = registry_path() else {
        return Vec::new();
    };
    let current_stamp = fs::metadata(&path)
        .ok()
        .map(|md| (md.modified().ok(), md.len()));

    let mut cache = registry_cache()
        .lock()
        .unwrap_or_else(|err| err.into_inner());
    if let Some(cached) = cache.as_ref()
        && cached.path == path
        && cached.stamp == current_stamp
    {
        return cached.entries.clone();
    }

    let entries = if current_stamp.is_some() {
        read_registry_from_disk(&path)
    } else {
        Vec::new()
    };
    *cache = Some(RegistryCache {
        path,
        stamp: current_stamp,
        entries: entries.clone(),
    });
    entries
}

/// Return active `fdsync`-managed worktrees that currently exist on disk.
pub fn active_existing_worktrees() -> Vec<PathBuf> {
    list_repos()
        .into_iter()
        .filter(|entry| entry.is_active() && entry.worktree_exists())
        .map(|entry| entry.worktree)
        .collect()
}

/// Resolve `path` (a repository root or any subdirectory/file within it)
/// against `fdsync`'s registry. Picks the deepest matching worktree root.
pub fn resolve_repo(path: &Path) -> Option<FdsyncRepoState> {
    let entries = list_repos();
    if entries.is_empty() {
        return None;
    }
    let normalized = canonicalize_or_original(path.to_path_buf());
    let mut best: Option<(usize, FdsyncRepoEntry)> = None;
    for entry in entries {
        if normalized == entry.worktree || normalized.starts_with(&entry.worktree) {
            let depth = entry.worktree.components().count();
            if best.as_ref().is_none_or(|(best_depth, _)| depth > *best_depth) {
                best = Some((depth, entry));
            }
        }
    }
    let (_, entry) = best?;
    if entry.dropped {
        Some(FdsyncRepoState::Dropped {
            worktree: entry.worktree,
        })
    } else if let Some(gitdir) = entry.gitdir.filter(|dir| dir.is_dir()) {
        Some(FdsyncRepoState::Active {
            worktree: entry.worktree,
            gitdir,
        })
    } else {
        Some(FdsyncRepoState::Dropped {
            worktree: entry.worktree,
        })
    }
}

/// If `workdir` is the exact root of an active `fdsync`-managed repository,
/// return its external Git directory.
pub fn active_git_dir_for_worktree(workdir: &Path) -> Option<PathBuf> {
    let normalized = canonicalize_or_original(workdir.to_path_buf());
    match resolve_repo(&normalized)? {
        FdsyncRepoState::Active { worktree, gitdir } if worktree == normalized => Some(gitdir),
        _ => None,
    }
}

/// Whether `workdir` is an active `fdsync`-managed repository root.
pub fn is_managed_worktree(workdir: &Path) -> bool {
    active_git_dir_for_worktree(workdir).is_some()
}

/// Whether `workdir` is a dropped `fdsync` project (`No repository (dropped)`).
pub fn is_dropped_worktree(workdir: &Path) -> bool {
    let normalized = canonicalize_or_original(workdir.to_path_buf());
    matches!(
        resolve_repo(&normalized),
        Some(FdsyncRepoState::Dropped { worktree }) if worktree == normalized
    )
}

/// Parse non-sensitive display/author git config settings (such as `user.name`
/// and `user.email`) from `fdsync`'s isolated git config file so `gix` can
/// mirror `fdsync git`'s user identity without touching credentials or URL rules.
pub fn safe_git_config_overrides() -> Vec<String> {
    let Some(path) = fdsync_git_config_path() else {
        return Vec::new();
    };
    let Ok(contents) = fs::read_to_string(&path) else {
        return Vec::new();
    };
    parse_safe_git_config_overrides(&contents)
}

fn parse_safe_git_config_overrides(contents: &str) -> Vec<String> {
    let mut section: Option<String> = None;
    let mut values: HashMap<String, String> = HashMap::new();

    for raw_line in contents.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            let inner = line[1..line.len() - 1].trim();
            // Skip sections with subsections (like [credential "..."], [url "..."]).
            if inner.contains('"') || inner.contains(char::is_whitespace) {
                section = None;
            } else {
                section = Some(inner.to_ascii_lowercase());
            }
            continue;
        }
        let Some(ref sec) = section else {
            continue;
        };
        let Some((key, val)) = line.split_once('=') else {
            continue;
        };
        let key = key.trim().to_ascii_lowercase();
        if key.is_empty() {
            continue;
        }
        let full_key = format!("{sec}.{key}");
        if !is_safe_config_key(&full_key) {
            continue;
        }
        let val = strip_inline_comment_and_quotes(val.trim());
        values.insert(full_key, val);
    }

    let mut pairs: Vec<(String, String)> = values.into_iter().collect();
    pairs.sort_by(|a, b| a.0.cmp(&b.0));
    pairs
        .into_iter()
        .map(|(k, v)| format!("{k}={v}"))
        .collect()
}

fn is_safe_config_key(key: &str) -> bool {
    matches!(
        key,
        "user.name"
            | "user.email"
            | "user.signingkey"
            | "commit.gpgsign"
            | "tag.gpgsign"
            | "gpg.format"
            | "gpg.program"
            | "init.defaultbranch"
            | "core.autocrlf"
            | "core.excludesfile"
            | "core.quotepath"
            | "pull.rebase"
            | "push.autosetupremote"
            | "push.default"
    )
}

fn strip_inline_comment_and_quotes(raw: &str) -> String {
    if raw.starts_with('"') && raw.ends_with('"') && raw.len() >= 2 {
        return raw[1..raw.len() - 1]
            .replace("\\\"", "\"")
            .replace("\\\\", "\\");
    }
    // Strip unquoted trailing comments (`#` or `;`).
    let end = raw
        .find(['#', ';'])
        .unwrap_or(raw.len());
    raw[..end].trim().to_string()
}

/// Check whether `program` points to the `fdsync` executable.
pub fn program_is_fdsync(program: &OsStr) -> bool {
    Path::new(program)
        .file_name()
        .is_some_and(|name| name == OsStr::new("fdsync"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn parses_safe_config_keys_and_ignores_credentials() {
        let sample = r#"
[user]
    name = lingye
    email = user@example.com
[credential "https://github.com"]
    helper = !fdsync gh auth git-credential
[credential]
    helper = store
[url "https://github.com/"]
    insteadOf = git@github.com:
[http]
    extraHeader = Authorization: Bearer secret
[core]
    askPass = /bin/evil
    autocrlf = false
"#;
        let overrides = parse_safe_git_config_overrides(sample);
        assert_eq!(
            overrides,
            vec![
                "core.autocrlf=false".to_string(),
                "user.email=user@example.com".to_string(),
                "user.name=lingye".to_string(),
            ]
        );
    }

    #[test]
    fn reads_registry_distinguishing_active_and_dropped_entries() {
        let dir = tempdir().unwrap();
        let active_wt = dir.path().join("project-a");
        let active_git = dir.path().join("repos/project-a.git");
        let dropped_wt = dir.path().join("project-dropped");
        let explicit_dropped_wt = dir.path().join("project-explicit");
        let explicit_dropped_git = dir.path().join("repos/explicit.git");
        fs::create_dir_all(&active_wt).unwrap();
        fs::create_dir_all(&active_git).unwrap();
        fs::create_dir_all(&dropped_wt).unwrap();
        fs::create_dir_all(&explicit_dropped_wt).unwrap();
        fs::create_dir_all(&explicit_dropped_git).unwrap();

        let registry = dir.path().join("registry.json");
        let json = serde_json::json!({
            "repos": [
                {
                    "worktree": active_wt,
                    "gitdir": active_git,
                    "since": "2026-12-20T00:00:00Z"
                },
                {
                    "worktree": dropped_wt,
                    "gitdir": dir.path().join("repos/missing.git"),
                    "since": "2026-12-20T00:00:00Z"
                },
                {
                    "worktree": explicit_dropped_wt,
                    "gitdir": explicit_dropped_git,
                    "dropped": true
                }
            ]
        });
        fs::write(&registry, serde_json::to_string_pretty(&json).unwrap()).unwrap();

        let entries = read_registry_from_disk(&registry);
        assert_eq!(entries.len(), 3);
        assert!(entries[0].is_active());
        assert!(!entries[0].dropped);
        assert!(!entries[1].is_active());
        assert!(entries[1].dropped);
        assert!(!entries[2].is_active());
        assert!(entries[2].dropped);
    }
}
