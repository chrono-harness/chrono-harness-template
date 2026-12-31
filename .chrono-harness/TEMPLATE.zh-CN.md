# 使用说明

[English](TEMPLATE.md)

在仓库根目录运行 `mise trust` 和 `mise run harness-setup`。首装和重装都按[安装请求](installer/request.json)逐项选版，默认选择每个已选 Chrono 命令的最新公开正式版，并校验当前平台的 SHA-256。Rust 和 Verus 使用模板登记的配套版本。安装成功后取得的版本和 Linux、macOS SHA-256 存在 `.chrono-harness/state/tool-selection/versions.toml`。检出中的 `.config/mise/conf.d/selected-chrono-harness.toml` 为 mise 提供对应的下载地址。读取 GitHub 分页失败时，安装器退出并保留上次成功的选版。

安装、CI 和验证时需要能访问 GitHub Releases。启动器用 `curl` 下载 Linux x86_64 或 macOS arm64 对应的程序，使用 `shasum` 核对固定的 SHA-256，通过后才运行，退出时清理临时文件。编译生成的程序和库不得提交到 Git。

<a id="skills"></a>

## 生成和核对技能

新仓默认选择 `skills`，同时启用 Rust 契约、Verus 和登记工具。安装时只准备工具，不创建策略，也不接管已有技能或更改指南订阅。

用 `mise exec -- chrono-skills --version` 核对工具是否可用。按[编写示例](https://github.com/chrono-harness/chrono-harness-skills/tree/v0.1.0/examples/review)准备可信的 `policy.rs` 和 `SKILL.in.md`。将下面的 `path/to/skill` 换成它们所在的目录。只有在 `SKILL.md` 由该工具维护时才执行生成。

```sh
mise exec -- chrono-skills generate path/to/skill
mise exec -- chrono-skills check path/to/skill
```

两个命令都会重新运行 Verus。生成成功时替换目标文件。核对命令只读，内容逐字节相同返回 0，文件缺失或不同返回 1，执行出错返回 2。证明覆盖写入策略的判断。提示词是否易懂、用户是否授权以及代理实际如何执行，需要另行核实。

要在本项目停用工具，在[项目配方](../.config/mise/conf.d/chrono-harness.toml)的 `[settings]` 下找到已有的 `disable_tools` 数组，追加 `"http:chrono-skills"`，保留其余选项。原来为空时，这一行为 `disable_tools = ["http:chrono-skills"]`。提交更改后重新安装。

```sh
mise run harness-setup
mise ls --current --json http:chrono-skills
```

停用后查询返回 `[]`，其他项目仍可使用共享安装。重新启用时只移除这一项并重装。若原来保存的 Copier 组件列表未选 `skills`，更新时会保留该选择。在 Copier 中选择该组件须启用 `rust_contracts: true`。

## 为本地操作分配临时目录

新项目默认不选任何操作。要启用，先提交首次安装结果，在 [projects.json](projects.json) 中为一个可信动作登记唯一的操作 ID。在干净的检出中将下方的 `audit.download` 换成该 ID。

```sh
uvx --from copier==9.19.1 copier update --defaults --vcs-ref :current: \
  --answers-file .chrono-harness/template-answers.yml \
  -d 'worktree_operations=["audit.download"]'
```

检查答案、[清理策略](cleanup.json)、两平台配置和[生成的说明](USAGE.md)，保留已有检查、工具选择和分支绑定。提交后在可信主检出运行 `mise run harness-setup`。Worktree 命令和[维护程序](maintenance-worker.toml) 均需 v0.2.2 或更高版本。

如果 Worktree 报告 `enrolled policy changed`，核对已提交的变动，确认新目录尚未使用。在主检出运行 `mise exec -- chrono-worktree migrate --path "$PWD"`，采用本检出自己的策略。

按生成说明运行 `chrono-worktree use`，不要给动作传入凭据。仅当 `CHRONO_ARTIFACT_DIRECTORY` 非空且与 `TMPDIR` 一致时写入临时副本。等待读者退出，另存结果，核对进程退出码并确认 use 报告中的 `artifact_directory.handoff.status` 为 `finished`。

原定时服务对成功目录至少保留六小时，失败或中断后保留 24 小时。关闭前先停止新任务，确认维护已处理完分配目录和元数据，再用 `-d 'worktree_operations=[]'` 重新更新。

### 保存各工具的版本选择

首次准备完成后，在干净的 Git 工作区运行 Copier 更新。下面的命令把仓库默认值设为最新测试版，让 `chrono-pr` 跟随最新正式版，并把 `chrono-diagnostics` 固定到 `v0.1.0`。其余已选工具跟随仓库默认值。

```sh
uvx --from copier==9.19.1 copier update --defaults --vcs-ref :current: \
  --answers-file .chrono-harness/template-answers.yml \
  -d tool_install_channels=preview \
  -d 'tool_versions={"chrono-pr":"stable","chrono-diagnostics":"v0.1.0"}'
mise run harness-setup
```

把 Copier 更新的答案和生成文件一并提交，让其他检出使用相同的选版策略。`tool_versions` 的键是工具命令名，每个值都可以是 `stable`、`preview` 或精确的发行标签。`tool_install_channels` 还支持 `pinned`，用来读取仓库的固定配方。[固定配方](../.config/mise/conf.d/chrono-harness.toml)

要临时让全部已选组织工具跟随最新测试版，在仓库根目录运行 `CHRONO_TOOL_CHANNEL=preview mise run harness-setup`。下次运行普通的 `mise run harness-setup` 会再次采用保存的逐工具选择和仓库默认值。`CHRONO_TOOL_CHANNEL` 也接受 `stable` 或完整标签；每个已选工具都须提供对应发行。用 `mise current` 查看实际安装的版本。

在 mise 配置的 `[settings]` 中设置 `disable_tools = ["http:chrono-cache"]` 可停用对应工具，再次运行安装即生效。

首次准备宿主使用 Git、mise 和系统命令。模板会从 origin 识别 GitHub 仓库及其默认分支，再用本次核验过的 `chrono-host-bootstrap` 执行 `prepare-template`。若用户禁用该工具，首次准备仍会从随附配方临时安装一份，校验摘要并在用完后删除。

本仓默认接纳全部上游规则，可在 `.chrono-harness/rules.json` 按 ID 选择。安装后即可从根 [CLAUDE.md](../CLAUDE.md) 阅读本仓选中的规则与追加说明。

用 `mise exec -- chrono-pr pr-reminders` 查看本地提醒，再运行 `mise exec -- chrono-pr pr-status --pr NUMBER --head-sha SHA` 查询 GitHub。

chrono-pr 的仓库和目标分支来自 origin。平台提供的事件或 Git 远端 HEAD 决定默认分支。PR 查询的必需检查与时限可在 `.chrono-harness/pr-policy.json` 配置。

新建 GitHub Issue 即可使用随仓路线图。默认的 Issue 和里程碑工作流跟随本仓默认分支；登记 `.chrono-harness/release.json` 的 `version` 后，路线图可按该版本归集事项。

本地检查使用 runner 保管原件的仓库，可在首次 setup 并提交宿主配置后，从仓库根目录运行以下命令。选装后再次运行 `mise run harness-setup`，将生成的宿主保留策略提交到仓库。

```sh
uvx --from copier==9.19.1 copier update --defaults --vcs-ref :current: --answers-file .chrono-harness/template-answers.yml -d local_check_retention=true
```

若最后一次成功的本地完整检查报告也应到期，在同一条命令加上 `-d 'expire_local_check_slots=[".chrono-harness/state/collection/check.json"]'`，将示例路径换成本仓登记的实际报告路径。默认列表为空。需要长期使用的结果应在窗口内转入持久存储。

## 添加业务文件

宿主的 [config.json](config.json) 在 `registries.filemap` 选定 [FILEMAP.json](FILEMAP.json)。路径从仓库根目录算起。登记随对应的源码和测试一并提交。

1. 在 FILEMAP 的 `files` 添加实际路径、`owner`、`surface`、`cost` 和 `edges`。成本未测时可以引用 `unmeasured`。已有测试覆盖该文件时，写一条 `test-execution` 边并指向该测试的 ID。
2. 新测试的命令、实现语言、负责方及相应的被测项目或脚本登记在 [projects.json](projects.json)。在 FILEMAP 的 `execution_plans` 填入该测试要执行的操作 ID。模板中的 `test:rust-proof-policy-tests` 让已安装的登记判官核对实际生效的项目和 FILEMAP 声明。
3. 对需要证明的程序，在 `verification.roots` 填入会编译该文件的证明根及其操作。普通文档可以按 README 的数据登记作例子。

从仓库根目录运行 `mise exec -- chrono-harness check` 执行登记的检查。GitHub 上的 `check` 作业使用 PR 的合并提交，或 push 事件的前后提交。若文件漏登，打开该次运行的检查报告，按报错的路径补全登记。

### 安装 CI

绿色模板专用验收仓验证 Ubuntu 与 macOS 的首次安装。已采用旧模板安装工作流的宿主可删除该工作流，并从本仓 PR 配置和分支保护中移除对应安装检查。[安装验收仓](https://github.com/chrono-harness/chrono-harness-green-dependency-acceptance)

在已经包含登记的两次提交间，维护者可以查询应执行的测试。以下命令读取当前提交和它的第一父提交。

```bash
set -o pipefail
jq -n --arg base "$(git rev-parse HEAD^1)" --arg candidate "$(git rev-parse HEAD)" \
  '{config: ".chrono-harness/config.json", base: $base, candidate: $candidate}' | \
  mise exec -- chrono-judge-filemap endpoint-tests
```

输出的 `tests` 是本次选中的测试。查看 `findings` 中每个 `level: error` 的路径并修正登记。首次设置的现有文件及其使用方见[验证说明](verification/README.md)。

<a id="rust-verus"></a>

## Rust 项目使用 Verus

绿色模板启用 Copier 的 `rust_contracts` 选项。项目或源码登记发生变化时，正常检查用已安装的登记判官执行 `rust-contracts .chrono-harness/config.json`，核对全部已登记的生产单元，包含混合语言项目和脚本使用的 Rust 源码。运行 `mise exec -- chrono-judge-registration filemap .chrono-harness/FILEMAP.json` 可查看合并分片后的文件登记。

模板自己的[证明根](verification/template_setup.rs) 使用已有的 `rust-proof-policy` 单元。计划先运行 `validate.rust-proofs`，再运行 `verify.template-setup`。修改 Rust 模块或三个编译时嵌入的投影文件之一，都会选中该计划。可在编译依赖回执里核对这些输入。[安装验收](verification/README.zh-CN.md) 还会重新生成投影并逐字节比较。

1. 从产品规范中选定可观察结果和边界条件。在实际判断的生产函数上用 `verus! { ... }` 或 `#[cfg_attr(verus_keep_ghost, verus_spec(...))]` 写后置条件。函数只负责外部 I/O 或协议转换时，在声明紧邻的上一行写 `// verus-boundary <sha256> <理由>`，说明实际边界。诊断提供函数的 token 摘要。摘要变化时重新核对该函数的行为。
2. 在所属单元中登记 Verus 操作，使用 `--no-cheating`、`--no-external-by-default`、完整证明根和编译输出合同。在 FILEMAP 为生产源码登记 `product` 表面、所属单元或 runtime-input 边，以及相应的 `verification.roots`。让所属测试计划调度每个根。
3. 在该单元新增操作，工具为 `chrono-judge-registration`，参数为 `["rust-contracts", ".chrono-harness/config.json", "UNIT"]`，其中 `UNIT` 填写项目或脚本 ID。将操作纳入所属测试计划，并从每个生产源码登记 test-execution 边到该计划。新增登记分片时，把分片连到模板的 `test:rust-proof-policy-tests` 计划，使登记变化时核对全仓。
4. 提交候选后运行 `mise exec -- chrono-harness check`。漏写契约会报告文件、行号、函数，漏调度证明会报告单元和证明操作。查看 Verus 原始结果及编译器的源码绑定，并用行为测试验收真实 I/O 边界。

模板维护者在专用双平台验收作业中，对固定的模板提交验证 setup 生成器及安装使用的 shell 和 mise 投影。[模板维护验证](verification/README.md)

## 依赖更新

从绿色按钮新建的仓库每天检查 GitHub Actions，并将更新目标设为仓库当前的默认分支。在 GitHub 仓库设置中开启 **Allow auto-merge**，并为该分支指定实际 PR 状态检查为必需，Dependabot PR 便会在检查通过后自动合并。


在新仓运行首次 `mise run harness-setup`，提交生成的仓库和分支设置，再调整依赖更新。Copier 的 `dependabot_updates` 接受原生 v2 更新列表。每项使用 `package-ecosystem`、`directory` 或 `directories` 和 `schedule`；例如将现有 `schedule.interval` 从 `daily` 改为 `weekly`。将你要采用的完整列表写入一个 YAML 数据文件，顶层字段为 `dependabot_updates`，然后运行：

```sh
uvx --from copier==9.19.1 copier update --defaults --vcs-ref :current: --answers-file .chrono-harness/template-answers.yml --data-file updates.yml
```

要保留依赖更新 PR 并手动合并，在数据文件中设置 `dependabot_auto_merge: false`。要停用定期版本更新，设置 `dependabot_updates: []`。检查并提交生成的 `.github/dependabot.yml`、`.github/workflows/dependabot-auto-merge.yml` 和模板答案的变更。GitHub 的安全更新可在仓库设置中单独管理。

<a id="language"></a>

## 切换项目语言

首次设置后提交生成的配置。在干净的工作区运行以下命令，切换指南、规则和 GitHub 表单。

```sh
uvx --from copier==9.19.1 copier update --defaults --vcs-ref :current: --answers-file .chrono-harness/template-answers.yml -d language=zh-CN
mise run harness-setup
```

用 `-d language=en` 切回英文。将更新后的答案及生成文件一起提交。下次更新会读取保存的语言。项目自行编写的文字沿用原文。
