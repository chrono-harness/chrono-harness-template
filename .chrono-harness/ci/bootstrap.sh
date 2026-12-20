#!/bin/sh
launcher="$(/usr/bin/dirname "$0")/../verification/launch.sh"
answers=.chrono-harness/template-answers.yml
branch=integration/template-stable
template=chrono-harness/chrono-harness-template

# A copied workflow can receive a push before the first local setup.
if [ "${GITHUB_ACTIONS:-}" = true ] && [ "${GITHUB_EVENT_NAME:-}" = push ] &&
    [ "${GITHUB_REF:-}" = "refs/heads/$branch" ]; then
    grep -Fxq "repository: \"${GITHUB_REPOSITORY:?missing repository}\"" "$answers" || {
        echo 'Run harness-setup and commit the host binding before using this branch.' >&2
        exit 1
    }
fi

# prepare-template binds the new host before --installed generates its workflow.
# Only the template's own initial registration transfers to the new owner.
bind_template_push() {
    config=.chrono-harness/ci/github.json
    # An already bound checkout owns every branch it selects, including a namesake.
    git grep -q "^repository: \"$template\"$" HEAD -- "$answers" || {
        result=$?
        [ "$result" = 1 ] && return 0
        return "$result"
    }
    owner=$(jq -er '.repository | select(type == "string" and test("^[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+$"))' .chrono-harness/pr.json) || return $?
    origin=$(git remote get-url origin) || return $?
    case ${origin%.git} in
        "https://github.com/$owner"|"git@github.com:$owner"|"ssh://git@github.com/$owner") ;;
        *) echo 'Template binding differs from origin. Run harness-setup.' >&2; return 1 ;;
    esac
    grep -Fxq "repository: \"$owner\"" "$answers" || {
        echo 'Template answers differ from the bound host.' >&2
        return 1
    }
    [ "$owner" != "$template" ] || return 0
    [ ! -L "$config" ] && [ -f "$config" ] || return 1
    jq -e --arg template "$template" --arg branch "$branch" '
        if .template_branch_binding.template_repository != $template then
            error("unexpected template repository")
        else .collection.push_branches == ["dev", "main", $branch, ":default"] end
    ' "$config" >/dev/null || {
        result=$?
        [ "$result" = 1 ] && return 0
        return "$result"
    }
    git diff --quiet HEAD -- "$config" || return 1
    staged=$(mktemp "$config.XXXXXXXX") || return $?
    if jq --arg branch "$branch" '.collection.push_branches -= [$branch]' "$config" >"$staged" &&
        mv "$staged" "$config"; then
        return 0
    fi
    rm -f "$staged"
    return 1
}

if [ "$#" -eq 1 ] && [ "$1" = --installed ]; then
    bind_template_push || exit $?
fi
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
