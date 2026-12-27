use std::sync::LazyLock;
use anyhow::{Context, Result};
use regex::Regex;
use super::Collected;
use crate::http::Client;
use crate::model::{Homebrew, Maintainer, Package};

static VERSION: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?m)^\s*version\s+"([^"]+)""#).unwrap());
// formulas without version line
static DOWNLOAD: LazyLock<Regex> = LazyLock::new(|| Regex::new(r##"/releases/download/v?([^/"#]+)/"##).unwrap());
static SUMMARY: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?m)^\s*desc\s+"([^"]+)""#).unwrap());
static LICENSE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?m)^\s*license\s+"([^"]+)""#).unwrap());

// first match or nothing
fn first(pattern: &Regex, text: &str) -> Option<String> {
    pattern
        .captures(text)
        .map(|captures| captures[1].to_string())
}

fn recipe_version(recipe: &str) -> Option<String> {first(&VERSION, recipe).or_else(|| first(&DOWNLOAD, recipe))}

fn read(client: &Client, tap: &str, kind: &str, name: &str) -> Result<Package> {
    let owner = tap.split('/').next().unwrap_or(tap);
    let short_tap = tap.to_lowercase().replace("/homebrew-", "/");
    let (folder, flag) = if kind == "cask" {("Casks", "--cask ")} else {("Formula", "")};
    let path = format!("{folder}/{name}.rb");
    let recipe = client.text(&format!("https://raw.githubusercontent.com/{tap}/HEAD/{path}"))?;
    let version = recipe_version(&recipe).with_context(|| format!("no version in {path}"))?;

    Ok(Package {
        source: "homebrew".into(),
        channel: "Homebrew Tap".into(),
        repo: "homebrew_tap".into(),
        repo_name: "Homebrew Tap".into(),
        repo_url: format!("https://github.com/{tap}"),
        section: Some(kind.into()),
        name: name.into(),
        orig_version: version.clone(),
        version,
        url: format!("https://github.com/{tap}/blob/HEAD/{path}"),
        summary: first(&SUMMARY, &recipe),
        licenses: first(&LICENSE, &recipe).into_iter().collect(),
        maintainers: vec![Maintainer {
            name: owner.into(),
            url: format!("https://github.com/{owner}"),
        }],
        install: Some(format!("brew install {flag}{short_tap}/{name}")),
        ..Package::default()
    })
}

pub fn collect(client: &Client, config: &Homebrew) -> Result<Collected> {
    let casks = config.cask.iter().map(|name| ("cask", name));
    let formulas = config.formula.iter().map(|name| ("formula", name));
    let packages: Result<Vec<Package>> = casks
        .chain(formulas)
        .map(|(kind, name)| read(client, &config.tap, kind, name))
        .collect();
    Ok(packages?.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cask_versions_come_from_the_version_line() {
        let cask = "cask \"app\" do\n  version \"10.1.0\"\n  desc \"An app\"\nend";
        assert_eq!(recipe_version(cask).as_deref(), Some("10.1.0"));
        assert_eq!(first(&SUMMARY, cask).as_deref(), Some("An app"));
    }

    #[test]
    fn formula_versions_come_from_the_download_address() {
        let formula =
            "  license \"MIT\"\n  url \"https://github.com/a/b/releases/download/v2.1/app.tar.gz\"";
        assert_eq!(recipe_version(formula).as_deref(), Some("2.1"));
        assert_eq!(first(&LICENSE, formula).as_deref(), Some("MIT"));
    }

    #[test]
    fn recipes_without_a_version_are_rejected() {assert_eq!(recipe_version("class App < Formula\nend"), None);}
}