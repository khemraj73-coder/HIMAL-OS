//! Deterministic file-category rules, ported from the Python edition.
//!
//! Built-in extension rules classify downloads into Documents, Images,
//! Video, Audio, Archives and Programs; everything else is `Other`. Callers
//! may supply custom rules which replace the built-ins entirely, matching
//! `categorise()` in the Python `engine/categories.py`.

use anyhow::{Context, Result};
use std::{collections::HashMap, path::Path};

use crate::download::safe_filename;
use percent_encoding::percent_decode_str;

/// Built-in category → extensions table (extensions include the leading dot).
pub const DEFAULT_RULES: &[(&str, &[&str])] = &[
    (
        "Documents",
        &[
            ".pdf", ".doc", ".docx", ".odt", ".txt", ".rtf", ".xls", ".xlsx", ".ppt", ".pptx",
        ],
    ),
    (
        "Images",
        &[".jpg", ".jpeg", ".png", ".gif", ".webp", ".svg", ".bmp", ".tiff"],
    ),
    ("Video", &[".mp4", ".mkv", ".mov", ".avi", ".webm"]),
    ("Audio", &[".mp3", ".wav", ".flac", ".m4a", ".ogg"]),
    ("Archives", &[".zip", ".7z", ".rar", ".tar", ".gz", ".bz2"]),
    (
        "Programs",
        &[".exe", ".msi", ".msix", ".dmg", ".deb", ".rpm"],
    ),
];

/// Classify a filename (or path) into a category. Only the final extension
/// is considered, so `archive.tar.gz` is an Archive via `.gz`.
pub fn categorise(filename: &str) -> &'static str {
    categorise_with_rules(filename, None)
}

/// Classify using caller-supplied rules (category → extensions). When custom
/// rules are provided they replace, rather than extend, the built-ins —
/// the same contract as the Python implementation.
pub fn categorise_with_rules(
    filename: &str,
    rules: Option<&HashMap<String, Vec<String>>>,
) -> &'static str {
    let extension = Path::new(filename)
        .extension()
        .and_then(|value| value.to_str())
        .map(|value| format!(".{}", value.to_ascii_lowercase()));
    let Some(extension) = extension else {
        return "Other";
    };
    if let Some(rules) = rules {
        for (category, extensions) in rules {
            if extensions
                .iter()
                .any(|candidate| candidate.eq_ignore_ascii_case(&extension))
            {
                // Custom categories are caller-owned strings; leak is avoided
                // by matching against the known built-in names first and
                // falling back to "Other" for unknown custom labels. History
                // only ever stores the built-in taxonomy.
                return match category.as_str() {
                    "Documents" => "Documents",
                    "Images" => "Images",
                    "Video" => "Video",
                    "Audio" => "Audio",
                    "Archives" => "Archives",
                    "Programs" => "Programs",
                    _ => "Other",
                };
            }
        }
        return "Other";
    }
    for (category, extensions) in DEFAULT_RULES {
        if extensions.contains(&extension.as_str()) {
            return category;
        }
    }
    "Other"
}

/// Derive a safe filename and category from a download URL.
///
/// Accepts credential-free HTTP(S), FTP/FTPS and HLS playlist URLs. This is
/// the Rust counterpart of `download_metadata()` in the Python UI links
/// helper, generalised to every supported scheme.
pub fn download_metadata(raw_url: &str) -> Result<(String, &'static str)> {
    let parsed = url::Url::parse(raw_url).context("Invalid download URL")?;
    if !matches!(parsed.scheme(), "http" | "https" | "ftp" | "ftps")
        || parsed.host_str().is_none()
        || !parsed.username().is_empty()
        || parsed.password().is_some()
    {
        anyhow::bail!("Use a credential-free direct download URL");
    }
    let last_segment = parsed
        .path_segments()
        .and_then(|segments| segments.rfind(|segment| !segment.is_empty()));
    let decoded = last_segment
        .map(|segment| {
            percent_decode_str(segment)
                .decode_utf8_lossy()
                .into_owned()
        })
        .filter(|segment| !segment.is_empty());
    let name = safe_filename(decoded.as_deref().unwrap_or("download"));
    Ok((name.clone(), categorise(&name)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn built_in_categories_match_python_rules() {
        assert_eq!(categorise("report.PDF"), "Documents");
        assert_eq!(categorise("photo.jpeg"), "Images");
        assert_eq!(categorise("movie.MKV"), "Video");
        assert_eq!(categorise("song.flac"), "Audio");
        assert_eq!(categorise("backup.tar.gz"), "Archives");
        assert_eq!(categorise("setup.exe"), "Programs");
        assert_eq!(categorise("disk.img"), "Other");
        assert_eq!(categorise("no-extension"), "Other");
        assert_eq!(categorise("folder/video.mp4"), "Video");
    }

    #[test]
    fn custom_rules_replace_built_ins() {
        let mut rules: HashMap<String, Vec<String>> = HashMap::new();
        rules.insert("Video".to_owned(), vec![".xyz".to_owned()]);
        assert_eq!(categorise_with_rules("clip.xyz", Some(&rules)), "Video");
        // .mp4 is no longer classified because custom rules replace defaults.
        assert_eq!(categorise_with_rules("clip.mp4", Some(&rules)), "Other");
        rules.insert("Invented".to_owned(), vec![".abc".to_owned()]);
        assert_eq!(categorise_with_rules("file.abc", Some(&rules)), "Other");
    }

    #[test]
    fn metadata_derives_safe_name_and_category() {
        let (name, category) =
            download_metadata("https://cdn.example.test/media/My%20Video.mp4?token=x").unwrap();
        assert_eq!(name, "My Video.mp4");
        assert_eq!(category, "Video");

        let (name, category) = download_metadata("ftp://files.example.test/boot.iso").unwrap();
        assert_eq!(name, "boot.iso");
        assert_eq!(category, "Other");

        let (name, _) = download_metadata("https://example.test/").unwrap();
        assert_eq!(name, "download");
    }

    #[test]
    fn metadata_rejects_credentials_and_bad_schemes() {
        assert!(download_metadata("https://user:secret@example.test/a.zip").is_err());
        assert!(download_metadata("file:///etc/passwd").is_err());
        assert!(download_metadata("not a url").is_err());
    }
}
