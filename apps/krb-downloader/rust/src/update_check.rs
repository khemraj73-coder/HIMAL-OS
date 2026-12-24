//! Opt-in update checks against GitHub releases.
//!
//! Disabled by default (matching the Python edition's `update_checks`
//! setting). When enabled — or when the user runs `--check-updates` / the
//! GUI button — the latest GitHub release for the canonical repository is
//! compared with the running version. Nothing is downloaded or installed
//! automatically; the user is shown the release page and decides.

use anyhow::{Context, Result, bail};
use serde::Deserialize;

pub const RELEASES_REPOSITORY: &str = "khemraj73-coder/KRB-DOWNLOADER";

/// A parsed `MAJOR.MINOR.PATCH` version with pre-release awareness.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Version {
    pub major: u64,
    pub minor: u64,
    pub patch: u64,
    /// Pre-release suffix text (empty for a stable release). A version with
    /// a pre-release suffix sorts *before* the same stable version.
    pub pre_release: String,
}

/// Parse `v1.2.3`, `1.2`, `2.0.0-alpha.1` and similar tag names.
pub fn parse_version(value: &str) -> Option<Version> {
    let value = value.trim().strip_prefix('v').unwrap_or(value.trim());
    let (core, pre_release) = match value.split_once('-') {
        Some((core, suffix)) => (core, suffix.trim().to_owned()),
        None => (value, String::new()),
    };
    let core = core.split('+').next().unwrap_or(core);
    let mut parts = core.split('.');
    let major: u64 = parts.next()?.parse().ok()?;
    let minor: u64 = parts.next().unwrap_or("0").parse().ok()?;
    let patch: u64 = parts.next().unwrap_or("0").parse().ok()?;
    Some(Version {
        major,
        minor,
        patch,
        pre_release,
    })
}

impl Version {
    /// Total order: numeric core first, stable after pre-release.
    pub fn compare(&self, other: &Version) -> std::cmp::Ordering {
        use std::cmp::Ordering;
        match (self.major, self.minor, self.patch)
            .cmp(&(other.major, other.minor, other.patch))
        {
            Ordering::Equal => {}
            ordering => return ordering,
        }
        match (self.pre_release.is_empty(), other.pre_release.is_empty()) {
            (true, true) => Ordering::Equal,
            (true, false) => Ordering::Greater, // stable > pre-release
            (false, true) => Ordering::Less,
            (false, false) => compare_pre_release(&self.pre_release, &other.pre_release),
        }
    }

    pub fn is_newer_than(&self, current: &Version) -> bool {
        self.compare(current) == std::cmp::Ordering::Greater
    }
}

fn compare_pre_release(left: &str, right: &str) -> std::cmp::Ordering {
    use std::cmp::Ordering;
    let mut left_parts = left.split('.');
    let mut right_parts = right.split('.');
    loop {
        match (left_parts.next(), right_parts.next()) {
            (None, None) => return Ordering::Equal,
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
            (Some(l), Some(r)) => {
                let ordering = match (l.parse::<u64>(), r.parse::<u64>()) {
                    (Ok(l_num), Ok(r_num)) => l_num.cmp(&r_num),
                    (Ok(_), Err(_)) => Ordering::Less, // numeric < alphanumeric
                    (Err(_), Ok(_)) => Ordering::Greater,
                    _ => l.cmp(r),
                };
                if ordering != Ordering::Equal {
                    return ordering;
                }
            }
        }
    }
}

#[derive(Debug, Deserialize)]
struct GitHubRelease {
    tag_name: String,
    #[serde(default)]
    html_url: String,
    #[serde(default)]
    prerelease: bool,
}

/// Outcome of an update check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UpdateOutcome {
    /// A newer stable (or any newer) release exists.
    Available {
        latest: String,
        url: String,
    },
    /// The running version is current.
    Current {
        current: String,
    },
}

/// Compare `current_version` with the `latest_tag` from GitHub.
pub fn evaluate(current_version: &str, latest_tag: &str, url: &str) -> Result<UpdateOutcome> {
    let current = parse_version(current_version)
        .with_context(|| format!("Unparseable current version: {current_version}"))?;
    let latest = parse_version(latest_tag)
        .with_context(|| format!("Unparseable latest release tag: {latest_tag}"))?;
    if latest.is_newer_than(&current) {
        Ok(UpdateOutcome::Available {
            latest: latest_tag.to_owned(),
            url: url.to_owned(),
        })
    } else {
        Ok(UpdateOutcome::Current {
            current: current_version.to_owned(),
        })
    }
}

/// Ask GitHub for the latest release of `repository` (owner/name).
pub async fn check_latest_release(repository: &str, current_version: &str) -> Result<UpdateOutcome> {
    if !repository.contains('/')
        || repository
            .chars()
            .any(|c| c.is_control() || c.is_whitespace())
    {
        bail!("Invalid update repository: {repository}");
    }
    let endpoint = format!("https://api.github.com/repos/{repository}/releases/latest");
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(15))
        .user_agent(concat!("KRB-DOWNLOADER/", env!("CARGO_PKG_VERSION")))
        .build()?;
    let release: GitHubRelease = client
        .get(&endpoint)
        .header(reqwest::header::ACCEPT, "application/vnd.github+json")
        .send()
        .await
        .context("Update check request failed")?
        .error_for_status()
        .context("Update check was rejected by GitHub")?
        .json()
        .await
        .context("Update check response was not valid JSON")?;
    if release.prerelease {
        // /releases/latest already excludes pre-releases; stay defensive so
        // an alpha build is never pushed at users as a stable update.
        bail!("Latest GitHub release is marked as a pre-release");
    }
    evaluate(current_version, &release.tag_name, &release.html_url)
}

/// Convenience wrapper for [`check_latest_release`] on this repository.
pub async fn check_for_updates(current_version: &str) -> Result<UpdateOutcome> {
    check_latest_release(RELEASES_REPOSITORY, current_version).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cmp::Ordering;

    #[test]
    fn parses_common_tag_shapes() {
        assert_eq!(
            parse_version("v1.2.3"),
            Some(Version {
                major: 1,
                minor: 2,
                patch: 3,
                pre_release: String::new()
            })
        );
        assert_eq!(
            parse_version("2.0.0-alpha.1").map(|v| v.pre_release),
            Some("alpha.1".to_owned())
        );
        assert_eq!(parse_version("1.2").map(|v| (v.major, v.minor, v.patch)), Some((1, 2, 0)));
        assert_eq!(parse_version("not-a-version"), None);
        assert_eq!(parse_version(""), None);
    }

    #[test]
    fn stable_sorts_after_its_pre_releases() {
        let alpha = parse_version("2.0.0-alpha.1").unwrap();
        let alpha2 = parse_version("2.0.0-alpha.2").unwrap();
        let beta = parse_version("2.0.0-beta").unwrap();
        let stable = parse_version("2.0.0").unwrap();
        assert_eq!(alpha.compare(&alpha2), Ordering::Less);
        assert_eq!(alpha.compare(&beta), Ordering::Less);
        assert_eq!(alpha.compare(&stable), Ordering::Less);
        assert_eq!(stable.compare(&alpha), Ordering::Greater);
        assert!(parseout_newer("v0.3.0", "0.2.0"));
        assert!(!parseout_newer("v0.2.0", "0.2.0"));
        assert!(!parseout_newer("v0.1.9", "0.2.0"));
    }

    fn parseout_newer(latest: &str, current: &str) -> bool {
        parse_version(latest).unwrap().is_newer_than(&parse_version(current).unwrap())
    }

    #[test]
    fn evaluate_reports_available_and_current() {
        match evaluate("0.2.0", "v0.3.0", "https://example.test/releases/v0.3.0").unwrap() {
            UpdateOutcome::Available { latest, url } => {
                assert_eq!(latest, "v0.3.0");
                assert!(url.contains("v0.3.0"));
            }
            other => panic!("expected Available, got {other:?}"),
        }
        match evaluate("0.2.0", "v0.2.0", "https://example.test/").unwrap() {
            UpdateOutcome::Current { current } => assert_eq!(current, "0.2.0"),
            other => panic!("expected Current, got {other:?}"),
        }
        // Rust alpha users are not told their alpha is "outdated" by the
        // stable Python line: 2.0.0-alpha.1 is ahead of 0.2.0 numerically.
        assert!(!matches!(
            evaluate("2.0.0-alpha.1", "v0.2.0", "https://example.test/").unwrap(),
            UpdateOutcome::Available { .. }
        ));
    }
}
