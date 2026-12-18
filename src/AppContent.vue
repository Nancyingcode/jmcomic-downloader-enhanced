<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
import type { Component } from 'vue'
import { commands } from './bindings.ts'
import { NAvatar, NButton, NDropdown, NIcon, useMessage } from 'naive-ui'
import type { DropdownOption } from 'naive-ui'
import { getVersion } from '@tauri-apps/api/app'
import {
  PhBookOpen,
  PhBookmarkSimple,
  PhBooks,
  PhCalendarBlank,
  PhCaretDown,
  PhClockCounterClockwise,
  PhGearSix,
  PhInfo,
  PhMagnifyingGlass,
  PhUser,
} from '@phosphor-icons/vue'
import LoginDialog from './dialogs/LoginDialog.vue'
import SearchPane from './panes/SearchPane.vue'
import ChapterPane from './panes/ChapterPane/ChapterPane.vue'
import ProgressesPane from './panes/ProgressesPane/ProgressesPane.vue'
import FavoritePane from './panes/FavoritePane.vue'
import AboutDialog from './dialogs/AboutDialog.vue'
import DownloadedPane from './panes/DownloadedPane/DownloadedPane.vue'
import { useStore } from './store.ts'
import LogDialog from './dialogs/LogDialog.vue'
import WeeklyPane from './panes/WeeklyPane.vue'
import SettingsDialog from './dialogs/SettingsDialog/SettingsDialog.vue'
import { CurrentTabName } from './types.ts'

const store = useStore()

const message = useMessage()

const loginDialogShowing = ref<boolean>(false)
const aboutDialogShowing = ref<boolean>(false)
const logViewerShowing = ref<boolean>(false)
const settingsDialogShowing = ref<boolean>(false)

const isLoggedIn = computed<boolean>(() => store.userProfile !== undefined)

const versionLabel = ref<string>('')
onMounted(async () => {
  try {
    const version = await getVersion()
    // 顶栏只展示主次版本：0.18.0 -> v0.18
    versionLabel.value = `v${version.replace(/\.\d+$/, '')}`
  } catch (error) {
    console.error(error)
  }
})

const navItems: Array<{ name: CurrentTabName; label: string; icon: Component }> = [
  { name: 'search', label: '搜索', icon: PhMagnifyingGlass },
  { name: 'favorite', label: '收藏夹', icon: PhBookmarkSimple },
  { name: 'weekly', label: '每周必看', icon: PhCalendarBlank },
  { name: 'downloaded', label: '本地库存', icon: PhBooks },
  { name: 'chapter', label: '章节详情', icon: PhBookOpen },
]

const userMenuOptions: DropdownOption[] = [
  { label: '关于', key: 'about' },
  { type: 'divider' },
  { label: '登出', key: 'logout' },
]

function handleUserMenu(key: string | number) {
  if (key === 'about') {
    aboutDialogShowing.value = true
  } else if (key === 'logout') {
    logout()
  }
}

function logout() {
  store.userProfile = undefined
  store.getFavoriteResult = undefined
  if (store.config !== undefined) {
    store.config.username = ''
    store.config.password = ''
  }
  message.success('已登出')
}

watch(
  () => store.config,
  async () => {
    if (store.config === undefined) {
      return
    }

    const result = await commands.saveConfig(store.config)
    if (result.status === 'error') {
      console.error(result.error)
      return
    }
    message.success('保存配置成功')
  },
  { deep: true },
)

onMounted(async () => {
  // 屏蔽浏览器右键菜单；列表内部右键菜单由各面板自己处理
  document.oncontextmenu = (event) => {
    event.preventDefault()
  }
  // 获取配置
  store.config = await commands.getConfig()
  // 如果username和password不为空，尝试登录
  if (store.config.username !== '' && store.config.password !== '') {
    const result = await commands.login(store.config.username, store.config.password)
    if (result.status === 'error') {
      console.error(result.error)
      return
    }
    store.userProfile = result.data
    message.success('自动登录成功')
  }
})
</script>

<template>
  <div v-if="store.config !== undefined" class="shell">
    <header class="topbar">
      <div class="brand">
        <div class="brand__mark">
          <PhBookOpen :size="17" weight="fill" />
        </div>
        <div class="brand__name">JM 下载器</div>
        <div v-if="versionLabel !== ''" class="brand__ver">{{ versionLabel }}</div>
      </div>
      <nav class="nav">
        <button
          v-for="item in navItems"
          :key="item.name"
          type="button"
          class="nav__item"
          :class="{ 'is-active': store.currentTabName === item.name }"
          :title="item.label"
          @click="store.currentTabName = item.name">
          <component :is="item.icon" :size="16" />
          <span class="nav__label">{{ item.label }}</span>
          <span v-if="item.name === 'downloaded' && store.downloadedComics.length > 0" class="nav__badge">
            {{ store.downloadedComics.length }}
          </span>
        </button>
      </nav>
      <div class="topbar__spacer" />
      <div class="topbar__right">
        <span v-if="store.downloadSpeed !== ''" class="speed-chip">
          <span class="speed-chip__pulse" />
          {{ store.downloadSpeed }}
        </span>
        <button type="button" class="topbar__icon" title="日志" @click="logViewerShowing = true">
          <PhClockCounterClockwise :size="19" />
        </button>
        <button type="button" class="topbar__icon" title="配置" @click="settingsDialogShowing = true">
          <PhGearSix :size="19" />
        </button>
        <template v-if="isLoggedIn">
          <n-dropdown trigger="click" placement="bottom-end" :options="userMenuOptions" @select="handleUserMenu">
            <button type="button" class="user-chip" :title="store.userProfile?.username">
              <n-avatar
                round
                :size="26"
                :src="store.userProfile?.photo"
                fallback-src="https://cdn-msp.18comic.vip/templates/frontend/airav/img/title-png/more-ms-jm.webp?v=2" />
              <span class="user-chip__name">{{ store.userProfile?.username }}</span>
              <PhCaretDown :size="12" class="user-chip__caret" />
            </button>
          </n-dropdown>
        </template>
        <template v-else>
          <button type="button" class="topbar__icon" title="关于" @click="aboutDialogShowing = true">
            <PhInfo :size="19" />
          </button>
          <n-button type="primary" size="small" @click="loginDialogShowing = true">
            <template #icon>
              <n-icon>
                <PhUser />
              </n-icon>
            </template>
            登录
          </n-button>
        </template>
      </div>
    </header>

    <main class="workspace">
      <section class="panel panel--content">
        <div v-show="store.currentTabName === 'search'" class="pane"><SearchPane /></div>
        <div v-show="store.currentTabName === 'favorite'" class="pane"><FavoritePane /></div>
        <div v-show="store.currentTabName === 'weekly'" class="pane"><WeeklyPane /></div>
        <div v-show="store.currentTabName === 'downloaded'" class="pane"><DownloadedPane /></div>
        <div v-show="store.currentTabName === 'chapter'" class="pane"><ChapterPane /></div>
      </section>
      <section class="panel panel--queue">
        <ProgressesPane />
      </section>
    </main>

    <LoginDialog v-model:showing="loginDialogShowing" />
    <AboutDialog v-model:showing="aboutDialogShowing" />
    <LogDialog v-model:showing="logViewerShowing" />
    <SettingsDialog v-model:showing="settingsDialogShowing" />
  </div>
</template>

<style scoped>
.shell {
  height: 100vh;
  display: flex;
  flex-direction: column;
  overflow: hidden;
  background: var(--paper-100);
}

.topbar {
  flex: none;
  height: 58px;
  display: flex;
  align-items: center;
  gap: 14px;
  padding: 0 18px;
  background: rgba(255, 252, 247, .95);
  border-bottom: 1px solid var(--line);
}

.brand { display: flex; align-items: center; gap: 9px; flex: none; }

.brand__mark {
  width: 30px;
  height: 30px;
  border-radius: 9px;
  display: grid;
  place-items: center;
  color: #fff;
  background: linear-gradient(150deg, #FF9A3D 0%, #FF7A00 45%, #D85400 100%);
  box-shadow: inset 0 1px 0 rgba(255, 255, 255, .35), 0 6px 12px -6px rgba(194, 74, 0, .65);
}

.brand__name { font-size: 14.5px; font-weight: 700; letter-spacing: .01em; color: var(--ink-900); white-space: nowrap; }

.brand__ver {
  padding: 3px 5px;
  border-radius: 6px;
  border: 1px solid #F5D5B6;
  background: var(--brand-50);
  color: var(--brand-700);
  font-size: 9px;
  font-weight: 700;
  letter-spacing: .1em;
  line-height: 1;
  white-space: nowrap;
}

.nav { display: flex; align-items: center; gap: 2px; margin-left: 8px; min-width: 0; }

.nav__item {
  display: flex;
  align-items: center;
  gap: 6px;
  height: 34px;
  padding: 0 11px;
  border: 0;
  border-radius: 9px;
  background: transparent;
  font-family: var(--font-ui);
  font-size: 13px;
  font-weight: 500;
  color: var(--ink-600);
  white-space: nowrap;
  cursor: pointer;
  transition: background .16s ease, color .16s ease;
}

.nav__item:hover { background: var(--paper-100); color: var(--ink-900); }

.nav__item.is-active {
  background: var(--brand-50);
  color: var(--brand-700);
  font-weight: 600;
  box-shadow: inset 0 0 0 1px #F7DCC2;
}

.nav__badge {
  margin-left: 1px;
  padding: 3px 4px;
  border-radius: 5px;
  background: var(--ink-900);
  color: #fff;
  font: 600 10px/1 var(--font-num);
}

.nav__item.is-active .nav__badge { background: var(--brand-600); }

.topbar__spacer { margin-left: auto; }
.topbar__right { display: flex; align-items: center; gap: 6px; flex: none; }

.topbar__icon {
  width: 32px;
  height: 32px;
  border-radius: 9px;
  display: grid;
  place-items: center;
  border: 1px solid transparent;
  background: transparent;
  color: var(--ink-600);
  cursor: pointer;
}

.topbar__icon:hover { background: var(--paper-100); color: var(--ink-900); }

.speed-chip {
  display: flex;
  align-items: center;
  gap: 6px;
  height: 28px;
  padding: 0 9px;
  border-radius: 8px;
  border: 1px solid #CFEEDD;
  background: #EDF9F3;
  color: #146B49;
  font: 600 11.5px/1 var(--font-num);
  letter-spacing: .02em;
  white-space: nowrap;
}

.speed-chip__pulse {
  width: 6px;
  height: 6px;
  border-radius: 50%;
  background: #1F9E6B;
  box-shadow: 0 0 0 3px rgba(31, 158, 107, .16);
}

.user-chip {
  display: flex;
  align-items: center;
  gap: 7px;
  padding: 3px 8px 3px 3px;
  border: 0;
  border-radius: 999px;
  background: transparent;
  cursor: pointer;
}

.user-chip:hover { background: var(--paper-100); }

.user-chip__name {
  max-width: 120px;
  font-size: 12px;
  font-weight: 500;
  color: var(--ink-700);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.user-chip__caret { color: var(--ink-400); }

.workspace {
  flex: 1;
  min-height: 0;
  display: flex;
  gap: 12px;
  padding: 12px;
  background: linear-gradient(180deg, #F3ECE3 0%, #EFE7DC 100%);
}

.panel {
  position: relative;
  min-width: 0;
  min-height: 0;
  display: flex;
  flex-direction: column;
  overflow: hidden;
  border-radius: 14px;
  border: 1px solid #E9DFD2;
  background: var(--paper-50);
  box-shadow: 0 1px 2px rgba(54, 38, 20, .04), 0 20px 40px -32px rgba(42, 29, 13, .38);
}

.panel--content { flex: 1.42; }
.panel--queue { flex: 1; background: #FBF8F3; }

.pane { height: 100%; min-height: 0; overflow: hidden; }

:global(.n-notification-main__header) {
  @apply break-words;
}

@media (max-width: 1100px) {
  .topbar { padding: 0 12px; gap: 8px; }
  .nav { margin-left: 2px; }
  .nav__item { padding: 0 9px; }
  .nav__label, .brand__ver, .user-chip__name { display: none; }
  .brand__name { font-size: 13px; }
  .workspace { padding: 8px; gap: 8px; }
}
</style>
