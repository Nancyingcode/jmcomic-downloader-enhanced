<script setup lang="tsx">
import { Comic, commands } from '../../bindings.ts'
import { computed, nextTick, ref, useTemplateRef, watch, watchEffect } from 'vue'
import DownloadedComicCard from './components/DownloadedComicCard.vue'
import { open } from '@tauri-apps/plugin-dialog'
import { PhCheck, PhChecks, PhFilePdf, PhFileZip, PhFolderOpen, PhMagnifyingGlass, PhX } from '@phosphor-icons/vue'
import { useStore } from '../../store.ts'
import { DropdownOption, NDropdown, NSpin } from 'naive-ui'
import { PartialSelectionOptions, SelectionArea, SelectionEvent } from '@viselect/vue'
import UpdateDownloadedComicsButton from './components/UpdateDownloadedComicsButton.vue'
import PanePager from '../../components/PanePager.vue'
import { SelectionAreaApi } from '../../types.ts'

const store = useStore()

const selectionOptions: PartialSelectionOptions = {
  selectables: '.selectable',
  features: { deselectOnBlur: true },
  boundaries: '.downloaded-pane-selection-container',
}
const selectedIds = ref<Set<number>>(new Set())
const checkedIds = ref<Set<number>>(new Set())
const { dropdownX, dropdownY, dropdownShowing, dropdownOptions, showDropdown } = useDropdown()
const selectionAreaRef = useTemplateRef<SelectionAreaApi>('selectionAreaRef')
const listRef = useTemplateRef<HTMLElement>('listRef')

const PAGE_SIZE = 20
// 当前页码
const currentPage = ref<number>(1)
// 本地库存数据返回前显示 loading，避免误显示空列表
const loading = ref<boolean>(false)
// 本地库存搜索关键词
const searchKeyword = ref<string>('')
const normalizedSearchKeyword = computed<string>(() => searchKeyword.value.trim().toLowerCase())

function matchesSearchKeyword(comic: Comic, keyword: string): boolean {
  const comicId = String(comic.id)
  const searchFields = [
    comic.name,
    ...comic.author,
    ...comic.tags,
    comicId,
    `jm${comicId}`,
    `jm ${comicId}`,
  ]
  return searchFields.some((field) => field.toLowerCase().includes(keyword))
}

// 过滤结果由库存列表派生，不额外保存状态
const filteredComics = computed<Comic[]>(() => {
  if (normalizedSearchKeyword.value === '') {
    return store.downloadedComics
  }
  return store.downloadedComics.filter((comic) => matchesSearchKeyword(comic, normalizedSearchKeyword.value))
})

// 总页数
const pageCount = computed<number>(() => {
  if (filteredComics.value.length === 0) {
    return 1
  }
  return Math.ceil(filteredComics.value.length / PAGE_SIZE)
})
// 当前页的漫画
const currentPageComics = computed<Comic[]>(() => {
  const start = (currentPage.value - 1) * PAGE_SIZE
  const end = start + PAGE_SIZE
  return filteredComics.value.slice(start, end)
})
// 确保当前页码不超过总页数
watchEffect(() => {
  if (currentPage.value > pageCount.value) {
    currentPage.value = pageCount.value
  }
})

watch(searchKeyword, () => {
  currentPage.value = 1
})

watch([searchKeyword, currentPage], () => {
  selectedIds.value.clear()
  checkedIds.value.clear()
  selectionAreaRef.value?.selection?.clearSelection()
  listRef.value?.scrollTo({ top: 0 })
})

// 监听标签页变化，更新下载的漫画列表
watch(
  () => store.currentTabName,
  async () => {
    if (store.currentTabName !== 'downloaded') {
      return
    }

    loading.value = true
    try {
      store.downloadedComics = await commands.getDownloadedComics()
    } finally {
      loading.value = false
    }
  },
  { immediate: true },
)

async function selectExportDir() {
  if (store.config === undefined) {
    return
  }

  const selectedDirPath = await open({ directory: true })
  if (selectedDirPath === null) {
    return
  }

  store.config.exportDir = selectedDirPath
}

async function showExportDirInFileManager() {
  if (store.config === undefined) {
    return
  }
  const result = await commands.showPathInFileManager(store.config.exportDir)
  if (result.status === 'error') {
    console.error(result.error)
  }
}

function extractIds(elements: Element[]): number[] {
  return elements
    .map((element) => element.getAttribute('data-key'))
    .filter(Boolean)
    .map(Number)
}

function updateSelectedIds({
  store: {
    changed: { added, removed },
  },
}: SelectionEvent) {
  extractIds(added).forEach((id) => selectedIds.value.add(id))
  extractIds(removed).forEach((id) => selectedIds.value.delete(id))
}

function unselectAll({ event, selection }: SelectionEvent) {
  if (!event?.ctrlKey && !event?.metaKey) {
    selection.clearSelection()
    selectedIds.value.clear()
  }
}

function checkboxChecked(comic: Comic): boolean {
  return checkedIds.value.has(comic.id)
}

function handleCheckboxClick(comic: Comic) {
  if (checkedIds.value.has(comic.id)) {
    checkedIds.value.delete(comic.id)
  } else {
    checkedIds.value.add(comic.id)
  }
}

function handleContextMenu(comic: Comic) {
  if (selectedIds.value.has(comic.id)) {
    return
  }

  selectedIds.value.clear()
  selectedIds.value.add(comic.id)
}

async function exportCbz() {
  if (checkedIds.value.size === 0) {
    return
  }

  store.progressesPaneTabName = 'export'
  const comics = currentPageComics.value.filter((comic) => checkedIds.value.has(comic.id))
  for (const comic of comics) {
    const result = await commands.exportCbz(comic)
    if (result.status === 'error') {
      console.error(result.error)
      return
    }
  }
}

async function exportPdf() {
  if (checkedIds.value.size === 0) {
    return
  }

  store.progressesPaneTabName = 'export'
  const comics = currentPageComics.value.filter((comic) => checkedIds.value.has(comic.id))
  for (const comic of comics) {
    const result = await commands.exportPdf(comic)
    if (result.status === 'error') {
      console.error(result.error)
      return
    }
  }
}

function useDropdown() {
  const dropdownX = ref<number>(0)
  const dropdownY = ref<number>(0)
  const dropdownShowing = ref<boolean>(false)
  const dropdownOptions: DropdownOption[] = [
    {
      label: '勾选',
      key: 'check',
      icon: () => <PhCheck size={18} />,
      props: {
        onClick: () => {
          selectedIds.value.forEach((id) => checkedIds.value.add(id))
          dropdownShowing.value = false
        },
      },
    },
    {
      label: '取消勾选',
      key: 'uncheck',
      icon: () => <PhX size={18} />,
      props: {
        onClick: () => {
          selectedIds.value.forEach((id) => checkedIds.value.delete(id))
          dropdownShowing.value = false
        },
      },
    },
    {
      label: '全选',
      key: 'select-all',
      icon: () => <PhChecks size={18} />,
      props: {
        onClick: () => {
          currentPageComics.value.forEach((comic) => selectedIds.value.add(comic.id))
          dropdownShowing.value = false
        },
      },
    },
  ]

  async function showDropdown(e: MouseEvent) {
    dropdownShowing.value = false
    await nextTick()
    dropdownShowing.value = true
    dropdownX.value = e.clientX
    dropdownY.value = e.clientY
  }

  return {
    dropdownX,
    dropdownY,
    dropdownShowing,
    dropdownOptions,
    showDropdown,
  }
}
</script>

<template>
  <div v-if="store.config !== undefined" class="pane-col">
    <header class="ui-pane-head">
      <div class="ui-pane-head__top">
        <div>
          <div class="ui-eyebrow">LIBRARY · 本地库存</div>
          <h2 class="ui-pane-title">本地库存</h2>
        </div>
        <div class="ui-pane-meta">
          <template v-if="normalizedSearchKeyword !== ''">
            匹配 <strong>{{ filteredComics.length }}</strong> / {{ store.downloadedComics.length }} 本
          </template>
          <template v-else>
            共 <strong>{{ store.downloadedComics.length }}</strong> 本
          </template>
        </div>
      </div>
      <div class="lib-dir-row">
        <button type="button" class="lib-dir" title="点击更改导出目录" @click="selectExportDir">
          <span class="lib-dir__label">导出目录</span>
          <span class="lib-dir__path num">{{ store.config.exportDir }}</span>
        </button>
        <button type="button" class="ui-icon-btn" title="打开导出目录" @click="showExportDirInFileManager">
          <PhFolderOpen :size="15" />
        </button>
        <update-downloaded-comics-button />
      </div>
      <div class="search-box lib-search">
        <PhMagnifyingGlass :size="16" class="search-box__icon" />
        <input
          v-model="searchKeyword"
          class="search-box__input"
          type="text"
          placeholder="搜索本地库存：标题 / 作者 / JM 号 / 标签"
          spellcheck="false" />
        <button
          v-if="searchKeyword !== ''"
          type="button"
          class="search-box__clear"
          title="清空搜索"
          @click="searchKeyword = ''">
          <PhX :size="10" weight="bold" />
        </button>
      </div>
      <div class="lib-toolbar" :class="{ 'is-active': checkedIds.size > 0 }">
        <div class="sel-count">
          <span class="dotcheck"><PhCheck :size="10" weight="bold" /></span>
          已勾选 <span class="num">{{ checkedIds.size }}</span> 本
          <span class="sel-count__hint">· 左键拖动框选 · 右键更多</span>
        </div>
        <div class="toolbar-actions">
          <button
            type="button"
            class="ui-btn ui-btn--soft ui-btn--sm"
            :disabled="checkedIds.size === 0"
            @click="exportCbz">
            <PhFileZip :size="14" />导出 CBZ
          </button>
          <button
            type="button"
            class="ui-btn ui-btn--primary ui-btn--sm"
            :disabled="checkedIds.size === 0"
            @click="exportPdf">
            <PhFilePdf :size="14" />导出 PDF
          </button>
        </div>
      </div>
    </header>

    <div v-if="loading" class="ui-empty">
      <n-spin size="large" />
    </div>
    <template v-else>
      <SelectionArea ref="selectionAreaRef" :options="selectionOptions" @move="updateSelectedIds" @start="unselectAll" />
      <div ref="listRef" class="lib-list downloaded-pane-selection-container" @contextmenu="showDropdown">
        <div v-if="currentPageComics.length === 0" class="ui-empty">
          <template v-if="normalizedSearchKeyword !== ''">
            <span>没有匹配「{{ searchKeyword.trim() }}」的本地漫画</span>
            <span class="ui-hint">换个关键词，或清空搜索后查看全部库存</span>
          </template>
          <template v-else>
            <span>本地库存还是空的</span>
            <span class="ui-hint">下载完成的漫画会出现在这里</span>
          </template>
        </div>
        <DownloadedComicCard
          v-for="comic in currentPageComics"
          :key="comic.id"
          :data-key="comic.id"
          :class="['selectable', selectedIds.has(comic.id) ? 'is-selected' : '']"
          :comic="comic"
          :checkbox-checked="checkboxChecked"
          :handle-checkbox-click="handleCheckboxClick"
          :handle-context-menu="handleContextMenu" />
      </div>
    </template>

    <PanePager
      v-if="!loading"
      :page="currentPage"
      :page-count="pageCount"
      :info="`第 ${currentPage} / ${pageCount} 页 · 每页 ${PAGE_SIZE} 条`"
      @update:page="currentPage = $event" />

    <n-dropdown
      placement="bottom-start"
      trigger="manual"
      :x="dropdownX"
      :y="dropdownY"
      :options="dropdownOptions"
      :show="dropdownShowing"
      :on-clickoutside="() => (dropdownShowing = false)" />
  </div>
</template>
