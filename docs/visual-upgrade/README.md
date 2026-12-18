# JM 下载器 · 视觉升级方案

方向 A：**暖纸阅览室（Warm Paper Reading Room）** · 基线 v0.18.0（enhanced）

> 状态：已按 P0–P4 落地到 `feat/enhanced/visual-upgrade` 并合入 `enhanced`；实现摘要见根目录 [README.md](../../README.md) 的「enhanced 分支说明」。

## 交付物

| 文件 | 内容 |
| --- | --- |
| `docs/visual-upgrade/README.md` | 本方案文档 |
| `docs/visual-upgrade/visuals/01-main-search.png` | 主界面：搜索与下载队列（1600×1000） |
| `docs/visual-upgrade/visuals/02-chapter-export.png` | 章节详情与导出队列（1600×1000） |
| `docs/visual-upgrade/visuals/03-library-favorite.png` | 本地库存与收藏夹（1600×1000） |
| `docs/visual-upgrade/visuals/04-design-system.png` | 视觉规范板：Tokens 与组件（1600×1400） |
| `docs/visual-upgrade/mockups/` | HTML/CSS 视觉稿源文件，可直接改后再出图 |

重新出图（headless Chrome，与生成时一致）：

```powershell
$chrome = 'C:\Program Files\Google\Chrome\Application\chrome.exe'
$dir = 'E:\Projects\jmcomic-downloader-enhanced\docs\visual-upgrade'
$map = @{
  '01-main-search.html'      = '1600,1000'
  '02-chapter-export.html'   = '1600,1000'
  '03-library-favorite.html' = '1600,1000'
  '04-design-system.html'    = '1600,1400'
}
foreach ($k in $map.Keys) {
  $src = (Join-Path "$dir\mockups" $k) -replace '\\','/'
  $out = Join-Path "$dir\visuals" ($k -replace '\.html$', '.png')
  & $chrome --headless --disable-gpu --hide-scrollbars --force-device-scale-factor=1 `
    "--window-size=$($map[$k])" --virtual-time-budget=4000 "--screenshot=$out" "file:///$src"
}
```

视觉稿里的封面是纯 CSS 绘制的虚构素材（虚构标题、无外链图片），不依赖 CDN；产品实现时仍使用现有 `https://cdn-msp3.18comic.vip/media/albums/{id}_3x4.jpg`，按 3:4 容器 `object-fit: cover` 展示。

## 1. 升级目标

1. **一眼看懂"我的东西在哪、在干什么"**：主导航从 tab 条升级为顶栏；右栏固定为任务中心（未完成 / 已完成 / 导出），下载与导出状态同屏可见。
2. **降低视觉噪音**：整屏只保留一个暖橙主色和一种主操作按钮；红色不再用于"作者"这类普通信息。
3. **统一状态语言**：橙=进行中、黄=暂停、绿=已完成、红=失败、灰=排队；进度条、状态胶囊、章节底色全部同色系映射。
4. **可落地**：只改前端样式与布局结构，不改 Rust/Tauri 端与任何业务逻辑；Token 同时驱动 Naive UI `themeOverrides` 与自有 CSS 变量。

## 2. 现状诊断（基于当前代码）

| # | 位置 | 问题 | 影响 |
| --- | --- | --- | --- |
| 1 | `src/App.vue:13-38` | 主题只覆盖 `primaryColor`、圆角与 Dropdown 悬停 | Naive 默认冷灰底、默认边框与聚焦色渗入，与橙色品牌色割裂 |
| 2 | `src/AppContent.vue:75-94` | 顶层 `n-tabs` 左 50% / 右 50%；登录/日志/关于挤在右栏顶部，`ProgressesPane` 与内容同权 | 导航感弱；任务区与内容区争抢空间；操作入口分散在两栏 |
| 3 | `src/components/ComicCard.vue:58-76` | 作者用 `text-red`、分类用 `text-gray`；下载与打开目录按钮权重相同 | 红色的危险/错误语义被稀释；卡片缺少主 CTA |
| 4 | `src/components/IconButton.vue:12` | 悬停直接 `bg-orange text-white` | 密集列表中同时出现大量橙色块 |
| 5 | `UncompletedProgresses.vue:230-244` | 下载中用蓝、暂停黄、失败红、完成绿，与主色橙脱节；操作提示常驻 | 状态色不成体系；信息密度被提示文案占用 |
| 6 | `DownloadedPane.vue:261-264` | `animate-pulse text-red` 操作提示常驻闪烁 | 视觉干扰，且红色语义错位 |
| 7 | `ChapterDownloadPanel.vue:269-279` | 已下载绿、下载中紫、选中蓝 `rgb(204,232,255)` | 三套色系叠加；选中态与品牌无关 |
| 8 | Token 缺失 | 颜色、圆角、字号均为散落字面量 | 后续深色主题或调品牌色需要全局查找替换 |

（行号以当前 enhanced 分支文件为准；改动时以文件实际内容复核。）

## 3. 方向选择

| 方向 | 特征 | 优点 | 代价 |
| --- | --- | --- | --- |
| **A 暖纸阅览室（推荐）** | 暖白纸底 `#F7F1E8` + 墨色 `#211A13` + 单一暖橙 `#FF7A00` | 与现有主色（`App.vue` 已用 `#FF7A00`）无缝延续；长时间浏览不刺眼；"纸/书架"语义贴合漫画阅读与下载器定位 | 需覆盖 Naive 的 body/card 底色，影响面中等 |
| B 冷白工具风 | 纯白 + 冷灰描边 + 橙色点缀 | 改动最小（仅 token） | 与 v0.18 观感差别有限，缺少"升级"信号 |
| C 深墨夜间 | 深灰底 + 高对比橙 | 夜间友好 | 需双主题维护，封面亮部需重新适配 |

选择 A。Token 已按 50–950 档位命名，二期要做深色主题，只需替换 `--ink-*` / `--paper-*` 的映射，组件结构不用重写。

## 4. 设计 Tokens

### 4.1 色彩

| 组 | 值 |
| --- | --- |
| Brand | 50 `#FFF6EC` · 100 `#FFEAD8` · 200 `#FFD2AE` · 300 `#FFB47A` · 400 `#FF9238` · 500 `#FF7A00` · 600 `#DD5A00` · 700 `#B84300` · 800 `#92350A` |
| Ink（文字） | 950 `#17120D` · 900 `#211A13` · 800 `#342A20` · 700 `#4A3F34` · 600 `#66594C` · 500 `#817366` · 400 `#A09487` · 300 `#C2B7A9` · 200 `#DDD3C7` |
| Paper（底） | 0 `#FFFFFF` · 50 `#FFFCF7`（面板） · 100 `#F7F1E8`（窗口底） · 200 `#EFE6DA`（进度槽） · 线 `#EBE2D5` / 强线 `#DDD1C1` |
| 语义 | success `#1F9E6B`（深 `#187A53`/底 `#E6F7EF`）· warn `#CF8F17`（深 `#A66C06`/底 `#FFF3D9`）· danger `#D84848`（深 `#B83636`/底 `#FCEBEB`）· info `#3277E0` · violet `#6E56CF`（仅遗留标记） |

使用约束：

- 橙 500 / 600：主操作、进行中、选中、活动导航；橙 700 作为浅橙底上的文字强调。
- success 只给"已完成 / 已下载 / 导出完成"；warn 只给"暂停"；danger 只给"失败 / 删除"。
- 正文使用 ink-900，辅助用 ink-500，占位与禁用用 ink-400 / ink-300。

### 4.2 字体

| 角色 | 规格 |
| --- | --- |
| 字体族 | `"HarmonyOS Sans SC", "MiSans", "Microsoft YaHei UI", "Microsoft YaHei", "Segoe UI", system-ui, sans-serif`（不新增依赖，按本机可用回退） |
| 数字/等宽 | `"Bahnschrift", "DIN Alternate", "Segoe UI", sans-serif` + `font-variant-numeric: tabular-nums` 用于速度、百分比、JM 号、时间 |
| Display | 20 / 700 / -0.02em（面板大标题） |
| H2 | 15 / 700 / -0.01em（右栏标题、区块标题） |
| Body | 13 / 500；卡片标题 14.5 / 600 |
| Caption | 10.5–11 / 400 |
| Eyebrow | 9.5 / 700 / 0.16em / 大写 |

### 4.3 形状、投影、间距

| 项 | 值 |
| --- | --- |
| 圆角 | 4（键帽、tag 角）/ 8（小按钮、小控件）/ 9–11（输入、主按钮）/ 12（卡片、任务卡）/ 14（面板）/ 999（胶囊） |
| 投影 | shadow-1 `0 1px 2px rgba(46,32,18,.05), 0 4px 10px -6px rgba(46,32,18,.14)`；shadow-2 `0 2px 4px rgba(46,32,18,.06), 0 14px 28px -14px rgba(46,32,18,.24)` |
| 间距 | 4 / 6 / 8 / 10 / 12 / 14 / 18 / 24（面板内边距 14–18） |
| 控件高度 | 主输入/按钮 40；小按钮 30；图标按钮 28（紧凑处 22）；分段 34 容器 + 28 项 |

## 5. 布局与信息架构

```
┌ topbar 58 ── 品牌 | 5 项导航 | 速度 / 日志 / 设置 / 用户 ────────────────┐
├ workspace 12px 间距 ────────────────────────────────────────────────────┤
│ ┌ 内容面板 flex 1.42 ──────────────┐ ┌ 任务面板 flex 1 ────────────┐ │
│ │ 搜索 / 收藏 / 每周 / 库存 / 章节 │ │ 未完成 / 已完成 / 导出        │ │
│ │ 头部区（标题 + 主操作）           │ │ 标题 + 计数 + 工具            │ │
│ │ 列表区（滚动）                    │ │ 分段切换                      │ │
│ │ 底部（分页 / 图例 + 主操作）      │ │ 目录栏                        │ │
│ │                                  │ │ 任务列表（滚动）              │ │
│ │                                  │ │ 批量条 / 状态脚注             │ │
└───────────────────────────────────┘ └──────────────────────────────┘ │
```

- 导航：搜索 / 收藏夹 / 每周必看 / 本地库存 / 章节详情，带图标；活跃项浅橙底 + 橙 700 文字 + 1px 内描边；库存带数量徽标。
- 顶栏右侧：速度胶囊（下载中显示，空闲显示灰态）、日志、配置、用户头像 + 用户名 + 下拉（登录/登出、关于）。原右栏顶部的四个按钮全部收敛到这里。
- 右栏 = 现有 `ProgressesPane` 的视觉升级：标题行（队列名 + 计数 + 副信息 + 两个工具按钮）、分段切换（未完成/已完成/导出，带计数）、目录栏（下载或导出目录，随分段切换文案）、任务卡片列表、批量操作条（仅当有选中项）、底部键盘提示。
- 左栏底部操作：搜索=分页；章节=图例 + "下载 N 话"；库存=勾选条 + 导出动作 + 分页。
- 保留所有既有交互：框选（`@viselect/vue`）、右键菜单、双击暂停/继续、分页、刷新。

### 800×600 最小窗口降级

默认窗口为 800×600（`src-tauri/tauri.conf.json:16-17`），需要在该尺寸下检查：

1. 顶栏：隐藏版本徽标；未激活导航只显示图标（hover 提示文案）；用户名隐藏只留头像。
2. 右栏：宽度压缩到 ≥ 280px；任务卡 meta 中 ETA 换行；暂不折叠为抽屉（二期可做）。
3. 左栏：搜索行改为两行（输入框占满第一行，排序 + 搜索第二行）；漫画卡改单列；章节网格改 1 列。
4. 面板间距 12 → 8；内边距 18 → 12。
5. 长路径 `text-overflow: ellipsis`，不换行。

## 6. 组件规范（现状 → 方案）

| 组件（现有文件） | 现状 | 方案 |
| --- | --- | --- |
| 顶部导航（`AppContent.vue` 的 `n-tabs`） | 左半栏下划线 tab | 顶栏胶囊项 + 图标 + 徽标；选中浅橙底，弃用下划线 |
| 品牌（无） | 仅窗口标题 | 30×30 橙色渐变圆角块 + 书本图标 + "JM 下载器" + `v0.18` 版本徽标 |
| 主按钮（`n-button type=primary`） | 纯橙填充 | 40 / 30 高，橙渐变 + 1px 深橙描边 + 内高光 + 柔投影；每屏一个主按钮 |
| 次级按钮（`n-button`） | 默认白底描边 | 白底 + 强线描边；强调操作（同步、勾选新内容）用浅橙底 `brand-50` + 橙 700 文字 |
| 图标按钮（`IconButton.vue`） | 28→hover 橙底白字 | 28px 白底描边 / 小号无底；hover 浅橙底 + 橙 700，不再大面积反白；仅卡片主 CTA 用 28 橙实心（`icon-btn--brand`） |
| 输入框（`FloatLabelInput.vue` + `NSelect` + 搜索按钮） | 小尺寸浮动标签，位移大易挤字 | 40px 白底圆角 11；标签移到框外上方（10px ink-500），聚焦时橙 700；框内保留搜索图标 + 清除圆钮 + `Enter` 键帽；聚焦双层描边（橙 400 + 3px 12% 光晕） |
| 分段切换（`NRadioGroup` / `NTabs`） | 两种风格并存 | 统一 `seg`：34 容器 + 28 项 + 白底选中片；用于任务分段与"下载/导出" |
| 下拉（`NSelect` / `NDropdown`） | 悬停整行橙底白字 | 悬停 `brand-50` 底 + `brand-700` 字；菜单圆角 11 |
| 漫画卡（`ComicCard.vue`） | `n-card hoverable`，裸排文字，红色作者 | 白底 12 圆角描边；封面 90×120（3:4）圆角 9；标题 2 行 600；作者行 11.5 + 橙色小图标；分类 tag；底行 JM 号 + 动作；已下载在封面右上白色小胶囊；封面不缩放，hover 只加深阴影/描边 |
| 本地库存行（`DownloadedComicCard.vue`） | 复选框绝对定位盖封面 | 列表行：左侧 17px 方勾 + 56×74 封面 + 标题/tag/作者/JM 号/meta + 右侧 28 图标按钮（目录、CBZ、PDF）；勾选整行浅橙底 + 橙描边；提供列表/网格切换按钮 |
| 章节项（`ChapterDownloadPanel.vue` 的 `ChapterCheckbox`） | 3 列 checkbox，紫/绿/蓝三套底色 | 2 列 45px 项；四态：未下载（白）/ 已勾选（`#FFF9F3` + 橙描边 + 橙勾）/ 下载中（`#FFF7EE` + 橙描边 + "下载中 xx%"）/ 已下载（`#F2FAF6` + 绿勾 + "已下载"）；底部图例解释四态 |
| 任务卡（`UncompletedProgresses.vue`） | `NProgress` + 两列文字 | 44×58 缩略图 + 左侧 3px 状态竖条；行1：标题 + 章节 + 状态胶囊；行2：6px 进度条 + 百分比；行3：`已完成/总数 张 · 速度 · 剩余/预计`；右侧单个暂停/继续主按钮（其余放右键）；选中态整卡浅橙 + 3px 光晕，左上角圆勾标记 |
| 状态胶囊（无） | 无 | 20px 高 10px 字：进行中/已暂停/排队中/已完成/失败，与进度条同色系 |
| 进度条（`NProgress`） | 默认色，状态仅靠文字色 | 6px 圆条，槽 `paper-200`；填充按状态：橙渐变（进行中）/黄（暂停）/绿（完成）/红（失败）/灰（排队） |
| 目录栏（`NInputGroup`） | 只读输入 + 按钮 + 配置按钮 | 白底卡片：26px 浅橙文件夹图标 + "下载目录/导出目录"小标签 + 等宽路径 + 打开/更改两个 26px 图标按钮；配置移入顶栏 |
| 批量条（仅右键菜单） | 右键菜单里全选/继续/暂停/删除 | 选中后底部出现"已选 N 项 + 继续 / 暂停 / 删除"；右键菜单和框选保留 |
| Toast（`n-message`） | 默认样式 | 深墨底 `#231C15` + 圆形绿勾 + 文案 + 橙色动作文字（"在文件夹中显示"）+ 关闭 |
| 提示文字 | 红色 `animate-pulse` 常驻 | 10px ink-400 单行 + 键帽（`拖动` `右键` `双击`），移除闪烁动画 |
| 对话框（Settings/Login/About/Log） | Naive 默认弹窗 | 统一 14 圆角、`paper-50` 底、标题 15/700、底部主次按钮（本轮不出图，按 tokens 执行） |

## 7. 页面级改造

### 7.1 搜索（视觉图 01 左）

- 头部：eyebrow「DISCOVER · 发现」+ 标题「今天想读点什么？ 从搜索开始」+ 右上"共 N 条结果"。
- 搜索行：输入 40 + 排序下拉 40 + 主按钮"搜索"（带放大镜图标）；结果元信息行（关键词 / 排序 / 页码）+ 右侧 2 个视图切换按钮（网格 / 列表）。
- 网格 2 列；卡片如第 6 节；底部分页（左侧"第 x / y 页 · 每页 80 条"，右侧页码，当前页墨黑底白字）。

### 7.2 章节详情（视觉图 02 左）+ 导出队列（右）

- 顶部 hero：108×144 封面 + 标题 + JM 号徽标 + 作者 + 标签 + meta（共 N 话 / 已下载 x / 更新于）+ 一条总进度；右侧 3 个图标：打开目录、刷新、更多。
- 工具条：分段（下载 / 导出）+ 右侧"刷新"（白描边）、"勾选新内容"（浅橙）、"下载勾选章节"（橙主操作）。
- 列表头："章节列表 84 CHAPTERS" + "已勾选 N 话 · 约 M 张图"。
- 底部：四态图例 + 键位提示 + 主操作"下载 N 话"。
- 右侧分段切到"导出"：目录栏文案变"导出目录"；导出卡片支持 `PDF` / `CBZ` 格式徽标，进度条与任务卡一致，已完成带"在文件夹中显示"；底部提示"导出完成会自动同步到本地库存"；右下角深墨 Toast 演示导出成功。

### 7.3 本地库存（视觉图 03 左）+ 收藏夹（右）

- 库存：标题 + "共 128 本 · 占用 86.4 GB"；目录栏（导出目录）+ "更新库存"；勾选工具条（已勾选 N 本 + CBZ / PDF）；列表行；分页沿用。
- 收藏夹：右栏标题 + 计数 + 刷新/同步/更多；分段（全部/稍后读/精选/已归档，示例）；排序 + 来源下拉 + "同步收藏夹"；列表行（收藏时间、话数）；已弃用的"更新漫画"提示收进更多菜单。

### 7.4 每周必看

不出独立视觉图，沿用同一语言：顶部时期下拉 + 类型分段（替换现行 line tab），下方同漫画卡网格，底部分页。

## 8. 交互与动效

- 时长：hover 120ms、press 80ms、面板/卡片阴影过渡 160ms，ease-out；不做封面缩放（去掉 `hover:scale-106`，避免行高抖动）。
- 选中态：`border #FFB47A + ring 3px rgba(255,122,0,.10) + bg #FFFCF8`，替代全局 `rgb(204,232,255)`。
- 焦点可见：键盘 Tab 时 `outline: 2px solid #FF7A00; outline-offset: 2px`；鼠标点击不显示外框。
- 进度条：宽度变化 200ms linear；`prefers-reduced-motion: reduce` 时全部关闭过渡。
- 移除常驻动画（`animate-pulse`）；下载速度胶囊可保留 1.6s 轻脉冲圆点。
- 保持既有键位：Enter 搜索、Esc 关弹窗、双击任务暂停/继续；不新增快捷键。

## 9. 落地映射（代码级）

### 9.1 Token 文件

新增 `src/styles/tokens.css`（内容 = 视觉稿 `app.css` 顶部的 `:root` 变量块），在 `src/main.ts` 中置于 `virtual:uno.css` 之前导入：

```ts
import './styles/tokens.css'
import 'virtual:uno.css'
```

### 9.2 Naive UI 主题（示意，键名以当前安装的 naive-ui 2.40 为准）

```ts
const themeOverrides: GlobalThemeOverrides = {
  common: {
    primaryColor: '#FF7A00',
    primaryColorHover: '#FF9238',
    primaryColorPressed: '#DD5A00',
    primaryColorSuppl: '#FF9238',
    bodyColor: '#F7F1E8',
    cardColor: '#FFFCF7',
    modalColor: '#FFFCF7',
    textColorBase: '#211A13',
    textColor1: '#211A13',
    textColor2: '#4A3F34',
    textColor3: '#817366',
    textColorDisabled: '#C2B7A9',
    borderColor: '#EBE2D5',
    dividerColor: '#EBE2D5',
    borderRadius: '10px',
    borderRadiusSmall: '8px',
    heightMedium: '36px',
  },
  Button: { paddingMedium: '0 14px', paddingSmall: '0 10px' },
  Dropdown: {
    borderRadius: '11px',
    padding: '6px 4px',
    optionColorHover: '#FFF6EC',
    optionTextColorHover: '#B84300',
    optionColorActive: '#FFF6EC',
    optionTextColorActive: '#B84300',
  },
}
```

### 9.3 组件文件改动清单

| 文件 | 改动 |
| --- | --- |
| `src/main.ts` | 引入 tokens.css |
| `src/App.vue` | 扩展 themeOverrides（上） |
| `src/AppContent.vue` | 顶栏（品牌 + 导航 + 用户区）替换顶层 `n-tabs`；左内容 / 右任务双面板布局；保留 Login/About/Log 弹窗与配置监听 |
| `src/panes/ProgressesPane/ProgressesPane.vue` | 右面板壳：标题行、分段（`store.progressesPaneTabName`）、目录栏（随分段切换文案/路径）、速度移入顶栏 |
| `src/panes/ProgressesPane/components/UncompletedProgresses.vue` | 任务卡结构 + 状态胶囊 + 批量条；保留框选 / 右键 / 双击与所有 `commands.*` 调用 |
| `CompletedProgresses.vue` / `ExportProgresses.vue` | 卡片样式对齐；导出卡片格式徽标与进度条 |
| `src/components/ComicCard.vue` | 按新卡片重构；`pickComic` / `downloadComic` / `showComicDownloadDirInFileManager` 不变；封面加 `object-fit: cover` |
| `src/panes/DownloadedPane/DownloadedPane.vue` | 头部、目录栏、勾选工具条、移除闪烁提示；行/网格切换（可选） |
| `src/panes/DownloadedPane/components/DownloadedComicCard.vue` | 行式卡片 + 方勾 + 三图标按钮 |
| `src/panes/ChapterPane/ChapterPane.vue` | hero 头（大封面、标签、总进度）；`reloadPickedComic` 不变 |
| `src/panes/ChapterPane/components/ChapterDownloadPanel.vue` | 工具条、2 列章节项四态、图例、底部主按钮；`checkedIds`/`selectedIds` 逻辑不变 |
| `src/panes/ChapterPane/components/ChapterExportPanel.vue` | 与下载面板共用工具条与章节网格样式 |
| `src/components/IconButton.vue` | hover 改为浅橙底；可选 `variant`（ghost / outline / brand） |
| `src/components/FloatLabelInput.vue` | 标签外置，去掉浮动位移计算 |
| `src/panes/SearchPane.vue` / `FavoritePane.vue` / `WeeklyPane.vue` | 头部、搜索行、下拉统一；逻辑保持 |
| `src/dialogs/*` | 圆角/底色/标题层级对齐 tokens |

不改：`src-tauri/**`、`src/bindings.ts`、`src/store.ts`（可选新增 UI 状态：右栏折叠）。

## 10. 分阶段计划

| 阶段 | 内容 | 主要文件 | 验收 |
| --- | --- | --- | --- |
| P0 tokens 与主题 | tokens.css、themeOverrides 扩展 | `main.ts`、`App.vue`、`styles/tokens.css` | `pnpm build` 通过；旧页面不破版，底色/主色/圆角生效 |
| P1 顶栏与双栏壳 | 品牌、导航、用户区、左右面板 | `AppContent.vue` | 5 个面板可切换；登录/登出/日志/关于入口正常；配置监听保存仍生效 |
| P2 卡片与基础控件 | 漫画卡、库存卡、图标按钮、输入框、下拉、语义按钮 | `ComicCard.vue`、`DownloadedComicCard.vue`、`IconButton.vue`、`FloatLabelInput.vue` | 搜索/收藏/每周/库存四处卡片一致；封面加载失败有兜底底色 |
| P3 任务中心与章节 | 任务卡、状态胶囊、批量条、章节四态、导出卡 | `UncompletedProgresses.vue`、`CompletedProgresses.vue`、`ExportProgresses.vue`、`ChapterDownloadPanel.vue`、`ProgressesPane.vue` | 框选/右键/双击/全选可用；各状态色正确；导出流程不回归 |
| P4 对话框与收尾 | 弹窗、Toast、提示文案、800×600 适配 | `dialogs/*`、`DownloadedPane.vue` | 800×600 与 1600×1000 各页无裁切；`pnpm build` 通过；移除 `animate-pulse` |

每阶段单独提交（未获授权不 push），提交信息使用 `feat:`/`style:` 前缀并注明阶段。

## 11. 风险与边界

- 视觉稿封面为 CSS 绘制的虚构素材；真实实现沿用 CDN 封面（`.../media/albums/{id}_3x4.jpg`），非 3:4 比例用 `object-fit: cover` 裁切，加载失败用 `paper-200` 底 + 书名首字兜底。
- Naive UI 的 `themeOverrides` 键名随版本有差异，P0 时对照 `node_modules/naive-ui` 实际变量调整；尽量少用 `:deep` 覆写内部类名。
- 弹窗由 Naive teleport 到 body，`common.bodyColor` 不作用于弹窗内部，需在弹窗/卡片上显式用 `cardColor`。
- 800×600 下右栏折叠需要新的 UI 状态（`store.ts` 增加字段），本轮方案先压缩不折叠，列为二期。
- 视觉稿中的示意数据（3,520 条结果、128 本库存、1.84 MB/s 等）均为占位，不代表真实数据。
- 本轮仅交付方案与视觉稿，未修改任何产品代码；`git status` 中 `src-tauri/Cargo.toml` 的既有改动未触碰。

## 12. 验收清单（实现后逐项勾）

- [ ] 每个面板只有一个实心橙主按钮；红色不再用于作者等普通文本
- [ ] 状态色五态一致（队列 / 章节 / 导出 / 库存）
- [ ] 800×600 下搜索、下载勾选、任务暂停/继续、导出按钮可见且可点
- [ ] 键盘可达，焦点可见；Esc 关闭弹窗
- [ ] 数字使用 tabular-nums，进度百分比不跳动
- [ ] 无新增运行时依赖（不新增 UI 库/图标库；图标继续用 `@phosphor-icons/vue`）
- [ ] `pnpm build` 通过；Rust 端无改动
