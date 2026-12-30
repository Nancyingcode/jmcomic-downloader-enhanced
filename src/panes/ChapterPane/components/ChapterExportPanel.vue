<script setup lang="tsx">
import { PartialSelectionOptions, SelectionArea, SelectionEvent } from '@viselect/vue'
import { computed, defineComponent, nextTick, PropType, ref, watch, watchEffect, useTemplateRef } from 'vue'
import { ChapterInfo, commands } from '../../../bindings.ts'
import { useStore } from '../../../store.ts'
import { DropdownOption, NDropdown } from 'naive-ui'
import { ChapterPaneMode } from '../ChapterPane.vue'
import { SelectionAreaApi } from '../../../types.ts'
import { PhArrowClockwise, PhCheck, PhEye, PhFilePdf, PhFileZip } from '@phosphor-icons/vue'

const store = useStore()

const props = defineProps<{
  reload: () => void
  reloading: boolean
}>()

const chapterPaneMode = defineModel<ChapterPaneMode>('chapterPaneMode', { required: true })
const emit = defineEmits<{
  preview: [chapter: ChapterInfo]
}>()

const selectionOptions: PartialSelectionOptions = {
  selectables: '.selectable',
  features: { deselectOnBlur: true },
  boundaries: '.chapter-export-pane-selection-container',
}

const chapterInfos = computed<ChapterInfo[]>(() => store.pickedComic?.chapterInfos ?? [])
const checkedIds = ref<Set<number>>(new Set())
const selectedIds = ref<Set<number>>(new Set())
const exportingChapterIds = ref<Set<number>>(new Set())
const selectionAreaRef = useTemplateRef<SelectionAreaApi>('selectionAreaRef')

function clearCheckedAndSelected() {
  checkedIds.value.clear()
  selectedIds.value.clear()
  selectionAreaRef.value?.selection?.clearSelection()
}

watch(
  () => store.pickedComic,
  () => {
    clearCheckedAndSelected()
    exportingChapterIds.value.clear()
  },
)

watchEffect(() => {
  if (store.pickedComic === undefined) {
    return
  }

  const selectableChapterIds = new Set(
    chapterInfos.value.filter((chapter) => isChapterSelectable(chapter)).map((chapter) => chapter.chapterId),
  )

  for (const id of checkedIds.value) {
    if (!selectableChapterIds.has(id)) {
      checkedIds.value.delete(id)
    }
  }

  for (const id of selectedIds.value) {
    if (!selectableChapterIds.has(id)) {
      selectedIds.value.delete(id)
    }
  }
})

function extractIds(elements: Element[]): number[] {
  return elements
    .map((element) => element.getAttribute('data-key'))
    .filter(Boolean)
    .map(Number)
    .filter((id) => chapterInfos.value.find((chapter) => chapter.chapterId === id) !== undefined)
}

function unselectAll({ event, selection }: SelectionEvent) {
  if (!event?.ctrlKey && !event?.metaKey) {
    selection.clearSelection()
    selectedIds.value.clear()
  }
}

function updateSelectedIds({
  store: {
    changed: { added, removed },
  },
}: SelectionEvent) {
  extractIds(added).forEach((id) => selectedIds.value.add(id))
  extractIds(removed).forEach((id) => selectedIds.value.delete(id))
}

const dropdownX = ref<number>(0)
const dropdownY = ref<number>(0)
const dropdownShowing = ref<boolean>(false)
const dropdownOptions: DropdownOption[] = [
  {
    label: '勾选',
    key: 'check',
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
    props: {
      onClick: () => {
        selectedIds.value.forEach((id) => checkedIds.value.delete(id))
        dropdownShowing.value = false
      },
    },
  },
  {
    label: '全选',
    key: 'check-all',
    props: {
      onClick: () => {
        chapterInfos.value
          .filter((chapter) => isChapterSelectable(chapter))
          .forEach((chapter) => checkedIds.value.add(chapter.chapterId))
        dropdownShowing.value = false
      },
    },
  },
  {
    label: '取消全选',
    key: 'uncheck-all',
    props: {
      onClick: () => {
        checkedIds.value.clear()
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

async function exportPdf() {
  if (store.pickedComic === undefined) {
    return
  }

  const chapterIds = chapterInfos.value
    .filter((chapter) => isChapterSelectable(chapter) && checkedIds.value.has(chapter.chapterId))
    .map((chapter) => chapter.chapterId)
  if (chapterIds.length === 0) {
    return
  }

  store.progressesPaneTabName = 'export'
  chapterIds.forEach((id) => exportingChapterIds.value.add(id))

  const result = await commands.exportPdfChapters(store.pickedComic, chapterIds)
  if (result.status === 'error') {
    console.error(result.error)
    chapterIds.forEach((id) => exportingChapterIds.value.delete(id))
    return
  }

  clearCheckedAndSelected()
  exportingChapterIds.value.clear()
}

async function exportCbz() {
  if (store.pickedComic === undefined) {
    return
  }

  const chapterIds = chapterInfos.value
    .filter((chapter) => isChapterSelectable(chapter) && checkedIds.value.has(chapter.chapterId))
    .map((chapter) => chapter.chapterId)
  if (chapterIds.length === 0) {
    return
  }

  store.progressesPaneTabName = 'export'
  chapterIds.forEach((id) => exportingChapterIds.value.add(id))

  const result = await commands.exportCbzChapters(store.pickedComic, chapterIds)
  if (result.status === 'error') {
    console.error(result.error)
    chapterIds.forEach((id) => exportingChapterIds.value.delete(id))
    return
  }

  clearCheckedAndSelected()
  exportingChapterIds.value.clear()
}

function isDownloadingChapter(chapter: ChapterInfo) {
  const state = store.progresses.get(chapter.chapterId)?.state
  return state === 'Pending' || state === 'Downloading' || state === 'Paused'
}

function isDownloadedChapter(chapter: ChapterInfo) {
  return chapter.isDownloaded === true
}

function isExportingChapter(chapter: ChapterInfo) {
  return exportingChapterIds.value.has(chapter.chapterId)
}

function isChapterSelectable(chapter: ChapterInfo) {
  return !isDownloadingChapter(chapter) && isDownloadedChapter(chapter) && !isExportingChapter(chapter)
}

const ChapterItem = defineComponent({
  name: 'ExportChapterItem',
  props: {
    chapter: {
      type: Object as PropType<ChapterInfo>,
      required: true,
    },
  },
  setup(props) {
    const chapterId = computed(() => props.chapter.chapterId)
    const progress = computed(() => store.progresses.get(chapterId.value))
    const downloading = computed(() => isDownloadingChapter(props.chapter))
    const exporting = computed(() => isExportingChapter(props.chapter))
    const downloaded = computed(() => isDownloadedChapter(props.chapter))
    const pdfOnly = computed(() => props.chapter.isPdfExported && !props.chapter.isCbzExported)
    const cbzOnly = computed(() => props.chapter.isCbzExported && !props.chapter.isPdfExported)
    const both = computed(() => props.chapter.isPdfExported && props.chapter.isCbzExported)
    const selectable = computed(() => isChapterSelectable(props.chapter))
    const checked = computed(() => checkedIds.value.has(chapterId.value))
    const selected = computed(() => selectedIds.value.has(chapterId.value))

    function toggle() {
      if (!selectable.value) {
        return
      }
      if (checkedIds.value.has(chapterId.value)) {
        checkedIds.value.delete(chapterId.value)
      } else {
        checkedIds.value.add(chapterId.value)
      }
    }

    function openPreview(event: MouseEvent) {
      event.stopPropagation()
      emit('preview', props.chapter)
    }

    const statusText = computed(() => {
      if (exporting.value) return '导出中…'
      if (downloading.value) {
        const p = progress.value
        if (p !== undefined && p.state === 'Downloading' && Number.isFinite(p.percentage)) {
          return `下载中 ${Math.round(p.percentage)}%`
        }
        return '下载中'
      }
      if (!downloaded.value) return '未下载'
      if (checked.value) return '待导出'
      if (both.value) return '已导出 PDF+CBZ'
      if (pdfOnly.value) return '曾导出 PDF'
      if (cbzOnly.value) return '曾导出 CBZ'
      return '可导出'
    })

    return () => (
      <div
        data-key={chapterId.value}
        class={[
          'chap',
          selectable.value && 'selectable',
          (downloading.value || exporting.value) && 'chap--downloading',
          !downloaded.value && !downloading.value && 'chap--disabled',
          downloaded.value && pdfOnly.value && 'chap--pdf',
          downloaded.value && cbzOnly.value && 'chap--cbz',
          downloaded.value && both.value && 'chap--both',
          checked.value && 'chap--checked',
          selected.value && 'chap--selected',
        ]}
        onClick={toggle}>
        <span class="chap__check">
          <PhCheck size={11} weight="bold" />
        </span>
        <span class="chap__title" title={props.chapter.chapterTitle}>
          {props.chapter.chapterTitle}
        </span>
        <span class="chap__status">{statusText.value}</span>
        <button
          type="button"
          class="chap__preview"
          title={downloaded.value ? '本地优先预览' : '在线预览'}
          aria-label={`预览${props.chapter.chapterTitle}`}
          onMousedown={(event: MouseEvent) => event.stopPropagation()}
          onClick={openPreview}>
          <PhEye size={14} />
        </button>
      </div>
    )
  },
})
</script>

<template>
  <div v-if="store.pickedComic !== undefined" class="chapter-panel">
    <div class="chapter-toolbar">
      <div class="ui-seg ui-seg--inline">
        <button
          type="button"
          class="ui-seg__item"
          :class="{ 'is-active': chapterPaneMode === 'download' }"
          @click="chapterPaneMode = 'download'">
          下载
        </button>
        <button
          type="button"
          class="ui-seg__item"
          :class="{ 'is-active': chapterPaneMode === 'export' }"
          @click="chapterPaneMode = 'export'">
          导出
        </button>
      </div>
      <div class="chapter-toolbar__right">
        <button type="button" class="ui-btn ui-btn--secondary ui-btn--sm" :disabled="props.reloading" @click="props.reload">
          <PhArrowClockwise :size="14" :class="{ 'animate-spin': props.reloading }" />刷新
        </button>
        <button type="button" class="ui-btn ui-btn--soft ui-btn--sm" :disabled="checkedIds.size === 0" @click="exportCbz">
          <PhFileZip :size="14" />导出 CBZ
        </button>
        <button type="button" class="ui-btn ui-btn--primary ui-btn--sm" :disabled="checkedIds.size === 0" @click="exportPdf">
          <PhFilePdf :size="14" />导出 PDF
        </button>
      </div>
    </div>

    <div class="chapter-list-head">
      <div class="section-title">
        章节列表 <span class="num">{{ chapterInfos.length }} CHAPTERS</span>
      </div>
      <div class="section-meta">
        <span v-if="checkedIds.size > 0" class="picked-chip">
          <PhCheck :size="11" weight="bold" />已勾选 <span class="num">{{ checkedIds.size }}</span> 话
        </span>
      </div>
    </div>

    <SelectionArea ref="selectionAreaRef" :options="selectionOptions" @move="updateSelectedIds" @start="unselectAll" />

    <div class="chapter-export-pane-selection-container" @contextmenu="showDropdown">
      <div class="chapter-grid">
        <ChapterItem v-for="chapter in chapterInfos" :key="chapter.chapterId" :chapter="chapter" />
      </div>
    </div>

    <div class="chap-foot">
      <div class="legend">
        <span class="legend__item"><span class="legend__dot legend__dot--pdf"></span>仅曾导出 PDF</span>
        <span class="legend__item"><span class="legend__dot legend__dot--cbz"></span>仅曾导出 CBZ</span>
        <span class="legend__item"><span class="legend__dot legend__dot--both"></span>曾导出 PDF+CBZ</span>
      </div>
      <div class="chap-foot__right">
        <span class="ui-hint">
          <span class="ui-kbd">拖动</span><span class="ui-kbd">右键</span>勾选已下载章节后导出
        </span>
      </div>
    </div>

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
