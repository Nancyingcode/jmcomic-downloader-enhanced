<script setup lang="ts">
import { computed, ref } from 'vue'
import { commands, SearchSort } from '../bindings.ts'
import { NSelect } from 'naive-ui'
import { PhListBullets, PhMagnifyingGlass, PhSquaresFour, PhX } from '@phosphor-icons/vue'
import ComicCard from '../components/ComicCard.vue'
import PanePager from '../components/PanePager.vue'
import { useStore } from '../store.ts'
import { useAppMessage } from '../useAppMessage.ts'
import { getCachedComicDetail, getComicDetail } from '../comicDetail.ts'

const store = useStore()

const message = useAppMessage()

const sortOptions: Array<{ label: string; value: SearchSort }> = [
  { label: '最新', value: 'Latest' },
  { label: '最多点击', value: 'View' },
  { label: '最多图片', value: 'Picture' },
  { label: '最多爱心', value: 'Like' },
]

const searchInput = ref<string>('')
const searching = ref<boolean>(false)
const sortSelected = ref<SearchSort>('Latest')
const searchPage = ref<number>(1)
const viewMode = ref<'grid' | 'list'>('grid')

const SEARCH_HISTORY_KEY = 'jmcomic.searchHistory'
const MAX_SEARCH_HISTORY = 10

function loadSearchHistory(): string[] {
  if (typeof localStorage === 'undefined') {
    return []
  }
  try {
    const rawHistory = localStorage.getItem(SEARCH_HISTORY_KEY)
    if (rawHistory === null) {
      return []
    }
    const parsedHistory: unknown = JSON.parse(rawHistory)
    if (!Array.isArray(parsedHistory)) {
      return []
    }
    return parsedHistory
      .filter((item): item is string => typeof item === 'string' && item.trim() !== '')
      .slice(0, MAX_SEARCH_HISTORY)
  } catch (error) {
    console.error('读取搜索历史失败', error)
    return []
  }
}

function persistSearchHistory(history: string[]) {
  if (typeof localStorage === 'undefined') {
    return
  }
  try {
    localStorage.setItem(SEARCH_HISTORY_KEY, JSON.stringify(history))
  } catch (error) {
    console.error('保存搜索历史失败', error)
  }
}

const searchHistory = ref<string[]>(loadSearchHistory())

function rememberSearch(keyword: string) {
  const normalizedKeyword = keyword.trim()
  if (normalizedKeyword === '') {
    return
  }
  const nextHistory = [
    normalizedKeyword,
    ...searchHistory.value.filter((item) => item !== normalizedKeyword),
  ].slice(0, MAX_SEARCH_HISTORY)
  searchHistory.value = nextHistory
  persistSearchHistory(nextHistory)
}

function clearSearchHistory() {
  searchHistory.value = []
  persistSearchHistory([])
}

const searchPageCount = computed(() => {
  const PAGE_SIZE = 80
  if (store.searchResult === undefined) {
    return 0
  }
  const total = store.searchResult.total
  return Math.ceil(total / PAGE_SIZE)
})

const sortLabel = computed(() => sortOptions.find((option) => option.value === sortSelected.value)?.label ?? '最新')

const totalText = computed(() => (store.searchResult === undefined ? '0' : store.searchResult.total.toLocaleString()))

const searchLikes = ref<Map<number, string>>(new Map())
let likesLoadToken = 0

async function loadSearchLikes(comics: Array<{ id: number }>) {
  const loadToken = ++likesLoadToken
  const nextLikes = new Map<number, string>()
  for (const comic of comics) {
    const cachedDetail = getCachedComicDetail(comic.id)
    if (cachedDetail !== undefined) {
      nextLikes.set(comic.id, cachedDetail.likes)
    }
  }
  searchLikes.value = nextLikes

  await Promise.all(
    comics.map(async (comic) => {
      if (nextLikes.has(comic.id)) {
        return
      }
      const detail = await getComicDetail(comic.id)
      if (detail === undefined || loadToken !== likesLoadToken) {
        return
      }
      const updatedLikes = new Map(searchLikes.value)
      updatedLikes.set(comic.id, detail.likes)
      searchLikes.value = updatedLikes
    }),
  )
}

async function search(keyword: string, page: number, sort: SearchSort) {
  if (searching.value) {
    message.warning('有搜索正在进行，请稍后再试', '', { source: 'search', dedupeKey: 'search-busy' })
    return
  }

  const normalizedKeyword = keyword.trim()
  if (normalizedKeyword !== '') {
    rememberSearch(normalizedKeyword)
  }

  searching.value = true
  searchPage.value = page
  likesLoadToken += 1
  searchLikes.value = new Map()

  const result = await commands.search(normalizedKeyword, page, sort)
  if (result.status === 'error') {
    console.error(result.error)
    searching.value = false
    return
  }
  const searchResultVariant = result.data
  if ('SearchResult' in searchResultVariant) {
    const respData = searchResultVariant.SearchResult
    if (respData.content.length === 0) {
      message.warning('什么都没有搜到，请尝试其他关键词', '', { source: 'search' })
      searching.value = false
      return
    }
    store.searchResult = respData
    void loadSearchLikes(respData.content)
  } else if ('Comic' in searchResultVariant) {
    const comic = searchResultVariant.Comic
    store.pickedComic = comic
    store.currentTabName = 'chapter'
  }

  searching.value = false
}

async function searchFromHistory(keyword: string) {
  searchInput.value = keyword
  await search(keyword, 1, sortSelected.value)
}
</script>

<template>
  <div class="pane-col">
    <header class="ui-pane-head">
      <div class="ui-pane-head__top">
        <div>
          <div class="ui-eyebrow">DISCOVER · 发现</div>
          <h2 class="ui-pane-title">今天想读点什么？<em>从搜索开始</em></h2>
        </div>
        <div v-if="store.searchResult !== undefined" class="ui-pane-meta">
          共 <strong>{{ totalText }}</strong> 条结果
        </div>
      </div>
      <div class="search-row">
        <div class="search-box">
          <PhMagnifyingGlass :size="17" class="search-box__icon" />
          <input
            v-model="searchInput"
            class="search-box__input"
            type="text"
            placeholder="关键词 / JM 号"
            spellcheck="false"
            @keydown.enter="search(searchInput.trim(), 1, sortSelected)" />
          <button
            v-if="searchInput !== ''"
            type="button"
            class="search-box__clear"
            title="清空关键词"
            @click="searchInput = ''">
            <PhX :size="10" weight="bold" />
          </button>
          <span class="ui-kbd">Enter</span>
        </div>
        <n-select
          class="search-select"
          size="medium"
          v-model:value="sortSelected"
          :options="sortOptions"
          :show-checkmark="false"
          @update:value="search(searchInput.trim(), 1, $event)" />
        <button
          type="button"
          class="ui-btn ui-btn--primary"
          :disabled="searching"
          @click="search(searchInput.trim(), 1, sortSelected)">
          <PhMagnifyingGlass :size="16" />
          {{ searching ? '搜索中' : '搜索' }}
        </button>
      </div>
      <div v-if="searchHistory.length > 0" class="search-history">
        <span class="search-history__label">最近搜索</span>
        <div class="search-history__list">
          <button
            v-for="keyword in searchHistory"
            :key="keyword"
            type="button"
            class="search-history__chip"
            :title="keyword"
            @click="searchFromHistory(keyword)">
            {{ keyword }}
          </button>
        </div>
        <button type="button" class="search-history__clear" title="清空搜索历史" @click="clearSearchHistory">
          清空
        </button>
      </div>
      <div v-if="store.searchResult !== undefined" class="catalog-sub">
        <div class="result-line">
          关键词 <strong>{{ store.searchResult.searchQuery }}</strong>
          <span class="ui-dot-sep" />
          排序 <strong>{{ sortLabel }}</strong>
        </div>
        <div class="view-toggle">
          <button
            type="button"
            class="view-toggle__btn"
            :class="{ 'is-active': viewMode === 'grid' }"
            title="网格视图"
            @click="viewMode = 'grid'">
            <PhSquaresFour :size="14" />
          </button>
          <button
            type="button"
            class="view-toggle__btn"
            :class="{ 'is-active': viewMode === 'list' }"
            title="列表视图"
            @click="viewMode = 'list'">
            <PhListBullets :size="14" />
          </button>
        </div>
      </div>
    </header>

    <div v-if="store.searchResult !== undefined" class="comic-grid" :class="{ 'is-list': viewMode === 'list' }">
      <ComicCard
        v-for="comicInSearch in store.searchResult.content"
        :key="comicInSearch.id"
        :comic-id="comicInSearch.id"
        :comic-title="comicInSearch.name"
        :comic-author="comicInSearch.author"
        :comic-category="comicInSearch.category"
        :comic-category-sub="comicInSearch.categorySub"
        :comic-downloaded="comicInSearch.isDownloaded"
        :comic-download-dir="comicInSearch.comicDownloadDir"
        :comic-update-at="comicInSearch.updateAt"
        :comic-likes="searchLikes.get(comicInSearch.id)"
        :comic-liked="comicInSearch.liked"
        :comic-favorite="comicInSearch.isFavorite"
        :layout="viewMode" />
    </div>
    <div v-else class="ui-empty">
      <span>输入关键词或 JM 号开始搜索</span>
      <span class="ui-hint">按 Enter 直接搜索，切换排序立即生效</span>
    </div>

    <PanePager
      v-if="searchPageCount > 0"
      :page="searchPage"
      :page-count="searchPageCount"
      :info="`第 ${searchPage} / ${searchPageCount} 页 · 每页 80 条`"
      @update:page="search(searchInput.trim(), $event, sortSelected)" />
  </div>
</template>
