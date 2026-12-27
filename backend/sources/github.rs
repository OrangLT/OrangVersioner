use std::collections::BTreeMap;
use anyhow::{Context, Result};
use serde::Deserialize;
use super::Collected;
use crate::http::Client;
use crate::model::{Maintainer, Package, Release};
use crate::version;

#[derive(Deserialize)]
struct Asset {name: String,}

#[derive(Deserialize)]
struct GithubRelease {
    tag_name: String,
    name: Option<String>,
    html_url: String,
    draft: bool,
    prerelease: bool,
    published_at: Option<String>,
    assets: Vec<Asset>,
}

// file ending, shown name
const FORMATS: [(&str, &str); 13] = [
    (".appimage", "AppImage"),
    (".apk", "apk"),
    (".deb", "deb"),
    (".dmg", "dmg"),
    (".exe", "exe"),
    (".msi", "msi"),
    (".pkg", "pkg"),
    (".rpm", "rpm"),
    (".tar.gz", "tar"),
    (".tar.xz", "tar"),
    (".tar.zst", "tar"),
    (".tgz", "tar"),
    (".zip", "zip"),
];

// which files release has
fn formats(assets: &[Asset]) -> Option<String> {
    let found: BTreeMap<String, &str> = FORMATS
        .into_iter()
        .filter(|(extension, _)| {
            assets
                .iter()
                .any(|asset| asset.name.to_lowercase().ends_with(extension))
        })
        .map(|(_, label)| (label.to_lowercase(), label))
        .collect();
    let labels: Vec<&str> = found.into_values().collect();
    (!labels.is_empty()).then(|| labels.join(", "))
}

// darwin contains win too
fn only_windows(assets: &[Asset]) -> bool {
    !assets.is_empty()
        && assets.iter().all(|asset| {
            asset
                .name
                .to_lowercase()
                .split(|character: char| !character.is_ascii_alphanumeric())
                .any(|word| word.starts_with("win") || matches!(word, "exe" | "msi"))
        })
}

// github latest lags sometimes
fn newer<'a>(all: &'a [GithubRelease], latest: &GithubRelease) -> Option<&'a GithubRelease> {
    all.iter()
        .filter(|release| !release.draft && !release.prerelease)
        .max_by(|a, b| a.published_at.cmp(&b.published_at))
        .filter(|release| {
            release.published_at > latest.published_at
                && version::compare(
                    &version::from_tag(&release.tag_name),
                    &version::from_tag(&latest.tag_name),
                )
                .is_gt()
        })
}

fn package(repository: &str, release: &GithubRelease) -> Package {
    let (owner, name) = repository
        .split_once('/')
        .unwrap_or((repository, repository));
    Package {
        source: "github".into(),
        channel: "GitHub Releases".into(),
        repo: "github".into(),
        repo_name: "GitHub Releases".into(),
        repo_url: format!("https://github.com/{repository}/releases"),
        section: formats(&release.assets),
        name: name.into(),
        version: version::from_tag(&release.tag_name),
        orig_version: release.tag_name.clone(),
        url: release.html_url.clone(),
        maintainers: vec![Maintainer {name: owner.into(), url: format!("https://github.com/{owner}"),}],
        updated_at: release.published_at.clone(),
        ..Package::default()
    }
}

pub fn collect(client: &Client, repository: &str) -> Result<Collected> {
    let api = format!("https://api.github.com/repos/{repository}/releases");
    let all: Vec<GithubRelease> = client.json(&format!("{api}?per_page=50"))?;
    // 404 when only prereleases
    let marked: Option<GithubRelease> = client.find_json(&format!("{api}/latest"))?;
    let latest = marked
        .as_ref()
        .or_else(|| all.iter().find(|release| !release.draft))
        .with_context(|| format!("{repository} has no releases"))?;

    let packages = match newer(&all, latest) {
        Some(release) if only_windows(&release.assets) => vec![
            package(repository, latest),
            Package {
                channel: "GitHub Releases Windows".into(),
                repo: "github_windows".into(),
                repo_name: "GitHub Releases Windows".into(),
                // do not outdate linux
                separate: true,
                ..package(repository, release)
            },
        ],
        Some(release) => vec![package(repository, release)],
        None => vec![package(repository, latest)],
    };

    // for history tab
    let releases = all
        .into_iter()
        .filter(|release| !release.draft)
        .filter_map(|release| {
            Some(Release {
                version: version::from_tag(&release.tag_name),
                title: release
                    .name
                    .filter(|name| !name.is_empty())
                    .unwrap_or(release.tag_name),
                url: release.html_url,
                prerelease: release.prerelease,
                published_at: release.published_at?,
            })
        })
        .collect();

    Ok(Collected {
        packages,
        releases: Some(releases),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn release(tag: &str, day: u8, asset: &str) -> GithubRelease {
        GithubRelease {tag_name: tag.into(), name: None, html_url: String::new(), draft: false, prerelease: false, published_at: Some(format!("2026-12-{day:02}T00:00:00Z")), assets: vec![Asset { name: asset.into() }],}
    }

    #[test]
    fn mac_files_are_not_windows_files() {
        let named = |name: &str| [Asset { name: name.into() }];
        assert!(!only_windows(&named("app-darwin-arm64.zip")));
        assert!(only_windows(&named("app_win7_1.0.zip")));
        assert!(only_windows(&named("Setup.exe")));
        assert!(!only_windows(&[]));
    }

    #[test]
    fn newer_releases_are_found_when_github_marks_an_older_one_as_latest() {
        let latest = release("10.1.0", 13, "app_linux.tar.gz");
        let all = [release("10.1.1", 25, "app_win.zip"), release("10.1.0", 13, "app_linux.tar.gz"),];
        let found = newer(&all, &latest).unwrap();
        assert_eq!(found.tag_name, "10.1.1");
        assert!(only_windows(&found.assets));
        assert!(newer(&all[1..], &latest).is_none());
    }

    #[test]
    fn formats_come_from_file_names() {
        let assets = ["a.tar.gz", "a.tar.xz", "A.AppImage", "a.deb", "SHA256SUMS"]
            .map(|name| Asset { name: name.into() });
        assert_eq!(formats(&assets).as_deref(), Some("AppImage, deb, tar"));
        assert_eq!(formats(&[]), None);
    }
}