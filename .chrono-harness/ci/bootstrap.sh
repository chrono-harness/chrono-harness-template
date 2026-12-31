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

# Keep the private verified download, but publish the same PATH in independent jobs.
exec 3< "$bootstrap_paths" || exit $?
manager=
if ! command -v mise >/dev/null; then
    IFS= read -r mise_directory <&3 || exit $?
    [ -n "$mise_directory" ] && [ -f "$mise_directory/mise" ] && [ -x "$mise_directory/mise" ] || exit 1
    manager=$RUNNER_TEMP/chrono-verified-mise
    mkdir -m 700 "$manager" || exit $?
    ln -s "$mise_directory/mise" "$manager/mise" || exit $?
    PATH=$manager:$PATH
    export PATH
fi
if [ -x .chrono-harness/bin/verus ]; then
    mise install rust 3<&- || exit $?
fi

if [ -n "$manager" ]; then
    printf '%s\n' "$manager" >> "$github_path" || exit $?
fi
cat <&3 >> "$github_path"
