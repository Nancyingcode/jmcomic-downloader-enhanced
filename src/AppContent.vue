<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
import { commands, type Config } from './bindings.ts'
import LoginDialog from './dialogs/LoginDialog.vue'
import MessageCenterDialog from './dialogs/MessageCenterDialog.vue'
import { useAppMessage } from './useAppMessage.ts'
import { useMessageCenterStore } from './stores/messageCenter.ts'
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
import ImmersiveTitlebar from './components/ImmersiveTitlebar.vue'

const store = useStore()

const message = useAppMessage()
const messageCenter = useMessageCenterStore()

const loginDialogShowing = ref<boolean>(false)
const aboutDialogShowing = ref<boolean>(false)
const logViewerShowing = ref<boolean>(false)
const settingsDialogShowing = ref<boolean>(false)
const messageCenterShowing = ref<boolean>(false)

const isLoggedIn = computed<boolean>(() => store.userProfile !== undefined)

const isTauriRuntime = '__TAURI_INTERNALS__' in window

// `npm run dev` 直接在浏览器中运行时没有 Tauri 后端，提供默认配置避免界面被 v-if 隐藏成白屏
function createBrowserPreviewConfig(): Config {
  return {
    username: '',
    password: '',
    downloadDir: '',
    exportDir: '',
    downloadFormat: 'Jpeg',
    dirFmt: '{comic_title}/{chapter_title}',
    proxyMode: 'System',
    proxyHost: '127.0.0.1',
    proxyPort: 7890,
    enableFileLogger: false,
    chapterConcurrency: 3,
    chapterDownloadIntervalSec: 0,
    imgConcurrency: 20,
    imgDownloadIntervalSec: 0,
    downloadAllFavoritesIntervalSec: 0,
    updateDownloadedComicsIntervalSec: 0,
    apiDomainMode: 'Domain3',
    customApiDomain: '',
    fetchedApiDomains: [],
    shouldDownloadCover: true,
    createPdfConcurrency: 4,
    enableMergePdf: true,
    exportSkipMode: 'None',
  }
}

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
  if (store.currentTabName === 'favorite') {
    store.currentTabName = 'search'
  }
  if (store.config !== undefined) {
    store.config.username = ''
    store.config.password = ''
  }
  message.success('已登出', '', { source: 'login' })
}

watch(
  () => store.config,
  async () => {
    if (store.config === undefined || !isTauriRuntime) {
      return
    }

    const result = await commands.saveConfig(store.config)
    if (result.status === 'error') {
      console.error(result.error)
      return
    }
    store.lastSyncedAt = Date.now()
    message.success('保存配置成功', '', { source: 'config', dedupeKey: 'config-save' })
  },
  { deep: true },
)

onMounted(async () => {
  // 屏蔽浏览器右键菜单；列表内部右键菜单由各面板自己处理
  document.oncontextmenu = (event) => {
    event.preventDefault()
  }
  if (!isTauriRuntime) {
    store.config = createBrowserPreviewConfig()
    store.lastSyncedAt = Date.now()
    return
  }
  // 获取配置
  store.config = await commands.getConfig()
  store.lastSyncedAt = Date.now()
  // 如果username和password不为空，尝试登录
  if (store.config.username !== '' && store.config.password !== '') {
    const result = await commands.login(store.config.username, store.config.password, 'startup-auto-login')
    if (result.status === 'error') {
      console.error(result.error)
      return
    }
    store.userProfile = result.data
    message.success('自动登录成功', '', { source: 'login' })
  }
})
</script>

<template>
  <div v-if="store.config !== undefined" class="shell">
    <ImmersiveTitlebar
      :logged-in="isLoggedIn"
      :user-name="store.userProfile?.username"
      :user-photo="store.userProfile?.photo"
      :unread-count="messageCenter.unreadCount"
      :unread-error-count="messageCenter.unreadErrorCount"
      @open-log="logViewerShowing = true"
      @open-message-center="messageCenterShowing = true"
      @open-settings="settingsDialogShowing = true"
      @open-about="aboutDialogShowing = true"
      @open-login="loginDialogShowing = true"
      @select-user-menu="handleUserMenu" />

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
    <MessageCenterDialog v-model:showing="messageCenterShowing" />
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
  .workspace { padding: 8px; gap: 8px; }
}
</style>
