#!/bin/sh
launcher="$(/usr/bin/dirname "$0")/../verification/launch.sh"
answers=.chrono-harness/template-answers.yml
branch=integration/template-promotion
template=chrono-harness/chrono-harness-template

# A copied workflow can receive a push before the first local setup.
case ${GITHUB_EVENT_NAME:-} in
    push) destination=${GITHUB_REF:-} ;;
    pull_request) destination=refs/heads/${GITHUB_BASE_REF:-} ;;
    *) destination= ;;
esac
if [ "${GITHUB_ACTIONS:-}" = true ] && [ "$destination" = "refs/heads/$branch" ]; then
    grep -Fxq "repository: \"${GITHUB_REPOSITORY:?missing repository}\"" "$answers" || {
        echo 'Run harness-setup and commit the host binding before using this branch.' >&2
        exit 1
    }
fi

# prepare-template binds the new host before --installed generates its workflow.
# Only the template's own initial registration transfers to the new owner.
bind_template_branches() {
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
    # Actions binds pr.json only. Local setup also migrates the tracked answers.
    if [ "${GITHUB_ACTIONS:-}" = true ]; then
        [ "$owner" = "${GITHUB_REPOSITORY:-}" ] || {
            echo 'Template binding differs from the Actions repository.' >&2
            return 1
        }
        git diff --quiet HEAD -- "$answers" || {
            result=$?
            echo 'Could not verify unchanged template answers in Actions.' >&2
            return "$result"
        }
        return 0
    fi
    grep -Fxq "repository: \"$owner\"" "$answers" || {
        echo 'Template answers differ from the bound host.' >&2
        return 1
    }
    [ "$owner" != "$template" ] || return 0
    [ ! -L "$config" ] && [ -f "$config" ] || return 1
    staged=$(mktemp "$config.XXXXXXXX") || return $?
    if jq -e --arg template "$template" --arg branch "$branch" '
        def bind: if . == ["dev", "main", $branch, ":default"] then . - [$branch] else . end;
        if .template_branch_binding.template_repository != $template then
            error("unexpected template repository")
        else
            (.collection.push_branches, .collection.pull_request_branches) |= bind |
            if .full_contexts.worktree_origin.promotions.main == $branch then
                del(.full_contexts.worktree_origin.promotions.main) |
                if .full_contexts.worktree_origin.promotions == {} then
                    del(.full_contexts.worktree_origin.promotions)
                else . end
            else . end
        end
    ' "$config" >"$staged"; then
        if cmp -s "$staged" "$config"; then
            rm -f "$staged"
            return 0
        fi
        if git diff --quiet HEAD -- "$config" && mv "$staged" "$config"; then
            return 0
        fi
        echo 'Preserve local CI edits before binding the template.' >&2
    fi
    rm -f "$staged"
    return 1
}

if [ "$#" -eq 1 ] && [ "$1" = --installed ]; then
    bind_template_branches || exit $?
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
