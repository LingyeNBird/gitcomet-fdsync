//! Lightweight side-table mapping commit IDs and author display names to
//! author email addresses, plus GitHub avatar URL resolution.
//!
//! Kept outside `Commit` so adding avatar resolution does not alter the core
//! `Commit` layout or break hundreds of test fixtures.

use rustc_hash::FxHashMap;
use std::sync::{Arc, OnceLock, RwLock};

const MAX_COMMIT_ENTRIES: usize = 50_000;
const MAX_AUTHOR_ENTRIES: usize = 4_096;

#[derive(Default)]
struct AuthorEmailRegistry {
    by_commit: FxHashMap<Arc<str>, Arc<str>>,
    by_author: FxHashMap<Arc<str>, Arc<str>>,
    /// Interned unique emails so repeated commits by the same author share one `Arc<str>`.
    interned_emails: FxHashMap<String, Arc<str>>,
}

static REGISTRY: OnceLock<RwLock<AuthorEmailRegistry>> = OnceLock::new();

fn registry() -> &'static RwLock<AuthorEmailRegistry> {
    REGISTRY.get_or_init(|| RwLock::new(AuthorEmailRegistry::default()))
}

fn intern_email(reg: &mut AuthorEmailRegistry, email: &str) -> Arc<str> {
    if let Some(existing) = reg.interned_emails.get(email) {
        return Arc::clone(existing);
    }
    if reg.interned_emails.len() >= MAX_AUTHOR_ENTRIES {
        reg.interned_emails.clear();
    }
    let arc: Arc<str> = Arc::from(email);
    reg.interned_emails.insert(email.to_owned(), Arc::clone(&arc));
    arc
}

/// Record a commit's author email in the side-table.
pub fn record(commit_id: &str, author: &str, email: &str) {
    let email = email.trim();
    if email.is_empty() {
        return;
    }
    let Ok(mut reg) = registry().write() else {
        return;
    };
    let email_arc = intern_email(&mut reg, email);
    if !commit_id.is_empty() {
        if reg.by_commit.len() >= MAX_COMMIT_ENTRIES && !reg.by_commit.contains_key(commit_id) {
            reg.by_commit.clear();
        }
        reg.by_commit
            .insert(Arc::from(commit_id), Arc::clone(&email_arc));
    }
    let author = author.trim();
    if !author.is_empty() {
        if reg.by_author.len() >= MAX_AUTHOR_ENTRIES && !reg.by_author.contains_key(author) {
            reg.by_author.clear();
        }
        let prefer_new = reg.by_author.get(author).is_none_or(|existing| {
            resolve_github_avatar_url(existing.as_ref()).is_none()
                && resolve_github_avatar_url(email).is_some()
        });
        if prefer_new {
            reg.by_author.insert(Arc::from(author), email_arc);
        }
    }
}

/// Look up an author email by commit ID first, falling back to author display name.
pub fn lookup(commit_id: Option<&str>, author: &str) -> Option<Arc<str>> {
    let reg = registry().read().ok()?;
    if let Some(id) = commit_id
        && let Some(email) = reg.by_commit.get(id)
    {
        return Some(Arc::clone(email));
    }
    let author = author.trim();
    if !author.is_empty()
        && let Some(email) = reg.by_author.get(author)
    {
        return Some(Arc::clone(email));
    }
    None
}

/// Extract `<email>` from a formatted `"Name <email>"` string, if present.
pub fn extract_angle_bracket_email(raw: &str) -> Option<&str> {
    let (_, after) = raw.rsplit_once('<')?;
    let email = after.strip_suffix('>')?.trim();
    (!email.is_empty()).then_some(email)
}

fn is_valid_github_login(s: &str) -> bool {
    let len = s.len();
    if len == 0 || len > 39 {
        return false;
    }
    let bytes = s.as_bytes();
    if !bytes[0].is_ascii_alphanumeric() || !bytes[len - 1].is_ascii_alphanumeric() {
        return false;
    }
    bytes
        .iter()
        .all(|b| b.is_ascii_alphanumeric() || *b == b'-')
}

/// Resolve a GitHub avatar URL from a commit author email address.
///
/// Mirrors the WCM logic:
/// - `{id}+{user}@users.noreply.github.com` -> `https://avatars.githubusercontent.com/u/{id}?s=64`
/// - `{user}@users.noreply.github.com` -> `https://github.com/{user}.png?size=64`
pub fn resolve_github_avatar_url(email: &str) -> Option<String> {
    let clean = email.trim().to_ascii_lowercase();
    let local = clean.strip_suffix("@users.noreply.github.com")?;
    if let Some((id_part, user_part)) = local.split_once('+') {
        if !id_part.is_empty()
            && id_part.bytes().all(|b| b.is_ascii_digit())
            && !user_part.is_empty()
        {
            return Some(format!("https://avatars.githubusercontent.com/u/{id_part}?s=64"));
        }
        return None;
    }
    if is_valid_github_login(local) {
        return Some(format!("https://github.com/{local}.png?size=64"));
    }
    None
}

/// Resolve the GitHub repository owner's avatar URL from a Git remote URL.
///
/// Supports:
/// - `https://github.com/<owner>/<repo>(.git)?`
/// - `http://github.com/<owner>/<repo>(.git)?`
/// - `git@github.com:<owner>/<repo>(.git)?`
/// - `ssh://git@github.com/<owner>/<repo>(.git)?`
pub fn resolve_github_remote_owner_avatar_url(remote_url: &str) -> Option<String> {
    let clean = remote_url.trim();
    if clean.is_empty() {
        return None;
    }
    let rest = clean
        .strip_prefix("https://")
        .or_else(|| clean.strip_prefix("http://"))
        .or_else(|| clean.strip_prefix("ssh://git@"))
        .or_else(|| clean.strip_prefix("git@"))?;
    // Allow optional userinfo before github.com in HTTPS URLs.
    let host_and_path = rest
        .split_once('@')
        .filter(|(before, _)| !before.contains('/') && !before.contains(':'))
        .map_or(rest, |(_, after)| after);
    let after_host = if host_and_path.len() > "github.com".len()
        && host_and_path[.."github.com".len()].eq_ignore_ascii_case("github.com")
    {
        &host_and_path["github.com".len()..]
    } else {
        return None;
    };
    let path = after_host
        .strip_prefix('/')
        .or_else(|| after_host.strip_prefix(':'))?;
    let mut segments = path.split('/').filter(|seg| !seg.is_empty());
    let owner = segments.next()?;
    let _repo = segments.next()?;
    if !is_valid_github_login(owner) {
        return None;
    }
    Some(format!("https://github.com/{owner}.png?size=64"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_github_noreply_avatars() {
        assert_eq!(
            resolve_github_avatar_url("40601554+LingyeNBird@users.noreply.github.com").as_deref(),
            Some("https://avatars.githubusercontent.com/u/40601554?s=64")
        );
        assert_eq!(
            resolve_github_avatar_url("octocat@users.noreply.github.com").as_deref(),
            Some("https://github.com/octocat.png?size=64")
        );
        assert_eq!(resolve_github_avatar_url("admin@local"), None);
    }

    #[test]
    fn resolves_github_remote_owner_avatars() {
        assert_eq!(
            resolve_github_remote_owner_avatar_url("https://github.com/Auto-Explore/GitComet.git")
                .as_deref(),
            Some("https://github.com/Auto-Explore.png?size=64")
        );
        assert_eq!(
            resolve_github_remote_owner_avatar_url("git@github.com:LingyeNBird/repo.git")
                .as_deref(),
            Some("https://github.com/LingyeNBird.png?size=64")
        );
        assert_eq!(
            resolve_github_remote_owner_avatar_url("ssh://git@github.com/foo-bar/baz").as_deref(),
            Some("https://github.com/foo-bar.png?size=64")
        );
        assert_eq!(
            resolve_github_remote_owner_avatar_url("https://gitlab.com/foo/bar.git"),
            None
        );
    }
}
