<script setup lang="tsx">
import { PartialSelectionOptions, SelectionArea, SelectionEvent } from '@viselect/vue'
import { computed, defineComponent, nextTick, PropType, ref, watch, watchEffect, useTemplateRef } from 'vue'
import { ChapterInfo, commands } from '../../../bindings.ts'
import { useStore } from '../../../store.ts'
import { DropdownOption, NDropdown } from 'naive-ui'
import { ChapterPaneMode } from '../ChapterPane.vue'
import { SelectionAreaApi } from '../../../types.ts'
import { PhArrowClockwise, PhCheck, PhDownloadSimple, PhEye } from '@phosphor-icons/vue'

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
  boundaries: '.chapter-download-pane-selection-container',
}

const chapterInfos = computed<ChapterInfo[]>(() => store.pickedComic?.chapterInfos ?? [])
const checkedIds = ref<Set<number>>(new Set())
const selectedIds = ref<Set<number>>(new Set())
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

async function downloadCheckedChapters() {
  if (store.pickedComic === undefined) {
    return
  }

  const chapterIdsToDownload = chapterInfos.value
    .filter((chapter) => isChapterSelectable(chapter) && checkedIds.value.has(chapter.chapterId))
    .map((chapter) => chapter.chapterId)
  if (chapterIdsToDownload.length === 0) {
    return
  }

  await commands.createDownloadTasks(store.pickedComic, chapterIdsToDownload)
}

function isDownloadingChapter(chapter: ChapterInfo) {
  const state = store.progresses.get(chapter.chapterId)?.state
  return state === 'Pending' || state === 'Downloading' || state === 'Paused'
}

function isDownloadedChapter(chapter: ChapterInfo) {
  return chapter.isDownloaded === true
}

function isChapterSelectable(chapter: ChapterInfo) {
  return !isDownloadingChapter(chapter) && !isDownloadedChapter(chapter)
}

const newChapterCount = computed(() => chapterInfos.value.filter((chapter) => isChapterSelectable(chapter)).length)

function checkNewChapters() {
  const newChapterIds = chapterInfos.value
    .filter((chapter) => isChapterSelectable(chapter))
    .map((chapter) => chapter.chapterId)
  checkedIds.value = new Set(newChapterIds)
}

const ChapterItem = defineComponent({
  name: 'ChapterItem',
  props: {
    chapter: {
      type: Object as PropType<ChapterInfo>,
      required: true,
    },
  },
  setup(props) {
    const chapterId = computed(() => props.chapter.chapterId)
    const progress = computed(() => store.progresses.get(chapterId.value))
    const isDownloadedChapterFlag = computed(() => props.chapter.isDownloaded === true)
    const downloading = computed(() => {
      const state = progress.value?.state
      return state === 'Pending' || state === 'Downloading' || state === 'Paused'
    })
    const selectable = computed(() => !downloading.value && !isDownloadedChapterFlag.value)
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
      const p = progress.value
      if (p !== undefined) {
        if (p.state === 'Downloading') {
          return Number.isFinite(p.percentage) ? `下载中 ${Math.round(p.percentage)}%` : '下载中'
        }
        if (p.state === 'Paused') return '已暂停'
        if (p.state === 'Pending') return '排队中'
        if (p.state === 'Failed') return '下载失败'
      }
      if (isDownloadedChapterFlag.value) return '已下载'
      return checked.value ? '待下载' : '未下载'
    })

    const useNumeric = computed(() => progress.value !== undefined && progress.value.state === 'Downloading')

    return () => (
      <div
        data-key={chapterId.value}
        class={[
          'chap',
          selectable.value && 'selectable',
          isDownloadedChapterFlag.value && 'chap--downloaded',
          downloading.value && 'chap--downloading',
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
        <span class={['chap__status', useNumeric.value && 'num']}>{statusText.value}</span>
        <button
          type="button"
          class="chap__preview"
          title={isDownloadedChapterFlag.value ? '本地优先预览' : '在线预览'}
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
        <button type="button" class="ui-btn ui-btn--soft ui-btn--sm" :disabled="newChapterCount === 0" @click="checkNewChapters">
          <PhCheck :size="14" />勾选新内容
        </button>
        <button type="button" class="ui-btn ui-btn--primary ui-btn--sm" :disabled="checkedIds.size === 0" @click="downloadCheckedChapters">
          <PhDownloadSimple :size="14" />下载勾选章节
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

    <div class="chapter-download-pane-selection-container" @contextmenu="showDropdown">
      <div class="chapter-grid">
        <ChapterItem v-for="chapter in chapterInfos" :key="chapter.chapterId" :chapter="chapter" />
      </div>
    </div>

    <div class="chap-foot">
      <div class="legend">
        <span class="legend__item"><span class="legend__dot legend__dot--done"></span>已下载</span>
        <span class="legend__item"><span class="legend__dot legend__dot--active"></span>下载中</span>
        <span class="legend__item"><span class="legend__dot legend__dot--picked"></span>已勾选</span>
        <span class="legend__item"><span class="legend__dot legend__dot--idle"></span>未下载</span>
      </div>
      <div class="chap-foot__right">
        <span class="ui-hint">
          <span class="ui-kbd">拖动</span><span class="ui-kbd">右键</span>框选 · 右键菜单
        </span>
        <button
          type="button"
          class="ui-btn ui-btn--primary ui-btn--sm"
          :disabled="checkedIds.size === 0"
          @click="downloadCheckedChapters">
          <PhDownloadSimple :size="14" />下载 <span class="num">{{ checkedIds.size }}</span> 话
        </button>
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
