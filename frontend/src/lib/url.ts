// site can live deeper
const base = import.meta.env.BASE_URL.replace(/\/$/, '')
export const link = (path: string) => `${base}${path}`
// full url for readme
export const absolute = (path: string) => new URL(link(path), import.meta.env.SITE).href

// html for readme
export function embedCode(project: string, image: string, alt: string): string {
  return `<a href="${absolute(`/project/${project}/versions`)}">
  <img src="${absolute(`/badge/${image}`)}" alt="${alt}">
</a>`
}