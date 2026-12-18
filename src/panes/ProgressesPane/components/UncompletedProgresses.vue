<script setup lang="tsx">
import { ProgressData, SelectionAreaApi } from '../../../types.ts'
import { ref, watchEffect, computed, nextTick, useTemplateRef, defineComponent, PropType } from 'vue'
import { PartialSelectionOptions, SelectionArea, SelectionEvent } from '@viselect/vue'
import { commands } from '../../../bindings.ts'
import { DropdownOption, NDropdown } from 'naive-ui'
import { useStore } from '../../../store.ts'
import ComicCover from '../../../components/ComicCover.vue'
import {
  PhPause,
  PhChecks,
  PhTrash,
  PhCaretRight,
  PhCloudArrowDown,
  PhClock,
  PhWarningCircle,
  PhCheck,
} from '@phosphor-icons/vue'

const store = useStore()

const selectionOptions: PartialSelectionOptions = {
  selectables: '.selectable',
  features: { deselectOnBlur: true },
  boundaries: '.uncompleted-progresses-selection-container',
}
const selectionAreaRef = useTemplateRef<SelectionAreaApi>('selectionAreaRef')
const containerRef = useTemplateRef<HTMLElement>('containerRef')
const selectedIds = ref<Set<number>>(new Set())

const uncompletedProgresses = computed<[number, ProgressData][]>(() =>
  Array.from(store.progresses.entries())
    .filter(([, { state }]) => state !== 'Completed')
    .sort((a, b) => b[1].totalImgCount - a[1].totalImgCount),
)

const groups = computed<Array<{ key: string; label: string; items: [number, ProgressData][] }>>(() => {
  const active = uncompletedProgresses.value.filter(([, p]) => p.state === 'Downloading')
  const waiting = uncompletedProgresses.value.filter(([, p]) => p.state !== 'Downloading')
  return [
    { key: 'active', label: '进行中', items: active },
    { key: 'waiting', label: '已暂停 / 排队', items: waiting },
  ].filter((group) => group.items.length > 0)
})

watchEffect(() => {
  // 只保留未完成的章节id
  const uncompletedIds = new Set(uncompletedProgresses.value.map(([chapterId]) => chapterId))
  for (const id of selectedIds.value) {
    if (!uncompletedIds.has(id)) {
      selectedIds.value.delete(id)
    }
  }
})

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

async function pauseTask(p: ProgressData) {
  const result = await commands.pauseDownloadTask(p.chapterInfo.chapterId)
  if (result.status === 'error') {
    console.error(result.error)
  }
}

async function resumeTask(p: ProgressData) {
  const result = await commands.resumeDownloadTask(p.chapterInfo.chapterId)
  if (result.status === 'error') {
    console.error(result.error)
  }
}

async function deleteTask(p: ProgressData) {
  const result = await commands.deleteDownloadTask(p.chapterInfo.chapterId)
  if (result.status === 'error') {
    console.error(result.error)
  }
}

async function retryTask(p: ProgressData) {
  const result = await commands.createDownloadTask(p.comic, p.chapterInfo.chapterId)
  if (result.status === 'error') {
    console.error(result.error)
  }
}

function forEachSelected(apply: (p: ProgressData) => void) {
  selectedIds.value.forEach((chapterId) => {
    const p = store.progresses.get(chapterId)
    if (p !== undefined) {
      apply(p)
    }
  })
}

function resumeSelected() {
  forEachSelected((p) => void resumeTask(p))
}

function pauseSelected() {
  forEachSelected((p) => {
    if (p.state === 'Completed' || p.state === 'Failed') {
      return
    }
    void pauseTask(p)
  })
}

function deleteSelected() {
  forEachSelected((p) => void deleteTask(p))
}

const dropdownX = ref<number>(0)
const dropdownY = ref<number>(0)
const dropdownShowing = ref<boolean>(false)
const dropdownOptions: DropdownOption[] = [
  {
    label: '全选',
    key: 'select-all',
    icon: () => <PhChecks size={18} />,
    props: {
      onClick: () => {
        const selection = selectionAreaRef.value?.selection
        const container = containerRef.value
        if (selection === undefined || container === null) {
          dropdownShowing.value = false
          return
        }
        selection.select(Array.from(container.querySelectorAll('.selectable')))
        dropdownShowing.value = false
      },
    },
  },
  {
    label: '继续',
    key: 'resume',
    icon: () => <PhCaretRight size={18} />,
    props: {
      onClick: () => {
        resumeSelected()
        dropdownShowing.value = false
      },
    },
  },
  {
    label: '暂停',
    key: 'pause',
    icon: () => <PhPause size={18} />,
    props: {
      onClick: () => {
        pauseSelected()
        dropdownShowing.value = false
      },
    },
  },
  {
    label: '删除',
    key: 'cancel',
    icon: () => <PhTrash size={18} />,
    props: {
      onClick: () => {
        deleteSelected()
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

function stateLabel(state: ProgressData['state']): string {
  if (state === 'Downloading') return '下载中'
  if (state === 'Pending') return '排队中'
  if (state === 'Paused') return '已暂停'
  if (state === 'Failed') return '下载失败'
  if (state === 'Completed') return '已完成'
  return ''
}

// indicator 由 ProgressesPane 拼成“状态 [x/y]”；状态已由胶囊展示，这里只取剩余部分，避免重复
function indicatorRest(p: ProgressData): string {
  const raw = p.indicator
  if (!raw) {
    return ''
  }
  const label = stateLabel(p.state)
  if (label !== '' && raw.startsWith(label)) {
    return raw.slice(label.length).trim()
  }
  return raw
}

const COUNT_PATTERN = /^\d+\/\d+$/

const UncompletedProgress = defineComponent({
  name: 'UncompletedProgress',
  props: {
    p: {
      type: Object as PropType<ProgressData>,
      required: true,
    },
  },
  setup(props) {
    const chapterId = computed(() => props.p.chapterInfo.chapterId)
    const selected = computed(() => selectedIds.value.has(chapterId.value))
    const downloading = computed(() => props.p.state === 'Downloading')
    const pending = computed(() => props.p.state === 'Pending')
    const paused = computed(() => props.p.state === 'Paused')
    const failed = computed(() => props.p.state === 'Failed')

    const pctKnown = computed(() => !Number.isNaN(props.p.percentage))
    const pctText = computed(() => (pctKnown.value ? `${Math.round(props.p.percentage)}%` : '—'))
    const barWidth = computed(() =>
      pctKnown.value ? `${Math.min(100, Math.max(0, props.p.percentage))}%` : '0%',
    )
    const rest = computed(() => indicatorRest(props.p))
    const showRest = computed(() => rest.value !== '' && !COUNT_PATTERN.test(rest.value))

    const barClass = computed(() => {
      if (props.p.state === 'Paused') return 'ui-bar--paused'
      if (props.p.state === 'Pending') return 'ui-bar--pending'
      if (props.p.state === 'Failed') return 'ui-bar--failed'
      if (props.p.state === 'Completed') return 'ui-bar--done'
      return ''
    })

    const pillClass = computed(() => {
      if (props.p.state === 'Downloading') return 'ui-pill--orange'
      if (props.p.state === 'Paused') return 'ui-pill--warn'
      if (props.p.state === 'Failed') return 'ui-pill--danger'
      if (props.p.state === 'Completed') return 'ui-pill--success'
      return 'ui-pill--muted'
    })

    async function retryOrResume() {
      if (props.p.state === 'Paused') {
        await resumeTask(props.p)
      } else {
        await retryTask(props.p)
      }
    }

    async function onDoubleClick() {
      if (props.p.state === 'Downloading' || props.p.state === 'Pending') {
        await pauseTask(props.p)
      } else if (props.p.state === 'Paused') {
        await resumeTask(props.p)
      } else {
        await retryTask(props.p)
      }
    }

    function onContextMenu() {
      if (selectedIds.value.has(props.p.chapterInfo.chapterId)) {
        return
      }
      selectedIds.value.clear()
      selectedIds.value.add(props.p.chapterInfo.chapterId)
    }

    return () => (
      <div
        class={[
          'task',
          props.p.state === 'Downloading' && 'task--downloading',
          props.p.state === 'Paused' && 'task--paused',
          props.p.state === 'Pending' && 'task--pending',
          props.p.state === 'Failed' && 'task--failed',
          'selectable',
          selected.value && 'is-selected',
        ]}
        onDblclick={onDoubleClick}
        onContextmenu={onContextMenu}>
        {selected.value && (
          <span class="task__pick">
            <PhCheck size={10} weight="bold" />
          </span>
        )}
        <ComicCover comicId={props.p.comic.id} comicTitle={props.p.comic.name} size="xs" />
        <div class="task__main">
          <div class="task__row1">
            <span class="task__title" title={props.p.comic.name}>
              {props.p.comic.name}
            </span>
            <span class="task__chapter" title={props.p.chapterInfo.chapterTitle}>
              {props.p.chapterInfo.chapterTitle}
            </span>
            <span class={['ui-pill', pillClass.value]}>
              {downloading.value && <PhCloudArrowDown size={10} />}
              {pending.value && <PhClock size={10} />}
              {paused.value && <PhPause size={10} />}
              {failed.value && <PhWarningCircle size={10} />}
              {stateLabel(props.p.state)}
            </span>
          </div>
          <div class="task__progress-row">
            <div class={['ui-bar', barClass.value]}>
              <div class="ui-bar__fill" style={{ width: barWidth.value }} />
            </div>
            <span class="ui-pct">{pctText.value}</span>
          </div>
          <div class="task__meta">
            <span>
              <span class="num">
                {props.p.downloadedImgCount}/{props.p.totalImgCount}
              </span>{' '}
              张
            </span>
            {showRest.value && <span class="ui-dot-sep" />}
            {showRest.value && <span>{rest.value}</span>}
          </div>
        </div>
        <div
          class="task__actions"
          onClick={(e: MouseEvent) => e.stopPropagation()}
          onDblclick={(e: MouseEvent) => e.stopPropagation()}>
          {downloading.value && (
            <button type="button" class="mini-ic mini-ic--brand" title="暂停" onClick={() => void pauseTask(props.p)}>
              <PhPause size={13} />
            </button>
          )}
          {(paused.value || failed.value) && (
            <button type="button" class="mini-ic mini-ic--brand" title="继续" onClick={() => void retryOrResume()}>
              <PhCaretRight size={13} />
            </button>
          )}
          {(paused.value || pending.value || failed.value) && (
            <button type="button" class="mini-ic" title="删除" onClick={() => void deleteTask(props.p)}>
              <PhTrash size={13} />
            </button>
          )}
        </div>
      </div>
    )
  },
})
</script>

<template>
  <div class="queue-pane" @contextmenu="showDropdown">
    <SelectionArea ref="selectionAreaRef" :options="selectionOptions" @move="updateSelectedIds" @start="unselectAll" />
    <div ref="containerRef" class="uncompleted-progresses-selection-container">
      <div v-if="uncompletedProgresses.length === 0" class="ui-empty">
        <span>还没有下载任务</span>
        <span class="ui-hint">在搜索、收藏夹或章节详情中开始下载</span>
      </div>
      <template v-for="group in groups" :key="group.key">
        <div class="task-group">{{ group.label }}</div>
        <UncompletedProgress v-for="[chapterId, p] in group.items" :key="chapterId" :data-key="chapterId" :p="p" />
      </template>
    </div>
    <div v-if="selectedIds.size > 0" class="bulkbar">
      <div class="bulkbar__count">
        <span class="dotcheck">
          <PhCheck :size="10" weight="bold" />
        </span>
        已选 <span class="num">{{ selectedIds.size }}</span> 项
      </div>
      <div class="bulkbar__actions">
        <button type="button" class="ui-btn ui-btn--soft ui-btn--sm" @click="resumeSelected">
          <PhCaretRight :size="13" />继续
        </button>
        <button type="button" class="ui-btn ui-btn--secondary ui-btn--sm" @click="pauseSelected">
          <PhPause :size="13" />暂停
        </button>
        <button type="button" class="ui-btn ui-btn--danger ui-btn--sm" @click="deleteSelected">
          <PhTrash :size="13" />删除
        </button>
      </div>
    </div>
    <div class="queue-hint">
      <span class="ui-hint">
        <span class="ui-kbd">拖动</span><span class="ui-kbd">右键</span><span class="ui-kbd">双击</span>框选 · 批量 · 暂停/继续
      </span>
      <span class="ui-hint">{{ uncompletedProgresses.length }} 个任务</span>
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
