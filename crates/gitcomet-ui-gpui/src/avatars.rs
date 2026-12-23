//! Cached GitHub avatar loader for commit authors and remote repository owners.
//!
//! Two-level cache:
//! 1. In-memory `Arc<gpui::RenderImage>` map (zero-allocation paint path).
//! 2. On-disk cache under `$XDG_CACHE_HOME/gitcomet/avatars/` (or `~/.cache/gitcomet/avatars/`),
//!    with a 30-day TTL for valid images and a 7-day negative cache `.miss` marker
//!    so unavailable URLs are not repeatedly fetched from GitHub.

#![allow(clippy::disallowed_methods)]

use gpui::{App, Bounds, Corners, Pixels, RenderImage, Window};
use rustc_hash::FxHashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, SystemTime};

const AVATAR_DISK_TTL: Duration = Duration::from_secs(30 * 24 * 60 * 60);
const AVATAR_MISS_TTL: Duration = Duration::from_secs(7 * 24 * 60 * 60);
const MAX_AVATAR_BYTES: usize = 512 * 1024;
const TARGET_AVATAR_DIM: u32 = 64;
const MAX_IN_MEMORY_AVATARS: usize = 512;

enum AvatarState {
    Loading,
    Ready(Arc<RenderImage>),
    Failed,
}

#[derive(Default)]
struct AvatarCache {
    entries: FxHashMap<String, AvatarState>,
    refresh_scheduled: bool,
}

static CACHE: OnceLock<Mutex<AvatarCache>> = OnceLock::new();

fn cache() -> &'static Mutex<AvatarCache> {
    CACHE.get_or_init(|| Mutex::new(AvatarCache::default()))
}

fn cache_dir() -> Option<PathBuf> {
    if let Some(xdg) = std::env::var_os("XDG_CACHE_HOME")
        && !xdg.is_empty()
    {
        return Some(PathBuf::from(xdg).join("gitcomet").join("avatars"));
    }
    std::env::var_os("HOME").map(|home| {
        PathBuf::from(home)
            .join(".cache")
            .join("gitcomet")
            .join("avatars")
    })
}

/// Stable 128-bit FNV-1a hex digest for cache file names (no extra crypto crate needed).
fn url_cache_stem(url: &str) -> String {
    let mut h1: u64 = 0xcbf29ce484222325;
    let mut h2: u64 = 0x84222325cbf29ce4;
    for &b in url.as_bytes() {
        h1 ^= u64::from(b);
        h1 = h1.wrapping_mul(0x00000100000001b3);
        h2 ^= u64::from(b).wrapping_add(0x9e);
        h2 = h2.wrapping_mul(0x00000100000001b3);
    }
    format!("{h1:016x}{h2:016x}")
}

fn is_fresh(path: &std::path::Path, ttl: Duration) -> bool {
    let Ok(meta) = std::fs::metadata(path) else {
        return false;
    };
    let Ok(modified) = meta.modified() else {
        return false;
    };
    SystemTime::now()
        .duration_since(modified)
        .is_ok_and(|age| age < ttl)
}

fn read_disk_cache(url: &str) -> DiskLookup {
    let Some(dir) = cache_dir() else {
        return DiskLookup::Miss;
    };
    let stem = url_cache_stem(url);
    let img_path = dir.join(format!("{stem}.img"));
    if is_fresh(&img_path, AVATAR_DISK_TTL)
        && let Ok(bytes) = std::fs::read(&img_path)
        && !bytes.is_empty()
        && bytes.len() <= MAX_AVATAR_BYTES
    {
        return DiskLookup::Hit(bytes);
    }
    let miss_path = dir.join(format!("{stem}.miss"));
    if is_fresh(&miss_path, AVATAR_MISS_TTL) {
        return DiskLookup::NegativeHit;
    }
    DiskLookup::Miss
}

fn write_disk_hit(url: &str, bytes: &[u8]) {
    let Some(dir) = cache_dir() else {
        return;
    };
    if std::fs::create_dir_all(&dir).is_err() {
        return;
    }
    let stem = url_cache_stem(url);
    let img_path = dir.join(format!("{stem}.img"));
    let tmp_path = dir.join(format!("{stem}.img.tmp"));
    let miss_path = dir.join(format!("{stem}.miss"));
    if std::fs::write(&tmp_path, bytes).is_ok() {
        let _ = std::fs::rename(&tmp_path, &img_path);
        let _ = std::fs::remove_file(&miss_path);
    }
}

fn write_disk_miss(url: &str) {
    let Some(dir) = cache_dir() else {
        return;
    };
    if std::fs::create_dir_all(&dir).is_err() {
        return;
    }
    let stem = url_cache_stem(url);
    let miss_path = dir.join(format!("{stem}.miss"));
    let _ = std::fs::write(&miss_path, b"");
}

enum DiskLookup {
    Hit(Vec<u8>),
    NegativeHit,
    Miss,
}

fn decode_render_image(bytes: &[u8]) -> Option<Arc<RenderImage>> {
    let img = image::load_from_memory(bytes).ok()?;
    let (w, h) = (img.width(), img.height());
    if w == 0 || h == 0 {
        return None;
    }
    // Center-crop to square if rectangular.
    let square = if w != h {
        let side = w.min(h);
        img.crop_imm((w - side) / 2, (h - side) / 2, side, side)
    } else {
        img
    };
    let resized = if square.width() > TARGET_AVATAR_DIM {
        square.resize_exact(
            TARGET_AVATAR_DIM,
            TARGET_AVATAR_DIM,
            image::imageops::FilterType::Triangle,
        )
    } else {
        square
    };
    let mut bgra = resized.into_rgba8();
    for pixel in bgra.chunks_exact_mut(4) {
        pixel.swap(0, 2);
    }
    Some(Arc::new(RenderImage::new(vec![image::Frame::new(bgra)])))
}

fn schedule_window_refresh(cx: &mut App) {
    let should_schedule = {
        let Ok(mut guard) = cache().lock() else {
            return;
        };
        if guard.refresh_scheduled {
            false
        } else {
            guard.refresh_scheduled = true;
            true
        }
    };
    if !should_schedule {
        return;
    }
    cx.spawn(async move |cx| {
        cx.background_executor()
            .timer(Duration::from_millis(40))
            .await;
        if let Ok(mut guard) = cache().lock() {
            guard.refresh_scheduled = false;
        }
        let _ = cx.update(|cx| cx.refresh_windows());
    })
    .detach();
}

/// Look up a cached avatar image for `url`, kicking off a deduplicated background
/// disk/HTTP load if not yet in memory. Never blocks the UI thread.
pub(crate) fn avatar_for_url(url: &str, cx: &mut App) -> Option<Arc<RenderImage>> {
    {
        let Ok(mut guard) = cache().lock() else {
            return None;
        };
        if let Some(entry) = guard.entries.get(url) {
            return match entry {
                AvatarState::Ready(image) => Some(Arc::clone(image)),
                AvatarState::Loading | AvatarState::Failed => None,
            };
        }
        if guard.entries.len() >= MAX_IN_MEMORY_AVATARS {
            guard
                .entries
                .retain(|_, state| matches!(state, AvatarState::Loading));
        }
        guard
            .entries
            .insert(url.to_owned(), AvatarState::Loading);
    }

    let url_owned = url.to_owned();
    let http_client = cx.http_client();
    cx.spawn(async move |cx| {
        let disk_url = url_owned.clone();
        let disk_result = cx
            .background_executor()
            .spawn(async move {
                match read_disk_cache(&disk_url) {
                    DiskLookup::Hit(bytes) => {
                        if let Some(decoded) = decode_render_image(&bytes) {
                            return Some(Ok(decoded));
                        }
                        None
                    }
                    DiskLookup::NegativeHit => Some(Err(())),
                    DiskLookup::Miss => None,
                }
            })
            .await;

        let resolved: Option<Arc<RenderImage>> = match disk_result {
            Some(Ok(img)) => Some(img),
            Some(Err(())) => None,
            None => match http_client.get(&url_owned, true).await {
                Ok(resp) if resp.status.is_success() && !resp.body.is_empty() && resp.body.len() <= MAX_AVATAR_BYTES => {
                    let body = resp.body;
                    let save_url = url_owned.clone();
                    cx.background_executor()
                        .spawn(async move {
                            let decoded = decode_render_image(&body);
                            if decoded.is_some() {
                                write_disk_hit(&save_url, &body);
                            } else {
                                write_disk_miss(&save_url);
                            }
                            decoded
                        })
                        .await
                }
                Ok(resp) if resp.status.as_u16() == 404 || resp.status.as_u16() == 410 => {
                    let save_url = url_owned.clone();
                    cx.background_executor()
                        .spawn(async move { write_disk_miss(&save_url) })
                        .await;
                    None
                }
                _ => None,
            },
        };

        let got_image = resolved.is_some();
        if let Ok(mut guard) = cache().lock() {
            guard.entries.insert(
                url_owned,
                match resolved {
                    Some(img) => AvatarState::Ready(img),
                    None => AvatarState::Failed,
                },
            );
        }
        if got_image {
            let _ = cx.update(schedule_window_refresh);
        }
    })
    .detach();

    None
}

/// Resolve and fetch a GitHub avatar for a commit author.
pub(crate) fn avatar_for_commit_author(
    commit_id: Option<&str>,
    author: &str,
    email_hint: Option<&str>,
    cx: &mut App,
) -> Option<Arc<RenderImage>> {
    let looked_up;
    let email = if let Some(hint) = email_hint.filter(|e| !e.trim().is_empty()) {
        hint
    } else if let Some(extracted) = gitcomet_core::author_emails::extract_angle_bracket_email(author) {
        extracted
    } else {
        looked_up = gitcomet_core::author_emails::lookup(commit_id, author)?;
        looked_up.as_ref()
    };
    let url = gitcomet_core::author_emails::resolve_github_avatar_url(email)?;
    avatar_for_url(&url, cx)
}

/// Resolve and fetch a GitHub repository owner avatar from a remote URL.
pub(crate) fn avatar_for_remote_url(remote_url: &str, cx: &mut App) -> Option<Arc<RenderImage>> {
    let url = gitcomet_core::author_emails::resolve_github_remote_owner_avatar_url(remote_url)?;
    avatar_for_url(&url, cx)
}

/// Paint a `RenderImage` clipped to a circle inside `bounds`.
pub(crate) fn paint_circular_avatar(
    bounds: Bounds<Pixels>,
    image: Arc<RenderImage>,
    window: &mut Window,
) {
    let radius = bounds.size.width.min(bounds.size.height) * 0.5;
    paint_rounded_avatar(bounds, radius, image, window);
}

/// Paint a `RenderImage` clipped to a rounded rectangle inside `bounds`.
pub(crate) fn paint_rounded_avatar(
    bounds: Bounds<Pixels>,
    radius: Pixels,
    image: Arc<RenderImage>,
    window: &mut Window,
) {
    let _ = window.paint_image(
        bounds,
        bounds,
        Corners::all(radius),
        0.0,
        image,
        0,
        false,
    );
}
