<a id="绿色模板首次设置登记"></a>

# Verify first setup in a template repository

[简体中文](README.zh-CN.md) · [Template guide](../TEMPLATE.md)

## First install and downloads

Run `mise run harness-setup` at the root. The installer follows Copier's download and verification procedure. The template task uses the bootstrap selected in that installation to bind the host to its current origin and apply any local check retention policy.

Git tracks the sources, launchers and download recipes. The installer comes from [Distribution v0.1.15](https://github.com/chrono-harness/chrono-harness-distribution/releases/tag/v0.1.15). Each invocation of `launch.sh` needs access to GitHub Releases. It selects `template-host`, `ci-bootstrap`, the original observer or the Python extension for the platform from [template v0.1.34](https://github.com/chrono-harness/chrono-harness-template/releases/tag/v0.1.34). The shared `../installer/fetch.sh` uses curl to download a temporary file and shasum to check its SHA-256. A download or digest failure stops execution before the file can run or load. The caller removes the temporary file. Publish new platform assets before updating versions and digests. Keep old releases available to existing hosts.

## Files and responsibilities

The template owns the following inputs unless the table names another owner. Costs are unmeasured except where stated.

| Input | Producer and consumer | Operation |
| --- | --- | --- |
| `template_setup.rs` | One crate contains production decisions, independent boundary expectations and the generator | `check.sh` proves and compiles the crate. First setup uses the generated files. |
| `../setup.sh`, `setup_io.rs` | The launcher calls the platform Rust program. It reads mise, configuration, actual tools and pinned CI action outputs. | The setup task and acceptance workflow run `prepare-template` and optional retention. CI adds one installed-program digest check. |
| `../../.config/mise/conf.d/template-bootstrap.toml` | Generated from the same root using the mise platform and installer receipt or fixed recipe | Registers the setup task and supplies the selected digest. |
| `../check-template-host.sh`, `launch.sh`, `host_io.rs` | Rust reads the links, mise requests and PR config after setup | The acceptance workflow checks the template and derived hosts against GitHub and reads reminders. |
| `../ci/bootstrap.sh`, `launch.sh`, `ci_bootstrap.rs`, `ci_bootstrap_io.rs` | Rust reads the platform configuration, standalone profile, installed tools and target path types | CI installs the registered tools with no arguments. Local `--installed` links selected tools and runs generation when the links allow it. Platform downloads avoid a local build. |
| `test-bootstrap-path.sh` | Runs the hosted `../ci/bootstrap.sh` wrapper with a mock launcher and mise | `check.sh` compares the complete paths from two jobs and checks existing installations, Rust prerequisites, occupied targets and failed commands. |
| `../install-tools.sh`, `../installer/request.json`, `../installer/fetch.sh` | Two platform launch paths and a list of 21 tools use the Rust installer from Distribution | Setup selects a channel, verifies installed files and commits a version receipt. |
| `../../.config/mise/conf.d/chrono-harness.toml`, `selected-chrono-harness.toml` in that directory | Fixed tool versions and digests plus Copier's dynamic overrides | mise installs them and `template-bootstrap.toml` reads the platform digest. |
| `check.sh`, `proof_driver.rs`, `proof_io.rs` | The launcher verifies a platform release. Rust schedules the pinned tools, proof root and three tracked outputs. | The acceptance workflow proves the crate and compares bytes after first setup and host verification. |
| `link-observer/Cargo.toml`, `Cargo.lock`, `src/main.rs` | Pinned Rust inputs and Linux Verus registration and proof arguments | The acceptance job runs `check.sh --observe-linux DIR` to generate a report. |
| `link-observer/src/trace.rs`, `files.rs`, `process.rs`, `origin.rs` | The observer processes strace output, dependency files, link hops, child results and compiler provenance | It records the trace, dependency files, stdout, stderr, exit status and report under their established names. |
| `link-observer/src/policy.rs`, `tests.rs` | Production and Verus share escape decoding and selection rules. Rust tests mock external commands. | `template_setup.rs` verifies those functions. Ubuntu runs the contract tests before collection. |
| [Acceptance workflow](https://github.com/chrono-harness/chrono-harness-green-dependency-acceptance/blob/dev/.github/workflows/check.yml) | The dedicated acceptance repository pins the template commit, GitHub origin and default branch | Both platforms exercise first setup. Ubuntu collects link inputs for the proof. |

## Check the proof and generated files

After setup in the template checkout, run `sh .chrono-harness/verification/check.sh`. The proof root embeds three tracked files at compile time. The generator compares their bytes with fresh output. After changing the proof definition, use `--write` to regenerate the setup script, mise task and host check in that order.

The proof uses `template_setup.rs`, Verus `0.2026.12.06.d8ac11a`, vstd from that release and Rust `1.100.1`. The flags are `--no-cheating --no-external-by-default --compile --edition=2021`. Inspect Verus and comparison output directly. The two-platform `template-host` includes the proof driver. Verus checks the mode, first operation, stop on failure and subsequent ordering. The default mode proves then compares. The Linux observation mode runs Cargo tests and a build before starting the observer. All modes clean up their private directory on exit. Command replays on Ubuntu and macOS check arguments, working directory, streams, exit status, cleanup and partial output after interruption.

Ubuntu requests linker dependencies in the same compilation and uses strace from the runner image to record process launches and actual Rust compiler library opens. `observation.json` records the verified checkout, toolchain, target, original paths, symlink hops, digests and lengths. Inspect `observer.version` and `observer.executable` for the Rust observer. Older reports identify the interpreter in `python`. For [#151](https://github.com/chrono-harness/chrono-harness-template/issues/151), the `chrono-setup-linux-link` artifact keeps the raw trace, dependency files, commands, exits and streams for one day. A failed observation fails the step and preserves available output. Run the default check to verify generated files separately.

## Check installation and host identity

The acceptance workflow runs `sh .chrono-harness/setup.sh "$platform" "$BOOTSTRAP" "$BOOTSTRAP_PIN"` with the executable and recipe paths from the install action. Local setup passes only the platform. Both verify the actual executable before running it.

mise supplies the platform, quoted list of disabled tools, installation paths and fixed configuration. Receipts list Linux x64 then macOS arm64. The system SHA-256 tool computes the digest and `cmp` compares the full value including prefix and newline. Installed executables must stay stable during use. Temporary executables live in the private run directory. The Rust entry passes through failures from system commands, mise, `prepare-template` and retention scripts. Acceptance checks the bound result on success and the absence of a binding on failure.

From the checkout root the workflow runs `sh .chrono-harness/check-template-host.sh "$GITHUB_REPOSITORY" "$HOST_BRANCH" "$CHRONO_PR"`. The first two arguments come from the GitHub event. The third points to the program verified against the pinned action. `readlink -n` supplies target bytes. A suffix protects trailing newlines during command substitution. `mise ls --current --json http:chrono-pr` reports requested versions including missing installs, or an empty array when disabled or absent. jq decodes this and the host config and compares the repository and branch in the same compact JSON encoding.

The host build adds `--cfg template_host` to the same Verus root and flags. Rust compares the actual links, tool selection and host binding. Success exits 0. A link or binding mismatch exits 1. Failures reading selections or reminders, locating tools or parsing JSON preserve the command's diagnostics and exit value. Derived repositories use the same release URLs and digests. The template's dedicated acceptance job installs and proves a pinned commit.

`template_setup.rs` defines the generation and verification policy. The compiled `setup_io.rs` reads mise, checks the pinned program digest, prepares the host and handles optional retention and cleanup. The host build selects this execution path. Both platforms exercise argument and child-process behavior.

## Release and CI bootstrap

Check the project results and source artifact for the last commit of the stable PR. After merge, confirm the main push covering that commit passed. Tag the actual landing commit. The acceptance repository takes the full commit resolved from the tag. The Linux observer compares the request against the checkout's HEAD. A local invocation reads its current checkout.

The packaged CI launcher works in a fresh host without mise. It passes the original script path and arguments to the native program. Rust preserves the pinned mise download, SHA-256 check, declared link order and error exits. Local standalone `--installed` uses the linked `chrono-ci` and `chrono-harness` to generate workflows when both exist. Verus builds Linux x86_64 and macOS arm64 programs with `--cfg template_ci_bootstrap` on the same root. It verifies platform, mode, tool names, existing-target protection, selection and generation conditions. Compare downloads, command exits and actual file changes through the original launcher on both platforms.
