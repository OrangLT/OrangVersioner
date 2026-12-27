mod android;
mod aur;
mod copr;
mod feed;
mod github;
mod homebrew;
mod ppa;
mod source;
mod vaur;
use anyhow::Result;
use jiff::Timestamp;
use crate::http::Client;
use crate::model::{Package, Project, Release};

#[derive(Default)]
pub struct Collected {
    pub packages: Vec<Package>,
    pub releases: Option<Vec<Release>>,
}

impl From<Vec<Package>> for Collected {
    fn from(packages: Vec<Package>) -> Self {
        Self {
            packages,
            releases: None,
        }
    }
}

// check to run later
type Run<'a> = Box<dyn Fn(&Client) -> Result<Collected> + Send + 'a>;

pub struct Task<'a> {pub source: &'static str,  pub run: Run<'a>,}

// only sources in catalog
pub fn tasks<'a>(project: &'a Project) -> Vec<Task<'a>> {
    let sources = &project.sources;
    let mut tasks: Vec<Task> = Vec::new();
    // short helper
    let mut add = |source, run: Run<'a>| tasks.push(Task { source, run });
    if let Some(repository) = &sources.github {add("github", Box::new(|client| github::collect(client, repository)),);}
    if let Some(names) = &sources.aur {add("aur", Box::new(|client| aur::collect(client, names)));}
    if let Some(name) = &sources.copr {add("copr", Box::new(|client| copr::collect(client, name)));}
    if let Some(archive) = &sources.ppa {add("ppa", Box::new(|client| ppa::collect(client, archive)));}
    if let Some(config) = &sources.homebrew {add("homebrew", Box::new(|client| homebrew::collect(client, config)),);}
    if let Some(config) = &sources.feed {add("feed", Box::new(|client| feed::collect(client, config)));}
    if let Some(id) = &sources.fdroid {add("fdroid", Box::new(|client| android::fdroid(client, id)));}
    if let Some(id) = &sources.play {add("play", Box::new(|client| android::play(client, id)));}
    if let Some(names) = &sources.vaur {add("vaur", Box::new(|client| vaur::collect(client, names)));}
    if let Some(config) = &sources.source {add("source", Box::new(|client| source::collect(client, config)));}
    tasks
}

fn from_unix(seconds: i64) -> Option<String> {
    Timestamp::from_second(seconds)
        .ok()
        .map(|time| time.to_string())
}
// any timezone to utc
fn normalize_time(text: &str) -> Option<String> {from_unix(text.parse::<Timestamp>().ok()?.as_second())}

#[cfg(test)]
mod tests {
    use super::normalize_time;

    #[test]
    fn times_are_normalized_to_utc_seconds() {
        assert_eq!(
            normalize_time("2026-12-13T18:12:53.901428+00:00").as_deref(),
            Some("2026-12-13T18:12:53Z")
        );
        assert_eq!(normalize_time("yesterday"), None);
    }
}