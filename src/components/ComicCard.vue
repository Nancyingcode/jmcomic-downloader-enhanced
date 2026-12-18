<script setup lang="ts">
import { CategoryRespData, CategorySubRespData, commands } from '../bindings.ts'
import { useStore } from '../store.ts'
import IconButton from './IconButton.vue'
import ComicCover from './ComicCover.vue'
import { PhDownloadSimple, PhFolderOpen, PhPencilSimple } from '@phosphor-icons/vue'

const store = useStore()

const props = defineProps<{
  comicId: number
  comicTitle: string
  comicAuthor: string
  comicCategory: CategoryRespData
  comicCategorySub: CategorySubRespData
  comicDownloaded: boolean
  comicDownloadDir: string
}>()

async function pickComic() {
  const result = await commands.getComic(props.comicId)
  if (result.status === 'error') {
    console.error(result.error)
    return
  }
  store.pickedComic = result.data
  store.currentTabName = 'chapter'
}

async function downloadComic() {
  const result = await commands.downloadComic(props.comicId)
  if (result.status === 'error') {
    console.error(result.error)
    return
  }
}

async function showComicDownloadDirInFileManager() {
  if (store.config === undefined) {
    return
  }
  const result = await commands.showPathInFileManager(props.comicDownloadDir)
  if (result.status === 'error') {
    console.error(result.error)
  }
}
</script>

<template>
  <article class="comic">
    <button type="button" class="comic__cover" :title="comicTitle" @click="pickComic">
      <ComicCover :comic-id="comicId" :comic-title="comicTitle" size="md" :downloaded="comicDownloaded" />
    </button>
    <div class="comic__body">
      <button type="button" class="comic__title" :title="comicTitle" @click="pickComic">{{ comicTitle }}</button>
      <div class="comic__author">
        <PhPencilSimple :size="12" />
        <span class="comic__author-name">{{ comicAuthor }}</span>
      </div>
      <div class="comic__tags">
        <span v-if="comicCategory?.title" class="ui-tag">{{ comicCategory.title }}</span>
        <span v-if="comicCategorySub?.title" class="ui-tag">{{ comicCategorySub.title }}</span>
      </div>
      <div class="comic__foot">
        <span class="comic__id num">JM {{ comicId }}</span>
        <div class="comic__actions">
          <IconButton v-if="comicDownloaded" title="打开下载目录" @click="showComicDownloadDirInFileManager">
            <PhFolderOpen :size="15" />
          </IconButton>
          <IconButton variant="brand" title="一键下载所有章节" @click="downloadComic">
            <PhDownloadSimple :size="15" />
          </IconButton>
        </div>
      </div>
    </div>
  </article>
</template>

<style scoped>
.comic {
  min-width: 0;
  display: flex;
  gap: 12px;
  padding: 10px;
  border-radius: 12px;
  border: 1px solid var(--line);
  background: #fff;
  box-shadow: 0 1px 2px rgba(50, 35, 18, .03);
  transition: border-color .16s ease, box-shadow .16s ease;
}
.comic:hover {
  border-color: #F0C9A6;
  box-shadow: 0 10px 22px -16px rgba(120, 70, 20, .35);
}

.comic__cover {
  flex: none;
  padding: 0;
  border: 0;
  border-radius: 9px;
  background: transparent;
  cursor: pointer;
}
.comic__body { flex: 1; min-width: 0; display: flex; flex-direction: column; padding: 2px 0 1px; }
.comic__title {
  display: -webkit-box;
  -webkit-line-clamp: 2;
  -webkit-box-orient: vertical;
  overflow: hidden;
  padding: 0;
  border: 0;
  background: transparent;
  text-align: left;
  font-family: var(--font-ui);
  font-size: 14.5px;
  line-height: 1.38;
  font-weight: 600;
  letter-spacing: -.01em;
  color: var(--ink-900);
  cursor: pointer;
}
.comic__title:hover { color: var(--brand-600); }
.comic__author {
  display: flex;
  align-items: center;
  gap: 4px;
  margin-top: 5px;
  font-size: 11.5px;
  color: var(--ink-500);
  white-space: nowrap;
  overflow: hidden;
}
.comic__author svg { flex: none; color: var(--brand-500); }
.comic__author-name { overflow: hidden; text-overflow: ellipsis; }
.comic__tags { display: flex; flex-wrap: wrap; gap: 4px; margin-top: 7px; }
.comic__foot { display: flex; align-items: center; gap: 6px; margin-top: auto; padding-top: 8px; }
.comic__id { font-size: 10.5px; font-weight: 500; letter-spacing: .04em; color: var(--ink-400); white-space: nowrap; }
.comic__actions { margin-left: auto; display: flex; align-items: center; gap: 4px; }
</style>
