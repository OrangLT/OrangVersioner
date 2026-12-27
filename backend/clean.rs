use std::sync::LazyLock;
use anyhow::{Result, bail, ensure};
use regex::Regex;
use crate::model::{Catalog, Package, Release, Sources};

// longer text gets cut
const MAXIMUM_TEXT: usize = 300;
const MAXIMUM_VERSION: usize = 80;

// becomes part of url
static PROJECT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[a-z0-9][a-z0-9-]{0,62}$").unwrap());
static COLOR: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^#[0-9a-fA-F]{6}$").unwrap());
// safe inside shell command
static PACKAGE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[A-Za-z0-9_][A-Za-z0-9@._+-]{0,127}$").unwrap());
// owner/name
static OWNED: LazyLock<Regex> = LazyLock::new(|| {Regex::new(r"^@?[A-Za-z0-9][A-Za-z0-9._-]{0,99}/[A-Za-z0-9._-]{1,100}$").unwrap()});
// no ../ in path
static FILE: LazyLock<Regex> = LazyLock::new(|| {Regex::new(r"^[A-Za-z0-9_-][A-Za-z0-9._-]*(/[A-Za-z0-9_-][A-Za-z0-9._-]*)*$").unwrap()});

// invisible and direction characters
fn is_hidden(character: char) -> bool {
    character.is_control()
        || matches!(character, '\u{200b}'..='\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{feff}' | '\u{fffe}' | '\u{ffff}')
}

fn text(value: &str, maximum: usize) -> String {
    value
        .chars()
        .filter(|character| !is_hidden(*character))
        .take(maximum)
        .collect::<String>()
        .trim()
        .to_string()
}

// blocks javascript links
fn is_link(value: &str) -> bool {
    value
        .strip_prefix("https://")
        .is_some_and(|rest| rest.starts_with(|first: char| first.is_ascii_alphanumeric()))
        && value.len() <= 2000
        && !value.chars().any(|character| {
            character.is_whitespace() || is_hidden(character) || "\"'<>\\`".contains(character)
        })
}

// safe as file name
fn identifier(value: &str) -> String {
    let safe: String = value
        .to_lowercase()
        .chars()
        .take(100)
        .map(|character| {
            if character.is_ascii_alphanumeric() || matches!(character, '.' | '_' | '-') {
                character
            } else {'-'}
        })
        .collect();
    safe.trim_matches('.').to_string()
}

// every package goes through
pub fn package(mut package: Package) -> Option<Package> {
    package.repo = identifier(&package.repo);
    package.version = text(&package.version, MAXIMUM_VERSION);
    package.orig_version = text(&package.orig_version, MAXIMUM_VERSION);
    if package.repo.is_empty()
        || package.version.is_empty()
        || !is_link(&package.url)
        || !is_link(&package.repo_url)
    {
        // bad data, drop
        return None;
    }
    // unsafe name, no command
    if !PACKAGE.is_match(&package.name) {package.install = None;}

    let short = |value: &str| text(value, MAXIMUM_TEXT);
    package.name = short(&package.name);
    package.channel = short(&package.channel);
    package.repo_name = short(&package.repo_name);
    package.section = package.section.as_deref().map(short);
    package.summary = package.summary.as_deref().map(short);
    package.category = package.category.as_deref().map(short);
    for list in [
        &mut package.licenses,
        &mut package.arches,
        &mut package.failed_arches,
    ] {
        list.truncate(50);
        for value in list {
            *value = short(value);
        }
    }
    package.maintainers.truncate(50);
    // drop people without link
    package.maintainers.retain(|person| is_link(&person.url));
    for person in &mut package.maintainers {person.name = short(&person.name);}
    (!package.name.is_empty()).then_some(package)
}

pub fn release(mut release: Release) -> Option<Release> {
    release.version = text(&release.version, MAXIMUM_VERSION);
    release.title = text(&release.title, MAXIMUM_TEXT);
    is_link(&release.url).then_some(release)
}

// checker
fn sources(sources: &Sources) -> Result<()> {
    let taps = sources.homebrew.iter().map(|config| &config.tap);
    let files = sources.source.iter().map(|config| &config.repository);
    let owned = [&sources.github, &sources.copr, &sources.ppa]
        .into_iter()
        .flatten()
        .chain(taps)
        .chain(files);
    for name in owned {
        ensure!(
            OWNED.is_match(name) && !name.contains(".."),
            "{name:?} is not in the form owner/name"
        );
    }

    let recipes = sources
        .homebrew
        .iter()
        .flat_map(|config| config.formula.iter().chain(&config.cask));
    let names = [&sources.aur, &sources.vaur]
        .into_iter()
        .flatten()
        .flatten();
    let applications = [&sources.fdroid, &sources.play].into_iter().flatten();
    for name in recipes.chain(names).chain(applications) {
        ensure!(PACKAGE.is_match(name), "{name:?} is not a package name");
    }

    if let Some(config) = &sources.source {
        ensure!(
            FILE.is_match(&config.file),
            "{:?} is not a file path",
            config.file
        );
    }
    if let Some(config) = &sources.feed {
        for url in config.channels.values().chain([&config.site]) {ensure!(is_link(url), "{url:?} is not an https address");}
    }
    Ok(())
}

// stop on bad one
pub fn catalog(catalog: &Catalog) -> Result<()> {
    ensure!(
        COLOR.is_match(&catalog.site.color),
        "{:?} is not a color like #1d6ff2",
        catalog.site.color
    );
    for url in [&catalog.site.url, &catalog.site.repository] {
        ensure!(is_link(url), "{url:?} is not an https address");
    }
    for (index, project) in catalog.projects.iter().enumerate() {
        ensure!(
            PROJECT.is_match(&project.name),
            "{:?} is not a project name, use a-z, 0-9 and -",
            project.name
        );
        if catalog.projects[..index]
            .iter()
            .any(|other| other.name == project.name)
        {
            bail!("the project {} is listed twice", project.name);
        }
        for url in [&project.homepage, &project.repository] {
            ensure!(is_link(url), "{url:?} is not an https address");
        }
        sources(&project.sources)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Maintainer;

    fn sample(name: &str, repo: &str) -> Package {
        Package {
            repo: repo.into(),
            repo_url: "https://example.org".into(),
            name: name.into(),
            version: "1.0".into(),
            url: "https://example.org/app".into(),
            install: Some(format!("sudo dnf install {name}")),
            ..Package::default()
        }
    }

    #[test]
    fn hostile_names_never_reach_an_install_command() {
        for name in [
            "app; rm -rf ~",
            "$(id)",
            "app`id`",
            "--root=/",
            "a b",
            "app\nid",
        ] {
            assert_eq!(
                package(sample(name, "copr")).unwrap().install,
                None,
                "{name}"
            );
        }
        assert!(
            package(sample("gtk+3.0-bin", "aur"))
                .unwrap()
                .install
                .is_some()
        );
    }

    #[test]
    // pls don't, we all don't want to have rm rfed system.
    fn repositories_cannot_leave_their_folder() {
        for repo in ["../../etc", "..", "a/../../b", "/etc", "a\\..\\b"] {
            if let Some(clean) = package(sample("app", repo)) {
                assert!(!clean.repo.contains(['/', '\\']), "{repo}");
                assert!(!clean.repo.starts_with('.'), "{repo}");
            }
        }
        assert_eq!(
            package(sample("app", "copr_fedora_44")).unwrap().repo,
            "copr_fedora_44"
        );
    }

    #[test]
    fn only_https_links_are_kept() {
        for url in [
            "javascript:alert(1)",
            "http://example.org",
            "data:text/html,x",
            "https://",
            "https://a\" onclick=\"x",
        ] {
            assert!(!is_link(url), "{url}");
        }
        let mut hostile = sample("app", "aur");
        hostile.maintainers.push(Maintainer {
            name: "x".into(),
            url: "javascript:alert(1)".into(),
        });
        assert!(package(hostile).unwrap().maintainers.is_empty());
    }

    #[test]
    fn hidden_characters_are_removed() {
        assert_eq!(text("a\u{202e}b\u{0}c\u{200b}", 10), "abc");
        assert_eq!(
            text(&"9".repeat(500), MAXIMUM_VERSION).len(),
            MAXIMUM_VERSION
        );
    }

    #[test]
    fn catalogs_are_checked() {
        let build = |name: &str, github: &str, color: &str| -> Catalog {
            serde_json::from_value(serde_json::json!({
                "site": {"name": "x", "color": color, "url": "https://example.org", "repository": "https://example.org"},
                "projects": [{
                    "name": name, "title": "x", "summary": "x",
                    "homepage": "https://example.org", "repository": "https://example.org",
                    "sources": {"github": github}
                }]
            }))
            .unwrap()
        };
        let parse = |name: &str, github: &str| build(name, github, "#1d6ff2");
        assert!(catalog(&build("app", "owner/app", "red;}")).is_err());
        assert!(catalog(&parse("app", "owner/app")).is_ok());
        assert!(catalog(&parse("../app", "owner/app")).is_err());
        assert!(catalog(&parse("app", "owner/app/../../x")).is_err());
        assert!(catalog(&parse("app", "owner/..")).is_err());
    }
}