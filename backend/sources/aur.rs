use anyhow::{Result, bail};
use serde::Deserialize;
use super::{Collected, from_unix};
use crate::http::{Client, encode};
use crate::model::{Maintainer, Package};
use crate::version;

#[derive(Deserialize)]
struct Response {error: Option<String>, results: Vec<AurPackage>,}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct AurPackage {
    name: String, version: String, description: Option<String>,
    #[serde(default)]
    license: Vec<String>, maintainer: Option<String>,
    #[serde(default)]
    co_maintainers: Vec<String>, last_modified: i64,
}

// aur answer to package
fn package(aur: AurPackage) -> Package {
    Package {
        source: "aur".into(),
        channel: "AUR".into(),
        repo: "aur".into(),
        repo_name: "AUR".into(),
        repo_url: "https://aur.archlinux.org".into(),
        version: version::from_package(&aur.version),
        orig_version: aur.version,
        url: format!("https://aur.archlinux.org/packages/{}", encode(&aur.name)),
        summary: aur.description,
        licenses: aur.license,
        maintainers: aur
            .maintainer
            .into_iter()
            .chain(aur.co_maintainers)
            .map(|name| Maintainer {
                url: format!(
                    "https://aur.archlinux.org/packages?SeB=m&K={}",
                    encode(&name)
                ),
                name: format!("{}@aur", name.to_lowercase()),
            })
            .collect(),
        updated_at: from_unix(aur.last_modified),
        install: Some(format!("paru -S {}", aur.name)),
        name: aur.name,
        ..Package::default()
    }
}

pub fn collect(client: &Client, names: &[String]) -> Result<Collected> {
    // arg[]=one&arg[]=two
    let query: Vec<String> = names
        .iter()
        .map(|name| format!("arg%5B%5D={}", encode(name)))
        .collect();
    let response: Response = client.json(&format!(
        "https://aur.archlinux.org/rpc/v5/info?{}",
        query.join("&")
    ))?;
    if let Some(error) = response.error {
        bail!("AUR: {error}");
    }
    Ok(response
        .results
        .into_iter()
        .map(package)
        .collect::<Vec<_>>()
        .into())
}