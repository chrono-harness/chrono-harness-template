#!/bin/sh
launcher="$(/usr/bin/dirname "$0")/../verification/launch.sh"
if [ "${GITHUB_ACTIONS:-}" != true ] || [ "$#" -ne 0 ]; then
    exec /bin/sh "$launcher" ci-bootstrap "$0" "$@"
fi

# The hosted launcher adds its verified mise directory to GITHUB_PATH when needed.
# Run the Rust prerequisite in this step before publishing paths for later steps.
github_path=${GITHUB_PATH:?missing Actions path file}
bootstrap_paths=$(mktemp "${RUNNER_TEMP:?missing Actions temporary directory}/template-bootstrap-paths.XXXXXXXX") || exit $?
trap 'rm -f -- "$bootstrap_paths"' EXIT
GITHUB_PATH=$bootstrap_paths /bin/sh "$launcher" ci-bootstrap "$0" || exit $?

if [ -x .chrono-harness/bin/verus ]; then
    if ! command -v mise >/dev/null; then
        IFS= read -r mise_directory < "$bootstrap_paths" || exit $?
        PATH=$mise_directory:$PATH
        export PATH
    fi
    mise install rust || exit $?
fi

cat "$bootstrap_paths" >> "$github_path"
