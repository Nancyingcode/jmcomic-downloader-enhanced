# 项目规则：jmcomic-downloader-enhanced

> 本文件是 `Nancyingcode/jmcomic-downloader-enhanced` 的分支与协作规则，改编自 `ok-wuthering-waves` 的个人 Fork 分支工作流，映射到本仓库的 `main` / `enhanced` 分支模型。

## 仓库与远程

- `origin`：`git@github.com:Nancyingcode/jmcomic-downloader-enhanced.git`（个人 Fork）
- `upstream`：`lanyeeee/jmcomic-downloader`（上游项目）；上游 PR 目标分支以 README 约定为准，当前为 `develop`
- 开始修改前检查：`git branch --show-current`、`git status --short`、`git remote -v`；不得覆盖未提交的用户修改
- 切换分支或 worktree 后重新确认当前分支与对应规范

## 长期分支

| 分支 | 定位 | 约束 |
| --- | --- | --- |
| `main` | 与上游保持同步的干净基线 | 不直接提交个人定制、临时修复或本地配置，只接收上游已合并内容 |
| `enhanced` | 个人自用功能与定制版本的长期集成分支（默认开发分支） | 可包含个人功能，以及需要提前使用的上游修复 |

- 不把 `enhanced` 合入 `main`
- 个人提交（例如 `perf: optimize frontend build time`）只留在 `enhanced`，不进入 `main`

## 临时分支命名

| 类型 | 命名 | 创建基线 | 目标 |
| --- | --- | --- | --- |
| 上游修复 | `fix/upstream/<slug>` | 最新且干净的 `main` | 向 `lanyeeee/jmcomic-downloader` 提 PR |
| 上游功能 | `feat/upstream/<slug>` | 最新且干净的 `main` | 向 `lanyeeee/jmcomic-downloader` 提 PR |
| 自用修复 | `fix/enhanced/<slug>` | `enhanced` | 合回 `enhanced` |
| 自用功能 | `feat/enhanced/<slug>` | `enhanced` | 合回 `enhanced` |

- 分支用途不明确且会影响修改位置时，先澄清是“准备向上游贡献”还是“仅自用”；可先只读分析，不要仅凭当前分支猜测
- 当前处于 detached HEAD、基线分支被其他 worktree 使用，或工作区有未提交改动时，先检查并选择不覆盖已有工作的方式，不强制切换或清理
- 已在符合用途的分支中工作时不必重复创建分支

## 合并与同步

- `fix/upstream/*`、`feat/upstream/*`：以原项目默认/目标分支为 PR base（本仓库当前为 `develop`），以功能分支为 head；创建 PR 前核实上游实际目标分支
- 上游贡献分支可按需提前合入 `enhanced`，但不得把 `enhanced` 的改动反向带入上游贡献分支
- `fix/enhanced/*`、`feat/enhanced/*`：完成验证后合回 `enhanced`，不直接向上游提交自用定制
- 上游合并 PR 后，先同步本地 `main`，再合入 `enhanced`
- 未获用户明确授权，不执行 `git push`、创建 PR、合并 PR、强推、硬重置、删除分支或丢弃用户修改；已有清晰授权的同一操作不重复询问
- `main` 无法快进时停止并检查历史，不通过 `reset --hard` 或强推绕过

## 从 enhanced 提取上游贡献

- 先从更新后的 `main` 新建 `fix/upstream/<slug>` 或 `feat/upstream/<slug>`
- 优先用 `git cherry-pick <commit>` 挑选明确、独立的提交；提交混杂其他个人改动时先拆分或重排
- 检查对个人配置、私有功能和其他提交的依赖，在上游基线上重新构建、测试
- 提 PR 前检查 `git diff upstream/<目标分支>...HEAD` 与 `git log upstream/<目标分支>..HEAD`，确保范围只包含本次贡献

## 代码修改与交付检查

- 一个分支聚焦一个明确需求，提交保持原子化
- 提交信息使用中文（沿用仓库习惯，如 `fix:`、`feat:`、`build:` 前缀）
- 修改前确认当前分支和预期目标；不要把 `enhanced` 的专有配置或功能带进上游 PR
- 按当前分支的项目规范与配置执行适用的 typecheck / lint / test / build：前端 `pnpm build`，Rust `cargo check`；发布构建需启用 `custom-protocol` 特性（`pnpm tauri build` 或 `cargo build --release --features custom-protocol`）
- 完成任务后简要说明当前分支、改动摘要、验证结果，以及建议的合并/PR 目标；未运行的检查如实说明
