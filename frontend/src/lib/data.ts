import json from '../../../data/site.json'
export type Status = 'newest' | 'unique' | 'devel' | 'outdated' | 'legacy' | 'rolling'
export interface Maintainer 
{
  name: string
  url: string
}

export interface Package {
  source: string
  channel: string
  repo: string
  repoName: string
  repoUrl: string
  section: string | null
  name: string
  version: string
  origVersion: string
  url: string
  summary: string | null
  category: string | null
  licenses: string[]
  maintainers: Maintainer[]
  arches: string[]
  failedArches: string[]
  updatedAt: string | null
  install: string | null
  status: Status
}

export interface Release 
{
  version: string
  title: string
  url: string
  prerelease: boolean
  publishedAt: string
}

export interface VersionEvent {
  at: string
  project: string
  repo: string
  repoName: string
  name: string
  from: string | null
  to: string | null
}

export interface Failure {
  project: string
  source: string
  error: string
}

export interface Project {
  name: string
  title: string
  summary: string
  homepage: string
  repository: string
  newest: string | null
  packages: Package[]
  repositories: Package[]
  releases: Release[]
  events: VersionEvent[]
  failures: Failure[]
}

export interface Change {
  at: string
  project: string
  repositories: string[]
  from: string | null
  to: string | null
}

interface SiteData 
{
  site: { name: string; color: string; url: string; repository: string }
  checkedAt: string | null
  projects: Project[]
}

// made by backend
const data = json as unknown as SiteData
export const { site, checkedAt, projects } = data

// one page per project
export function projectPaths() {return projects.map((project) => ({ params: { name: project.name }, props: { project } }))}

// no duplicates, sorted
export function unique(values: (string | null)[]): string[] {return [...new Set(values.filter((value) => value !== null))].sort()}

// same day, same change
export function groupChanges(events: VersionEvent[]): Change[] {
  const groups = new Map<string, Change>()
  for (const { at, project, repoName, from, to } of events) {
    const key = [at.slice(0, 10), project, from, to].join('|')
    const group = groups.get(key)
    if (!group) groups.set(key, { at, project, repositories: [repoName], from, to })
    else if (!group.repositories.includes(repoName)) group.repositories.push(repoName)
  }
  return [...groups.values()]
}