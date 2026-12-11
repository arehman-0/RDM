//! Notify-only app update check.
//!
//! The installers are not code-signed and there is no update feed yet, so the
//! app never installs anything by itself: it asks GitHub for the latest
//! release, compares versions and hands the UI a link to open. The pure parts
//! (version parsing, comparison, release JSON) are unit-tested without a
//! network or a GUI.

use std::time::Duration;

use anyhow::{anyhow, Context, Result};
use serde::{Deserialize, Serialize};

/// `owner/repo` whose releases are checked.
pub const RELEASES_REPO: &str = "arehman-0/RDM";

/// A parsed `major.minor.patch` version (a leading `v` and any `-pre` / `+build`
/// suffix are ignored; a pre-release sorts before its release).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version {
    major: u64,
    minor: u64,
    patch: u64,
    /// `true` for a final release, so `1.0.0 > 1.0.0-rc1`.
    release: bool,
}

impl Version {
    pub fn parse(raw: &str) -> Option<Version> {
        let s = raw.trim().trim_start_matches(['v', 'V']);
        let s = s.split('+').next()?;
        let (core, pre) = match s.split_once('-') {
            Some((c, _)) => (c, true),
            None => (s, false),
        };
        let mut parts = core.split('.');
        let major = parts.next()?.parse().ok()?;
        let minor = parts.next().unwrap_or("0").parse().ok()?;
        let patch = parts.next().unwrap_or("0").parse().ok()?;
        if parts.next().is_some() {
            return None;
        }
        Some(Version {
            major,
            minor,
            patch,
            release: !pre,
        })
    }
}

/// `true` when `latest` is strictly newer than `current`. Unparseable input is
/// never "newer": a bad tag must not nag the user.
pub fn is_newer(current: &str, latest: &str) -> bool {
    match (Version::parse(current), Version::parse(latest)) {
        (Some(c), Some(l)) => l > c,
        _ => false,
    }
}

/// What the UI shows.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateInfo {
    pub current: String,
    pub latest: String,
    pub available: bool,
    /// Release page to open in the browser (https only).
    pub url: String,
    /// First lines of the release notes, for a tooltip.
    pub notes: String,
}

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    html_url: String,
    #[serde(default)]
    body: Option<String>,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
}

const MAX_NOTES_CHARS: usize = 600;

/// Turn GitHub's `releases/latest` JSON into an [`UpdateInfo`].
pub fn parse_release(current: &str, json: &[u8]) -> Result<UpdateInfo> {
    let r: Release = serde_json::from_slice(json).context("unreadable release data")?;
    if r.draft || r.prerelease {
        return Err(anyhow!("latest release is a draft or pre-release"));
    }
    if !r.html_url.starts_with("https://") {
        return Err(anyhow!("release URL is not https"));
    }
    let latest = r.tag_name.trim().trim_start_matches(['v', 'V']).to_string();
    let available = is_newer(current, &latest);
    let notes: String = r
        .body
        .unwrap_or_default()
        .chars()
        .take(MAX_NOTES_CHARS)
        .collect();
    Ok(UpdateInfo {
        current: current.to_string(),
        latest,
        available,
        url: r.html_url,
        notes,
    })
}

/// Ask GitHub for the latest release of [`RELEASES_REPO`].
pub async fn check(current: &str) -> Result<UpdateInfo> {
    let client = reqwest::Client::builder()
        .user_agent(concat!("idm-replica/", env!("CARGO_PKG_VERSION")))
        .timeout(Duration::from_secs(15))
        .build()
        .context("http client")?;
    let url = format!("https://api.github.com/repos/{RELEASES_REPO}/releases/latest");
    let resp = client
        .get(url)
        .header("Accept", "application/vnd.github+json")
        .send()
        .await
        .context("could not reach GitHub")?;
    let status = resp.status();
    if status == reqwest::StatusCode::NOT_FOUND {
        return Err(anyhow!("no release has been published yet"));
    }
    if !status.is_success() {
        return Err(anyhow!("GitHub answered {status}"));
    }
    let body = resp.bytes().await.context("reading release data")?;
    parse_release(current, &body)
}

/// "Check for updates" button.
#[tauri::command]
pub async fn check_app_update() -> Result<UpdateInfo, String> {
    check(env!("CARGO_PKG_VERSION"))
        .await
        .map_err(|e| format!("{e:#}"))
}

/// Only pages of this project's own releases may be opened from the UI.
pub fn is_release_url(url: &str) -> bool {
    let prefix = format!("https://github.com/{RELEASES_REPO}/");
    url.starts_with(&prefix) && !url.contains(['\\', ' ', '\n', '\r'])
}

/// "Download update": open the release page in the default browser.
#[tauri::command]
pub fn open_update_page(url: String) -> Result<(), String> {
    if !is_release_url(&url) {
        return Err("Refusing to open a link outside this project's releases.".into());
    }
    crate::browser_ext::open_default(&url)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_common_shapes() {
        assert!(Version::parse("0.1.0").is_some());
        assert_eq!(Version::parse("v1.2.3"), Version::parse("1.2.3"));
        assert_eq!(Version::parse("1.2"), Version::parse("1.2.0"));
        assert_eq!(Version::parse("1.2.3+build5"), Version::parse("1.2.3"));
        assert!(Version::parse("nightly").is_none());
        assert!(Version::parse("1.2.3.4").is_none());
        assert!(Version::parse("").is_none());
    }

    #[test]
    fn compares_numerically_not_lexically() {
        assert!(is_newer("0.9.0", "0.10.0"));
        assert!(is_newer("0.1.0", "v0.1.1"));
        assert!(is_newer("0.1.0", "1.0.0"));
        assert!(!is_newer("0.1.0", "0.1.0"));
        assert!(!is_newer("0.2.0", "0.1.9"));
    }

    #[test]
    fn prerelease_sorts_before_release() {
        assert!(is_newer("1.0.0-rc1", "1.0.0"));
        assert!(!is_newer("1.0.0", "1.0.0-rc1"));
    }

    #[test]
    fn garbage_is_never_newer() {
        assert!(!is_newer("0.1.0", "latest"));
        assert!(!is_newer("dev", "0.2.0"));
    }

    fn release_json(tag: &str, url: &str, extra: &str) -> Vec<u8> {
        format!(r#"{{"tag_name":"{tag}","html_url":"{url}","body":"notes"{extra}}}"#).into_bytes()
    }

    #[test]
    fn newer_release_is_available() {
        let j = release_json("v0.2.0", "https://github.com/o/r/releases/tag/v0.2.0", "");
        let info = parse_release("0.1.0", &j).unwrap();
        assert!(info.available);
        assert_eq!(info.latest, "0.2.0");
        assert_eq!(info.notes, "notes");
    }

    #[test]
    fn same_release_is_not_available() {
        let j = release_json("v0.1.0", "https://github.com/o/r/releases/tag/v0.1.0", "");
        assert!(!parse_release("0.1.0", &j).unwrap().available);
    }

    #[test]
    fn rejects_drafts_prereleases_and_non_https() {
        let u = "https://github.com/o/r/releases/tag/v9";
        assert!(parse_release("0.1.0", &release_json("v9", u, r#","draft":true"#)).is_err());
        assert!(parse_release("0.1.0", &release_json("v9", u, r#","prerelease":true"#)).is_err());
        assert!(parse_release("0.1.0", &release_json("v9", "http://evil.example/x", "")).is_err());
        assert!(parse_release("0.1.0", b"not json").is_err());
    }

    #[test]
    fn only_own_release_urls_open() {
        assert!(is_release_url(
            "https://github.com/arehman-0/RDM/releases/tag/v0.2.0"
        ));
        assert!(!is_release_url(
            "https://github.com/someone-else/RDM/releases"
        ));
        assert!(!is_release_url("http://github.com/arehman-0/RDM/releases"));
        assert!(!is_release_url("https://github.com/arehman-0/RDM-evil/x"));
        assert!(!is_release_url("https://github.com/arehman-0/RDM/a b"));
        assert!(!is_release_url("file:///C:/Windows/System32/calc.exe"));
    }

    #[test]
    fn long_notes_are_truncated() {
        let long = "x".repeat(5000);
        let j = format!(
            r#"{{"tag_name":"v2.0.0","html_url":"https://github.com/o/r/x","body":"{long}"}}"#
        );
        let info = parse_release("0.1.0", j.as_bytes()).unwrap();
        assert_eq!(info.notes.chars().count(), MAX_NOTES_CHARS);
    }
}
