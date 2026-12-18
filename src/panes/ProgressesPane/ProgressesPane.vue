<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref } from 'vue'
import { commands, events } from '../../bindings.ts'
import { open } from '@tauri-apps/plugin-dialog'
import { PhFolderOpen, PhGearSix, PhPencilSimple } from '@phosphor-icons/vue'
import { useStore } from '../../store.ts'
import SettingsDialog from '../../dialogs/SettingsDialog/SettingsDialog.vue'
import UncompletedProgresses from './components/UncompletedProgresses.vue'
import CompletedProgresses from './components/CompletedProgresses.vue'
import ExportProgresses from './components/ExportProgresses.vue'
import { ProgressData, ProgressesPaneTabName } from '../../types.ts'

const store = useStore()

const settingsDialogShowing = ref<boolean>(false)

const stateCounts = computed(() => {
  const counts = { downloading: 0, paused: 0, pending: 0, failed: 0, completed: 0 }
  store.progresses.forEach(({ state }) => {
    if (state === 'Downloading') {
      counts.downloading += 1
    } else if (state === 'Paused') {
      counts.paused += 1
    } else if (state === 'Pending') {
      counts.pending += 1
    } else if (state === 'Failed') {
      counts.failed += 1
    } else {
      counts.completed += 1
    }
  })
  return counts
})

const uncompletedCount = computed(
  () => stateCounts.value.downloading + stateCounts.value.paused + stateCounts.value.pending + stateCounts.value.failed,
)

const tabs = computed<Array<{ name: ProgressesPaneTabName; label: string; count: number }>>(() => [
  { name: 'uncompleted', label: '未完成', count: uncompletedCount.value },
  { name: 'completed', label: '已完成', count: stateCounts.value.completed },
  { name: 'export', label: '导出', count: store.exportProgressCount },
])

const isExportTab = computed(() => store.progressesPaneTabName === 'export')

const title = computed(() => (isExportTab.value ? '导出队列' : '下载队列'))

const activeCount = computed(() => {
  if (store.progressesPaneTabName === 'completed') {
    return stateCounts.value.completed
  }
  if (store.progressesPaneTabName === 'export') {
    return store.exportProgressCount
  }
  return uncompletedCount.value
})

const subText = computed(() => {
  const counts = stateCounts.value
  if (store.progressesPaneTabName === 'completed') {
    return counts.completed === 0 ? '暂无已完成任务' : `${counts.completed} 个已完成`
  }
  if (store.progressesPaneTabName === 'export') {
    return store.exportProgressCount === 0 ? '暂无导出任务' : `${store.exportProgressCount} 个导出任务`
  }
  const parts: string[] = []
  if (counts.downloading > 0) parts.push(`${counts.downloading} 个下载中`)
  if (counts.paused > 0) parts.push(`${counts.paused} 个暂停`)
  if (counts.pending > 0) parts.push(`${counts.pending} 个排队`)
  if (counts.failed > 0) parts.push(`${counts.failed} 个失败`)
  return parts.length === 0 ? '暂无任务' : parts.join(' · ')
})

const dirPath = computed(() => {
  if (store.config === undefined) {
    return ''
  }
  return isExportTab.value ? store.config.exportDir : store.config.downloadDir
})

let unListenDownloadEvent: (() => void) | undefined
onMounted(async () => {
  await events.downloadEvent
    .listen(async ({ payload: { event, data } }) => {
      if (event === 'Speed') {
        store.downloadSpeed = data.speed
      } else if (event === 'Sleeping') {
        const progressData = store.progresses.get(data.chapterId)
        if (progressData !== undefined) {
          progressData.indicator = `将在${data.remainingSec}秒后继续下载`
        }
      } else if (event === 'TaskCreate') {
        const { chapterInfo, downloadedImgCount, totalImgCount } = data

        store.progresses.set(chapterInfo.chapterId, {
          ...data,
          percentage: 0,
          indicator: `排队中 ${downloadedImgCount}/${totalImgCount}`,
        })
      } else if (event === 'TaskUpdate') {
        const { chapterId, state, downloadedImgCount, totalImgCount } = data

        const progressData = store.progresses.get(chapterId)
        if (progressData === undefined) {
          return
        }

        progressData.state = state
        progressData.downloadedImgCount = downloadedImgCount
        progressData.totalImgCount = totalImgCount

        if (state === 'Completed') {
          progressData.chapterInfo.isDownloaded = true
          await syncPickedComic()
          await syncComicInSearch(progressData)
          await syncComicInFavorite(progressData)
          await syncComicInWeekly(progressData)
        }

        progressData.percentage = (downloadedImgCount / totalImgCount) * 100

        let indicator = ''
        if (state === 'Pending') {
          indicator = `排队中`
        } else if (state === 'Downloading') {
          indicator = `下载中`
        } else if (state === 'Paused') {
          indicator = `已暂停`
        } else if (state === 'Completed') {
          indicator = `下载完成`
        } else if (state === 'Failed') {
          indicator = `下载失败`
        }
        if (totalImgCount !== 0) {
          indicator += ` ${downloadedImgCount}/${totalImgCount}`
        }

        progressData.indicator = indicator
      } else if (event === 'TaskDelete') {
        store.progresses.delete(data.chapterId)
      }
    })
    .then((unListenFn) => {
      unListenDownloadEvent = unListenFn
    })
})

onUnmounted(() => {
  unListenDownloadEvent?.()
})

async function syncPickedComic() {
  if (store.pickedComic === undefined) {
    return
  }
  const result = await commands.getSyncedComic(store.pickedComic)
  if (result.status === 'error') {
    console.error(result.error)
    return
  }
  Object.assign(store.pickedComic, result.data)
}

async function syncComicInSearch(progressData: ProgressData) {
  if (store.searchResult === undefined) {
    return
  }
  const comic = store.searchResult.content.find((comic) => comic.id === progressData.comic.id)
  if (comic === undefined) {
    return
  }
  const result = await commands.getSyncedComicInSearch(comic)
  if (result.status === 'error') {
    console.error(result.error)
    return
  }
  Object.assign(comic, result.data)
}

async function syncComicInFavorite(progressData: ProgressData) {
  if (store.getFavoriteResult === undefined) {
    return
  }
  const comic = store.getFavoriteResult.list.find((comic) => comic.id === progressData.comic.id)
  if (comic === undefined) {
    return
  }
  const result = await commands.getSyncedComicInFavorite(comic)
  if (result.status === 'error') {
    console.error(result.error)
    return
  }
  Object.assign(comic, result.data)
}

async function syncComicInWeekly(progressData: ProgressData) {
  if (store.getWeeklyResult === undefined) {
    return
  }
  const comic = store.getWeeklyResult.list.find((comic) => comic.id === progressData.comic.id)
  if (comic === undefined) {
    return
  }
  const result = await commands.getSyncedComicInWeekly(comic)
  if (result.status === 'error') {
    console.error(result.error)
    return
  }
  Object.assign(comic, result.data)
}

async function showDirInFileManager() {
  if (store.config === undefined || dirPath.value === '') {
    return
  }
  const result = await commands.showPathInFileManager(dirPath.value)
  if (result.status === 'error') {
    console.error(result.error)
  }
}

async function selectDir() {
  if (store.config === undefined) {
    return
  }

  const selectedDirPath = await open({ directory: true })
  if (selectedDirPath === null) {
    return
  }

  if (isExportTab.value) {
    store.config.exportDir = selectedDirPath
  } else {
    store.config.downloadDir = selectedDirPath
  }
}
</script>

<template>
  <div v-if="store.config !== undefined" class="progresses">
    <header class="progresses__head">
      <div class="progresses__title-row">
        <span class="progresses__title">{{ title }}</span>
        <span class="count-pill">{{ activeCount }}</span>
        <span class="progresses__sub">{{ subText }}</span>
        <div class="progresses__actions">
          <button type="button" class="ui-icon-btn" title="配置" @click="settingsDialogShowing = true">
            <PhGearSix :size="15" />
          </button>
        </div>
      </div>
      <div class="ui-seg" role="tablist">
        <button
          v-for="tab in tabs"
          :key="tab.name"
          type="button"
          role="tab"
          :aria-selected="store.progressesPaneTabName === tab.name"
          class="ui-seg__item"
          :class="{ 'is-active': store.progressesPaneTabName === tab.name }"
          @click="store.progressesPaneTabName = tab.name">
          {{ tab.label }}<span class="ui-seg__num">{{ tab.count }}</span>
        </button>
      </div>
      <div class="ui-dirbar progresses__dirbar">
        <div class="ui-dirbar__icon">
          <PhFolderOpen :size="14" />
        </div>
        <div class="ui-dirbar__text">
          <div class="ui-dirbar__label">{{ isExportTab ? '导出目录' : '下载目录' }}</div>
          <div class="ui-dirbar__path" :title="dirPath">{{ dirPath }}</div>
        </div>
        <button type="button" class="ui-icon-btn" title="打开目录" @click="showDirInFileManager">
          <PhFolderOpen :size="14" />
        </button>
        <button type="button" class="ui-icon-btn" title="更改目录" @click="selectDir">
          <PhPencilSimple :size="14" />
        </button>
      </div>
    </header>
    <div class="progresses__body">
      <UncompletedProgresses v-show="store.progressesPaneTabName === 'uncompleted'" />
      <CompletedProgresses v-show="store.progressesPaneTabName === 'completed'" />
      <ExportProgresses v-show="store.progressesPaneTabName === 'export'" />
    </div>
    <SettingsDialog v-model:showing="settingsDialogShowing" />
  </div>
</template>

<style scoped>
.progresses { height: 100%; min-height: 0; display: flex; flex-direction: column; }
.progresses__head { flex: none; padding: 14px 16px 0; }
.progresses__title-row { display: flex; align-items: center; gap: 7px; min-height: 24px; }
.progresses__title {
  font-size: 15px;
  font-weight: 700;
  letter-spacing: -.01em;
  color: var(--ink-900);
  white-space: nowrap;
}
.count-pill {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  height: 20px;
  min-width: 20px;
  padding: 0 6px;
  border-radius: 999px;
  border: 1px solid #EBE1D4;
  background: var(--paper-100);
  font: 600 10.5px/1 var(--font-num);
  color: var(--ink-600);
}
.progresses__sub {
  margin-left: 1px;
  font-size: 10.5px;
  color: var(--ink-400);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}
.progresses__actions { margin-left: auto; display: flex; align-items: center; gap: 2px; flex: none; }
.progresses__actions .ui-icon-btn { border-color: transparent; background: transparent; box-shadow: none; }
.progresses__head .ui-seg { margin-top: 10px; }
.progresses__dirbar { margin-top: 10px; }
.progresses__body { flex: 1; min-height: 0; display: flex; flex-direction: column; overflow: hidden; }
.progresses__body > * { flex: 1; min-height: 0; }
</style>
