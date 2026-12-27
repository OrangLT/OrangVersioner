use std::thread;
use anyhow::{Result, bail};
use jiff::Timestamp;
use crate::clean;
use crate::history;
use crate::http::Client;
use crate::model::{Catalog, Check, Failure, Package, Project, Release, State};
use crate::sources::{self, Collected};
use crate::store;

// keeps state file small
const MAXIMUM_EVENTS: usize = 1000;
struct Outcome {
    packages: Vec<Package>,
    releases: Vec<Release>,
    failures: Vec<Failure>,
    sources: usize,
}

// sorts 9 before 10
fn natural_key(text: &str) -> Vec<(String, u64)> {
    let mut key = vec![(String::new(), 0_u64)];
    for character in text.to_lowercase().chars() {
        let Some((word, number)) = key.last_mut() else {continue;};
        if let Some(digit) = character.to_digit(10) {*number = number.saturating_mul(10).saturating_add(digit.into());} else if *number > 0 {key.push((character.to_string(), 0));} else {word.push(character);}
    }
    key
}

// check all sources together
fn collect_project(client: &Client, project: &Project, previous: &State) -> Outcome {
    let before = previous
        .packages
        .get(&project.name)
        .map_or(&[][..], Vec::as_slice);
    // one thread per source
    let results: Vec<(&str, Result<Collected>)> = thread::scope(|scope| {
        let running: Vec<_> = sources::tasks(project)
            .into_iter()
            .map(|task| (task.source, scope.spawn(move || (task.run)(client))))
            .collect();
        running
            .into_iter()
            .map(|(source, handle)| {
                let result = handle
                    .join()
                    .unwrap_or_else(|_| Err(anyhow::anyhow!("the check crashed")));
                (source, result)
            })
            .collect()
    });

    let mut outcome = Outcome {
        packages: Vec::new(),
        releases: previous
            .releases
            .get(&project.name)
            .cloned()
            .unwrap_or_default(),
        failures: Vec::new(),
        sources: results.len(),
    };
    for (source, result) in results {
        match result {
            Ok(collected) => {
                outcome
                    .packages
                    .extend(collected.packages.into_iter().filter_map(clean::package));
                if let Some(releases) = collected.releases {
                    outcome.releases = releases.into_iter().filter_map(clean::release).collect();
                }
            }
            // failed, keep old data
            Err(error) => {
                outcome.packages.extend(
                    before
                        .iter()
                        .filter(|package| package.source == source)
                        .cloned(),
                );
                outcome.failures.push(Failure {
                    project: project.name.clone(),
                    source: source.into(),
                    error: format!("{error:#}"),
                });
            }
        }
    }
    outcome.packages.sort_by_cached_key(|package| {
        (
            natural_key(&package.repo_name),
            package.name.clone(),
            package.section.clone(),
        )
    });
    outcome
}

pub fn run() -> Result<()> {
    let catalog: Catalog = store::read(store::CATALOG)?;
    clean::catalog(&catalog)?;
    let previous: State = store::read_optional(store::STATE)?.unwrap_or_default();
    // seconds only
    let now = Timestamp::from_second(Timestamp::now().as_second())?.to_string();
    let client = Client::new();

    let outcomes: Vec<Outcome> = thread::scope(|scope| {
        let running: Vec<_> = catalog
            .projects
            .iter()
            .map(|project| scope.spawn(|| collect_project(&client, project, &previous)))
            .collect();
        running
            .into_iter()
            .filter_map(|handle| handle.join().ok())
            .collect()
    });
    // never save half results
    if outcomes.len() != catalog.projects.len() {bail!("a check crashed, the previous data is kept");}

    let mut state = State {
        // forget removed projects
        events: previous
            .events
            .into_iter()
            .filter(|event| {
                catalog
                    .projects
                    .iter()
                    .any(|project| project.name == event.project)
            })
            .collect(),
        ..State::default()
    };
    let mut failures = Vec::new();
    let (mut packages, mut sources) = (0, 0);

    for (project, outcome) in catalog.projects.iter().zip(outcomes) {
        let before = previous
            .packages
            .get(&project.name)
            .map_or(&[][..], Vec::as_slice);
        state.events.extend(history::changes(
            &project.name,
            before,
            &outcome.packages,
            &now,
        ));
        packages += outcome.packages.len();
        sources += outcome.sources;
        failures.extend(outcome.failures);
        state
            .packages
            .insert(project.name.clone(), outcome.packages);
        state
            .releases
            .insert(project.name.clone(), outcome.releases);
    }

    for failure in &failures {eprintln!("{}: {} failed: {}",failure.project, failure.source, failure.error);}
    // probably no internet
    if failures.len() == sources {bail!("every source failed, the previous data is kept");}

    // newest first
    state.events.sort_by(|a, b| b.at.cmp(&a.at));
    state.events.truncate(MAXIMUM_EVENTS);
    println!(
        "{packages} packages in {} projects, {}/{sources} sources ok",
        catalog.projects.len(),
        sources - failures.len()
    );

    store::write_json(store::STATE, &state)?;
    store::write_json(
        store::CHECK,
        &Check {
            checked_at: now,
            failures,
        },
    )
}

#[cfg(test)]
mod tests {
    use super::natural_key;

    #[test]
    fn repositories_are_sorted_naturally() {
        let mut names = [
            "VAUR",
            "Fedora 100 COPR",
            "chat.example.org Linux",
            "Fedora 45 COPR",
            "AUR",
        ];
        names.sort_by_key(|name| natural_key(name));
        assert_eq!(
            names,
            [
                "AUR",
                "chat.example.org Linux",
                "Fedora 45 COPR",
                "Fedora 100 COPR",
                "VAUR"
            ]
        );
}   }