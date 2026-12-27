# Deployment
The update workflow runs every 6 hours and on every push to `main`. It checks the repositories, deploys to GitHub Pages and commits data/state.json if a version changed. If `main` is protected, allow GitHub Actions to push to it. Turn Pages on once:

```sh
gh api -X POST repos/OrangLT/OrangVersioner/pages -f build_type=workflow
```

Optional repository variables:

| Variable             | Use                                                                 |
| -------------------- | ------------------------------------------------------------------- |
| SITE_URL             | Address of the site if it is not on GitHub Pages of this repository |
| COLLECTOR_USER_AGENT | User agent for the checks, for example with a contact address       |
| RUNNER               | Label of a self-hosted runner                                       |

## Own runner

GitHub's runners are the default and need no setup. To use your own machine with Docker:

```sh
cd other/runner
echo "RUNNER_TOKEN=$(gh api -X POST repos/OrangLT/OrangVersioner/actions/runners/registration-token -q .token)" > .env
docker compose up -d --build
gh variable set RUNNER -R OrangLT/OrangVersioner -b orangversioner
```

The token works for one hour and is only needed for the first start. Delete the RUNNER variable to go back to GitHub's runners.
Run `docker compose down -v` to remove the runner with all its files.

In a public repository a pull request can try to run its code on your machine. Before you start the runner, open Settings, Actions, General and require approval for all external contributors.