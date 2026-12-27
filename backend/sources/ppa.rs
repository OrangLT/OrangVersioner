use std::collections::BTreeMap;
use anyhow::{Result, ensure};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use super::{Collected, normalize_time};
use crate::http::Client;
use crate::model::{Maintainer, Package};
use crate::version;

#[derive(Deserialize)]
struct Page {entries: Vec<Published>, next_collection_link: Option<String>,}

#[derive(Deserialize)]
struct Published {
    source_package_name: String,
    source_package_version: String,
    distro_series_link: String,
    component_name: String,
    section_name: Option<String>,
    date_published: Option<String>,
}

#[derive(Deserialize)]
struct Series {
    name: String,
    version: String,
    active: bool,
}

const API: &str = "https://api.launchpad.net/";
// never loop forever
const MAXIMUM_PAGES: usize = 20;

// follow only launchpad links
fn fetch<T: DeserializeOwned>(client: &Client, url: &str) -> Result<T> {
    ensure!(url.starts_with(API), "Launchpad linked to another site");
    client.json(url)
}

pub fn collect(client: &Client, archive: &str) -> Result<Collected> {
    let (owner, name) = archive.split_once('/').unwrap_or((archive, "ppa"));
    let home = format!("https://launchpad.net/~{owner}/+archive/ubuntu/{name}");
    let mut published = Vec::new();
    let mut next = Some(format!("{API}devel/~{owner}/+archive/ubuntu/{name}?ws.op=getPublishedSources&status=Published"));
    for _ in 0..MAXIMUM_PAGES {
        let Some(url) = next else { break };
        let page: Page = fetch(client, &url)?;
        published.extend(page.entries);
        next = page.next_collection_link;
    }

    // remember ubuntu names
    let mut series: BTreeMap<String, Series> = BTreeMap::new();
    let mut packages = Vec::new();
    for entry in published {
        let link = &entry.distro_series_link;
        if !series.contains_key(link) {series.insert(link.clone(), fetch(client, link)?);}
        let release = &series[link];
        // ubuntu version is dead
        if !release.active {continue;}
        packages.push(Package {
            source: "ppa".into(),
            channel: "Ubuntu PPA".into(),
            repo: format!("ppa_ubuntu_{}", release.version),
            repo_name: format!("Ubuntu {} PPA", release.version),
            repo_url: home.clone(),
            section: Some(format!("{}/{}", release.name, entry.component_name)),
            version: version::from_package(&entry.source_package_version),
            orig_version: entry.source_package_version,
            url: format!("{home}/+packages"),
            category: entry.section_name,
            maintainers: vec![Maintainer {name: format!("{owner}@launchpad"), url: format!("https://launchpad.net/~{owner}"),}],
            updated_at: entry.date_published.as_deref().and_then(normalize_time),
            install: Some(format!("sudo add-apt-repository ppa:{archive} && sudo apt install {}", entry.source_package_name)),
            name: entry.source_package_name,
            ..Package::default()
        });
    }
    Ok(packages.into())
}