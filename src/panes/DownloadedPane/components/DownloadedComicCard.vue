<script setup lang="ts">
import { computed } from 'vue'
import { Comic, commands } from '../../../bindings.ts'
import { useStore } from '../../../store.ts'
import { PhCheck, PhFilePdf, PhFileZip, PhFolderOpen, PhPencilSimple } from '@phosphor-icons/vue'
import IconButton from '../../../components/IconButton.vue'
import ComicCover from '../../../components/ComicCover.vue'

const store = useStore()

const props = defineProps<{
  comic: Comic
  checkboxChecked: (comic: Comic) => boolean
  handleCheckboxClick: (comic: Comic) => void
  handleContextMenu: (comic: Comic) => void
}>()

const checked = computed(() => props.checkboxChecked(props.comic))
const chapterCount = computed(() => props.comic.chapterInfos.length)
const authorText = computed(() => props.comic.author.join(' / '))
const tags = computed(() => props.comic.tags.slice(0, 2))

function pickComic() {
  store.pickedComic = props.comic
  store.currentTabName = 'chapter'
}

async function exportCbz() {
  store.progressesPaneTabName = 'export'
  const result = await commands.exportCbz(props.comic)
  if (result.status === 'error') {
    console.error(result.error)
    return
  }
}

async function exportPdf() {
  store.progressesPaneTabName = 'export'
  const result = await commands.exportPdf(props.comic)
  if (result.status === 'error') {
    console.error(result.error)
    return
  }
}

async function showComicDownloadDirInFileManager() {
  if (store.config === undefined) {
    return
  }

  const comicDownloadDir = props.comic.comicDownloadDir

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
  <div class="lib-row" :class="{ 'is-checked': checked }" @contextmenu="handleContextMenu(comic)">
    <button
      type="button"
      class="ui-check"
      :class="{ 'is-checked': checked }"
      :title="checked ? '取消勾选' : '勾选'"
      @click.stop="handleCheckboxClick(comic)">
      <PhCheck :size="11" weight="bold" />
    </button>
    <button type="button" class="lib-row__cover" :title="comic.name" @click="pickComic">
      <ComicCover :comic-id="comic.id" :comic-title="comic.name" size="sm" />
    </button>
    <div class="lib-main">
      <div class="lib-row__name">
        <button type="button" class="lib-row__title" :title="comic.name" @click="pickComic">{{ comic.name }}</button>
        <span v-for="tag in tags" :key="tag" class="ui-tag">{{ tag }}</span>
      </div>
      <div class="lib-row__sub">
        <PhPencilSimple :size="12" />
        <span class="lib-row__author">{{ authorText }}</span>
        <span class="ui-dot-sep" />
        <span class="num">JM {{ comic.id }}</span>
      </div>
      <div class="lib-row__meta">
        <span>共 <span class="num">{{ chapterCount }}</span> 话</span>
      </div>
    </div>
    <div class="lib-actions">
      <IconButton title="打开下载目录" @click="showComicDownloadDirInFileManager">
        <PhFolderOpen :size="15" />
      </IconButton>
      <IconButton title="导出 cbz" @click="exportCbz">
        <PhFileZip :size="15" />
      </IconButton>
      <IconButton title="导出 pdf" @click="exportPdf">
        <PhFilePdf :size="15" />
      </IconButton>
    </div>
  </div>
</template>

<style scoped>
.lib-row {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 8px 10px;
  border-radius: 12px;
  border: 1px solid var(--line);
  background: #fff;
  box-shadow: 0 1px 2px rgba(45, 30, 12, .03);
  transition: border-color .16s ease, box-shadow .16s ease, background .16s ease;
}
.lib-row.is-checked {
  border-color: #F1C29A;
  background: #FFFBF6;
  box-shadow: 0 0 0 2px rgba(255, 122, 0, .07);
}
.lib-row__cover {
  flex: none;
  padding: 0;
  border: 0;
  border-radius: 7px;
  background: transparent;
  cursor: pointer;
}
.lib-main { flex: 1; min-width: 0; }
.lib-row__name { display: flex; align-items: center; gap: 6px; min-width: 0; }
.lib-row__title {
  padding: 0;
  border: 0;
  background: transparent;
  font-family: var(--font-ui);
  font-size: 13.5px;
  font-weight: 600;
  color: var(--ink-900);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
  cursor: pointer;
}
.lib-row__title:hover { color: var(--brand-600); }
.lib-row__sub {
  display: flex;
  align-items: center;
  gap: 6px;
  margin-top: 4px;
  font-size: 10.5px;
  color: var(--ink-500);
  white-space: nowrap;
  overflow: hidden;
}
.lib-row__sub svg { flex: none; color: var(--brand-500); }
.lib-row__author { overflow: hidden; text-overflow: ellipsis; }
.lib-row__meta {
  display: flex;
  align-items: center;
  gap: 6px;
  margin-top: 5px;
  font-size: 10px;
  color: var(--ink-400);
  white-space: nowrap;
}
.lib-actions { margin-left: auto; display: flex; align-items: center; gap: 4px; flex: none; }
</style>
