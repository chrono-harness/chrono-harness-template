# Start a Chrono Harness repository

For several repositories, choose a Worktree installer and pinned worker that support `--scope`. On a trusted primary, run `CHRONO_WORKTREE_SCOPE=/absolute/scope.json mise run harness-setup`. Keep the file local and under your control. With no selection a fresh installation maintains this clone alone.

Start with `{"schema":"chrono-worktree-scope/v1","roots":["/work/projects"],"owners":[]}` and replace the example directory. This records inventory only. To authorize maintenance, [register trusted primary checkouts](https://github.com/chrono-harness/chrono-harness-worktree#readme) and include their linked checkout locations. Review `maintenance_scope`, errors and each owner's original receipt. Uninstall before changing the scope or returning to single-clone maintenance.

[简体中文](README.zh-CN.md)

Choose **Use this template → Create a new repository** on GitHub, clone your new repository and install mise. From the repository root, run:

```sh
mise trust
mise run harness-setup
```

Setup includes [Chrono Skills](.chrono-harness/TEMPLATE.md#skills), Rust and Verus. You can generate a `SKILL.md` from a trusted Rust policy and check it for drift. Setup leaves skill files untouched.

Setup installs a user timer on local primary checkouts. Every two hours, Worktree checks managed checkouts. Once a checkout has been idle for six hours and meets the other safety conditions, Worktree preserves changes on a local `retained/` branch before removing it. CI and linked checkouts skip installation.

Use `CHRONO_WORKTREE_TIMER=off mise run harness-setup` to skip timer installation. To stop an existing timer, run `mise exec -- chrono-worktree host-maintenance-uninstall --host-root . --label-prefix chrono.worktree` from the primary checkout. Keep the variable set on subsequent setup runs.

When setup needs GitHub release metadata, it uses the supplied CI credentials or your existing `gh` login for github.com. Check it with `gh auth status --hostname github.com`. Without credentials, public queries share GitHub's anonymous rate limit. Keep tokens out of template answers and version files.

Setup reads the GitHub repository and default branch from `origin`. Run `mise current` to see the installed tools. Open `AGENTS.md` or `CLAUDE.md` for this project's working instructions. The project starts in English. You can [switch the generated guides and GitHub forms to Simplified Chinese](.chrono-harness/TEMPLATE.md#language).

On each setup, the template selects the latest public stable release for every selected Chrono command and verifies the download for your platform. You can save a different channel or an exact version per command. [Version selection](.chrono-harness/TEMPLATE.md#tool-versions) · [Component release roadmap](https://github.com/chrono-harness/chrono-harness-main/issues/15)

A host can use a default branch such as `trunk`. The initial push reads the default branch from the GitHub event. Local setup generates case-sensitive branch filters for that branch, `dev` and `main`. On a new repository, start the registered worktree from the parentless default-branch commit and submit the generated workflow and host answers in its first pull request. Rerun setup after renaming the default branch. Pull requests check their merge commit. Landed pushes check the event's before and after commits.

When adding your first source file, register its path, owner and affected checks in [FILEMAP.json](.chrono-harness/FILEMAP.json). Follow the example of `.chrono-harness/verification/template_setup.rs` in the [file registration guide](.chrono-harness/TEMPLATE.md#project-files).

GitHub Actions dependencies receive daily update checks. [Configure Dependabot](.chrono-harness/TEMPLATE.md#dependency-updates)

All components are selected by default. See the [template guide](.chrono-harness/TEMPLATE.md) for installation, local rules and the issue roadmap. Existing projects can use the [Copier template](https://github.com/chrono-harness/chrono-harness-copier). [Component index](https://github.com/chrono-harness/chrono-harness-main)

Template maintainers update affected requirements in feature PRs. Find dependencies and release records by stable ID in the [product specification](spec/catalog.json) and [version policy](https://github.com/chrono-harness/chrono-harness-main/blob/dev/spec/versions.md).
