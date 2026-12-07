# Using the repository template

[简体中文](TEMPLATE.zh-CN.md)

Run `mise trust` and `mise run harness-setup` at the repository root. New repositories created from `main` install stable tools. The template's `dev` branch uses previews. Setup resolves the newest public release in the configured channel and verifies its SHA-256 for your platform. Rust and Verus use the paired versions in the recipe. See `.chrono-harness/state/tool-selection/versions.toml` for the installed versions and digests. If a GitHub page cannot be read, setup reports the error and preserves the last successful selection.

The first setup uses Git, mise and system commands. It identifies the GitHub repository and default branch from origin, verifies `chrono-host-bootstrap` and runs `prepare-template`. If that tool is disabled, setup installs a verified temporary copy from the recipe and removes it afterwards.

<a id="language"></a>

## Project language

The GitHub template opens in English. Read the [Chinese guide](TEMPLATE.zh-CN.md) at any time. After the first setup, commit your host configuration. In a clean working tree, switch the generated working guide, inherited rules and GitHub forms with:

```sh
uvx --from copier==9.19.1 copier update --defaults --vcs-ref :current: --answers-file .chrono-harness/template-answers.yml -d language=zh-CN
mise run harness-setup
```

Use `-d language=en` to switch back. Commit the generated files and answers together. Future updates read the saved language. Text you write for your project stays in the language you wrote it in.

<a id="tool-versions"></a>

## Save tool versions

To use preview versions by default, follow stable releases of `chrono-pr` and pin `chrono-diagnostics`, run:

```sh
uvx --from copier==9.19.1 copier update --defaults --vcs-ref :current: \
  --answers-file .chrono-harness/template-answers.yml \
  -d tool_install_channels=preview \
  -d 'tool_versions={"chrono-pr":"stable","chrono-diagnostics":"v0.1.0"}'
mise run harness-setup
```

Commit the answers and generated files for other checkouts and CI. Each selected command accepts `stable`, `preview` or an exact release tag. A default of `pinned` uses the [fixed recipe](../.config/mise/conf.d/chrono-harness.toml). For a single install, run `CHRONO_TOOL_CHANNEL=preview mise run harness-setup`, substituting `stable` or an exact tag as needed. All selected tools must have a matching release. Run setup without the override to restore the saved policy. See installed versions with `mise current`. To disable a tool, set e.g. `disable_tools = ["http:chrono-cache"]` in mise's `[settings]` and run setup again.

## Rules, pull requests and local reports

Select upstream rules by ID in `.chrono-harness/rules.json`. Read them and the host additions in [CLAUDE.md](../CLAUDE.md). Use `mise exec -- chrono-pr pr-reminders` for local reminders and `mise exec -- chrono-pr pr-status --pr NUMBER --head-sha SHA` to query GitHub. The repository and default branch come from origin and the platform event or remote HEAD. Configure required checks and deadlines in `.chrono-harness/pr-policy.json`.

Create a GitHub issue to use the roadmap. The milestone workflow follows the default branch. Set a version in `.chrono-harness/release.json` to group issues by release.

If your project uses the runner to retain local reports, run the same Copier update with `-d local_check_retention=true`, run setup and commit the generated retention policy. To expire a successful full report, add e.g. `-d 'expire_local_check_slots=[".chrono-harness/state/collection/check.json"]'` with the registered report path. The default list is empty. Copy reports you need to keep to durable storage within the configured window.

<a id="project-files"></a>

## Register project files

[config.json](config.json) selects [FILEMAP.json](FILEMAP.json) in `registries.filemap`. Paths are relative to the repository root. Commit registrations alongside their files.

1. Add the path, owner, surface, cost and edges to `files`. Use `unmeasured` for unknown costs. A `test-execution` edge points to the test that covers the file.
2. Register the test's command, implementation language, owner and target project or script in [projects.json](projects.json). Put the operation IDs in the FILEMAP execution plan. For example, `test:setup-proof` verifies the setup source and compares its generated files byte for byte.
3. For proved programs, list the proof root and its operation in `verification.roots`. Use the README registration as an example for documentation.

Run `mise exec -- chrono-harness check` from the repository root. GitHub checks the PR merge commit or the push event's before and after commits. Check reports name missing file registrations.

### Installation CI

The template repository runs the `Harness setup` workflow. In a repository created from it, all jobs in that workflow are skipped by default, including runner selection and the result job. To enable installation checks, set the repository Actions variable `CHRONO_TEMPLATE_SETUP_CI` to `true` under **Settings → Secrets and variables → Actions → Variables**. Remove the variable to turn them off.

Existing copies can adopt this behavior by updating the `scope.if` condition in `.github/workflows/check.yml` and removing `Linux setup` from `required_checks` in `.chrono-harness/pr-policy.json`. Run `mise run harness-setup` to refresh the local PR configuration. Require `Linux setup` in the PR policy and branch protection only if the repository uses installation CI as a merge requirement.

When enabled, the `Linux setup` PR status reports the selected installation results. An ordinary documentation or application change runs no installation. Changes to the installation or host binding run on Ubuntu and macOS. Changes to Ubuntu’s registry snapshot or linker observation run on Ubuntu. A release tag and the first push to a target branch run both platforms. Ordinary feature branch pushes leave setup to the pull request.

To see which tests two registered commits select:

```bash
set -o pipefail
jq -n --arg base "$(git rev-parse HEAD^1)" --arg candidate "$(git rev-parse HEAD)" \
  '{config: ".chrono-harness/config.json", base: $base, candidate: $candidate}' | \
  mise exec -- chrono-judge-filemap endpoint-tests
```

Read the `tests` list and resolve each `level: error` in `findings`. The [verification guide](verification/README.md) records the setup files and their consumers.

<a id="rust-verus"></a>

## Verify a Rust project with Verus

The default check requires at least one proof of production code for each production project or script registered as Rust. Other languages use their registered test plans. Python 3 reads the selected project and FILEMAP declarations. The recipe supplies Verus.

1. Select an observable requirement and its boundary conditions. Add `requires` and `ensures` to the Rust function actually used by production. A Cargo project can use `#[cfg_attr(verus_keep_ghost, verus_spec(...))]`, import `vstd::prelude::*` only for Verus and register that cfg with Cargo's `unexpected_cfgs.check-cfg`.
2. Add a `tool: verus` action to the production unit. Use `verify.setup-source` for the version and argument conventions. Supply the project's proof root, output and dep-info path. Schedule output directory creation and verification in the unit's test execution plan.
3. In FILEMAP, register the production source with `surface: product`, `verification.role: program` and the actual proof roots and operation IDs. Set the production owner or add a `runtime-input` edge to the project. Connect the unit's test with `test-execution`.
4. Commit the candidate and run `mise exec -- chrono-harness check`. Read the Verus result, confirm the source binding and exercise a failing boundary before restoring it. Record the functions, contracts and external inputs covered in the PR. Use behavior checks for network, database and caller interactions.

<a id="dependency-updates"></a>

## Dependency updates

The template checks GitHub Actions daily against the repository's default branch. Enable **Allow auto-merge** on GitHub and require the PR checks for that branch to merge green Dependabot updates automatically. CI uses commit-pinned setup Actions for host preparation and PR reminders. Dependabot updates the bootstrap and PR Actions independently. Linux x86_64 and macOS arm64 verify the pinned binaries and exercise the configured channels for the other tools.

After committing the first setup, supply a YAML data file with a `dependabot_updates` list using native v2 fields such as `package-ecosystem`, `directory` or `directories` and `schedule`. To check weekly, set `schedule.interval` to `weekly`. Apply the complete list with:

```sh
uvx --from copier==9.19.1 copier update --defaults --vcs-ref :current: --answers-file .chrono-harness/template-answers.yml --data-file updates.yml
```

Set `dependabot_auto_merge: false` to merge dependency PRs manually, or `dependabot_updates: []` to disable scheduled updates. Review the generated Dependabot configuration, auto-merge workflow and template answers together. GitHub manages security updates in repository settings.
