<script setup lang="ts">
import { CategoryRespData, CategorySubRespData, type Comic, commands } from '../bindings.ts'
import { computed, ref, watch } from 'vue'
import { useStore } from '../store.ts'
import IconButton from './IconButton.vue'
import ComicCover from './ComicCover.vue'
import { PhDownloadSimple, PhFolderOpen, PhHeart, PhInfo, PhPencilSimple } from '@phosphor-icons/vue'
import { NPopover } from 'naive-ui'
import { getComicDetail, rememberComicDetail } from '../comicDetail.ts'

const store = useStore()

const props = defineProps<{
  comicId: number
  comicTitle: string
  comicAuthor: string
  comicCategory: CategoryRespData
  comicCategorySub: CategorySubRespData
  comicDownloaded: boolean
  comicDownloadDir: string
  comicUpdateAt?: number
  comicLikes?: string
  comicLiked?: boolean
  comicFavorite?: boolean
  layout?: 'grid' | 'list'
}>()

// 搜索与每周必看接口的更新时间单位不一致（秒/毫秒都可能），统一换算到毫秒展示
const updateDateText = computed<string>(() => {
  const rawValue = props.comicUpdateAt
  if (rawValue === undefined || rawValue <= 0) {
    return ''
  }
  const timestamp = rawValue < 1_000_000_000_000 ? rawValue * 1000 : rawValue
  const date = new Date(timestamp)
  if (Number.isNaN(date.getTime())) {
    return ''
  }
  const pad = (value: number) => String(value).padStart(2, '0')
  return `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())}`
})

const detailShowing = ref<boolean>(false)
const detail = ref<Comic>()
const detailLoading = ref<boolean>(false)
const detailFailed = ref<boolean>(false)

watch(detailShowing, (isShowing) => {
  if (isShowing) {
    void ensureDetail()
  }
})

async function ensureDetail() {
  if (detailLoading.value || detail.value !== undefined) {
    return
  }
  detailLoading.value = true
  detailFailed.value = false
  try {
    const comic = await getComicDetail(props.comicId)
    if (comic === undefined) {
      detailFailed.value = true
      return
    }
    detail.value = comic
  } finally {
    detailLoading.value = false
  }
}

async function pickComic() {
  const result = await commands.getComic(props.comicId)
  if (result.status === 'error') {
    console.error(result.error)
    return
  }
  rememberComicDetail(result.data)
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
  <article class="comic" :class="{ 'is-list': layout === 'list' }">
    <button type="button" class="comic__cover" :title="comicTitle" @click="pickComic">
      <ComicCover :comic-id="comicId" :comic-title="comicTitle" size="md" :downloaded="comicDownloaded" />
    </button>
    <div class="comic__body">
      <div class="comic__head">
        <button type="button" class="comic__title" :title="comicTitle" @click="pickComic">{{ comicTitle }}</button>
        <div v-if="comicFavorite || comicDownloaded || comicLiked" class="comic__badges">
          <span v-if="comicFavorite" class="ui-pill ui-pill--orange">已收藏</span>
          <span v-if="comicDownloaded" class="ui-pill ui-pill--success">已下载</span>
          <span v-if="comicLiked" class="ui-pill ui-pill--muted">已赞</span>
        </div>
      </div>
      <div class="comic__author">
        <PhPencilSimple :size="12" />
        <span class="comic__author-name">{{ comicAuthor }}</span>
        <span class="ui-dot-sep" />
        <span class="comic__id num">JM {{ comicId }}</span>
        <template v-if="comicLikes !== undefined && comicLikes !== ''">
          <span class="ui-dot-sep" />
          <span class="comic__likes num" title="点赞数">
            <PhHeart :size="11" weight="fill" />
            {{ comicLikes }}
          </span>
        </template>
      </div>
      <div class="comic__tags">
        <span v-if="comicCategory?.title" class="ui-tag">{{ comicCategory.title }}</span>
        <span v-if="comicCategorySub?.title" class="ui-tag">{{ comicCategorySub.title }}</span>
        <span v-if="updateDateText !== ''" class="comic__updated num">更新 {{ updateDateText }}</span>
      </div>
      <div class="comic__foot">
        <div class="comic__actions">
          <n-popover v-model:show="detailShowing" trigger="click" placement="left" :width="320">
            <template #trigger>
              <IconButton title="查看详情">
                <PhInfo :size="15" />
              </IconButton>
            </template>
            <div class="comic-detail">
              <div v-if="detailLoading" class="comic-detail__loading">正在加载详情…</div>
              <div v-else-if="detailFailed" class="comic-detail__loading">详情加载失败，请稍后重试</div>
              <template v-else-if="detail !== undefined">
                <div class="comic-detail__stats">
                  <span>共 {{ detail.chapterInfos.length }} 话</span>
                  <span>浏览 {{ detail.total_views }}</span>
                  <span>点赞 {{ detail.likes }}</span>
                  <span>评论 {{ detail.comment_total }}</span>
                </div>
                <div class="comic-detail__desc">
                  {{ detail.description.trim() !== '' ? detail.description : '暂无简介' }}
                </div>
              </template>
              <div v-else class="comic-detail__loading">正在准备详情…</div>
            </div>
          </n-popover>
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
.comic__head { display: flex; flex-wrap: wrap; align-items: flex-start; gap: 4px 6px; }
.comic__badges { display: flex; flex-wrap: wrap; gap: 4px; margin-left: auto; }
.comic__title {
  flex: 1 1 120px;
  min-width: 0;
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
.comic__tags { display: flex; flex-wrap: wrap; align-items: center; gap: 4px; margin-top: 7px; }
.comic__updated { margin-left: auto; font-size: 10px; font-weight: 500; color: var(--ink-400); white-space: nowrap; }
.comic__foot { display: flex; align-items: center; gap: 6px; margin-top: auto; padding-top: 8px; }
.comic__id { font-size: 10.5px; font-weight: 500; letter-spacing: .04em; color: var(--ink-400); white-space: nowrap; }
.comic__likes {
  flex: none;
  display: inline-flex;
  align-items: center;
  gap: 3px;
  font-size: 10.5px;
  font-weight: 600;
  color: var(--brand-600);
  white-space: nowrap;
}
.comic__likes svg { color: var(--brand-500); }
.comic__actions { margin-left: auto; display: flex; align-items: center; gap: 4px; }

.comic.is-list .comic__body {
  display: grid;
  grid-template-columns: minmax(0, 1fr) auto;
  grid-template-areas:
    "head foot"
    "author author"
    "tags tags";
  column-gap: 8px;
}
.comic.is-list .comic__head { grid-area: head; }
.comic.is-list .comic__author { grid-area: author; margin-top: 4px; }
.comic.is-list .comic__tags { grid-area: tags; margin-top: 4px; }
.comic.is-list .comic__foot { grid-area: foot; margin-top: 0; padding-top: 0; align-self: start; }

.comic-detail { display: flex; flex-direction: column; gap: 8px; }
.comic-detail__stats { display: flex; flex-wrap: wrap; gap: 8px; font: 600 11px/1 var(--font-num); color: var(--ink-600); }
.comic-detail__desc {
  max-height: 200px;
  overflow: auto;
  font-size: 12px;
  line-height: 1.55;
  color: var(--ink-700);
  white-space: pre-wrap;
  word-break: break-word;
}
.comic-detail__loading { font-size: 12px; color: var(--ink-400); }
</style>
