# Development

| Folder              | Content                                                                                                                |
| ------------------- | ---------------------------------------------------------------------------------------------------------------------- |
| `backend`           | Rust program that checks the repositories and writes the badges and the API. One file per source in backend/sources.   |
| `frontend`          | Astro site                                                                                                             |
| `data`              | catalog.json with the projects, state.json with the last known versions                                                |
| `docs`              | These files.                                                                                                           |
| `other/ci`          | Build steps for GitHub Actions                                                                                         |
| `other/runner`      | Optional self-hosted runner                                                                                            |
| `.github/workflows` | When the build steps run. GitHub only reads workflows from this folder.                                                |

## Run it locally

Needs Rust 1.91 and Node.js 22.12 or newer.

```sh
cargo run -- collect
cd frontend
npm install
npm run dev
```

The site opens at http://localhost:4173/OrangVersioner/. Set `GITHUB_TOKEN` if you hit the GitHub rate limit.

## Settings

The site block in data/catalog.json sets up the site:

| Setting      | Use                                                                                                                  |
| ------------ | -------------------------------------------------------------------------------------------------------------------- |
| `name`       | Name in the header and the browser tab                                                                               |
| `color`      | One color as `#rrggbb`. Buttons, links, lines, backgrounds, the logo and the icons follow it in light and dark mode. |
| `url`        | Address of the site                                                                                                  |
| `repository` | Link in the footer                                                                                                   |

## Add a project

Add an entry to data/catalog.json with the sources it uses. data/catalog.json comes with a few examples, replace them with your own projects. Without an icon in frontend/public/icons/name.svg the site shows the first letter.
Names and addresses from the repositories are checked before use, see backend/clean.rs. If a source fails, the site keeps its previous result and says so on the project page.