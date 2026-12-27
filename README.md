<p align="center">
  <img src="frontend/src/logo.svg" width="96" alt="">
</p>
<h1 align="center">OrangVersioner</h1>
<p align="center">Shows which version of your projects every package repository has.</p>

<p align="center">
  <a href="https://oranglt.github.io/OrangVersioner/project/fish/versions">
    <img src="https://oranglt.github.io/OrangVersioner/badge/vertical-allrepos/fish.svg" alt="Packaging status">
  </a>
</p>

Checks GitHub, AUR, VAUR, Fedora COPR, Ubuntu PPAs, Homebrew taps, F-Droid, Google Play and electron-updater feeds. Builds a static site, README badges and a JSON API. The projects in this repository are examples.

## Start

Needs Rust 1.91 and Node.js 22.12 or newer.

```sh
cargo run -- collect
cd frontend
npm install
npm run dev
```

Add your projects and pick your color in [data/catalog.json](data/catalog.json).

## Docs

- [Version colors](docs/versions.md)
- [Badges for your README](docs/badges.md)
- [API](docs/api.md)
- [Development and adding projects](docs/development.md)
- [Deployment and own runner](docs/deployment.md)