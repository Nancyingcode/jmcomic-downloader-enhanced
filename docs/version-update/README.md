# JM 下载器 · enhanced 版本体系、更新与推送设计

> 视觉方向：暖纸阅览室（Warm Paper Reading Room） · 上游基线：v0.18.0（enhanced）
>
> 状态：方案已按 `v0.18.0-enhanced.4` 落地实现。本文档保留原始设计与验收记录，实现摘要见文末「落地记录」。

## 交付物

| 文件 | 内容 |
| --- | --- |
| `docs/version-update/README.md` | 本方案文档 |
| `docs/version-update/visuals/05-version-plan.png` | enhanced 自有版本体系：版本号读法、单一版本源、时间线、递增规则与通道（1600×1000） |
| `docs/version-update/visuals/06-update-center.png` | 更新中心：发现新版本、版本对比、更新说明、安装包选择（1600×1000） |
| `docs/version-update/visuals/07-install-push.png` | 安装交接与推送触达：下载完成、签名与 SHA256 校验通过、退出并安装、就绪 Toast（1600×1000） |
| `docs/version-update/visuals/08-update-settings.png` | 更新设置与推送矩阵：通道与开关、触达矩阵、发布链路、`latest.json` 示意（1600×1000） |
| `docs/version-update/mockups/` | HTML/CSS 视觉稿源文件（共享 `app.css`），修改后可重新出图 |

设计图编号 05–08 延续现有视觉升级的 01–04。图中版本、日期、体积、耗时、任务数均为示意数据，不代表真实发布记录。

## 1. 结论

1. enhanced 使用独立版本线 `0.18.0-enhanced.N`：上游基线 + 私有线标识 + 迭代号。下一版规划为 `v0.18.0-enhanced.4`。
2. 版本只有一个事实源：规划新增 `enhanced-version.json`，由发布脚本派生标签、`tauri.conf.json` 版本、安装包命名、更新清单和关于页/更新中心显示，不再手改多处。
3. 更新中心是应用内唯一的版本发现、下载与安装入口，入口位于自绘标题栏的更新图标；更新弹窗不遮挡标题栏，发现与下载状态始终可见。
4. 「推送」首期是拉取式应用内触达，不引入服务端推送：后台检查发现新版本只点亮顶栏并写消息中心；安装包就绪后弹一次 Toast；下载/校验失败与安装完成按矩阵记录。
5. 默认只接收 stable 通道；beta 预发布需要手动开启。首期自动安装仅覆盖 Windows x64 的 NSIS 安装版，便携版走手动替换。
6. 安全边界：安装包必须通过更新签名验证并核对 `SHA256SUMS` 后才允许安装；清单只来自个人 Fork 仓库，不读取上游 Latest Release，不上报设备信息。

## 2. 现状基线（只读核对）

- 当前分支 `enhanced`，HEAD `581f7dc`；已有标签 `v0.18.0-enhanced.1`、`.2`、`.3`，以及上游同步标签 `v0.18.0`。当前 HEAD 在 `.3` 之后已合并「库存加载优化」「登录取消超时」，规划随 `.4` 发布。
- `src-tauri/tauri.conf.json` 当前版本 `0.18.0`；`package.json` 与 `src-tauri/Cargo.toml` 的版本仍是 `0.1.0`。`Publish.yml` 用 `jq` 从 `tauri.conf.json` 读取版本；`ImmersiveTitlebar.vue` / `AboutDialog.vue` 通过 Tauri `getVersion()` 取版本，顶栏展示时去掉修订号得到 `v0.18`。
- `.github/workflows/Publish.yml` 由 `v*` 标签或手动触发，使用 `tauri-action` 构建 Windows / Linux / macOS，上传安装包并创建草稿 Release。目前没有更新清单、签名、更新检查或应用内安装逻辑。
- `src-tauri/Cargo.toml` 未引入 updater 相关依赖，`src-tauri/capabilities/default.json` 只有窗口、opener、dialog 等权限。
- 可复用的现有基础：`MessageCenterDialog.vue` 与 `stores/messageCenter.ts` 的消息/未读/去重能力、`ImmersiveTitlebar.vue` 的图标按钮位、`SettingsDialog.vue` 的分段设置页，以及 `docs/visual-upgrade` 的暖纸阅览室 Token。

以上只用于对齐现状；本轮未修改这些文件。

## 3. enhanced 版本体系

### 3.1 版本号格式

`v<上游基线>-enhanced.<迭代号>`，可选预发布后缀 `-beta.<预发布序号>`。

| 段 | 示例 | 含义 | 变化时机 |
| --- | --- | --- | --- |
| 上游基线 | `0.18.0` | 当前同步的上游版本 | 同步上游新版本并合入 enhanced 时更新 |
| 私有线标识 | `enhanced` | 标识个人 Fork 版本线 | 固定 |
| 迭代号 | `4` | 面向用户的 enhanced 发布序号，正整数 | 每次自用发布 +1 |
| 预发布后缀（可选） | `beta.1` | 仅 beta 通道可见 | 预发布递增；首期可不启用 |

Git 标签和界面展示带 `v` 前缀，更新清单 `version` 与构建配置文件不带 `v`。

### 3.2 版本排序与关键边界

- SemVer 把 `-enhanced.N` 当作预发布：`0.18.0-enhanced.4` 在数值上小于同基线上游正式版 `0.18.0`。因此更新检查只比较 enhanced 通道自己的清单，不直接读取上游仓库的 Latest Release，也不与上游正式版混排。
- 同一基线按整数比较迭代号：`0.18.0-enhanced.5 > 0.18.0-enhanced.4`，避免字符串排序导致 `.12` 与 `.4` 顺序颠倒。
- 基线抬高后迭代号归 1：`0.19.0-enhanced.1 > 0.18.0-enhanced.12`。
- 预发布排序遵循 SemVer：`0.18.0-enhanced.5-beta.1 < 0.18.0-enhanced.5`；beta 不进入 stable 清单。

### 3.3 单一版本源

规划新增仓库根目录 `enhanced-version.json`（stable 形态）：

```json
{
  "base": "0.18.0",
  "revision": 4,
  "channel": "stable"
}
```

启用 beta 时允许可选 `prerelease` 字段（如 `beta.1`），只在 beta 清单使用；首期默认不启用。其余产物全部由脚本/CI 派生：

| 派生项 | 示例 |
| --- | --- |
| Git 标签 | `v0.18.0-enhanced.4` |
| 构建时注入 `tauri.conf.json` | `version: 0.18.0-enhanced.4`，`getVersion()` 返回完整版本 |
| 关于页 / 更新中心 | `v0.18.0-enhanced.4`；顶栏折叠为 `v0.18` + `ENHANCED` 徽标 |
| Windows 安装包 | `jmcomic-downloader_0.18.0-enhanced.4_windows_x64.exe` |
| Windows 便携版 | `jmcomic-downloader_0.18.0-enhanced.4_windows_x64_portable.zip` |
| 更新清单 | `latest.json`（`version` 字段不带 `v`）；另附 `SHA256SUMS.txt` |

`package.json` 与 `Cargo.toml` 不再作为版本依据，构建前只注入实际被 `getVersion()` 和打包读取的配置，减少手改漂移。

### 3.4 递增规则

| 场景 | 版本动作 | 示例 |
| --- | --- | --- |
| 自用功能 / 修复 / 优化发布 | 迭代号 +1 | `0.18.0-enhanced.4` → `.5` |
| 同步上游新版本并合入 enhanced | 基线更新，迭代号归 1 | `0.19.0-enhanced.1` |
| 实验分支 / 未发布提交 | 不占号、不打 tag | `feat/enhanced/*` 或本地 WIP |
| 预发布尝鲜（可选） | beta 后缀递增 | `0.18.0-enhanced.5-beta.1` → `beta.2` |
| 已发布版本有问题 | 向前发布更高迭代号，不重发同号 | `.4` 有问题 → 发布 `.5` 并撤回清单 |

### 3.5 发布通道

- **stable（默认）**：全部 `enhanced.N` 正式自用版本，应用默认只检查该通道。清单为 `latest.json`。
- **beta（可选）**：`enhanced.N-beta.M` 预发布，需在设置中显式切换后才参与检查；清单与 stable 分离（规划 `latest-beta.json`），不混入稳定通道，不进入默认更新源。

### 3.6 CI 版本守卫

1. 发布 workflow 只处理 enhanced 标签；上游镜像 `main` 不产生 enhanced 发布。
2. 校验标签与 `enhanced-version.json` 计算值一致、修订号为整数、标签未被复用。
3. 与上一个 enhanced 正式标签比较：基线相同时迭代号必须更大；基线增大时允许迭代号归 1，拒绝倒退。
4. 构建必须启用 `custom-protocol`，产物中的 `getVersion()` 必须等于计算版本。
5. 不一致则终止发布并保留日志，不更新清单。

## 4. 更新中心

### 4.1 入口与信息架构

- 入口：顶栏图标（位于消息铃铛旁，沿用 32px 图标按钮样式）与设置中的「检查更新」按钮。无更新时保持普通图标可手动检查；发现更新或安装包就绪时变为浅橙底 + 橙色提示点。
- 弹窗结构（视觉稿 06 / 07）：标题区（版本源、通道切换、关闭）→ 版本提示卡（当前版本 → 最新版本、发布日期、新增/修复/优化计数；或就绪状态与包体信息）→ 更新内容（新增/修复/优化三列，链接到 GitHub 完整说明）→ 安装包选择（NSIS 安装版推荐、便携版 ZIP）→ 安全提示 → 底部（自动检查开关、上次检查、稍后提醒、主按钮）。
- 遮罩只覆盖工作区，不覆盖自绘标题栏；因此更新状态在弹窗打开时仍可见。06 图状态为「发现新版本」（`.3 → .4`），07 图状态为「已下载且校验通过、等待退出并安装」。

### 4.2 更新状态

| 状态 | 触发 | 更新中心表现 | 顶栏 |
| --- | --- | --- | --- |
| `idle` / `checking` | 尚未检查 / 请求清单中 | 可用「检查更新」；手动检查显示加载态 | 普通图标，可带轻量检查指示 |
| `up-to-date` | 当前版本不旧于清单 | 显示当前版本、通道、上次检查；主按钮「重新检查」 | 普通 |
| `available` | 发现更高版本 | 版本对比、更新内容、安装包选择；主按钮「下载并安装 vX」；可稍后提醒或跳过此版本 | 点亮 + 橙点 |
| `downloading` / `verifying` | 用户点击下载或已开启自动下载 | 进度、速度、剩余时间；随后进入签名与 SHA256 校验 | 橙色高亮，可显示进度胶囊（二期增强） |
| `ready` | 下载完成且签名、SHA256 均通过 | 显示「更新已就绪，重启后生效」、步骤条、安装方式（退出并安装 / 仅打开所在文件夹）、安全校验与清理说明 | 保持点亮 |
| `installing` | 用户确认「退出并安装」 | 退出并安装后由安装器接管；新版本首次启动回执 | 应用退出 / 新版本启动恢复 |
| `error` | 清单/网络/下载/校验失败 | 在当前弹窗内显示错误摘要与重试；不破坏正在运行的应用 | 失败后恢复普通 |
| `unsupported` | 便携版或未覆盖平台 | 不提供应用内自动替换，主按钮改为打开下载页/所在文件夹并说明手动步骤 | 普通 |

### 4.3 安装与校验

- 下载暂存到应用数据目录 `updates/<version>/`，下载完成后先用内置公钥验证更新签名，再核对 `SHA256SUMS.txt` 中的校验和；任一不一致丢弃安装包并提示重试，校验通过前不执行。
- Windows x64 NSIS 安装版支持「退出并安装」；若开启「安装前暂停下载任务」，确认时暂停未完成任务并在新版本启动后按原状态恢复；安装成功后清理暂存包。
- 便携版 ZIP 不自动覆盖：提供「仅打开所在文件夹」或下载页，退出旧版本后手动替换，更新中心与关于页显示新版本。
- 首期不承诺 Linux / macOS 应用内安装；保留现有构建产物与手动下载路径，后续再逐平台评估。

## 5. 推送与触达

首期「推送」= 客户端主动拉取更新源 + 应用内三通道触达。没有服务端推送、账号绑定、设备上报或后台常驻通知；应用未运行时不会收到提示，启动后的首次检查或后续周期检查负责发现更新。

### 5.1 触达矩阵

| 事件 | 顶栏更新图标 | 应用内 Toast | 消息中心 |
| --- | --- | --- | --- |
| 后台检查发现新版本（available） | 点亮 + 橙点 | 不弹出 | 记录未读（信息，稍后处理） |
| 安装包就绪（ready，下载并校验通过） | 保持点亮 | 弹出一次（立即安装） | 记录未读（成功，同版本去重） |
| 下载或校验失败（failed） | 恢复普通 | 失败提示一次（重试） | 记录未读（错误，保留错误摘要） |
| 安装完成并重启（installed） | 恢复普通 | 轻提示一次（已更新到 vX） | 记录成功（可追溯） |
| 后台检查失败（网络/限流等） | 不变 | 不弹出 | 仅记录日志/消息中心错误（可去重） |
| 手动检查 | 即时更新 | 不弹 Toast | 结果在弹窗内反馈，不写消息中心 |

消息中心沿用现有 store 的 `dedupeKey` 思路：`update:available:<version>`、`update:ready:<version>`、`update:installed:<version>`，同一版本同一阶段只保留一条，避免每次周期检查重复提醒。

### 5.2 节奏与提醒

- 启动后约 15 秒首次静默检查，应用运行期间每 24 小时检查一次；手动检查不受限制。
- 同一版本只在 ready 时弹一次 Toast；「稍后提醒」默认 24 小时后再次提示；「跳过此版本」后不再自动提醒，但手动检查仍可见、可更新。
- 切换 stable / beta 后下次检查生效；正在进行的下载不会因为切换通道被静默替换。
- 周期检查使用单个后台任务 + 互斥，不与正在进行的下载任务争抢下载并发；失败按退避策略重试，避免离线时反复请求。

### 5.3 设置项（视觉稿 08）

- 发布通道：稳定版 stable（推荐）/ 尝鲜版 beta。
- 启动时自动检查更新：默认开启；只静默拉取清单，有新版本时点亮顶栏图标。
- 自动下载并校验安装包：默认开启；发现新版本后后台下载与校验，就绪后才通过 Toast 与消息中心提醒安装。
- 安装前暂停下载任务：默认开启；仅 Windows 安装版可用。
- 稍后提醒间隔：默认 24 小时；已跳过版本可在设置中查看（首期显示「无」或清空列表）。
- 推送方式说明：顶栏更新图标、应用内 Toast、消息中心记录；不请求系统通知权限。

## 6. 发布与分发链路

```text
enhanced-version.json + 发布说明
        │
        ▼
打标签 v0.18.0-enhanced.4
        │
        ▼
CI 校验（标签一致 / 单调递增 / custom-protocol）
        │
        ▼
构建 Windows x64（及现有其他平台产物）→ 生成更新签名与 SHA256SUMS
        │
        ▼
上传 Release 资产并直接发布：安装版、便携版、latest.json / latest-beta.json、SHA256SUMS.txt
        │
        ▼
stable 为正式 Release，beta 标记 prerelease；全部构建与清单步骤成功后自动公开
        │
        ▼
客户端下次检查读取已发布清单 → available → ready
```

- 清单使用与 Tauri updater 约定兼容的结构（视觉稿 08 为示意）：`version`、`notes`、`pub_date`、`platforms.windows-x86_64.signature`、`platforms.windows-x86_64.url`；`SHA256SUMS.txt` 作为独立资产上传，由客户端下载后核对。
- 更新签名私钥只放在 GitHub Secrets（如 `TAURI_SIGNING_PRIVATE_KEY` 及口令），公钥内嵌应用；仓库不保存私钥。签名私钥只用于更新包验签，不等同于 Windows Authenticode 代码签名证书。
- 发布说明按「新增 / 修复 / 优化」三类维护，作为 `notes` 的来源；更新中心以纯文本渲染，不解析 HTML。
- 回滚向前：不删除已发布资产；若某版本有问题，撤回/替换清单并把修复以更高迭代号发布。自动更新不降级。用户仍可从 GitHub Release 手动下载历史版本。
- 现有 `Publish.yml` 的构建矩阵保留；新增 enhanced 标签门禁、版本注入、清单/签名生成与资产上传步骤，并在全部步骤成功后自动发布 Release（`draft: false`），beta 自动标记 prerelease。

## 7. 分阶段落地（后续执行，不在本轮）

| 阶段 | 范围 | 验收要点 |
| --- | --- | --- |
| P0 版本基础 | `enhanced-version.json`、版本计算/注入脚本、CI 校验与发布说明模板 | 标签、`getVersion()`、安装包名、清单四处版本一致；异常标签阻止发布 |
| P1 发现与更新中心 | 清单检查、顶栏更新图标、更新弹窗（available / up-to-date / error / 手动检查）、消息中心记录 | 启动静默检查、周期检查、手动检查可用；无更新不打扰；清单异常可定位 |
| P2 下载、校验与安装 | 后台下载暂存、更新签名与 SHA256 校验、ready 状态、Toast/消息中心矩阵、Windows NSIS「退出并安装」、暂停/恢复任务 | 坏签名/错校验拒绝安装；取消与重试安全；重启后版本与状态正确；便携版走手动路径 |
| P3 扩展 | beta 通道、稍后提醒/跳过版本完善、日志与诊断、其他平台评估、可选 Windows 系统通知 | 通道隔离；提醒去重；失败可恢复；不引入服务端依赖 |

P1 之前先做技术验证：评估 `tauri-plugin-updater` 对预发布版本号、通道清单、NSIS 退出重启和签名格式的兼容性；若不满足，再改用自研 Rust 暂存/启动安装器方案。本轮未引入依赖、未写代码，此项属于实现前决策。

## 8. 风险与待确认

- `perMachine` 安装：现有 NSIS 配置为 `installMode: perMachine`，应用内退出并安装可能触发 UAC；若要更顺滑需评估 `perUser`，本轮不改变安装模式。
- 更新签名 ≠ 代码签名：Tauri 更新签名只能保证更新包来源与完整性，不能消除 Windows SmartScreen 对未购买 Authenticode 证书程序的警告。
- 便携版无法在运行中可靠自替换；首期明确走手动替换，不尝试结束自身进程后覆盖。
- 清单缓存与网络失败：后台检查失败保持静默并退避；手动检查给出错误原因与重试入口。
- 预发布排序：任何地方都不得把 `0.18.0-enhanced.N` 与上游 `0.18.0` 直接做「谁更新」的比较，或将上游 Latest Release 作为 enhanced 的更新源。
- 视觉稿中 3.2 MB / 4.3 MB / 3 秒 / 2 个下载任务等均为示意；实际发布前以真实构建产物与校验值为准。

## 9. 重新出图

使用本机 headless Chrome，与生成时一致：

```powershell
$chrome = 'C:\Program Files\Google\Chrome\Application\chrome.exe'
$dir = 'E:\Projects\jmcomic-downloader-enhanced\docs\version-update'
$names = @('05-version-plan.html','06-update-center.html','07-install-push.html','08-update-settings.html')
foreach ($name in $names) {
  $src = ((Join-Path "$dir\mockups" $name) -replace '\\','/')
  $out = Join-Path "$dir\visuals" ($name -replace '\.html$','.png')
  $chromeArgs = @('--headless','--disable-gpu','--hide-scrollbars','--force-device-scale-factor=1',
    '--window-size=1600,1000','--virtual-time-budget=4000',"--screenshot=$out","file:///$src")
  Start-Process -FilePath $chrome -ArgumentList $chromeArgs -Wait -WindowStyle Hidden
}
```

## 10. 落地记录

- 版本源：新增 `enhanced-version.json`、`scripts/version.mjs` 与 `scripts/generate-manifest.mjs`，版本号同步为 `0.18.0-enhanced.4`；标签校验与清单生成脚本已加入 `Publish.yml`。
- Rust：新增 `src-tauri/src/updater.rs` 与 `src-tauri/src/types/update.rs`，实现版本比较、清单检查、后台下载、更新签名验证与 SHA256 校验、退出并安装、便携版手动路径、安装前暂停/恢复下载任务，以及 `get_update_state` 等命令与 `UpdateEvent`。
- 前端：新增 `src/stores/update.ts`、`src/dialogs/UpdateCenterDialog.vue`、`src/dialogs/SettingsDialog/components/UpdateSettings.vue` 与 `src/components/UpdateReadyToast.vue`；顶栏增加 ENHANCED 标记与更新入口，消息中心新增 `update` 来源，`AppContent.vue` 接入启动/周期检查、自动下载、就绪 Toast 与安装回执。
- 配置：`Config` 新增 `updateChannel`、`autoCheckUpdates`、`autoDownloadUpdates`、`pauseDownloadsBeforeInstall`、`remindLaterHours`。
- 发布：新增 `docs/releases/v0.18.0-enhanced.4.md`；Windows 构建步骤会签名安装包并生成 `latest.json`、`SHA256SUMS.txt` 与发布说明正文。
- 签名密钥：本地生成的更新私钥位于被 `.gitignore` 忽略的 `artifacts/jm-updater.key`，公钥已内嵌到 Rust 更新模块；推送前需要把私钥与口令配置为仓库 Secrets（`TAURI_SIGNING_PRIVATE_KEY`、`TAURI_SIGNING_PRIVATE_KEY_PASSWORD`）。
- 本轮未创建 Git 提交、标签或 push；构建与测试结果另行汇报。
