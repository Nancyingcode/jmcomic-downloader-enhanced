<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import {
  PhArrowCircleUp,
  PhArrowsClockwise,
  PhCircleWavyCheck,
  PhDownloadSimple,
  PhFolderOpen,
  PhPackage,
  PhShieldCheck,
  PhX,
} from '@phosphor-icons/vue'
import { useStore } from '../store.ts'
import { useUpdateStore } from '../stores/update.ts'

const showing = defineModel<boolean>('showing', { required: true })
const emit = defineEmits<{
  (event: 'install'): void
}>()

const store = useStore()
const updateStore = useUpdateStore()

const updateState = computed(() => updateStore.state)
const phase = computed(() => updateStore.state.phase)
const release = computed(() => updateStore.state.release)
const progress = computed<number>(() => updateStore.progressPercent)
const isStableChannel = computed<boolean>(() => store.config?.updateChannel !== 'beta')
const channelText = computed<string>(() => (isStableChannel.value ? '稳定版 stable' : '尝鲜版 beta'))

const selectedAsset = ref<'installer' | 'portable'>('installer')
const actionError = ref<string>('')

const NOTE_TAG_CLASSES: Record<string, string> = {
  新增: 'uc-tag--new',
  修复: 'uc-tag--fix',
  优化: 'uc-tag--imp',
}

type NoteGroup = {
  title: string
  tagClass: string
  items: string[]
}

function cleanNoteLine(line: string): string {
  return line
    .replace(/^[-*]\s+/, '')
    .replace(/\*\*/g, '')
    .replace(/`/g, '')
    .trim()
}

const noteGroups = computed<NoteGroup[]>(() => {
  const notes = updateStore.state.release?.notes ?? ''
  const groups: NoteGroup[] = []
  let current: NoteGroup | undefined
  for (const rawLine of notes.split(/\r?\n/)) {
    const line = rawLine.trim()
    if (line === '') {
      continue
    }
    const heading = /^#{1,6}\s+(.+)$/.exec(line)
    if (heading !== null) {
      const title = heading[1].trim()
      current = { title, tagClass: NOTE_TAG_CLASSES[title] ?? 'uc-tag--plain', items: [] }
      groups.push(current)
      continue
    }
    if (current === undefined) {
      current = { title: '更新内容', tagClass: 'uc-tag--plain', items: [] }
      groups.push(current)
    }
    const item = cleanNoteLine(line)
    if (item !== '') {
      current.items.push(item)
    }
  }
  return groups.filter((group) => group.items.length > 0)
})

const countNew = computed<number>(() => noteGroups.value.find((group) => group.title === '新增')?.items.length ?? 0)
const countFix = computed<number>(() => noteGroups.value.find((group) => group.title === '修复')?.items.length ?? 0)
const countOptimize = computed<number>(() => noteGroups.value.find((group) => group.title === '优化')?.items.length ?? 0)
const hasStats = computed<boolean>(() => countNew.value + countFix.value + countOptimize.value > 0)

const primaryLabel = computed<string>(() => {
  const info = release.value
  if (info === null) {
    return '检查更新'
  }
  if (selectedAsset.value === 'portable' && info.portableUrl !== null) {
    return '在浏览器下载便携版'
  }
  return `下载并安装 v${info.version}`
})

watch(
  () => [showing.value, release.value?.version ?? ''] as const,
  () => {
    actionError.value = ''
    if (release.value?.portableUrl == null) {
      selectedAsset.value = 'installer'
    }
  },
)

function errorText(error: unknown): string {
  return error instanceof Error ? error.message : String(error)
}

function parseBase(version: string): string {
  const index = version.indexOf('-')
  return index >= 0 ? version.slice(0, index) : version
}

function formatBytes(value: number | null | undefined): string {
  if (value === null || value === undefined) {
    return '—'
  }
  const mb = value / 1024 / 1024
  return mb >= 100 ? `${mb.toFixed(0)} MB` : `${mb.toFixed(1)} MB`
}

function formatDate(value: string): string {
  if (value.trim() === '') {
    return '—'
  }
  const date = new Date(value)
  if (Number.isNaN(date.getTime())) {
    return value
  }
  const pad = (part: number) => String(part).padStart(2, '0')
  return `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())} ${pad(date.getHours())}:${pad(date.getMinutes())}`
}

function formatCheckedAt(value: number | null): string {
  if (value === null) {
    return '尚未检查'
  }
  return formatDate(new Date(value).toISOString())
}

function close() {
  showing.value = false
}

function toggleAutoCheck() {
  if (store.config !== undefined) {
    store.config.autoCheckUpdates = !store.config.autoCheckUpdates
  }
}

async function handlePrimary() {
  const info = release.value
  if (info === null) {
    handleRecheck()
    return
  }
  actionError.value = ''
  if (selectedAsset.value === 'portable' && info.portableUrl !== null) {
    try {
      await updateStore.openUrl(info.portableUrl)
    } catch (error) {
      actionError.value = errorText(error)
    }
    return
  }
  await updateStore.download()
}

function handleRecheck() {
  actionError.value = ''
  void updateStore.check()
}

function skipVersion() {
  updateStore.skipVersion()
}

function handleRetryDownload() {
  actionError.value = ''
  void updateStore.download()
}

function handleCancel() {
  void updateStore.cancelDownload()
}

function handleInstall() {
  if (!updateStore.state.installSupported) {
    return
  }
  emit('install')
}

function remindLater() {
  updateStore.remindLater(store.config?.remindLaterHours ?? 24)
}

async function handleOpenFolder() {
  actionError.value = ''
  try {
    await updateStore.revealReady()
  } catch (error) {
    actionError.value = errorText(error)
  }
}

async function handleOpenRelease() {
  const url = release.value?.notesUrl ?? ''
  if (url === '') {
    return
  }
  actionError.value = ''
  try {
    await updateStore.openUrl(url)
  } catch (error) {
    actionError.value = errorText(error)
  }
}
</script>

<template>
  <transition name="uc-fade">
    <div v-if="showing" class="uc-layer" @mousedown.self="close">
      <div class="uc-modal" role="dialog" aria-modal="true" aria-label="软件更新">
        <header class="uc-head">
          <div class="uc-title">
            <span class="uc-mark"><PhArrowCircleUp :size="18" weight="bold" /></span>
            <div>
              <div class="uc-title__main">软件更新</div>
              <div class="uc-title__sub">更新源 GitHub Releases · enhanced 通道 · 仅检查本仓库个人版本</div>
            </div>
          </div>
          <div class="uc-head__right">
            <div class="uc-channel">
              <span :class="{ 'is-active': isStableChannel }">稳定版 stable</span>
              <span :class="{ 'is-active': !isStableChannel }">尝鲜版 <small>BETA</small></span>
            </div>
            <button type="button" class="uc-close" aria-label="关闭" @click="close">
              <PhX :size="14" />
            </button>
          </div>
        </header>

        <div class="uc-body">
          <!-- 检查中 -->
          <section v-if="phase === 'checking'" class="uc-state">
            <span class="uc-spinner" />
            <div class="uc-state__title">正在检查更新…</div>
            <div class="uc-state__desc">正在读取 enhanced 通道的更新清单</div>
          </section>

          <!-- 已是最新 -->
          <template v-else-if="phase === 'idle' || phase === 'upToDate'">
            <section class="uc-hero uc-hero--calm">
              <div>
                <div class="uc-kicker">CURRENT VERSION · 当前版本</div>
                <div class="uc-flow">
                  <div class="uc-vf">
                    <small>当前版本</small>
                    <span class="uc-vf__new num">v{{ updateState.currentVersion }}</span>
                  </div>
                  <span class="uc-pill uc-pill--success">已是最新</span>
                </div>
                <div class="uc-hero__meta">
                  上游基线 {{ parseBase(updateState.currentVersion) }} · 通道 {{ channelText }} · 上次检查 {{ formatCheckedAt(updateState.lastCheckedAt) }}
                </div>
              </div>
            </section>
            <section class="uc-section">
              <div class="uc-empty">
                <div class="uc-empty__title">当前没有可用更新</div>
                <div class="uc-empty__desc">发现新版本后会在这里展示更新说明与安装包信息；也可以随时手动重新检查。</div>
              </div>
            </section>
          </template>

          <!-- 发现新版本 -->
          <template v-else-if="phase === 'available' && release !== null">
            <section class="uc-hero">
              <div class="uc-hero__main">
                <div class="uc-kicker">NEW VERSION AVAILABLE</div>
                <div class="uc-flow">
                  <div class="uc-vf">
                    <small>当前版本</small>
                    <span class="uc-vf__old num">v{{ updateState.currentVersion }}</span>
                  </div>
                  <span class="uc-vf-arrow">→</span>
                  <div class="uc-vf">
                    <small>最新版本</small>
                    <span class="uc-vf__new num">v{{ release.version }}</span>
                  </div>
                  <span class="uc-pill uc-pill--orange">建议更新</span>
                </div>
                <div class="uc-hero__meta">
                  发布于 {{ formatDate(release.pubDate) }} · 上游基线 {{ release.base }} · 迭代号 {{ release.revision }} · 通道 {{ release.channel }}
                </div>
              </div>
              <div v-if="hasStats" class="uc-stats">
                <div class="uc-stat uc-stat--new"><b class="num">{{ countNew }}</b><span>新增</span></div>
                <div class="uc-stat uc-stat--fix"><b class="num">{{ countFix }}</b><span>修复</span></div>
                <div class="uc-stat uc-stat--imp"><b class="num">{{ countOptimize }}</b><span>优化</span></div>
              </div>
            </section>

            <section v-if="noteGroups.length > 0" class="uc-section">
              <div class="uc-sec-head">
                <div class="uc-sec-title">更新内容</div>
                <button v-if="release.notesUrl" type="button" class="uc-link" @click="handleOpenRelease">在 GitHub 查看完整说明 ↗</button>
              </div>
              <div class="uc-notes">
                <div v-for="(group, index) in noteGroups" :key="index" class="uc-note-group">
                  <span class="uc-tag" :class="group.tagClass">{{ group.title }}</span>
                  <ul>
                    <li v-for="(item, itemIndex) in group.items" :key="itemIndex">{{ item }}</li>
                  </ul>
                </div>
              </div>
            </section>

            <section class="uc-section">
              <div class="uc-sec-head">
                <div class="uc-sec-title">选择安装包</div>
                <span class="uc-auto">已识别 <b>Windows x64</b> · 当前为{{ updateState.installSupported ? '安装版' : '便携版' }}</span>
              </div>
              <div class="uc-assets">
                <button type="button" class="uc-asset" :class="{ 'is-selected': selectedAsset === 'installer' }" @click="selectedAsset = 'installer'">
                  <span class="uc-asset__radio" />
                  <span class="uc-asset__icon"><PhPackage :size="16" /></span>
                  <span class="uc-asset__body">
                    <span class="uc-asset__name">安装版（NSIS）<em class="uc-chip">推荐</em></span>
                    <span class="uc-asset__file">{{ release.installName }}</span>
                    <span class="uc-asset__meta">{{ release.installSize !== null ? formatBytes(release.installSize) + ' · ' : '' }}覆盖安装向导 · 自动保留配置与下载记录</span>
                  </span>
                </button>
                <button v-if="release.portableUrl !== null" type="button" class="uc-asset" :class="{ 'is-selected': selectedAsset === 'portable' }" @click="selectedAsset = 'portable'">
                  <span class="uc-asset__radio" />
                  <span class="uc-asset__icon"><PhPackage :size="16" /></span>
                  <span class="uc-asset__body">
                    <span class="uc-asset__name">便携版（ZIP）</span>
                    <span class="uc-asset__file">{{ release.portableName }}</span>
                    <span class="uc-asset__meta">{{ release.portableSize !== null ? formatBytes(release.portableSize) + ' · ' : '' }}解压即用 · 需先退出旧版本后手动替换</span>
                  </span>
                </button>
              </div>
            </section>
          </template>

          <!-- 下载与校验 -->
          <template v-else-if="(phase === 'downloading' || phase === 'verifying') && release !== null">
            <section class="uc-hero">
              <div class="uc-hero__main">
                <div class="uc-kicker">{{ phase === 'verifying' ? 'VERIFYING UPDATE' : 'DOWNLOADING UPDATE' }}</div>
                <div class="uc-flow">
                  <div class="uc-vf">
                    <small>当前版本</small>
                    <span class="uc-vf__old num">v{{ updateState.currentVersion }}</span>
                  </div>
                  <span class="uc-vf-arrow">→</span>
                  <div class="uc-vf">
                    <small>目标版本</small>
                    <span class="uc-vf__new num">v{{ release.version }}</span>
                  </div>
                </div>
                <div class="uc-hero__meta">
                  {{ phase === 'verifying' ? '正在校验更新签名与 SHA256…' : `已下载 ${formatBytes(updateState.downloaded)} / ${formatBytes(updateState.total)}` }}
                </div>
              </div>
              <span class="uc-percent num">{{ phase === 'verifying' ? 100 : progress }}%</span>
            </section>
            <div class="uc-progress"><i :style="{ width: `${phase === 'verifying' ? 100 : progress}%` }" /></div>
            <div class="uc-secure-note">
              <PhShieldCheck :size="12" />
              <span>下载完成后先验证更新签名，再核对 <code>SHA256SUMS.txt</code>；任一不一致即丢弃安装包并提示重试。</span>
            </div>
          </template>

          <!-- 已就绪 -->
          <template v-else-if="phase === 'ready' && release !== null">
            <section class="uc-hero">
              <div class="uc-hero__main">
                <div class="uc-kicker uc-kicker--ok">
                  <PhCircleWavyCheck :size="13" weight="fill" />READY TO INSTALL · 安装包已通过校验
                </div>
                <div class="uc-ready-title">更新已就绪，重启后生效</div>
                <div class="uc-flow">
                  <div class="uc-vf">
                    <small>当前版本</small>
                    <span class="uc-vf__old num">v{{ updateState.currentVersion }}</span>
                  </div>
                  <span class="uc-vf-arrow">→</span>
                  <div class="uc-vf">
                    <small>最新版本</small>
                    <span class="uc-vf__new num">v{{ release.version }}</span>
                  </div>
                  <span class="uc-pill uc-pill--success">校验通过</span>
                </div>
                <div class="uc-hero__meta">
                  通道 {{ release.channel }} · 上游基线 {{ release.base }} · 迭代号 {{ release.revision }} · 安装包 {{ formatBytes(updateState.total ?? release.installSize) }}
                </div>
              </div>
              <div class="uc-stats">
                <div class="uc-stat uc-stat--ok"><b class="num">100%</b><span>已下载</span></div>
                <div class="uc-stat uc-stat--new"><b class="num">{{ formatBytes(updateState.total ?? release.installSize) }}</b><span>安装包</span></div>
              </div>
            </section>

            <section v-if="noteGroups.length > 0" class="uc-section">
              <div class="uc-sec-head">
                <div class="uc-sec-title">更新内容</div>
                <button v-if="release.notesUrl" type="button" class="uc-link" @click="handleOpenRelease">在 GitHub 查看完整说明 ↗</button>
              </div>
              <div class="uc-notes">
                <div v-for="(group, index) in noteGroups" :key="index" class="uc-note-group">
                  <span class="uc-tag" :class="group.tagClass">{{ group.title }}</span>
                  <ul>
                    <li v-for="(item, itemIndex) in group.items" :key="itemIndex">{{ item }}</li>
                  </ul>
                </div>
              </div>
            </section>

            <section class="uc-section">
              <div class="uc-sec-head">
                <div class="uc-sec-title">安装方式</div>
                <span class="uc-auto">已识别 <b>Windows x64</b>{{ updateState.installSupported ? ' · 安装版（NSIS）' : ' · 便携版' }}</span>
              </div>
              <div class="uc-assets">
                <button type="button" class="uc-asset is-selected" :disabled="!updateState.installSupported" @click="handleInstall">
                  <span class="uc-asset__radio" />
                  <span class="uc-asset__icon"><PhArrowsClockwise :size="16" /></span>
                  <span class="uc-asset__body">
                    <span class="uc-asset__name">退出并安装<em class="uc-chip">推荐</em></span>
                    <span class="uc-asset__desc">自动退出当前版本并运行安装程序，配置、登录状态、本地库存与任务队列都会保留。</span>
                    <span class="uc-asset__file">{{ release.installName }}</span>
                  </span>
                </button>
                <button type="button" class="uc-asset" @click="handleOpenFolder">
                  <span class="uc-asset__radio" />
                  <span class="uc-asset__icon"><PhFolderOpen :size="16" /></span>
                  <span class="uc-asset__body">
                    <span class="uc-asset__name">仅打开所在文件夹</span>
                    <span class="uc-asset__desc">应用保持运行，由你在方便时手动运行安装包；适合仍有下载或导出任务正在进行的场景。</span>
                    <span class="uc-asset__file uc-asset__file--muted">应用数据目录 / updates / {{ release.version }}</span>
                  </span>
                </button>
              </div>
            </section>
            <div class="uc-secure-note">
              <PhShieldCheck :size="12" />
              <span>更新签名验证通过，<code>SHA256SUMS.txt</code> 校验一致；安装包位于应用数据目录 <code>updates/</code>。</span>
            </div>
          </template>

          <!-- 安装中 -->
          <section v-else-if="phase === 'installing'" class="uc-state">
            <span class="uc-spinner" />
            <div class="uc-state__title">正在退出并安装更新…</div>
            <div class="uc-state__desc">安装程序接管后，新版本启动时会恢复此前暂停的下载任务</div>
          </section>

          <!-- 错误或未知状态 -->
          <section v-else class="uc-state">
            <div class="uc-state__title">更新未完成</div>
            <div class="uc-state__desc">{{ updateState.error ?? '当前没有可展示的更新状态，请重新检查更新' }}</div>
          </section>

          <div v-if="actionError !== ''" class="uc-error">{{ actionError }}</div>
        </div>

        <footer class="uc-foot">
          <div class="uc-foot__left">
            <template v-if="phase === 'downloading' || phase === 'verifying'">
              <span class="uc-spinner uc-spinner--sm" />
              <span>{{ phase === 'verifying' ? '正在校验更新签名与 SHA256…' : `下载中 ${progress}% · ${formatBytes(updateState.downloaded)} / ${formatBytes(updateState.total)}` }}</span>
            </template>
            <template v-else-if="phase === 'ready'">
              <PhShieldCheck :size="13" class="uc-foot__icon" />
              <span>{{ updateState.installSupported ? '安装前将自动暂停未完成的下载任务，新版本启动后恢复' : '当前运行形态不支持应用内自动安装，请手动运行已下载的安装包' }}</span>
            </template>
            <template v-else-if="phase === 'installing'">
              <span>正在退出并安装更新…</span>
            </template>
            <template v-else-if="phase === 'checking'">
              <span>正在读取 enhanced 通道更新清单…</span>
            </template>
            <template v-else>
              <button
                type="button"
                class="uc-switch"
                :class="{ 'is-on': store.config?.autoCheckUpdates === true }"
                :aria-pressed="store.config?.autoCheckUpdates === true"
                @click="toggleAutoCheck">
                <i />
              </button>
              <span>启动时自动检查更新</span>
              <span v-if="updateState.lastCheckedAt !== null" class="uc-foot__hint">上次检查 {{ formatCheckedAt(updateState.lastCheckedAt) }}</span>
            </template>
          </div>
          <div class="uc-foot__actions">
            <template v-if="phase === 'available' || phase === 'ready'">
              <button type="button" class="uc-btn uc-btn--ghost uc-btn--sm" @click="skipVersion">跳过此版本</button>
              <button type="button" class="uc-btn uc-btn--ghost uc-btn--sm" @click="remindLater">稍后提醒</button>
            </template>
            <template v-if="phase === 'available'">
              <button type="button" class="uc-btn uc-btn--primary" @click="handlePrimary">
                <PhDownloadSimple :size="14" />{{ primaryLabel }}
              </button>
            </template>
            <template v-else-if="phase === 'downloading' || phase === 'verifying'">
              <button type="button" class="uc-btn uc-btn--ghost uc-btn--sm" @click="handleCancel">取消下载</button>
            </template>
            <template v-else-if="phase === 'ready'">
              <button type="button" class="uc-btn uc-btn--outline uc-btn--sm" @click="handleOpenFolder">
                <PhFolderOpen :size="14" />仅打开文件夹
              </button>
              <button
                type="button"
                class="uc-btn uc-btn--primary"
                :disabled="!updateState.installSupported"
                :title="updateState.installSupported ? '' : '便携版或当前平台不支持应用内安装，请手动运行已下载的安装包'"
                @click="handleInstall">
                <PhArrowsClockwise :size="14" />退出并安装 v{{ release?.version }}
              </button>
            </template>
            <template v-else-if="phase === 'idle' || phase === 'upToDate'">
              <button type="button" class="uc-btn uc-btn--outline uc-btn--sm" @click="handleRecheck">
                <PhArrowsClockwise :size="14" />重新检查
              </button>
            </template>
            <template v-else-if="phase === 'error'">
              <button type="button" class="uc-btn uc-btn--ghost uc-btn--sm" @click="close">关闭</button>
              <button v-if="release !== null" type="button" class="uc-btn uc-btn--primary" @click="handleRetryDownload">
                <PhDownloadSimple :size="14" />重试下载
              </button>
              <button
                type="button"
                class="uc-btn"
                :class="release !== null ? 'uc-btn--outline uc-btn--sm' : 'uc-btn--primary'"
                @click="handleRecheck">
                <PhArrowsClockwise :size="14" />重新检查
              </button>
            </template>
          </div>
        </footer>
      </div>
    </div>
  </transition>
</template>

<style scoped>
.uc-layer {
  position: fixed;
  inset: 64px 0 0 0;
  z-index: 45;
  display: flex;
  align-items: center;
  justify-content: center;
  padding: 12px 16px 16px;
  background:
    radial-gradient(900px 500px at 78% 8%, rgba(120, 82, 40, .18), transparent 65%),
    rgba(43, 32, 22, .40);
}
.uc-modal {
  width: min(790px, 100%);
  max-height: 100%;
  display: flex;
  flex-direction: column;
  border-radius: 18px;
  overflow: hidden;
  background: var(--paper-50);
  border: 1px solid #E3D5C3;
  box-shadow:
    0 34px 64px -24px rgba(30, 20, 10, .6),
    0 12px 24px -16px rgba(30, 20, 10, .4),
    inset 0 1px 0 #fff;
}

.uc-head {
  flex: none;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  padding: 13px 18px 12px;
  border-bottom: 1px solid var(--line);
  background: linear-gradient(180deg, rgba(255, 255, 255, .85), rgba(255, 251, 245, .35));
}
.uc-title { display: flex; align-items: center; gap: 10px; min-width: 0; }
.uc-mark {
  width: 34px;
  height: 34px;
  flex: none;
  border-radius: 10px;
  display: grid;
  place-items: center;
  color: #fff;
  background: linear-gradient(150deg, #FF9A3D 0%, #F26A00 60%, #D85400 100%);
  box-shadow: inset 0 1px 0 rgba(255, 255, 255, .38), 0 7px 14px -7px rgba(194, 74, 0, .7);
}
.uc-title__main { font-size: 15px; font-weight: 700; color: var(--ink-900); line-height: 1.2; }
.uc-title__sub { margin-top: 3px; font-size: 10px; color: var(--ink-500); line-height: 1.2; }
.uc-head__right { flex: none; display: flex; align-items: center; gap: 8px; }
.uc-channel {
  display: flex;
  align-items: center;
  gap: 2px;
  padding: 3px;
  border-radius: 10px;
  background: #EFE6DA;
  border: 1px solid #E4D6C4;
}
.uc-channel span {
  height: 26px;
  padding: 0 12px;
  display: inline-flex;
  align-items: center;
  gap: 5px;
  border-radius: 8px;
  font-size: 11px;
  font-weight: 600;
  color: var(--ink-500);
  white-space: nowrap;
}
.uc-channel span.is-active {
  background: #fff;
  color: var(--brand-700);
  box-shadow: 0 1px 2px rgba(54, 38, 20, .12), inset 0 0 0 1px rgba(242, 211, 180, .9);
}
.uc-channel small {
  font: 700 8px/1 var(--font-num);
  letter-spacing: .06em;
  padding: 2px 4px;
  border-radius: 4px;
  background: var(--paper-200);
  color: var(--ink-500);
}
.uc-close {
  width: 28px;
  height: 28px;
  border-radius: 8px;
  border: 1px solid var(--line);
  background: #fff;
  color: var(--ink-500);
  display: grid;
  place-items: center;
  cursor: pointer;
}
.uc-close:hover { background: var(--paper-100); color: var(--ink-900); }

.uc-body {
  flex: 1;
  min-height: 0;
  overflow: auto;
  display: flex;
  flex-direction: column;
  gap: 11px;
  padding: 13px 18px 11px;
}

.uc-state {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 8px;
  padding: 34px 0;
  text-align: center;
}
.uc-state__title { font-size: 14px; font-weight: 700; color: var(--ink-900); }
.uc-state__desc { max-width: 520px; font-size: 11.5px; line-height: 1.6; color: var(--ink-600); white-space: pre-wrap; word-break: break-word; }
.uc-spinner {
  width: 22px;
  height: 22px;
  border-radius: 50%;
  border: 2px solid var(--brand-100);
  border-top-color: var(--brand-500);
  animation: uc-spin .8s linear infinite;
}
.uc-spinner--sm { width: 13px; height: 13px; border-width: 2px; }
@keyframes uc-spin { to { transform: rotate(360deg); } }

.uc-empty {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 6px;
  padding: 26px 0;
  text-align: center;
}
.uc-empty__title { font-size: 12.5px; font-weight: 600; color: var(--ink-700); }
.uc-empty__desc { font-size: 10.5px; line-height: 1.5; color: var(--ink-400); }

.uc-hero {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 14px;
  padding: 12px 16px 11px;
  border-radius: 14px;
  border: 1px solid #F3D3B3;
  background:
    radial-gradient(340px 130px at 100% 0%, rgba(255, 146, 56, .2), transparent 70%),
    linear-gradient(135deg, #FFF8EF 0%, #FFF1E1 55%, #FFFCF7 100%);
}
.uc-hero--calm {
  border-color: var(--line);
  background: linear-gradient(135deg, #FFFCF7 0%, #F9F3EA 100%);
}
.uc-hero__main { min-width: 0; }
.uc-kicker {
  font-size: 9px;
  font-weight: 700;
  letter-spacing: .14em;
  color: var(--brand-700);
  line-height: 1.2;
}
.uc-kicker--ok { display: flex; align-items: center; gap: 5px; color: var(--success-600); }
.uc-ready-title { margin-top: 5px; font-size: 19px; line-height: 1.25; font-weight: 700; letter-spacing: -.015em; color: var(--ink-900); }
.uc-flow { display: flex; align-items: center; gap: 8px; margin-top: 6px; }
.uc-vf { display: flex; flex-direction: column; gap: 3px; }
.uc-vf small { font-size: 9px; font-weight: 600; color: var(--ink-400); letter-spacing: .04em; }
.uc-vf span { font-family: var(--font-num); font-variant-numeric: tabular-nums; line-height: 1; white-space: nowrap; }
.uc-vf__old {
  font-size: 15.5px;
  font-weight: 600;
  color: var(--ink-500);
  text-decoration: line-through;
  text-decoration-color: rgba(129, 115, 102, .45);
  text-decoration-thickness: 1.5px;
}
.uc-vf-arrow { width: 20px; margin-top: 10px; color: var(--brand-500); font-family: var(--font-num); font-weight: 700; text-align: center; }
.uc-vf__new { font-size: 21px; font-weight: 700; color: var(--ink-900); letter-spacing: -.01em; }
.uc-hero__meta { margin-top: 8px; font-size: 10.5px; line-height: 1.4; color: var(--ink-600); }

.uc-pill {
  display: inline-flex;
  align-items: center;
  height: 22px;
  padding: 0 8px;
  border-radius: 999px;
  font-size: 10px;
  font-weight: 600;
  white-space: nowrap;
}
.uc-pill--orange { margin-top: 11px; color: var(--brand-700); background: var(--brand-50); border: 1px solid #F6D2AE; }
.uc-pill--success { margin-top: 11px; color: var(--success-600); background: var(--success-100); border: 1px solid var(--success-line); }

.uc-stats { flex: none; display: flex; gap: 6px; }
.uc-stat {
  width: 62px;
  padding: 8px 0 7px;
  text-align: center;
  border-radius: 10px;
  background: rgba(255, 255, 255, .78);
  border: 1px solid rgba(243, 211, 179, .9);
}
.uc-stat b { display: block; font-size: 15px; line-height: 1; color: var(--ink-900); white-space: nowrap; }
.uc-stat span { display: block; margin-top: 4px; font-size: 9px; color: var(--ink-500); white-space: nowrap; }
.uc-stat--new b { color: var(--brand-600); }
.uc-stat--fix b { color: var(--danger-600); }
.uc-stat--imp b { color: var(--info-500); }
.uc-stat--ok b { color: var(--success-600); }

.uc-section { display: flex; flex-direction: column; gap: 6px; }
.uc-sec-head { display: flex; align-items: baseline; justify-content: space-between; gap: 8px; }
.uc-sec-title { font-size: 12px; font-weight: 700; color: var(--ink-900); }
.uc-link {
  border: 0;
  padding: 0;
  background: transparent;
  font-family: inherit;
  font-size: 10px;
  font-weight: 600;
  color: var(--brand-700);
  cursor: pointer;
}
.uc-link:hover { text-decoration: underline; }
.uc-auto { font-size: 10px; color: var(--ink-500); }
.uc-auto b { color: var(--ink-800); font-weight: 600; }

.uc-notes {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(180px, 1fr));
  gap: 12px;
  padding: 9px 12px;
  border-radius: 12px;
  border: 1px solid var(--line);
  background: #fff;
}
.uc-note-group { min-width: 0; }
.uc-tag {
  display: inline-flex;
  align-items: center;
  height: 20px;
  padding: 0 7px;
  border-radius: 6px;
  font-size: 9.5px;
  font-weight: 700;
  white-space: nowrap;
}
.uc-tag--new { color: var(--brand-700); background: var(--brand-50); border: 1px solid #F4D6BA; }
.uc-tag--fix { color: var(--danger-600); background: var(--danger-100); border: 1px solid var(--danger-line); }
.uc-tag--imp { color: var(--info-500); background: var(--info-100); border: 1px solid #CFE0FB; }
.uc-tag--plain { color: var(--ink-600); background: var(--paper-100); border: 1px solid var(--line); }
.uc-note-group ul { margin: 6px 0 0; padding: 0; list-style: none; display: flex; flex-direction: column; gap: 4px; }
.uc-note-group li { position: relative; padding-left: 9px; font-size: 10px; line-height: 1.5; color: var(--ink-600); word-break: break-word; }
.uc-note-group li::before { content: ''; position: absolute; left: 0; top: 6.5px; width: 4px; height: 4px; border-radius: 50%; background: #D9C7B1; }

.uc-assets { display: grid; grid-template-columns: repeat(auto-fit, minmax(240px, 1fr)); gap: 10px; }
.uc-asset {
  display: flex;
  align-items: flex-start;
  gap: 9px;
  padding: 9px 11px;
  border-radius: 12px;
  border: 1px solid var(--line-strong);
  background: #fff;
  font-family: inherit;
  text-align: left;
  cursor: pointer;
  transition: border-color .16s ease, background .16s ease, box-shadow .16s ease;
}
.uc-asset.is-selected { border-color: #FFB47A; background: #FFFBF5; box-shadow: 0 0 0 3px rgba(255, 122, 0, .10); }
.uc-asset:disabled { opacity: .5; cursor: not-allowed; }
.uc-asset__radio {
  flex: none;
  width: 15px;
  height: 15px;
  margin-top: 3px;
  border-radius: 50%;
  border: 1.5px solid #C9B9A6;
  display: grid;
  place-items: center;
}
.uc-asset.is-selected .uc-asset__radio { border-color: var(--brand-500); background: var(--brand-500); }
.uc-asset.is-selected .uc-asset__radio::after { content: ''; width: 6px; height: 6px; border-radius: 50%; background: #fff; }
.uc-asset__icon {
  flex: none;
  width: 28px;
  height: 28px;
  border-radius: 8px;
  display: grid;
  place-items: center;
  background: var(--paper-100);
  color: var(--ink-600);
  border: 1px solid var(--line);
}
.uc-asset.is-selected .uc-asset__icon { background: var(--brand-50); color: var(--brand-700); border-color: #F4D6BA; }
.uc-asset__body { flex: 1; min-width: 0; display: flex; flex-direction: column; gap: 3px; }
.uc-asset__name { display: flex; align-items: center; gap: 6px; font-size: 11.5px; font-weight: 700; color: var(--ink-900); line-height: 1.3; }
.uc-chip {
  font-style: normal;
  height: 18px;
  padding: 0 5px;
  display: inline-flex;
  align-items: center;
  border-radius: 5px;
  border: 1px solid #F4D6BA;
  background: var(--brand-50);
  color: var(--brand-700);
  font-size: 9px;
  font-weight: 700;
  white-space: nowrap;
}
.uc-asset__file { font: 500 9px/1.4 var(--font-code, Consolas, monospace); color: var(--ink-600); word-break: break-all; }
.uc-asset__file--muted { font-family: inherit; font-size: 9.5px; color: var(--ink-400); }
.uc-asset__desc { font-size: 10px; line-height: 1.5; color: var(--ink-600); }
.uc-asset__meta { font-size: 9.5px; line-height: 1.4; color: var(--ink-400); }

.uc-secure-note { display: flex; align-items: center; gap: 6px; font-size: 9.5px; line-height: 1.4; color: var(--ink-500); }
.uc-secure-note svg { flex: none; color: var(--success-600); }
.uc-secure-note code { font-family: var(--font-code, Consolas, monospace); font-size: 9px; color: var(--ink-700); }

.uc-progress { height: 7px; border-radius: 999px; background: var(--paper-200); overflow: hidden; }
.uc-progress i { display: block; height: 100%; border-radius: 999px; background: linear-gradient(90deg, #FF9238, #FF7A00); transition: width .16s linear; }
.uc-percent { font-size: 22px; font-weight: 700; color: var(--brand-600); white-space: nowrap; }

.uc-error {
  padding: 7px 10px;
  border-radius: 9px;
  border: 1px solid var(--danger-line);
  background: var(--danger-100);
  color: var(--danger-600);
  font-size: 10.5px;
  line-height: 1.5;
  word-break: break-word;
}

.uc-foot {
  flex: none;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  padding: 11px 18px 12px;
  border-top: 1px solid var(--line);
  background: linear-gradient(180deg, rgba(247, 241, 232, .45), rgba(247, 241, 232, .9));
}
.uc-foot__left { min-width: 0; display: flex; align-items: center; gap: 7px; font-size: 10.5px; color: var(--ink-600); }
.uc-foot__left > span:last-child { white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
.uc-foot__icon { flex: none; color: var(--success-600); }
.uc-foot__hint { font: 500 9.5px/1 var(--font-num); letter-spacing: .02em; color: var(--ink-400); white-space: nowrap; }
.uc-foot__actions { flex: none; display: flex; align-items: center; gap: 8px; }

.uc-switch {
  position: relative;
  flex: none;
  width: 28px;
  height: 16px;
  padding: 0;
  border: 0;
  border-radius: 999px;
  background: #DCD0BF;
  box-shadow: inset 0 1px 2px rgba(60, 40, 20, .16);
  cursor: pointer;
}
.uc-switch i { position: absolute; top: 2px; left: 2px; width: 12px; height: 12px; border-radius: 50%; background: #fff; box-shadow: 0 1px 2px rgba(0, 0, 0, .2); transition: left .16s ease; }
.uc-switch.is-on { background: var(--brand-500); box-shadow: inset 0 1px 2px rgba(120, 50, 0, .3); }
.uc-switch.is-on i { left: 14px; }

.uc-btn {
  height: 32px;
  padding: 0 13px;
  border-radius: 10px;
  border: 1px solid transparent;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 6px;
  font-family: inherit;
  font-size: 12px;
  font-weight: 600;
  line-height: 1;
  white-space: nowrap;
  flex: none;
  cursor: pointer;
  transition: background .16s ease, border-color .16s ease, filter .16s ease;
}
.uc-btn--sm { height: 28px; padding: 0 10px; border-radius: 8px; font-size: 11.5px; }
.uc-btn:disabled { opacity: .5; cursor: not-allowed; }
.uc-btn--primary {
  color: #fff;
  background: linear-gradient(180deg, #FF9238 0%, #F26A00 100%);
  border-color: #D95700;
  box-shadow: inset 0 1px 0 rgba(255, 255, 255, .35), 0 6px 14px -8px rgba(194, 74, 0, .75);
}
.uc-btn--primary:hover:not(:disabled) { filter: brightness(1.05); }
.uc-btn--outline { color: var(--ink-800); background: #fff; border-color: var(--line-strong); box-shadow: 0 1px 1px rgba(40, 25, 10, .04), inset 0 1px 0 #fff; }
.uc-btn--outline:hover:not(:disabled) { background: var(--paper-50); border-color: var(--ink-300); }
.uc-btn--ghost { color: var(--ink-600); background: transparent; }
.uc-btn--ghost:hover:not(:disabled) { background: var(--paper-100); color: var(--ink-900); }

.uc-fade-enter-active, .uc-fade-leave-active { transition: opacity .16s ease; }
.uc-fade-enter-from, .uc-fade-leave-to { opacity: 0; }

@media (max-width: 900px) {
  .uc-channel { display: none; }
  .uc-stats { display: none; }
}
</style>
