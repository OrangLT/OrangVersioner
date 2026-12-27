use anyhow::{Context, Result};
use super::Collected;
use crate::http::{Client, encode};
use crate::model::Package;

// splits key and value
fn values<'a>(recipe: &'a str, key: &str) -> Vec<&'a str> {
    recipe
        .lines()
        .filter_map(|line| line.trim().split_once(" = "))
        .filter(|(name, _)| *name == key)
        .map(|(_, value)| value)
        .collect()
}

fn package(name: &str, recipe: &str) -> Option<Package> {
    let first = |key| values(recipe, key).first().copied();
    let version = first("pkgver")?;
    Some(Package {
        source: "vaur".into(),
        channel: "VAUR".into(),
        repo: "vaur".into(),
        repo_name: "VAUR".into(),
        repo_url: "https://vaur.butterfly.so".into(),
        name: name.into(),
        version: version.into(),
        orig_version: format!("{version}-{}", first("pkgrel").unwrap_or("1")),
        url: format!("https://vaur.butterfly.so/packages/{}", encode(name)),
        summary: first("pkgdesc").map(str::to_string),
        licenses: values(recipe, "license")
            .into_iter()
            .map(str::to_string)
            .collect(),
        ..Package::default()
    })
}

pub fn collect(client: &Client, names: &[String]) -> Result<Collected> {
    let packages: Result<Vec<Package>> = names
        .iter()
        .map(|name| {
            // no api, read recipe
            let recipe = client.text(&format!("https://raw.githubusercontent.com/bflycomputer/vaur/HEAD/packages/safe/{}/recipe/.SRCINFO", encode(name)))?;
            package(name, &recipe).with_context(|| format!("no version for {name} in VAUR"))
        })
        .collect();
    Ok(packages?.into())
}

#[cfg(test)]
mod tests {
    use super::package;
    #[test]
    fn recipes_are_read() {
        let recipe =
            "pkgbase = app\n\tpkgdesc = An app\n\tpkgver = 10.1.0\n\tpkgrel = 2\n\tlicense = MIT\n";
        let app = package("app", recipe).unwrap();
        assert_eq!(app.version, "10.1.0");
        assert_eq!(app.orig_version, "10.1.0-2");
        assert_eq!(app.licenses, ["MIT"]);
        assert!(package("app", "404: Not Found").is_none());
    }
}