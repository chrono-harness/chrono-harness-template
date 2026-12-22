# Project tool guide

[Template setup](TEMPLATE.md) · [Rules](../CLAUDE.md) · [Attribution](licenses/methodology-attribution.md) · [Specification](../spec/catalog.json)

[简体中文](USAGE.zh-CN.md)

Find components, repositories and examples in the [Chrono Harness project index](https://github.com/chrono-harness/chrono-harness-main).

Setup binds the repository and default branch from origin. Selected components: `cache`, `ci`, `diagnostics`, `distribution`, `harness`, `host-bootstrap`, `host-release`, `inputs`, `instructions`, `judge-ci`, `judge-cost`, `judge-filemap`, `judge-mixed`, `judge-projects`, `registration`, `judge-routes`, `judge-workflow`, `pr`, `test-git`, `worktree`, `verus`.

[Contribution guidelines](https://github.com/chrono-harness/chrono-harness-instructions/blob/dev/docs/contributing.md)

## Install and select versions

On first checkout, run `mise trust` and `mise run harness-setup`. Ordinary setup selects the latest public stable release for each chosen Chrono command. Use [Copier answers](template-answers.yml) to set individual channels or exact tags in `tool_versions`. For a single run use `CHRONO_TOOL_CHANNEL=preview mise run harness-setup`, substituting `stable` or an exact `v` tag as needed. Run ordinary setup to restore saved choices.

Local setup checks the selected Host Bootstrap, binds the repository and links installed tools with `ci/bootstrap.sh --installed`. The [GitHub check](../.github/workflows/file-checks.yml) runs [ci/bootstrap.sh](ci/bootstrap.sh) without arguments. In a fresh CI checkout, mise uses the [fixed recipe](../.config/mise/conf.d/chrono-harness.toml). Action updates follow separate dependency PRs.

When setup needs GitHub release metadata, it uses the supplied CI credentials or your existing `gh` login for github.com. Check it with `gh auth status --hostname github.com`. Without credentials, public queries share GitHub's anonymous rate limit. Keep tokens out of template answers and version files.

## Rules and maintenance

Refresh the root guide with `mise run harness-setup`. In `.chrono-harness/rules.json`, select `all` with optional `exclude`, `only` with `include`, or `off` to disable inheritance.

On the primary checkout, setup installs user maintenance every 7200 seconds from the committed Worktree pin. CI and linked checkouts skip installation. Commit new maintenance files before running setup again. After 21600 continuous idle seconds, eligible managed checkouts are preserved on local branches under `retained/` before removal. Active or uncertain work stays protected.

Set `CHRONO_WORKTREE_TIMER=off` on setup to skip timer installation. To stop an existing timer, run `mise exec -- chrono-worktree host-maintenance-uninstall --host-root . --label-prefix chrono.worktree` in the primary checkout. Keep the variable set on future setup runs.

For several repositories, choose a Worktree installer and pinned worker that support `--scope`. On a trusted primary, run `CHRONO_WORKTREE_SCOPE=/absolute/scope.json mise run harness-setup`. Keep the file local and under your control. With no selection a fresh installation maintains this clone alone.

Start with `{"schema":"chrono-worktree-scope/v1","roots":["/work/projects"],"owners":[]}` and replace the example directory. This records inventory only. To authorize maintenance, [register trusted primary checkouts](https://github.com/chrono-harness/chrono-harness-worktree#readme) and include their linked checkout locations. Review `maintenance_scope`, errors and each owner's original receipt. Uninstall before changing the scope or returning to single-clone maintenance.

Copier keeps existing Worktree and cleanup policies when you manage your own checks. Before enabling the timer, commit your host config at `.chrono-harness/config.json`. Set `automatic_cleanup` in [worktree.json](worktree.json) to `.chrono-harness/cleanup.json`, register the policy and installation files, and check the paths in [cleanup.json](cleanup.json) against your artifact declarations. Preserve existing recovery and retention rules.

To remove the managed policy and installation files as well, finish outstanding work and update Copier with `-d worktree_maintenance=false`.

## Pull requests and language

To check a specific PR on GitHub, run `mise exec -- chrono-pr pr-status --pr NUMBER --head-sha SHA`. PR commands include a short local reminder on stderr when relevant.

To change language in a clean checkout, run the command below and select English or Simplified Chinese. Commit the generated files and answers together.

```sh
uvx --from copier==9.19.1 copier update --vcs-ref :current: --answers-file .chrono-harness/template-answers.yml --skip-answered --ask language
```

## When Verus starts but Z3 does not

The template supports the Z3 solver bundled with the pinned Verus package. `verus --version` can succeed even when the system cannot load Z3. On Linux x86_64, the Z3 shipped with Verus `0.2026.12.06.d8ac11a` needs glibc and libstdc++ providing `GLIBC_2.38` and `GLIBCXX_3.4.32`, respectively. Check the runtime on both your machine and the CI runner.

Read the original `stderr` from your project's failed Verus operation. If the loader reports missing libraries for Z3, use a compatible OS image with those libraries. The template has no custom solver path option. Keep environment isolation and the pinned package intact.

Rerun the same check on the same source and confirm that the proof actually ran, succeeded and verified the expected items. A skipped operation or zero verified items cannot confirm recovery.

<a id="rust-contracts"></a>

## Rust production contracts

State each observable business decision in an `ensures` clause on the function the application calls. For an external boundary, place `// verus-boundary <sha256> <reason>` immediately above the function. Use the source digest in the diagnostic and describe the external operation covered by its behavior test.

Register each production source with its proof root and operation in FILEMAP. Schedule that root in the owning test plan with both `--no-cheating` and `--no-external-by-default`. The registration judge checks source and plan coverage. The scheduled Verus operation proves the postcondition.

When registering a Rust unit, add an action using tool `chrono-judge-registration` and argv `["rust-contracts", ".chrono-harness/config.json", "UNIT"]` to its test plan. Replace `UNIT` with its production project or script ID. Bind production sources to that plan through test-execution edges. On first adoption and when changing project or source registrations, schedule the whole-host form with argv `["rust-contracts", ".chrono-harness/config.json"]`. Hosts with custom checks own these registrations. Run the repository's normal local and CI check.

## Recover from setup errors

- For `Unsupported installation platform`, use Linux x86_64 or macOS arm64.
- For failed downloads, check connectivity and the GitHub rate limit. Stop using any file with a digest mismatch. Verify the release, platform and pinned digest before repeating setup.
- For a host mismatch, check origin and its remote default branch. Confirm that `AGENTS.md` is a relative symlink to `CLAUDE.md`. Correct the binding, rerun setup and follow [host verification](verification/README.md).
- For an unregistered file, fix the path named in the report in FILEMAP. Commit and rerun `mise exec -- chrono-harness check`.

## Tools and guides

<a id="保存各工具的版本选择"></a>

[Save tool versions](TEMPLATE.md#tool-versions)

<a id="添加业务文件"></a>

[Register project files](TEMPLATE.md#project-files)

<a id="rust-verus"></a>

[Rust and Verus](TEMPLATE.md#rust-verus)

<a id="依赖更新"></a>

[Dependency updates](TEMPLATE.md#dependency-updates)
