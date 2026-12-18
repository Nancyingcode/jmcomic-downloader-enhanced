<script setup lang="ts">
import { ref, watch } from 'vue'
import { commands } from '../../bindings.ts'
import { useStore } from '../../store.ts'
import { PhFolderOpen } from '@phosphor-icons/vue'
import IconButton from '../../components/IconButton.vue'
import ChapterDownloadPanel from './components/ChapterDownloadPanel.vue'
import ChapterExportPanel from './components/ChapterExportPanel.vue'
import { NEmpty, useMessage } from 'naive-ui'

export type ChapterPaneMode = 'download' | 'export'

const store = useStore()

const message = useMessage()

const chapterPaneMode = ref<ChapterPaneMode>('download')
const reloading = ref(false)

watch(
  () => store.pickedComic,
  () => {
    chapterPaneMode.value = 'download'
  },
)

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
  <div class="h-full flex flex-col box-border">
    <n-empty v-if="store.pickedComic === undefined" description="请先选择漫画(搜索、收藏夹、每周必看、本地库存)" />
    <template v-else>
      <ChapterDownloadPanel
        v-if="chapterPaneMode === 'download'"
        v-model:chapter-pane-mode="chapterPaneMode"
        :reload="reloadPickedComic"
        :reloading="reloading" />
      <ChapterExportPanel
        v-else
        v-model:chapter-pane-mode="chapterPaneMode"
        :reload="reloadPickedComic"
        :reloading="reloading" />

      <div class="flex p-2 pt-0">
        <img
          class="w-24 mr-4 object-cover"
          :src="`https://cdn-msp3.18comic.vip/media/albums/${store.pickedComic.id}_3x4.jpg`"
          alt=""
          referrerpolicy="no-referrer" />
        <div class="flex flex-col w-full">
          <span class="font-bold text-lg line-clamp-2">{{ store.pickedComic.name }}</span>
          <span class="text-red">作者：{{ store.pickedComic.author }}</span>
          <span class="text-gray">标签：{{ store.pickedComic.tags }}</span>
          <IconButton
            v-if="store.pickedComic.isDownloaded"
            class="mt-auto mr-auto"
            title="打开下载目录"
            @click="showComicDownloadDirInFileManager">
            <PhFolderOpen :size="24" />
          </IconButton>
        </div>
      </div>
    </template>
  </div>
</template>
