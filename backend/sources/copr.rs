use std::collections::BTreeMap;
use anyhow::Result;
use serde::Deserialize;
use super::{Collected, from_unix};
use crate::http::{Client, encode};
use crate::model::{Maintainer, Package};
use crate::version;

const API: &str = "https://copr.fedorainfracloud.org/api_3";

#[derive(Deserialize)]
struct Monitor {packages: Vec<MonitoredPackage>,}

#[derive(Deserialize)]
struct MonitoredPackage {name: String, chroots: BTreeMap<String, Chroot>,}

#[derive(Deserialize)]
struct Chroot {state: String, build_id: u64, pkg_version: Option<String>,}

#[derive(Deserialize)]
struct PackageList {items: Vec<ListedPackage>,}

#[derive(Deserialize)]
struct ListedPackage {name: String, builds: Builds,}

#[derive(Deserialize)]
struct Builds {latest_succeeded: Option<SucceededBuild>,}

#[derive(Deserialize)]
struct SucceededBuild {chroots: Vec<String>, source_package: SourcePackage,}

#[derive(Deserialize)]
struct SourcePackage {version: String,}

#[derive(Deserialize)]
struct Build {ended_on: Option<i64>,}

struct Target<'a> {
    distro: &'a str,
    release: &'a str,
    arch: &'a str,
}

// fedora-44-x86_64 into parts
fn target(chroot: &str) -> Option<Target<'_>> {
    let (rest, arch) = chroot.rsplit_once('-')?;
    let (distro, release) = rest.rsplit_once('-')?;
    Some(Target {
        distro,
        release,
        arch,
    })
}

// nice names for people
fn repository_name(target: &Target) -> String {
    let distro = match target.distro {
        "amazonlinux" => "Amazon Linux",
        "centos-stream" => "CentOS Stream",
        "epel" => "EPEL",
        "fedora" => "Fedora",
        "mageia" => "Mageia",
        "openeuler" => "openEuler",
        "opensuse" => "openSUSE",
        "rocky" => "Rocky Linux",
        other => other,
    };
    let release = match target.release {
        "rawhide" => "Rawhide",
        "tumbleweed" => "Tumbleweed",
        other => other,
    };
    format!("{distro} {release} COPR")
}

// one fedora, many arches
struct Group {
    repo_name: String,
    built: Vec<(String, String, u64)>,
    failed: Vec<String>,
    older: Vec<String>,
}

fn group(package: &MonitoredPackage, fallback: Option<&SucceededBuild>) -> BTreeMap<String, Group> {
    let mut groups = BTreeMap::new();
    for (name, chroot) in &package.chroots {
        let Some(target) = target(name) else { continue };
        let group = groups
            .entry(format!("copr_{}_{}", target.distro, target.release))
            .or_insert_with(|| Group {
                repo_name: repository_name(&target),
                built: Vec::new(),
                failed: Vec::new(),
                older: Vec::new(),
            });
        let arch = target.arch.to_string();
        match (chroot.state.as_str(), &chroot.pkg_version) {
            ("succeeded" | "forked", Some(version)) => {
                group
                    .built
                    .push((arch.clone(), version.clone(), chroot.build_id));
            }
            ("failed", _) => group.failed.push(arch.clone()),
            _ => {}
        }
        if fallback.is_some_and(|build| build.chroots.contains(name)) {
            group.older.push(arch);
        }
    }
    groups
}

pub fn collect(client: &Client, project: &str) -> Result<Collected> {
    let (owner, name) = project.split_once('/').unwrap_or((project, project));
    let query = format!("ownername={}&projectname={}", encode(owner), encode(name));
    let monitor: Monitor = client.json(&format!("{API}/monitor?{query}"))?;
    // has last good build
    let list: PackageList = client.json(&format!("{API}/package/list?{query}&with_latest_succeeded_build=true"))?;
    let home = format!("https://copr.fedorainfracloud.org/coprs/{project}/");
    let mut finished: BTreeMap<u64, Option<String>> = BTreeMap::new();
    let mut packages = Vec::new();

    for monitored in &monitor.packages {
        let fallback = list
            .items
            .iter()
            .find(|item| item.name == monitored.name)
            .and_then(|item| item.builds.latest_succeeded.as_ref());

        for (repo, group) in group(monitored, fallback) {
            let newest = group
                .built
                .iter()
                .max_by(|(_, a, _), (_, b, _)| version::compare(a, b));
            let (orig_version, updated_at, arches) = match (newest, fallback) {
                (Some((_, version, build)), _) => {
                    // ask each build once
                    if !finished.contains_key(build) {
                        let build_info: Build = client.json(&format!("{API}/build/{build}"))?;
                        finished.insert(*build, build_info.ended_on.and_then(from_unix));
                    }
                    let arches = group
                        .built
                        .iter()
                        .map(|(arch, _, _)| arch.clone())
                        .collect();
                    (version.clone(), finished[build].clone(), arches)
                }
                // newest failed, use older
                (None, Some(build)) if !group.older.is_empty() => {
                    (build.source_package.version.clone(), None, group.older)
                }
                _ => continue,
            };

            packages.push(Package {
                source: "copr".into(),
                channel: "Fedora COPR".into(),
                repo,
                repo_name: group.repo_name,
                repo_url: home.clone(),
                section: Some(project.into()),
                name: monitored.name.clone(),
                version: version::from_package(&orig_version),
                orig_version,
                url: format!("{home}package/{}/", encode(&monitored.name)),
                maintainers: vec![Maintainer {
                    name: format!("{owner}@copr"),
                    url: format!("https://copr.fedorainfracloud.org/coprs/{owner}/"),
                }],
                arches,
                failed_arches: group.failed,
                updated_at,
                install: Some(format!(
                    "sudo dnf copr enable {project} && sudo dnf install {}",
                    monitored.name
                )),
                ..Package::default()
            });
        }
    }
    Ok(packages.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chroots_are_grouped_by_release() {
        let package: MonitoredPackage = serde_json::from_str(
            r#"{"name":"app","chroots":{
                "fedora-43-i386":{"state":"failed","build_id":2,"pkg_version":"2.0-1"},
                "fedora-43-x86_64":{"state":"succeeded","build_id":2,"pkg_version":"2.0-1"},
                "fedora-rawhide-x86_64":{"state":"failed","build_id":2,"pkg_version":"2.0-1"}
            }}"#,
        )
        .unwrap();
        let fallback = SucceededBuild {
            chroots: vec!["fedora-rawhide-x86_64".into()],
            source_package: SourcePackage {
                version: "1.0-1".into(),
            },
        };
        let groups = group(&package, Some(&fallback));
        let stable = &groups["copr_fedora_43"];
        assert_eq!(stable.repo_name, "Fedora 43 COPR");
        assert_eq!(stable.failed, ["i386"]);
        assert_eq!(stable.built.len(), 1);
        let rawhide = &groups["copr_fedora_rawhide"];
        assert!(rawhide.built.is_empty());
        assert_eq!(rawhide.older, ["x86_64"]);
    }
}