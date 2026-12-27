use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

// data/catalog.json
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Catalog {
    pub site: SiteConfig,
    pub projects: Vec<Project>,
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SiteConfig {
    pub name: String,
    pub color: String,
    pub url: String,
    pub repository: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Project {
    pub name: String,
    pub title: String,
    pub summary: String,
    pub homepage: String,
    pub repository: String,
    pub sources: Sources,
}

// where to look
#[derive(Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Sources {
    pub github: Option<String>,
    pub aur: Option<Vec<String>>,
    pub copr: Option<String>,
    pub ppa: Option<String>,
    pub homebrew: Option<Homebrew>,
    pub feed: Option<Feed>,
    pub fdroid: Option<String>,
    pub play: Option<String>,
    pub vaur: Option<Vec<String>>,
    pub source: Option<SourceFile>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SourceFile {
    pub repository: String,
    pub file: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Homebrew {
    pub tap: String,
    #[serde(default)]
    pub formula: Vec<String>,
    #[serde(default)]
    pub cask: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Feed {
    pub site: String,
    pub channels: BTreeMap<String, String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct Maintainer {
    pub name: String,
    pub url: String,
}

// one row in table
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Package {
    pub source: String,
    // repo family, like AUR
    pub channel: String,
    pub repo: String,
    pub repo_name: String,
    pub repo_url: String,
    // small text under repo
    pub section: Option<String>,
    pub name: String,
    pub version: String,
    // version before cleaning
    pub orig_version: String,
    pub url: String,
    pub summary: Option<String>,
    pub category: Option<String>,
    pub licenses: Vec<String>,
    pub maintainers: Vec<Maintainer>,
    pub arches: Vec<String>,
    // builds that failed
    pub failed_arches: Vec<String>,
    pub updated_at: Option<String>,
    pub install: Option<String>,
    // not compared with others
    #[serde(default)]
    pub separate: bool,
}

// order matters, best first
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Newest,
    Unique,
    Devel,
    Outdated,
    Legacy,
    Rolling,
}

#[derive(Clone, Serialize)]
pub struct RankedPackage {
    #[serde(flatten)]
    pub package: Package,
    pub status: Status,
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Release {
    pub version: String,
    pub title: String,
    pub url: String,
    pub prerelease: bool,
    pub published_at: String,
}

// one line in history
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Event {
    pub at: String,
    pub project: String,
    pub repo: String,
    pub repo_name: String,
    pub name: String,
    pub from: Option<String>,
    pub to: Option<String>,
}

// data/state.json, kept forever
#[derive(Default, Deserialize, Serialize)]
pub struct State {
    pub packages: BTreeMap<String, Vec<Package>>,
    pub releases: BTreeMap<String, Vec<Release>>,
    pub events: Vec<Event>,
}

#[derive(Clone, Deserialize, Serialize)]
pub struct Failure {
    pub project: String,
    pub source: String,
    pub error: String,
}

// data/check.json, last run
#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Check {
    pub checked_at: String,
    pub failures: Vec<Failure>,
}