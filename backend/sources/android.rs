use std::sync::LazyLock;
use anyhow::{Context, Result};
use regex::Regex;
use serde::Deserialize;
use super::Collected;
use crate::http::{Client, encode};
use crate::model::Package;

// google has no api
static PLAY_VERSION: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"\[\[\["(\d[\w.\-]*)"\]\]"#).unwrap());

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct FdroidResponse {suggested_version_code: u64, packages: Vec<FdroidVersion>,}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct FdroidVersion {version_name: String, version_code: u64,}

pub fn fdroid(client: &Client, id: &str) -> Result<Collected> {
    let response: FdroidResponse = client.json(&format!(
        "https://f-droid.org/api/v1/packages/{}",
        encode(id)
    ))?;
    // version fdroid recommends
    let suggested = response
        .packages
        .iter()
        .find(|package| package.version_code == response.suggested_version_code)
        .or(response.packages.first())
        .context("no versions on F-Droid")?;

    Ok(vec![Package {
        source: "fdroid".into(),
        channel: "F-Droid".into(),
        repo: "fdroid".into(),
        repo_name: "F-Droid".into(),
        repo_url: "https://f-droid.org".into(),
        name: id.into(),
        version: suggested.version_name.clone(),
        orig_version: format!("{} ({})", suggested.version_name, suggested.version_code),
        url: format!("https://f-droid.org/packages/{}", encode(id)),
        ..Package::default()
    }]
    .into())
}

pub fn play(client: &Client, id: &str) -> Result<Collected> {
    let url = format!(
        "https://play.google.com/store/apps/details?id={}",
        encode(id)
    );
    // version hidden in page
    let page = client.text(&format!("{url}&hl=en"))?;
    let version = PLAY_VERSION
        .captures(&page)
        .context("no version on Google Play")?[1]
        .to_string();

    Ok(vec![Package {
        source: "play".into(),
        channel: "Google Play".into(),
        repo: "google_play".into(),
        repo_name: "Google Play".into(),
        repo_url: "https://play.google.com/store/apps".into(),
        name: id.into(),
        orig_version: version.clone(),
        version,
        url,
        ..Package::default()
    }]
    .into())
}