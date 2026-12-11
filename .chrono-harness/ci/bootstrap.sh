#!/bin/sh
set -eu

if [ "${1:-}" = --ci-tools ] && [ "$#" -eq 1 ]; then
    echo "Missing the registered CI tool list." >&2
    exit 2
fi

# The generated workflow runs on ubuntu-24.04. Local setup already provides mise.
if ! command -v mise >/dev/null 2>&1; then
    : "${RUNNER_TEMP:?install mise to use the checks locally}"
    manager_dir=$(mktemp -d "$RUNNER_TEMP/template-mise.XXXXXXXX")
    curl --fail --silent --show-error --location \
        https://github.com/jdx/mise/releases/download/v2026.11.12/mise-v2026.11.12-linux-x64 \
        --output "$manager_dir/mise"
    (cd "$manager_dir" && printf '%s  mise\n' \
        9c12c24f5eac6b6357e5265e2629166cc3005459037f5d747680a99e375ff2ab | sha256sum -c -)
    chmod 700 "$manager_dir/mise"
    export PATH="$manager_dir:$PATH"
    printf '%s\n' "$manager_dir" >> "${GITHUB_PATH:?missing Actions path file}"
fi

bin=.chrono-harness/bin
mkdir -p "$bin"
link_program() {
    program=$bin/$1
    if [ -e "$program" ] && [ ! -L "$program" ]; then
        echo "A file already occupies the registered tool path: $program" >&2
        exit 1
    fi
    installed=$(mise which "$1")
    ln -sfn "$installed" "$program"
}

# Install only this job's declared, checksum-pinned assets.
if [ "${1:-}" = --ci-tools ]; then
    shift
    mise trust
    mise install "$@"
    for tool do link_program "${tool#http:}"; done
    printf '%s\n' "$PWD/$bin" >> "${GITHUB_PATH:?missing Actions path file}"
    exit 0
fi

# Only the executables declared as host-local entry points need links.
case "$(uname -s)-$(uname -m)" in
    Linux-x86_64) platform=linux-x86_64 ;;
    Darwin-arm64) platform=macos-aarch64 ;;
    *) echo 'Unsupported installation platform.' >&2; exit 1 ;;
esac
config=$(jq -er --arg platform "$platform" '.platforms[$platform]' .chrono-harness/config.json)
programs=$(jq -er '.tools[].program | select(startswith(".chrono-harness/bin/"))' "$config")
ci_selected=false
runner_selected=false
while IFS= read -r program; do
    case "${program#"$bin"/}" in */*|""|.|..) echo "Invalid tool path: $program" >&2; exit 1 ;; esac
    name=${program##*/}
    if [ "${1:-}" = --installed ]; then
        selected=$(mise ls --current --json "http:$name")
        if [ "$(printf '%s\n' "$selected" | jq -er 'length')" = 0 ]; then continue; fi
    fi
    link_program "$name"
    case "$name" in
        chrono-ci) ci_selected=true ;;
        chrono-harness) runner_selected=true ;;
    esac
done <<EOF
$programs
EOF
if [ -n "${GITHUB_PATH:-}" ]; then
    mise bin-paths >> "$GITHUB_PATH"
fi

# Local template setup has now bound the host answers and linked the selected generator and runner.
if [ "${GITHUB_ACTIONS:-}" != true ] && [ "${1:-}" = --installed ] && "$ci_selected" && "$runner_selected"; then
    "$bin/chrono-ci" generate --host-root . --config .chrono-harness/ci/github.json
fi
