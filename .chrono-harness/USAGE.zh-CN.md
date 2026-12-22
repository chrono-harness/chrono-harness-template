# 本仓工具入口

[模板设置](TEMPLATE.zh-CN.md) · [中文规则原文](https://github.com/chrono-harness/chrono-harness-instructions/blob/c614b7dd001c307d78724ae830887942d8ea1264/rules.json) · [来源说明](licenses/methodology-attribution.zh-CN.md) · [中文规范](../spec/catalog.zh-CN.json)

[English](USAGE.md)

组件的用途、开发仓库和示例见 [Chrono Harness 用户与开发者入口](https://github.com/chrono-harness/chrono-harness-main)。

首次设置时从 origin 绑定仓库和默认分支。本仓选装 `cache`、`ci`、`diagnostics`、`distribution`、`harness`、`host-bootstrap`、`host-release`、`inputs`、`instructions`、`judge-ci`、`judge-cost`、`judge-filemap`、`judge-mixed`、`judge-projects`、`registration`、`judge-routes`、`judge-workflow`、`pr`、`test-git`、`worktree`、`verus`。

[组织协作规范](https://github.com/chrono-harness/chrono-harness-instructions/blob/dev/docs/contributing.md)

## 安装与选版

首次检出运行 `mise trust` 和 `mise run harness-setup`。普通安装默认选择各个已选 Chrono 命令的最新公开正式版。在[模板答案](template-answers.yml)的 `tool_versions` 中可为每项指定通道或精确标签。单次覆盖用 `CHRONO_TOOL_CHANNEL=preview mise run harness-setup`，也可将 `preview` 换成 `stable` 或完整的 `v` 标签。再次运行普通安装即可恢复保存的选择。

本地安装校验所选 Host Bootstrap，绑定仓库，再由 `ci/bootstrap.sh --installed` 链接已安装工具。[GitHub 检查](../.github/workflows/file-checks.yml) 无参调用 [ci/bootstrap.sh](ci/bootstrap.sh)，在全新检出中由 mise 使用[固定配方](../.config/mise/conf.d/chrono-harness.toml)。Action 单独通过依赖更新 PR 升级。

安装器查询 GitHub 发行时沿用显式 CI 凭据或本机 `gh` 的 github.com 登录。可运行 `gh auth status --hostname github.com` 核对。没有凭据时，公开查询共用 GitHub 的匿名配额。请勿把令牌写入模板答案或版本文件。

## 规则和维护

刷新根指南使用 `mise run harness-setup`。`.chrono-harness/rules.json` 可用 `all` 配合 `exclude`，或 `only` 配合 `include` 逐项选择规则 ID，`off` 关闭继承。

主检出的安装流程用已提交的 Worktree 配方安装用户定时服务，每 7200 秒维护一次。CI 和关联检出跳过安装。新生成的维护配置先提交，再运行安装。受管检出连续空闲满 21600 秒且满足处置条件后，先在本地 `retained/` 分支保全，再移除。活跃或不确定的工作留在原处。

安装时设置 `CHRONO_WORKTREE_TIMER=off` 可跳过定时安装。停用已有服务时，在主检出运行 `mise exec -- chrono-worktree host-maintenance-uninstall --host-root . --label-prefix chrono.worktree`，以后安装时继续设置该变量。

跨库维护需要选用支持 `--scope` 的 Worktree 安装器和定时程序。在可信主检出运行 `CHRONO_WORKTREE_SCOPE=/absolute/scope.json mise run harness-setup`。范围文件由本机维护人员保管。首次安装未指定范围时只维护当前克隆。

先用 `{"schema":"chrono-worktree-scope/v1","roots":["/work/projects"],"owners":[]}` 替换示例路径做只读盘点。要授权维护，请[逐一登记可信主检出](https://github.com/chrono-harness/chrono-harness-worktree#readme)，并将关联树所在位置纳入范围。核对 `maintenance_scope`、错误和各仓原始回执。更改范围或退回单仓前先卸载已有服务。

自管检查的宿主保留已有工作树配置和清理策略。启用定时器前，提交宿主配置 `.chrono-harness/config.json`。将 [worktree.json](worktree.json) 的 `automatic_cleanup` 指向 `.chrono-harness/cleanup.json`，登记策略和安装文件，按本仓产物声明核对 [cleanup.json](cleanup.json) 中的路径。保留已有的恢复和保管规则。

如需同时移除受管策略和安装文件，先交接未完成工作，再用 `-d worktree_maintenance=false` 更新 Copier。

## 拉取请求与语言

需要查询指定 PR 时，运行 `mise exec -- chrono-pr pr-status --pr NUMBER --head-sha SHA`。有相关本地提醒时，PR 命令会在标准错误流中附上一行提示。

要切换项目语言，在干净的工作区运行以下命令选择英文或简体中文。将生成文件和答案一起提交。

```sh
uvx --from copier==9.19.1 copier update --vcs-ref :current: --answers-file .chrono-harness/template-answers.yml --skip-answered --ask language
```

## Verus 能启动，Z3 却无法运行

模板支持固定 Verus 发行包随附的 Z3 求解器。即使系统无法加载 Z3，`verus --version` 也可能成功。Linux x86_64 上，Verus `0.2026.12.06.d8ac11a` 随附的 Z3 需要 glibc 提供 `GLIBC_2.38`，libstdc++ 提供 `GLIBCXX_3.4.32`。本机和 CI 运行环境都要满足这些要求。

查看本项目失败的 Verus 操作的原始 `stderr`。如果加载器报告 Z3 缺少运行库，请换用提供这些库的兼容系统镜像。模板不支持自定义求解器路径。保留环境隔离和固定的发行包。

用相同源码重跑同一检查，确认该项证明实际执行、通过且验证了预期项目。跳过操作或验证数为零都不能证明已经恢复。

<a id="rust-contracts"></a>

## Rust 生产函数契约

在应用实际调用的函数上用 `ensures` 写明业务要求及边界输入的结果。外部边界函数声明前紧邻一行 `// verus-boundary <sha256> <理由>`。摘要取自源码检查诊断，理由写明行为测试覆盖的外部操作。

在 FILEMAP 中为生产源码登记证明根与操作，在所属测试计划中调度同时带 `--no-cheating` 和 `--no-external-by-default` 的 Verus 操作。登记判官核对函数与计划，Verus 验证后置条件。

接入 Rust 单元时，在所属测试计划加入操作，工具为 `chrono-judge-registration`，参数为 `["rust-contracts", ".chrono-harness/config.json", "UNIT"]`。将 `UNIT` 换成生产项目或脚本 ID，并以 test-execution 边把生产源码连到该计划。首次采用和变更项目或源码登记时，调度参数为 `["rust-contracts", ".chrono-harness/config.json"]` 的全仓操作。使用自定义检查的宿主在自己的登记中完成接入。本地和 CI 使用本仓正式检查入口。

## 处理设置错误

- 遇到 `Unsupported installation platform` 时，请使用 Linux x86_64 或 macOS arm64。
- 下载失败时检查网络和 GitHub 限额。摘要不符时停止使用该文件。核对发行版本、平台与固定摘要后，重新运行安装命令。
- 遇到宿主绑定错误时，检查 origin 和远端默认分支。核实 `AGENTS.md` 是指向 `CLAUDE.md` 的相对符号链接。修复后重新运行安装，再查看[宿主验证](verification/README.zh-CN.md)。
- 若检查报告文件漏登，按报告路径修复 FILEMAP，再提交并运行 `mise exec -- chrono-harness check`。

## 工具与文档

<a id="保存各工具的版本选择"></a>

[保存各工具的版本选择](TEMPLATE.zh-CN.md#tool-versions)

<a id="添加业务文件"></a>

[添加业务文件](TEMPLATE.zh-CN.md#project-files)

<a id="rust-verus"></a>

[Rust 与 Verus](TEMPLATE.zh-CN.md#rust-verus)

<a id="依赖更新"></a>

[依赖更新](TEMPLATE.zh-CN.md#dependency-updates)
