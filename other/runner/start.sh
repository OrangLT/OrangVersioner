set -euo pipefail
cd "${RUNNER_HOME:-/home/runner}"
# first start only
if [[ ! -f .runner ]]; then
  if [[ -z "${RUNNER_TOKEN:-}" ]]; then
    echo 'RUNNER_TOKEN is empty, see docs/deployment.md for how to get one' >&2
    exit 1
  fi
  ./config.sh --unattended --replace \
    --url "$REPOSITORY_URL" \
    --token "$RUNNER_TOKEN" \
    --name "$RUNNER_LABEL" \
    --labels "$RUNNER_LABEL"
fi

unset RUNNER_TOKEN
exec ./run.sh