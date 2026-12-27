use std::sync::LazyLock;
use anyhow::{Context, Result};
use regex::Regex;
use super::{Collected, normalize_time};
use crate::http::Client;
use crate::model::{Feed, Package};

// electron-updater yml files
static VERSION: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?m)^version:\s*['"]?([\w.+-]+)"#).unwrap());
static FILE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?m)^(?:path|\s*-\s*url):\s*['"]?([^'"\n]+)"#).unwrap());
static RELEASED: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?m)^releaseDate:\s*['"]?([^'"\n]+)"#).unwrap());

struct Entry {
    version: String,
    file: Option<String>,
    updated_at: Option<String>,
}

fn parse(feed: &str) -> Option<Entry> {
    let first = |pattern: &Regex| {
        pattern
            .captures(feed)
            .map(|captures| captures[1].trim().to_string())
    };
    Some(Entry {
        version: first(&VERSION)?,
        file: first(&FILE),
        updated_at: first(&RELEASED).as_deref().and_then(normalize_time),
    })
}

// App-Setup-1.0.exe to App
fn application(file: &str, version: &str) -> String {
    let name = file.split(version).next().unwrap_or(file);
    let name = name.trim_end_matches(['-', '_']);
    name.strip_suffix("-Setup").unwrap_or(name).to_string()
}

pub fn collect(client: &Client, config: &Feed) -> Result<Collected> {
    let host = config
        .site
        .trim_start_matches("https://")
        .trim_end_matches('/');
    let mut packages = Vec::new();

    for (label, url) in &config.channels {
        let entry = parse(&client.text(url)?)
            .with_context(|| format!("no version in the {label} feed of {host}"))?;
        // file sits beside feed
        let folder = url
            .rsplit_once('/')
            .map_or(url.as_str(), |(folder, _)| folder);
        packages.push(Package {
            source: "feed".into(),
            channel: host.into(),
            repo: format!("feed_{host}_{}", label.to_lowercase()),
            repo_name: format!("{host} {label}"),
            repo_url: config.site.clone(),
            name: entry.file.as_deref().map_or_else(
                || host.to_string(),
                |file| application(file, &entry.version),
            ),
            orig_version: entry.version.clone(),
            url: entry
                .file
                .as_deref()
                .map_or_else(|| config.site.clone(), |file| format!("{folder}/{file}")),
            version: entry.version,
            updated_at: entry.updated_at,
            ..Package::default()
        });
    }

    Ok(packages.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn feeds_are_read_with_and_without_a_path() {
        let linux = parse("version: 0.1.7\nfiles:\n  - url: App-0.1.7.AppImage\npath: App-0.1.7.AppImage\n",)
        .unwrap();
        assert_eq!(linux.version, "0.1.7");
        assert_eq!(linux.file.as_deref(), Some("App-0.1.7.AppImage"));
        let windows =
            parse("version: 0.1.8\nfiles:\n  - url: App-Setup-0.1.8.exe\nreleaseDate: '2026-09-18T04:26:32.451Z'")
                .unwrap();
        assert_eq!(windows.file.as_deref(), Some("App-Setup-0.1.8.exe"));
        assert_eq!(windows.updated_at.as_deref(), Some("2026-09-18T04:26:32Z"));
    }

    #[test]
    fn a_web_page_is_not_a_feed() {assert!(parse("<!doctype html><html lang=\"en\"></html>").is_none());}

    #[test]
    fn application_names_come_from_the_file() {
        assert_eq!(application("Example-Setup-0.1.8.exe", "0.1.8"), "Example");
        assert_eq!(
            application("Example-0.1.7-x86_64.AppImage", "0.1.7"),
            "Example"
        );
    }
}