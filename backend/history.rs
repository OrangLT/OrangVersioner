use crate::model::{Event, Package};

// cask and formula differ
fn same(a: &Package, b: &Package) -> bool {a.repo == b.repo && a.name == b.name && (a.source != "homebrew" || a.section == b.section)}
fn event(
    project: &str,
    package: &Package,
    at: &str,
    from: Option<&str>,
    to: Option<&str>,
) -> Event {
    Event {
        at: at.to_string(),
        project: project.to_string(),
        repo: package.repo.clone(),
        repo_name: package.repo_name.clone(),
        name: package.name.clone(),
        from: from.map(str::to_string),
        to: to.map(str::to_string),
    }
}

// compare old and new
pub fn changes(project: &str, before: &[Package], after: &[Package], now: &str) -> Vec<Event> {
    let mut events = Vec::new();
    for package in after {
        let old = before.iter().find(|old| same(old, package));
        let unchanged = old.is_some_and(|old| old.version == package.version);
        // first run, date unknown
        let undated = before.is_empty() && package.updated_at.is_none();
        if unchanged || undated {continue;}
        events.push(event(
            project,
            package,
            package.updated_at.as_deref().unwrap_or(now),
            old.map(|old| old.version.as_str()),
            Some(&package.version),
        ));
    }

    // package was removed
    for old in before {
        if !after.iter().any(|package| same(old, package)) {events.push(event(project, old, now, Some(&old.version), None));}
    }
    events
}

#[cfg(test)]
mod tests {
    use super::*;
    const NOW: &str = "2026-12-24T00:00:00Z";
    fn package(version: &str, updated_at: Option<&str>) -> Package {
        Package {
            source: "aur".into(),
            repo: "aur".into(),
            name: "app".into(),
            version: version.into(),
            updated_at: updated_at.map(str::to_string),
            ..Package::default()
        }
    }

    #[test]
    fn version_changes_become_events() {
        let events = changes("app", &[package("1.0", None)], &[package("2.0", None)], NOW);
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].from.as_deref(), Some("1.0"));
        assert_eq!(events[0].to.as_deref(), Some("2.0"));
        assert_eq!(events[0].at, NOW);
    }

    #[test]
    fn unchanged_versions_are_ignored() {assert!(changes("app", &[package("1.0", None)], &[package("1.0", None)], NOW).is_empty());}

    #[test]
    fn removed_packages_become_events() {
        let events = changes("app", &[package("1.0", None)], &[], NOW);
        assert_eq!(events[0].to, None);
    }

    #[test]
    fn a_first_check_does_not_invent_dates() {
        assert!(changes("app", &[], &[package("1.0", None)], NOW).is_empty());
        let dated = changes(
            "app",
            &[],
            &[package("1.0", Some("2026-01-01T00:00:00Z"))],
            NOW,
        );
        assert_eq!(dated[0].at, "2026-01-01T00:00:00Z");
}   }