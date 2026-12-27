use std::path::Path;
use anyhow::Result;
use serde::Serialize;
use crate::badge;
use crate::clean;
use crate::model::{Catalog, Check, Event, Failure, Package, Project, RankedPackage, Release, SiteConfig, State, Status,};
use crate::store;
use crate::version;

// badge column choices
const COLUMNS: [usize; 3] = [1, 2, 3];

// frontend reads this
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Site {
    site: SiteConfig,
    checked_at: Option<String>,
    projects: Vec<ProjectData>,
}

#[derive(Serialize)]
struct ProjectData {
    name: String,
    title: String,
    summary: String,
    homepage: String,
    repository: String,
    newest: Option<String>,
    packages: Vec<RankedPackage>,
    repositories: Vec<RankedPackage>,
    releases: Vec<Release>,
    events: Vec<Event>,
    failures: Vec<Failure>,
}

#[derive(Serialize)]
struct ApiProject<'a> {
    name: &'a str,
    title: &'a str,
    summary: &'a str,
    homepage: &'a str,
    newest: Option<&'a str>,
    repositories: usize,
}

// public json, keep names
#[derive(Serialize)]
struct ApiPackage<'a> {
    repo: &'a str,
    subrepo: Option<&'a str>,
    visiblename: &'a str,
    version: &'a str,
    origversion: &'a str,
    status: Status,
    summary: Option<&'a str>,
    categories: Vec<&'a str>,
    licenses: &'a [String],
    maintainers: Vec<&'a str>,
    url: &'a str,
}

// everything about one project
fn project_data(project: &Project, state: &State, check: Option<&Check>) -> ProjectData {
    let packages: Vec<Package> = state
        .packages
        .get(&project.name)
        .into_iter()
        .flatten()
        .cloned()
        // never trust saved file
        .filter_map(clean::package)
        .collect();
    let ranked = version::rank(&packages);
    ProjectData {
        name: project.name.clone(),
        title: project.title.clone(),
        summary: project.summary.clone(),
        homepage: project.homepage.clone(),
        repository: project.repository.clone(),
        newest: version::newest(&packages).map(str::to_string),
        repositories: version::best_per_repo(&ranked),
        packages: ranked,
        releases: state
            .releases
            .get(&project.name)
            .into_iter()
            .flatten()
            .cloned()
            .filter_map(clean::release)
            .collect(),
        events: state
            .events
            .iter()
            .filter(|event| event.project == project.name)
            .cloned()
            .collect(),
        failures: check
            .iter()
            .flat_map(|check| &check.failures)
            .filter(|failure| failure.project == project.name)
            .cloned()
            .collect(),
    }
}

// svg files
fn write_badges(folder: &Path, project: &ProjectData) -> Result<()> {
    let file = format!("{}.svg", project.name);
    let repositories = &project.repositories;
    for columns in COLUMNS {
        let content = badge::vertical(repositories, columns);
        store::write(
            folder.join(format!("vertical-allrepos/{columns}/{file}")),
            &content,
        )?;
        if columns == 1 {store::write(folder.join(format!("vertical-allrepos/{file}")), &content)?;}
    }
    store::write(
        folder.join(format!("tiny-repos/{file}")),
        &badge::repository_count(repositories),
    )?;
    store::write(
        folder.join(format!("latest-versions/{file}")),
        &badge::latest_version(project.newest.as_deref()),
    )?;
    for repository in repositories {
        store::write(
            folder.join(format!(
                "version-for-repo/{}/{file}",
                repository.package.repo
            )),
            &badge::repository(repository),
        )?;
    }
    Ok(())
}

// json files
fn write_api(folder: &Path, projects: &[ProjectData]) -> Result<()> {
    let index: Vec<ApiProject> = projects
        .iter()
        .map(|project| ApiProject {
            name: &project.name,
            title: &project.title,
            summary: &project.summary,
            homepage: &project.homepage,
            newest: project.newest.as_deref(),
            repositories: project.repositories.len(),
        })
        .collect();
    store::write_json(folder.join("projects.json"), &index)?;

    for project in projects {
        let packages: Vec<ApiPackage> = project
            .packages
            .iter()
            .map(|RankedPackage { package, status }| ApiPackage {
                repo: &package.repo,
                subrepo: package.section.as_deref(),
                visiblename: &package.name,
                version: &package.version,
                origversion: &package.orig_version,
                status: *status,
                summary: package.summary.as_deref(),
                categories: package.category.as_deref().into_iter().collect(),
                licenses: &package.licenses,
                maintainers: package
                    .maintainers
                    .iter()
                    .map(|person| person.name.as_str())
                    .collect(),
                url: &package.url,
            })
            .collect();
        store::write_json(
            folder.join(format!("project/{}.json", project.name)),
            &packages,
        )?;
    }
    Ok(())
}

pub fn run() -> Result<()> {
    let catalog: Catalog = store::read(store::CATALOG)?;
    clean::catalog(&catalog)?;
    let state: State = store::read(store::STATE)?;
    let check: Option<Check> = store::read_optional(store::CHECK)?;
    let projects: Vec<ProjectData> = catalog
        .projects
        .iter()
        .map(|project| project_data(project, &state, check.as_ref()))
        .collect();

    let public = Path::new(store::PUBLIC);
    let (badges, api) = (public.join("badge"), public.join("api"));
    // remove old projects too
    store::clear(&badges)?;
    store::clear(&api)?;
    for project in &projects {write_badges(&badges, project)?;}
    write_api(&api.join("v1"), &projects)?;
    println!("badges and API for {} projects", projects.len());
    store::write_json(
        store::SITE,
        &Site {
            site: catalog.site,
            checked_at: check.map(|check| check.checked_at),
            projects,
        },
    )
}