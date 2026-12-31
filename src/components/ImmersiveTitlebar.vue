<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref } from 'vue'
import type { Component } from 'vue'
import { getCurrentWindow } from '@tauri-apps/api/window'
import { getVersion } from '@tauri-apps/api/app'
import { NAvatar, NButton, NDropdown } from 'naive-ui'
import type { DropdownOption } from 'naive-ui'
import {
  PhArrowCircleUp,
  PhBell,
  PhBookOpen,
  PhBookmarkSimple,
  PhBooks,
  PhCalendarBlank,
  PhCaretDown,
  PhClockCounterClockwise,
  PhGearSix,
  PhInfo,
  PhMagnifyingGlass,
  PhMinus,
  PhSquare,
  PhUser,
  PhX,
} from '@phosphor-icons/vue'
import { useStore } from '../store.ts'
import { useUpdateStore } from '../stores/update.ts'
import type { CurrentTabName } from '../types.ts'

const props = defineProps<{
  loggedIn: boolean
  userName?: string
  userPhoto?: string
  unreadCount?: number
  unreadErrorCount?: number
}>()

const emit = defineEmits<{
  (event: 'open-log'): void
  (event: 'open-message-center'): void
  (event: 'open-update'): void
  (event: 'open-settings'): void
  (event: 'open-about'): void
  (event: 'open-login'): void
  (event: 'select-user-menu', key: string | number): void
}>()

const messageBellTitle = computed(() => {
  const unreadCount = props.unreadCount ?? 0
  if (unreadCount === 0) {
    return '消息中心'
  }
  return `消息中心（${unreadCount} 条未读）`
})

const store = useStore()
const updateStore = useUpdateStore()

const updateReady = computed<boolean>(() => updateStore.hasActiveUpdate)
const updateTooltip = computed<string>(() => {
  const state = updateStore.state
  const release = state.release
  if (release === null) {
    return '软件更新'
  }
  if (state.phase === 'ready') {
    return `更新已就绪：v${release.version}`
  }
  if (state.phase === 'downloading' || state.phase === 'verifying') {
    return `正在准备更新 v${release.version}（${updateStore.progressPercent}%）`
  }
  return `发现新版本 v${release.version}`
})

const navItems: Array<{ name: CurrentTabName; label: string; icon: Component }> = [
  { name: 'search', label: '搜索', icon: PhMagnifyingGlass },
  { name: 'favorite', label: '收藏夹', icon: PhBookmarkSimple },
  { name: 'weekly', label: '每周必看', icon: PhCalendarBlank },
  { name: 'downloaded', label: '本地库存', icon: PhBooks },
  { name: 'chapter', label: '章节详情', icon: PhBookOpen },
]

function isNavItemDisabled(name: CurrentTabName): boolean {
  return name === 'favorite' && !props.loggedIn
}

function selectNavItem(name: CurrentTabName) {
  if (isNavItemDisabled(name)) {
    return
  }
  store.currentTabName = name
}

const userMenuOptions: DropdownOption[] = [
  { label: '关于', key: 'about' },
  { type: 'divider' },
  { label: '登出', key: 'logout' },
]

const versionLabel = ref<string>('')
const isEnhancedBuild = ref<boolean>(false)
const syncTime = computed<string>(() => {
  if (store.lastSyncedAt === undefined) {
    return ''
  }
  const date = new Date(store.lastSyncedAt)
  const pad = (value: number) => String(value).padStart(2, '0')
  return `${pad(date.getMonth() + 1)}/${pad(date.getDate())} ${pad(date.getHours())}:${pad(date.getMinutes())}`
})

// 非 Tauri 环境（例如浏览器里调试前端）没有窗口能力，这里统一按空实现跳过
const appWindow = '__TAURI_INTERNALS__' in window ? getCurrentWindow() : undefined
const isMaximized = ref<boolean>(false)
let unlistenResized: (() => void) | undefined

async function syncMaximized() {
  if (appWindow === undefined) {
    return
  }
  isMaximized.value = await appWindow.isMaximized()
}

onMounted(async () => {
  try {
    const version = await getVersion()
    // 顶栏只展示主次版本：0.18.0-enhanced.4 -> v0.18，并单独标记 enhanced 版本线
    if (version.includes('-enhanced.')) {
      const base = version.slice(0, version.indexOf('-enhanced.'))
      versionLabel.value = `v${base.replace(/\.\d+$/, '')}`
      isEnhancedBuild.value = true
    } else {
      versionLabel.value = `v${version.replace(/\.\d+$/, '')}`
    }
  } catch (error) {
    console.error(error)
  }

  await syncMaximized()
  if (appWindow !== undefined) {
    unlistenResized = await appWindow.onResized(syncMaximized)
  }
})

onUnmounted(() => {
  unlistenResized?.()
})

function isInteractiveTarget(target: EventTarget | null) {
  return target instanceof Element && target.closest('button, a, input') !== null
}

async function handleTitlebarMouseDown(event: MouseEvent) {
  if (event.button !== 0 || isInteractiveTarget(event.target) || appWindow === undefined) {
    return
  }
  // startDragging 会接管鼠标捕获导致 dblclick 不再触发，双击最大化必须先在这里分派
  if (event.detail === 2) {
    await appWindow.toggleMaximize()
    return
  }
  await appWindow.startDragging()
}

async function minimizeWindow() {
  await appWindow?.minimize()
}

async function toggleMaximizeWindow() {
  await appWindow?.toggleMaximize()
}

async function closeWindow() {
  await appWindow?.close()
}
</script>

<template>
  <header class="titlebar" @mousedown="handleTitlebarMouseDown">
    <div class="titlebar__brand">
      <div class="brand__mark">
        <PhBookOpen :size="18" weight="fill" />
      </div>
      <div class="brand__name">JM 下载器</div>
      <div v-if="versionLabel !== ''" class="brand__ver">{{ versionLabel }}</div>
      <div v-if="isEnhancedBuild" class="brand__enh">ENHANCED</div>
    </div>
    <span class="titlebar__sep" />
    <div class="titlebar__sync">
      <span class="sync__dot" />
      <span class="sync__label">本地数据已同步</span>
      <span v-if="syncTime !== ''" class="sync__time">{{ syncTime }}</span>
    </div>

    <nav class="titlebar__nav">
      <button
        v-for="item in navItems"
        :key="item.name"
        type="button"
        class="nav__item"
        :class="{
          'is-active': store.currentTabName === item.name,
          'is-disabled': isNavItemDisabled(item.name),
        }"
        :disabled="isNavItemDisabled(item.name)"
        :aria-disabled="isNavItemDisabled(item.name)"
        :title="isNavItemDisabled(item.name) ? '登录后查看收藏夹' : item.label"
        @click="selectNavItem(item.name)">
        <component :is="item.icon" :size="15" />
        <span class="nav__label">{{ item.label }}</span>
        <span v-if="item.name === 'downloaded' && store.downloadedComics.length > 0" class="nav__badge">
          {{ store.downloadedComics.length }}
        </span>
      </button>
    </nav>

    <div class="titlebar__right">
      <span v-if="store.downloadSpeed !== ''" class="speed-chip">
        <span class="speed-chip__pulse" />
        {{ store.downloadSpeed }}
      </span>
      <button
        type="button"
        class="titlebar__icon titlebar__bell"
        :title="messageBellTitle"
        @click="emit('open-message-center')">
        <PhBell :size="18" />
        <span
          v-if="(props.unreadCount ?? 0) > 0"
          class="bell-badge"
          :class="{ 'bell-badge--error': (props.unreadErrorCount ?? 0) > 0 }">
          {{ (props.unreadCount ?? 0) > 99 ? '99+' : props.unreadCount }}
        </span>
      </button>
      <button
        type="button"
        class="titlebar__icon titlebar__upd"
        :class="{ 'titlebar__upd--ready': updateReady }"
        :title="updateTooltip"
        @click="emit('open-update')">
        <PhArrowCircleUp :size="18" :weight="updateReady ? 'bold' : 'regular'" />
      </button>
      <button type="button" class="titlebar__icon" title="日志" @click="emit('open-log')">
        <PhClockCounterClockwise :size="18" />
      </button>
      <button type="button" class="titlebar__icon" title="配置" @click="emit('open-settings')">
        <PhGearSix :size="18" />
      </button>
      <template v-if="loggedIn">
        <n-dropdown
          trigger="click"
          placement="bottom-end"
          :options="userMenuOptions"
          @select="emit('select-user-menu', $event)">
          <button type="button" class="user-chip" :title="userName">
            <n-avatar
              round
              :size="26"
              :src="userPhoto"
              fallback-src="https://cdn-msp.18comic.vip/templates/frontend/airav/img/title-png/more-ms-jm.webp?v=2" />
            <span class="user-chip__name">{{ userName }}</span>
            <PhCaretDown :size="12" class="user-chip__caret" />
          </button>
        </n-dropdown>
      </template>
      <template v-else>
        <button type="button" class="titlebar__icon" title="关于" @click="emit('open-about')">
          <PhInfo :size="18" />
        </button>
        <n-button type="primary" size="small" @click="emit('open-login')">
          <template #icon>
            <PhUser :size="15" />
          </template>
          登录
        </n-button>
      </template>
      <span class="titlebar__divider" />
      <div class="caption-group">
        <button type="button" class="caption-btn" title="最小化" aria-label="最小化" @click="minimizeWindow">
          <PhMinus :size="15" weight="bold" />
        </button>
        <button
          type="button"
          class="caption-btn"
          :title="isMaximized ? '还原' : '最大化'"
          :aria-label="isMaximized ? '还原' : '最大化'"
          @click="toggleMaximizeWindow">
          <PhSquare :size="14" />
        </button>
        <button
          type="button"
          class="caption-btn caption-btn--close"
          title="关闭"
          aria-label="关闭"
          @click="closeWindow">
          <PhX :size="15" weight="bold" />
        </button>
      </div>
    </div>
  </header>
</template>

<style scoped>
.titlebar {
  position: relative;
  z-index: 20;
  flex: none;
  height: 64px;
  display: flex;
  align-items: center;
  padding: 0 9px 0 16px;
  background:
    radial-gradient(520px 130px at 7% 0%, rgba(255, 151, 52, .14) 0%, rgba(255, 151, 52, 0) 72%),
    radial-gradient(520px 130px at 89% 0%, rgba(54, 160, 120, .08) 0%, rgba(54, 160, 120, 0) 72%),
    linear-gradient(180deg, rgba(255, 252, 247, .98) 0%, rgba(255, 250, 243, .93) 100%);
  box-shadow: inset 0 1px 0 rgba(255, 255, 255, .92), 0 1px 0 rgba(219, 206, 188, .42);
  user-select: none;
}

.titlebar::after {
  content: '';
  position: absolute;
  left: 18px;
  right: 18px;
  bottom: 0;
  height: 1px;
  background: linear-gradient(
    90deg,
    rgba(221, 209, 193, 0),
    rgba(221, 209, 193, .72) 10%,
    rgba(221, 209, 193, .5) 52%,
    rgba(221, 209, 193, .72) 90%,
    rgba(221, 209, 193, 0)
  );
  pointer-events: none;
}

.titlebar__brand { display: flex; align-items: center; gap: 10px; position: relative; z-index: 2; flex: none; }

.brand__mark {
  width: 34px;
  height: 34px;
  border-radius: 10px;
  display: grid;
  place-items: center;
  color: #fff;
  background: linear-gradient(150deg, #FF9A3D 0%, #FF7A00 47%, #D85400 100%);
  box-shadow: inset 0 1px 0 rgba(255, 255, 255, .38), 0 7px 14px -7px rgba(194, 74, 0, .7);
}

.brand__name { font-size: 15px; font-weight: 700; letter-spacing: .01em; color: var(--ink-900); white-space: nowrap; }

.brand__ver {
  height: 20px;
  padding: 0 6px;
  display: inline-flex;
  align-items: center;
  border-radius: 6px;
  border: 1px solid #F5D5B6;
  background: var(--brand-50);
  color: var(--brand-700);
  font: 700 9.5px/1 var(--font-num);
  letter-spacing: .07em;
  white-space: nowrap;
}

.brand__enh {
  height: 19px;
  padding: 0 6px;
  display: inline-flex;
  align-items: center;
  border-radius: 6px;
  border: 1px solid #2B2118;
  background: #2B2118;
  color: #FFF3E4;
  font: 700 8.5px/1 var(--font-num);
  letter-spacing: .12em;
  white-space: nowrap;
}

.titlebar__sep {
  flex: none;
  width: 1px;
  height: 24px;
  margin: 0 14px;
  background: linear-gradient(180deg, rgba(33, 26, 19, 0), rgba(33, 26, 19, .12) 25%, rgba(33, 26, 19, .12) 75%, rgba(33, 26, 19, 0));
}

.titlebar__sync { display: flex; align-items: center; gap: 7px; position: relative; z-index: 2; flex: none; white-space: nowrap; }

.sync__dot { width: 8px; height: 8px; border-radius: 50%; background: var(--success-500); box-shadow: 0 0 0 4px rgba(31, 158, 107, .12); }
.sync__label { font-size: 12px; font-weight: 600; color: #276B52; }
.sync__time { font: 500 10.5px/1 var(--font-num); letter-spacing: .03em; color: #8E7F70; }

.titlebar__nav {
  position: absolute;
  left: 50%;
  top: 50%;
  transform: translate(-50%, -50%);
  z-index: 2;
  display: flex;
  align-items: center;
  gap: 2px;
  padding: 4px;
  border-radius: 14px;
  border: 1px solid rgba(225, 213, 197, .82);
  background: linear-gradient(180deg, rgba(244, 238, 229, .94), rgba(239, 232, 222, .84));
  box-shadow: inset 0 1px 2px rgba(64, 43, 18, .055), 0 1px 0 rgba(255, 255, 255, .7);
}

.nav__item {
  flex: none;
  height: 38px;
  padding: 0 12px;
  border: 0;
  border-radius: 10px;
  background: transparent;
  display: flex;
  align-items: center;
  gap: 6px;
  font-family: var(--font-ui);
  font-size: 12.5px;
  font-weight: 600;
  line-height: 1;
  color: #6B5E51;
  white-space: nowrap;
  cursor: pointer;
  transition: background .16s ease, color .16s ease, box-shadow .16s ease;
}
.nav__item:hover { color: var(--ink-900); }
.nav__item.is-disabled,
.nav__item:disabled {
  opacity: .42;
  cursor: not-allowed;
}
.nav__item.is-disabled:hover { color: #6B5E51; }
.nav__item.is-active {
  background: linear-gradient(180deg, #FFFFFF 0%, #FFFBF5 100%);
  color: var(--ink-900);
  box-shadow:
    0 1px 2px rgba(54, 38, 20, .10),
    0 9px 16px -13px rgba(80, 50, 20, .42),
    inset 0 0 0 1px rgba(242, 211, 180, .88);
}
.nav__item.is-active svg { color: var(--brand-600); }

.nav__badge {
  height: 18px;
  min-width: 18px;
  padding: 0 5px;
  border-radius: 6px;
  display: grid;
  place-items: center;
  background: #E8DDCF;
  color: #5B4D3F;
  font: 600 10px/1 var(--font-num);
  letter-spacing: .02em;
}
.nav__item.is-active .nav__badge { background: var(--brand-500); color: #fff; }

.titlebar__right { margin-left: auto; display: flex; align-items: center; gap: 4px; position: relative; z-index: 2; }

.speed-chip {
  height: 30px;
  display: flex;
  align-items: center;
  gap: 6px;
  padding: 0 10px;
  border-radius: 9px;
  border: 1px solid #CFEEDD;
  background: #EDF9F3;
  color: #146B49;
  font: 600 11.5px/1 var(--font-num);
  letter-spacing: .02em;
  white-space: nowrap;
  box-shadow: inset 0 1px 0 rgba(255, 255, 255, .7);
}
.speed-chip__pulse { width: 6px; height: 6px; border-radius: 50%; background: var(--success-500); box-shadow: 0 0 0 3px rgba(31, 158, 107, .16); }

.titlebar__icon {
  width: 32px;
  height: 32px;
  padding: 0;
  border: 1px solid rgba(228, 216, 200, .92);
  border-radius: 9px;
  background: rgba(255, 255, 255, .72);
  color: var(--ink-600);
  display: grid;
  place-items: center;
  flex: none;
  cursor: pointer;
  box-shadow: 0 1px 1px rgba(40, 25, 10, .03), inset 0 1px 0 #fff;
  transition: background .16s ease, border-color .16s ease, color .16s ease;
}
.titlebar__icon:hover { background: #fff; border-color: #F4D6BA; color: var(--brand-700); }

.titlebar__upd { position: relative; }
.titlebar__upd--ready,
.titlebar__upd--ready:hover {
  background: var(--brand-50);
  border-color: #F4D3B2;
  color: var(--brand-700);
}
.titlebar__upd--ready::after {
  content: '';
  position: absolute;
  top: -3px;
  right: -3px;
  width: 9px;
  height: 9px;
  border-radius: 50%;
  background: var(--brand-500);
  box-shadow: 0 0 0 2px #FFFCF7;
}

.titlebar__bell { position: relative; }
.bell-badge {
  position: absolute;
  top: -5px;
  right: -5px;
  min-width: 16px;
  height: 16px;
  padding: 0 4px;
  border-radius: 999px;
  background: var(--brand-500);
  color: #fff;
  font: 600 9px/16px var(--font-num);
  text-align: center;
  box-shadow: 0 0 0 2px #FFFCF7;
}
.bell-badge--error { background: var(--danger-500); }

.user-chip {
  height: 34px;
  display: flex;
  align-items: center;
  gap: 7px;
  padding: 3px 9px 3px 3px;
  border: 1px solid #E7DDD0;
  border-radius: 999px;
  background: rgba(255, 255, 255, .78);
  flex: none;
  cursor: pointer;
  box-shadow: 0 1px 2px rgba(45, 30, 12, .04), inset 0 1px 0 #fff;
}
.user-chip:hover { background: #fff; }
.user-chip__name {
  max-width: 92px;
  font-size: 12px;
  font-weight: 500;
  color: var(--ink-700);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}
.user-chip__caret { color: var(--ink-400); flex: none; }

.titlebar__divider {
  width: 1px;
  height: 24px;
  margin: 0 5px 0 7px;
  background: linear-gradient(180deg, rgba(33, 26, 19, 0), rgba(33, 26, 19, .12) 25%, rgba(33, 26, 19, .12) 75%, rgba(33, 26, 19, 0));
}

.caption-group { display: flex; align-items: center; gap: 2px; }

.caption-btn {
  width: 40px;
  height: 34px;
  padding: 0;
  border: 0;
  border-radius: 9px;
  background: transparent;
  color: #5F5346;
  display: grid;
  place-items: center;
  flex: none;
  cursor: pointer;
  transition: background .16s ease, color .16s ease;
}
.caption-btn:hover { background: var(--paper-100); color: var(--ink-900); }
.caption-btn--close:hover { background: var(--danger-100); color: var(--danger-600); }

/* 居中胶囊在 1400px 以下会与右侧操作区重叠，回到文档流并隐藏同步状态 */
@media (max-width: 1400px) {
  .titlebar__sep,
  .titlebar__sync { display: none; }
  .titlebar__nav { position: static; transform: none; margin-left: 12px; }
}

@media (max-width: 1100px) {
  .titlebar { padding: 0 6px 0 12px; gap: 6px; }
  .titlebar__nav { margin-left: 2px; padding: 3px; }
  .nav__item { height: 34px; padding: 0 9px; }
  .nav__label,
  .brand__ver,
  .brand__enh,
  .user-chip__name { display: none; }
  .user-chip { padding: 3px; gap: 4px; }
  .caption-btn { width: 34px; }
}
</style>
