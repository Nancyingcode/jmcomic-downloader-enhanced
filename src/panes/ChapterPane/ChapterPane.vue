<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { commands } from '../../bindings.ts'
import type { ChapterInfo } from '../../bindings.ts'
import { useStore } from '../../store.ts'
import { PhArrowClockwise, PhFolderOpen, PhPencilSimple } from '@phosphor-icons/vue'
import ChapterDownloadPanel from './components/ChapterDownloadPanel.vue'
import ChapterExportPanel from './components/ChapterExportPanel.vue'
import ComicCover from '../../components/ComicCover.vue'
import ChapterImagePreview from '../../components/ChapterImagePreview.vue'
import { useMessage } from 'naive-ui'

export type ChapterPaneMode = 'download' | 'export'

const store = useStore()

const message = useMessage()

const chapterPaneMode = ref<ChapterPaneMode>('download')
const reloading = ref(false)
const previewChapter = ref<ChapterInfo>()

const totalChapters = computed(() => store.pickedComic?.chapterInfos.length ?? 0)
const downloadedChapters = computed(
  () => store.pickedComic?.chapterInfos.filter((chapter) => chapter.isDownloaded === true).length ?? 0,
)
const downloadPercent = computed(() => {
  if (totalChapters.value === 0) {
    return 0
  }
  return Math.round((downloadedChapters.value / totalChapters.value) * 100)
})
const authorText = computed(() => (store.pickedComic?.author ?? []).join(' / '))
const comicTags = computed(() => (store.pickedComic?.tags ?? []).slice(0, 5))

watch(
  () => store.pickedComic,
  () => {
    chapterPaneMode.value = 'download'
    previewChapter.value = undefined
  },
)

function openChapterPreview(chapter: ChapterInfo) {
  previewChapter.value = chapter
}

async function reloadPickedComic() {
  if (store.pickedComic === undefined || reloading.value) {
    return
  }

  reloading.value = true
  const loadingMessage = message.loading('正在刷新漫画信息', { duration: 0 })
  try {
    const result = await commands.getComic(store.pickedComic.id)
    if (result.status === 'error') {
      console.error(result.error)
      loadingMessage.type = 'error'
      loadingMessage.content = `刷新漫画信息失败：${result.error.message}`
      setTimeout(() => loadingMessage.destroy(), 3000)
      return
    }

    store.pickedComic = result.data
    loadingMessage.type = 'success'
    loadingMessage.content = '刷新漫画信息成功'
    setTimeout(() => loadingMessage.destroy(), 1500)
  } finally {
    reloading.value = false
  }
}

async function showComicDownloadDirInFileManager() {
  if (store.pickedComic === undefined) {
    return
  }

  const comicDownloadDir = store.pickedComic.comicDownloadDir
  if (comicDownloadDir === undefined || comicDownloadDir === null) {
    console.error('comicDownloadDir的值为undefined或null')
    return
  }

  const result = await commands.showPathInFileManager(comicDownloadDir)
  if (result.status === 'error') {
    console.error(result.error)
  }
}
</script>

<template>
  <div class="chapter-pane">
    <div v-if="store.pickedComic === undefined" class="ui-empty">
      <span>请先选择一本漫画</span>
      <span class="ui-hint">在搜索、收藏夹、每周必看或本地库存中点击漫画</span>
    </div>
    <template v-else>
      <section class="chapter-hero">
        <ComicCover :comic-id="store.pickedComic.id" :comic-title="store.pickedComic.name" size="hero" />
        <div class="hero-main">
          <div class="hero-top">
            <h2 class="hero-title">{{ store.pickedComic.name }}</h2>
            <span class="hero-badge">JM <strong class="num">{{ store.pickedComic.id }}</strong></span>
            <div class="hero-actions">
              <button
                v-if="store.pickedComic.isDownloaded"
                type="button"
                class="ui-icon-btn"
                title="打开下载目录"
                @click="showComicDownloadDirInFileManager">
                <PhFolderOpen :size="15" />
              </button>
              <button
                type="button"
                class="ui-icon-btn"
                title="刷新漫画信息"
                :disabled="reloading"
                @click="reloadPickedComic">
                <PhArrowClockwise :size="15" :class="{ 'animate-spin': reloading }" />
              </button>
            </div>
          </div>
          <div v-if="authorText !== ''" class="hero-author">
            <PhPencilSimple :size="13" />
            <span>{{ authorText }}</span>
          </div>
          <div v-if="comicTags.length > 0" class="hero-tags">
            <span
              v-for="(tag, index) in comicTags"
              :key="tag"
              class="ui-tag"
              :class="{ 'ui-tag--brand': index === 0 }">
              {{ tag }}
            </span>
          </div>
          <div class="hero-meta">
            <span>共 <span class="num">{{ totalChapters }}</span> 话</span>
            <span class="ui-dot-sep" />
            <span>已下载 <span class="num">{{ downloadedChapters }}</span> / {{ totalChapters }} 话</span>
          </div>
          <div class="hero-progress">
            <div class="ui-bar">
              <div class="ui-bar__fill" :style="{ width: `${downloadPercent}%` }" />
            </div>
            <div class="hero-progress__label">已下载 <strong>{{ downloadPercent }}%</strong></div>
          </div>
        </div>
      </section>

      <ChapterDownloadPanel
        v-if="chapterPaneMode === 'download'"
        v-model:chapter-pane-mode="chapterPaneMode"
        :reload="reloadPickedComic"
        :reloading="reloading"
        @preview="openChapterPreview" />
      <ChapterExportPanel
        v-else
        v-model:chapter-pane-mode="chapterPaneMode"
        :reload="reloadPickedComic"
        :reloading="reloading"
        @preview="openChapterPreview" />
      <ChapterImagePreview
        v-if="previewChapter !== undefined"
        :key="`${store.pickedComic.id}:${previewChapter.chapterId}`"
        :comic="store.pickedComic"
        :chapter="previewChapter"
        @close="previewChapter = undefined" />
    </template>
  </div>
</template>
