use std::sync::LazyLock;
use anyhow::{Context, Result};
use regex::Regex;
use super::Collected;
use crate::http::Client;
use crate::model::{Maintainer, Package, SourceFile};

// json, toml or shell
static VERSION: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?im)^\s*"?version"?\s*[:=]\s*"([^"]+)""#).unwrap());

fn version(file: &str) -> Option<String> {
    VERSION
        .captures(file)
        .map(|captures| captures[1].to_string())
}

pub fn collect(client: &Client, config: &SourceFile) -> Result<Collected> {
    let SourceFile { repository, file } = config;
    let (owner, name) = repository
        .split_once('/')
        .unwrap_or((repository, repository));
    let text = client.text(&format!("https://raw.githubusercontent.com/{repository}/HEAD/{file}"))?;
    let version = version(&text).with_context(|| format!("no version in {file}"))?;

    Ok(vec![Package {
        source: "source".into(),
        channel: "GitHub Source".into(),
        repo: "github_source".into(),
        repo_name: "GitHub Source".into(),
        repo_url: format!("https://github.com/{repository}"),
        name: name.into(),
        orig_version: version.clone(),
        version,
        url: format!("https://github.com/{repository}"),
        maintainers: vec![Maintainer {
            name: owner.into(),
            url: format!("https://github.com/{owner}"),
        }],
        ..Package::default()
    }]
    .into())
}

#[cfg(test)]
mod tests {
    use super::version;

    #[test]
    fn versions_are_read_from_common_files() {
        assert_eq!(version("{\n  \"version\": \"1.5.0\"\n}").as_deref(), Some("1.5.0"));
        assert_eq!(version("[package]\nversion = \"1.0.0\"").as_deref(), Some("1.0.0"));
        assert_eq!(version("VERSION=\"1.6.0\"").as_deref(), Some("1.6.0"));
        assert_eq!(version("{}"), None);
    }
}