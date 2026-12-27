use std::cmp::Ordering;
use std::collections::BTreeSet;
use std::sync::LazyLock;
use regex::Regex;
use crate::model::{Package, RankedPackage, Status};

// words that mean unfinished
const PRERELEASES: [&str; 8] = ["a", "alpha", "b", "beta", "dev", "pre", "preview", "rc"];
// built from latest commit
const ROLLING_SUFFIXES: [&str; 5] = ["-git", "-svn", "-hg", "-bzr", "-nightly"];
// git builds like r12.gabc123
static ROLLING_VERSION: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(^|[.\-+_])r\d+[.\-+_]g?[0-9a-f]{6,}").unwrap());
// version inside release tag
static TAG_VERSION: LazyLock<Regex> = LazyLock::new(|| {Regex::new(r"(?i)\d+(?:\.\d+)*(?:[-._]?(?:alpha|beta|rc|pre)[-._]?\d*)?").unwrap()});
// rank, number, word
type Part = (u8, u64, String);

// split digits from letters
fn tokens(version: &str) -> Vec<String> {
    let mut tokens: Vec<String> = Vec::new();
    let mut previous = None;
    for character in version.to_lowercase().chars() {
        let kind = match character {
            '0'..='9' => Some(true),
            'a'..='z' => Some(false),
            _ => None,
        };
        if kind.is_some() {
            if kind != previous {tokens.push(String::new());}
            if let Some(token) = tokens.last_mut() {token.push(character);}
        }
        previous = kind;
    }
    tokens
}
// missing part means zero
fn filler() -> Part {(1, 0, String::new())}
// beta, zero, word, number
fn part(token: String) -> Part {
    if token.starts_with(|character: char| character.is_ascii_digit()) {
        // too big, use maximum
        match token.parse().unwrap_or(u64::MAX) {
            0 => filler(),
            value => (3, value, String::new()),
        }
    } else if PRERELEASES.contains(&token.as_str()) {(0, 0, token)} else {(2, 0, token)}
}

// 4.0 equals 4.0.0
pub fn compare(left: &str, right: &str) -> Ordering {
    let mut left: Vec<Part> = tokens(left).into_iter().map(part).collect();
    let mut right: Vec<Part> = tokens(right).into_iter().map(part).collect();
    let length = left.len().max(right.len());
    left.resize_with(length, filler);
    right.resize_with(length, filler);
    left.cmp(&right)
}

// drop epoch and revision
pub fn from_package(raw: &str) -> String {
    let without_epoch = match raw.split_once(':') {
        Some((epoch, rest)) if epoch.chars().all(|character| character.is_ascii_digit()) => rest,
        _ => raw,
    };
    without_epoch
        .rsplit_once('-')
        .map_or(without_epoch, |(version, _)| version)
        .to_string()
}

pub fn from_tag(tag: &str) -> String {
    TAG_VERSION
        .find(tag)
        .map_or(tag, |found| found.as_str())
        .to_string()
}

fn is_prerelease(version: &str) -> bool {
    tokens(version)
        .iter()
        .any(|token| PRERELEASES.contains(&token.as_str()))
}

fn is_rolling(package: &Package) -> bool {
    ROLLING_SUFFIXES
        .iter()
        .any(|suffix| package.name.ends_with(suffix))
        || ROLLING_VERSION.is_match(&package.version)
}

// stable first, then prerelease
pub fn newest(packages: &[Package]) -> Option<&str> {
    let released = || {
        packages
            .iter()
            .filter(|package| !package.separate && !is_rolling(package))
    };
    released()
        .filter(|package| !is_prerelease(&package.version))
        .max_by(|a, b| compare(&a.version, &b.version))
        // only prereleases exist
        .or_else(|| released().max_by(|a, b| compare(&a.version, &b.version)))
        .map(|package| package.version.as_str())
}

fn status(package: &Package, packages: &[Package], newest: Option<&str>, single: bool) -> Status {
    // windows only release
    if package.separate {return Status::Newest;}
    // git builds never compared
    let Some(newest) = newest.filter(|_| !is_rolling(package)) else {return Status::Rolling;};
    match compare(&package.version, newest) {
        // ahead of newest stable
        Ordering::Greater => Status::Devel,
        Ordering::Equal if single => Status::Unique,
        Ordering::Equal => Status::Newest,
        Ordering::Less => {
            // newer in same repo
            let superseded = packages.iter().any(|other| {
                other.repo == package.repo
                    && !is_rolling(other)
                    && compare(&other.version, &package.version).is_gt()
            });
            if superseded {Status::Legacy} else {Status::Outdated}
        }
    }
}

// give every package status
pub fn rank(packages: &[Package]) -> Vec<RankedPackage> {
    let newest = newest(packages);
    let repos: BTreeSet<&str> = packages
        .iter()
        .map(|package| package.repo.as_str())
        .collect();
    packages
        .iter()
        .map(|package| RankedPackage {
            package: package.clone(),
            status: status(package, packages, newest, repos.len() == 1),
        })
        .collect()
}

// one row per repo
pub fn best_per_repo(packages: &[RankedPackage]) -> Vec<RankedPackage> {
    let mut best: Vec<RankedPackage> = Vec::new();
    for candidate in packages {
        match best
            .iter_mut()
            .find(|known| known.package.repo == candidate.package.repo)
        {
            // lower status is better
            Some(known) if candidate.status < known.status => *known = candidate.clone(),
            Some(_) => {}
            None => best.push(candidate.clone()),
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    fn package(repo: &str, name: &str, version: &str) -> Package {
        Package {
            repo: repo.into(),
            name: name.into(),
            version: version.into(),
            ..Package::default()
        }
    }
    fn statuses(packages: &[Package]) -> Vec<Status> {rank(packages).iter().map(|ranked| ranked.status).collect()}

    #[test]
    fn versions_are_ordered_by_component() {
        let ordered = [
            "0.1.9",
            "1.0alpha1",
            "1.0beta2",
            "1.0rc1",
            "1.0",
            "1.0.1",
            "1.9",
            "1.10",
            "9.0.0.4",
            "10.1.0",
        ];
        let mut sorted = ordered;
        sorted.reverse();
        sorted.sort_by(|a, b| compare(a, b));
        assert_eq!(sorted, ordered);
    }

    #[test]
    fn trailing_zeros_do_not_change_a_version() {assert_eq!(compare("4.0", "4.0.0"), Ordering::Equal);}

    #[test]
    fn distribution_suffixes_are_removed() {
        assert_eq!(from_package("10.1.0-1"), "10.1.0");
        assert_eq!(from_package("10.1.0-1~noble1"), "10.1.0");
        assert_eq!(from_package("1:2.0-3"), "2.0");
        assert_eq!(from_package("0.1.0.r56.g036b22c-1"), "0.1.0.r56.g036b22c");
    }

    #[test]
    fn release_tags_are_reduced_to_the_version() {
        assert_eq!(from_tag("10.1.0"), "10.1.0");
        assert_eq!(from_tag("v9.0.0.4"), "9.0.0.4");
        assert_eq!(from_tag("Win-9.0.0"), "9.0.0");
        assert_eq!(from_tag("9.0.2-Linux"), "9.0.2");
        assert_eq!(from_tag("4.0-Lin"), "4.0");
        assert_eq!(from_tag("v2.0-rc1"), "2.0-rc1");
    }

    #[test]
    fn packages_are_compared_across_repositories() {
        let packages = [
            package("aur", "app", "3.0.1"),
            package("github", "app", "4.0"),
            package("aur", "app-git", "5.0.r3.gabcdef1"),
        ];
        assert_eq!(newest(&packages), Some("4.0"));
        assert_eq!(
            statuses(&packages),
            [Status::Outdated, Status::Newest, Status::Rolling]
        );
    }

    #[test]
    fn older_versions_next_to_a_newer_one_are_legacy() {
        let packages = [
            package("aur", "app", "1.0"),
            package("aur", "app2", "2.0"),
            package("github", "app", "2.0"),
        ];
        assert_eq!(
            statuses(&packages),
            [Status::Legacy, Status::Newest, Status::Newest]
        );
    }

    #[test]
    fn prereleases_do_not_make_stable_packages_outdated() {
        let packages = [
            package("aur", "app", "2.0rc1"),
            package("github", "app", "1.0"),
        ];
        assert_eq!(statuses(&packages), [Status::Devel, Status::Newest]);
    }

    #[test]
    fn a_project_in_one_repository_is_unique() {
        assert_eq!(
            statuses(&[package("github", "app", "1.0")]),
            [Status::Unique]
        );
    }

    #[test]
    fn a_release_for_one_platform_does_not_outdate_the_others() {
        let mut windows = package("github_windows", "app", "10.1.1");
        windows.separate = true;
        let packages = [package("aur", "app", "10.1.0"), windows];
        assert_eq!(newest(&packages), Some("10.1.0"));
        assert_eq!(statuses(&packages), [Status::Newest, Status::Newest]);
    }

    #[test]
    fn the_best_package_represents_a_repository() {
        let ranked = rank(&[
            package("aur", "app-git", "3.r1.gabcdef1"),
            package("aur", "app", "2.0"),
            package("github", "app", "2.0"),
        ]);
        let names: Vec<_> = best_per_repo(&ranked)
            .into_iter()
            .map(|best| best.package.name)
            .collect();
        assert_eq!(names, ["app", "app"]);
    }
}