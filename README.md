<p align="center">
    <img src="src-tauri/icons/icon.png" alt="JM 下载器" width="120" style="align-self: center"/>
</p>

# 📚 禁漫天堂下载器

一个用于 18comic.vip 禁漫天堂 jmcomic 18comic 的多线程下载器，带图形界面，带收藏夹，**免费下载收费的漫画**，下载速度飞快。图形界面基于[Tauri](https://v2.tauri.app/start/)

🔽 在[Release页面](https://github.com/Nancyingcode/jmcomic-downloader-enhanced/releases)可以直接下载

**如果本项目对你有帮助，欢迎点个 Star⭐ 支持！你的支持是我持续更新维护的动力🙏**

# ✨ enhanced 分支说明

本仓库是 [lanyeeee/jmcomic-downloader](https://github.com/lanyeeee/jmcomic-downloader) 的个人 Fork：`main` 只跟随上游同步，个人定制集中在 `enhanced` 分支。

`enhanced` 相对上游的主要改动：

- **视觉升级（暖纸阅览室）**：顶栏导航 + 左右双面板（内容区 / 任务中心），统一设计 Token（`src/styles/tokens.css`、`ui.css`、`queue.css`、`panes.css`），重做顶栏、搜索/收藏/每周/库存/章节五个页面、漫画卡、任务卡与导出队列、章节四态勾选；保留框选、右键菜单与双击暂停/继续。设计与视觉稿见 [docs/visual-upgrade/README.md](docs/visual-upgrade/README.md)。
- **沉浸式标题栏**：主窗口改为无边框自绘标题栏：左侧品牌、版本与同步状态，中间悬浮胶囊导航，右侧速度胶囊与窗口控制；空白区域拖动窗口、双击最大化，最小化 / 最大化 / 关闭走 Tauri Window API。
- **收藏夹**：支持自动重新登录；登录后顶栏显示用户菜单与登出入口；弃用的「更新漫画」说明收进更多菜单。
- **本地库存**：修复重复版本；加载完成前显示加载态；列表行区分框选态与勾选态。
- **章节图片预览**：章节列表每话提供独立预览入口（下载 / 导出两种模式均可用，不影响勾选与下载任务）；沉浸式阅读器支持本地图片优先与在线回退、WebP 切块还原、缩略图导航、页码输入、适应窗口 / 适应宽度 / 原始尺寸、25%–400% 缩放、拖动平移、全屏、键盘快捷键，以及相邻页预加载与缓存；本地图片读取或解码失败时自动切换在线预览。
- **消息中心**：顶栏新增消息中心入口与未读徽标；错误、警告与任务结果统一汇总，日志错误和批量任务不再大量弹窗堆叠。
- **搜索与卡片增强**：搜索卡片展示更新时间及收藏 / 下载 / 点赞状态，并新增「查看详情」浮层，按需加载话数、浏览量、点赞数、评论数与简介（按 id 缓存并限制并发）；搜索框下方展示最近搜索历史并可一键清空。
- **本地库存搜索**：支持按标题、作者、标签、JM 号过滤本地库存，实时显示匹配数量并可一键清空。
- **窗口与线路**：关闭时记住窗口位置与大小并在启动时恢复（最大化 / 最小化不覆盖记忆值，并校验恢复位置是否与显示器相交）；支持一键拉取并切换可用 API 线路；登录时显示加载进度，修复设置弹窗关闭按钮。
- **下载目录与收藏夹**：优化下载目录设置与目录操作入口；未登录时收藏夹入口禁用。
- **更新中心与推送**：`enhanced-version.json` 作为唯一版本源；顶栏更新入口展示版本对比、更新说明与安装包信息，后台下载并校验更新签名与 SHA256；Windows 安装版支持退出并安装，便携版引导手动运行安装包；设置新增「更新与推送」页，可切换 stable / beta 通道与自动检查、自动下载、安装前暂停任务；发现新版本写入消息中心，安装包就绪后弹出一次 Toast。
- **发布构建**：启用 `custom-protocol` 特性内嵌前端资源（`cargo build --release --features custom-protocol` 或 `pnpm tauri build`），缺少该特性时界面会连接 `devUrl` 报错。

视觉升级高保真视觉稿（1600×1400）：

![视觉规范板 · Design Tokens 与组件](docs/visual-upgrade/visuals/04-design-system.png)

其余视觉稿（主界面 · 搜索与下载队列、章节详情 · 导出队列、本地库存 · 收藏夹）与重新出图命令见 [docs/visual-upgrade/README.md](docs/visual-upgrade/README.md)。

# 🖥️ 图形界面

![主界面 · 搜索与下载队列](docs/visual-upgrade/visuals/01-main-search.png)

# 📖 使用方法

#### 🚀 不使用收藏夹

1. **不需要登录**，直接使用`漫画搜索`，选择要下载的漫画，点击后进入`章节详情`
2. 在`章节详情`勾选要下载的章节，点击`下载勾选章节`按钮开始下载
3. 下载完成后点击`打开下载目录`按钮查看结果

#### ⭐ 使用收藏夹

1. 点击`账号登录`按钮完成登录
2. 使用`漫画收藏`，选择要下载的漫画，点击后进入`章节详情`
3. 在`章节详情`勾选要下载的章节，点击`下载勾选章节`按钮开始下载
4. 下载完成后点击`打开下载目录`按钮查看结果

# ✨ 主要功能

- **漫画搜索**：关键词搜索、排序、分页浏览，保留最近搜索历史；点击漫画卡片进入章节详情；卡片展示更新时间及收藏 / 下载 / 点赞状态，支持查看详情浮层。
- **收藏夹**：登录后同步收藏夹，支持自动重新登录；未登录时收藏夹入口禁用；登录态下顶栏显示用户菜单与登出入口。
- **每周必看**：按时期浏览每周必看漫画列表。
- **章节详情与下载**：支持框选、右键菜单、双击暂停/继续；章节区分未下载、已勾选、下载中、已下载四种状态。
- **章节图片预览**：每话提供独立预览入口，沉浸式阅读器支持本地 / 在线来源、缩略图、翻页、缩放、全屏与快捷键，不改变勾选、下载与导出状态。
- **任务中心**：右栏集中显示未完成 / 已完成 / 导出队列，进度条、状态胶囊与速度统一展示，支持批量操作与打开下载目录。
- **消息中心**：顶栏消息入口汇总错误、警告与任务结果，显示未读数量。
- **本地库存**：统一管理已下载漫画，区分重复版本，支持关键词搜索、导出 CBZ / PDF、打开目录。
- **视觉升级（enhanced）**：暖纸阅览室主题、顶栏导航、左右双面板布局、沉浸式自绘标题栏与窗口位置记忆。

使用流程示意：

![章节详情 · 章节勾选与导出队列](docs/visual-upgrade/visuals/02-chapter-export.png)

![本地库存 · 收藏夹](docs/visual-upgrade/visuals/03-library-favorite.png)

# ❓ 常见问题

- [为什么下载过程中CPU占用很高](https://github.com/lanyeeee/jmcomic-downloader/discussions/11)
- [使用Ubuntu22.04时，搜索结果和收藏夹无法加载封面图](https://github.com/lanyeeee/jmcomic-downloader/discussions/31)
- [使用Ubuntu24.04时，窗口全白](https://github.com/lanyeeee/jmcomic-downloader/discussions/32)

# 📚 哔咔漫画下载器

[![picacomic-downloader](https://github-readme-stats-fast.vercel.app/api/pin/?username=lanyeeee&repo=picacomic-downloader)](https://github.com/lanyeeee/picacomic-downloader)

# ⚠️ 关于被杀毒软件误判为病毒

对于个人开发者来说，这个问题几乎是无解的(~~需要购买数字证书给软件签名，甚至给杀毒软件交保护费~~)  
我能想到的解决办法只有：

1. 根据下面的**如何构建(build)**，自行编译
2. 希望你相信我的承诺，我承诺你在[Release页面](https://github.com/Nancyingcode/jmcomic-downloader-enhanced/releases)下载到的所有东西都是安全的。切勿轻信他人分享的文件，请**仅**在[Release页面](https://github.com/Nancyingcode/jmcomic-downloader-enhanced/releases)下载。任何不是从该页面下载的版本均可能**已被篡改**并**真的包含病毒**(而非误报)，包括但不限于`网盘`、`通过邮箱或社交软件分享`、`issue或discussion里的文件`、`其他fork(仓库)`、`其他网站`

# 🛠️ 如何构建(build)

构建非常简单，一共就3条命令  
~~前提是你已经安装了Rust、Node、pnpm~~

#### 📋 前提

- [Rust](https://www.rust-lang.org/tools/install)
- [Node](https://nodejs.org/en)
- [pnpm](https://pnpm.io/installation)

#### 📝 步骤

#### 1. 克隆本仓库

```
git clone https://github.com/Nancyingcode/jmcomic-downloader-enhanced.git
```

#### 2.安装依赖

```
cd jmcomic-downloader-enhanced
pnpm install
```

#### 3.构建(build)

```
pnpm tauri build
```

# 🤝 提交PR

本仓库是个人 Fork，长期分支为 `main`（跟随上游同步，只接收上游已合并内容）和 `enhanced`（个人定制集成分支，默认开发分支），没有 `develop` 分支。向本仓库提交的 PR 目标是 `enhanced`；向原项目 [lanyeeee/jmcomic-downloader](https://github.com/lanyeeee/jmcomic-downloader) 提交的 PR 目标仍是 `develop`。

### 向本仓库提交 PR

- **分支**：从最新 `enhanced` 切出 `feat/enhanced/<slug>` 或 `fix/enhanced/<slug>`，完成后合回 `enhanced`；一个分支只做一件事。
- **基线**：个人定制只进入 `enhanced`，不提交到 `main`，也不把 `enhanced` 合并进 `main`。
- **提交信息**：使用中文，沿用 `feat:`、`fix:`、`docs:` 等前缀，提交保持原子化。
- **提交前自检**：`git status --short` 无未提交改动；分支基于最新 `enhanced`；按改动范围执行 `pnpm build`、`cargo check` 等检查；发布构建需启用 `custom-protocol` 特性（`pnpm tauri build` 或 `cargo build --release --features custom-protocol`）。
- **PR 描述**：写清改动摘要、影响范围、实际执行的检查与未执行的检查及原因。

### 向上游提交 PR

**向上游提交的 PR 请基于 `develop` 分支开发，并提交至 `develop` 分支**；来源分支使用 `fix/upstream/<slug>` 或 `feat/upstream/<slug>`，从干净的 `main` 切出，只包含可上游化的改动，不带入 `enhanced` 的专有配置。

**如果想新加一个功能，请先开个`issue`或`discussion`讨论一下，避免无效工作**

其他情况的PR欢迎直接提交，比如：

1. 🔧 对原有功能的改进
2. 🐛 修复BUG
3. ⚡ 使用更轻量的库实现原有功能
4. 📝 修订文档
5. ⬆️ 升级、更新依赖的PR也会被接受

# ⚠️ 免责声明

- 本工具仅作学习、研究、交流使用，使用本工具的用户应自行承担风险
- 作者不对使用本工具导致的任何损失、法律纠纷或其他后果负责
- 作者不对用户使用本工具的行为负责，包括但不限于用户违反法律或任何第三方权益的行为

# 💬 其他

任何使用中遇到的问题、任何希望添加的功能，都欢迎提交issue或开discussion交流，我会尽力解决
