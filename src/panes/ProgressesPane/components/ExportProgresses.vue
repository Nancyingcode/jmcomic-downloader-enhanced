<script setup lang="tsx">
import { commands, events } from '../../../bindings.ts'
import { computed, defineComponent, nextTick, onMounted, onUnmounted, PropType, ref, watchEffect } from 'vue'
import { DropdownOption, NDropdown } from 'naive-ui'
import { PhCheck, PhChecks, PhCircleNotch, PhFolderOpen, PhTrash } from '@phosphor-icons/vue'
import { PartialSelectionOptions, SelectionArea, SelectionEvent } from '@viselect/vue'
import { useStore } from '../../../store.ts'

type ProgressState = 'Processing' | 'Error' | 'End'

export interface ProgressData {
  uuid: string
  exportType: 'cbz' | 'pdf'
  state: ProgressState
  comicTitle: string
  current: number
  total: number
  percentage: number
  indicator: string
  chapterExportDir?: string
  comicId?: number
}

const store = useStore()
const selectionOptions: PartialSelectionOptions = {
  selectables: '.selectable',
  features: { deselectOnBlur: true },
  boundaries: '.export-progresses-selection-container',
}
const selectedIds = ref<Set<string>>(new Set())
const { dropdownX, dropdownY, dropdownShowing, dropdownOptions, showDropdown } = useDropdown()

const progresses = ref<Map<string, ProgressData>>(new Map())

watchEffect(() => {
  // 保证 selectedIds 中的 uuid 在 progresses 中存在；同时同步数量给任务中心分段计数
  const uuids = new Set(progresses.value.keys())
  for (const uuid of selectedIds.value) {
    if (!uuids.has(uuid)) {
      selectedIds.value.delete(uuid)
    }
  }
  store.exportProgressCount = progresses.value.size
})

async function syncPickedAndDownloadedComic(comicId: number) {
  const pickedComic = store.pickedComic?.id === comicId ? store.pickedComic : undefined
  const downloadedComic = store.downloadedComics.find((comic) => comic.id === comicId)

  if (pickedComic === undefined && downloadedComic === undefined) {
    return
  }

  const comic = pickedComic ?? downloadedComic
  if (comic === undefined) {
    return
  }

  const result = await commands.getSyncedComic(comic)
  if (result.status !== 'ok') {
    return
  }

  if (pickedComic !== undefined) {
    Object.assign(pickedComic, result.data)
  }
  if (downloadedComic !== undefined) {
    Object.assign(downloadedComic, result.data)
  }
}

let unListenExportCbzEvent: undefined | (() => void)
let unListenExportPdfEvent: undefined | (() => void)

onMounted(() => {
  events.exportCbzEvent
    .listen(async ({ payload: exportEvent }) => {
      if (exportEvent.event === 'Start') {
        const { uuid, comicTitle, total } = exportEvent.data
        progresses.value.set(uuid, {
          uuid,
          exportType: 'cbz',
          state: 'Processing',
          comicTitle,
          current: 0,
          total,
          percentage: 0,
          indicator: 'CBZ创建中',
        })
      } else if (exportEvent.event === 'Progress') {
        const { uuid, current } = exportEvent.data
        const progressData = progresses.value.get(uuid)
        if (progressData !== undefined) {
          progressData.state = 'Processing'
          progressData.current = current
          progressData.percentage = progressData.total === 0 ? 100 : (current / progressData.total) * 100
          progressData.indicator = `CBZ创建中 ${current}/${progressData.total}`
        }
      } else if (exportEvent.event === 'Error') {
        const { uuid } = exportEvent.data
        const progressData = progresses.value.get(uuid)
        if (progressData !== undefined) {
          progressData.state = 'Error'
          progressData.indicator = 'CBZ创建失败'
        }
      } else if (exportEvent.event === 'End') {
        const { uuid, comicId, chapterExportDir } = exportEvent.data
        const progressData = progresses.value.get(uuid)
        if (progressData !== undefined) {
          progressData.state = 'End'
          progressData.current = progressData.total
          progressData.percentage = 100
          progressData.chapterExportDir = chapterExportDir
          progressData.comicId = comicId
          progressData.indicator = 'CBZ创建完成'
        }
        await syncPickedAndDownloadedComic(comicId)
      }
    })
    .then((unListenFn) => {
      unListenExportCbzEvent = unListenFn
    })

  events.exportPdfEvent
    .listen(async ({ payload: exportEvent }) => {
      if (exportEvent.event === 'CreateStart') {
        const { uuid, comicTitle, total } = exportEvent.data
        progresses.value.set(uuid, {
          uuid,
          exportType: 'pdf',
          state: 'Processing',
          comicTitle,
          current: 0,
          total,
          percentage: 0,
          indicator: 'PDF创建中',
        })
      } else if (exportEvent.event === 'CreateProgress') {
        const { uuid, current } = exportEvent.data
        const progressData = progresses.value.get(uuid)
        if (progressData !== undefined) {
          progressData.state = 'Processing'
          progressData.current = current
          progressData.percentage = progressData.total === 0 ? 100 : (current / progressData.total) * 100
          progressData.indicator = `PDF创建中 ${current}/${progressData.total}`
        }
      } else if (exportEvent.event === 'CreateError') {
        const { uuid } = exportEvent.data
        const progressData = progresses.value.get(uuid)
        if (progressData !== undefined) {
          progressData.state = 'Error'
          progressData.indicator = '创建PDF失败'
        }
      } else if (exportEvent.event === 'CreateEnd') {
        const { uuid, comicId, chapterExportDir } = exportEvent.data
        const progressData = progresses.value.get(uuid)
        if (progressData !== undefined) {
          progressData.state = 'End'
          progressData.current = progressData.total
          progressData.percentage = 100
          progressData.chapterExportDir = chapterExportDir
          progressData.comicId = comicId
          progressData.indicator = 'PDF创建完成'
        }
        await syncPickedAndDownloadedComic(comicId)
      } else if (exportEvent.event === 'MergeStart') {
        const { uuid, comicTitle, total } = exportEvent.data
        progresses.value.set(uuid, {
          uuid,
          exportType: 'pdf',
          state: 'Processing',
          comicTitle,
          current: 0,
          total,
          percentage: 0,
          indicator: 'PDF合并中',
        })
      } else if (exportEvent.event === 'MergeProgress') {
        const { uuid, current } = exportEvent.data
        const progressData = progresses.value.get(uuid)
        if (progressData !== undefined) {
          progressData.state = 'Processing'
          progressData.current = current
          progressData.percentage = progressData.total === 0 ? 100 : (current / progressData.total) * 100
          progressData.indicator = `PDF合并中 ${current}/${progressData.total}`
        }
      } else if (exportEvent.event === 'MergeError') {
        const { uuid } = exportEvent.data
        const progressData = progresses.value.get(uuid)
        if (progressData !== undefined) {
          progressData.state = 'Error'
          progressData.indicator = 'PDF合并失败'
        }
      } else if (exportEvent.event === 'MergeEnd') {
        const { uuid, comicId, chapterExportDir } = exportEvent.data
        const progressData = progresses.value.get(uuid)
        if (progressData !== undefined) {
          progressData.state = 'End'
          progressData.current = progressData.total
          progressData.percentage = 100
          progressData.chapterExportDir = chapterExportDir
          progressData.comicId = comicId
          progressData.indicator = 'PDF合并完成'
        }
      }
    })
    .then((unListenFn) => {
      unListenExportPdfEvent = unListenFn
    })
})

onUnmounted(() => {
  unListenExportCbzEvent?.()
  unListenExportPdfEvent?.()
})

function extractIds(elements: Element[]): string[] {
  return elements
    .map((element) => element.getAttribute('data-key'))
    .filter(Boolean)
    .filter((uuid) => uuid !== null)
}

function updateSelectedIds({
  store: {
    changed: { added, removed },
  },
}: SelectionEvent) {
  extractIds(added).forEach((uuid) => selectedIds.value.add(uuid))
  extractIds(removed).forEach((uuid) => selectedIds.value.delete(uuid))
}

function unselectAll({ event, selection }: SelectionEvent) {
  if (!event?.ctrlKey && !event?.metaKey) {
    selection.clearSelection()
    selectedIds.value.clear()
  }
}

function deleteSelected() {
  selectedIds.value.forEach((uuid) => progresses.value.delete(uuid))
}

function useDropdown() {
  const dropdownX = ref<number>(0)
  const dropdownY = ref<number>(0)
  const dropdownShowing = ref<boolean>(false)
  const dropdownOptions: DropdownOption[] = [
    {
      label: '全选',
      key: 'check-all',
      icon: () => <PhChecks size={18} />,
      props: {
        onClick: () => {
          progresses.value.forEach((p, uuid) => {
            if (p.state !== 'Processing') {
              selectedIds.value.add(uuid)
            }
          })
          dropdownShowing.value = false
        },
      },
    },
    {
      label: '删除',
      key: 'delete',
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

  return {
    dropdownX,
    dropdownY,
    dropdownShowing,
    dropdownOptions,
    showDropdown,
  }
}

const ExportProgress = defineComponent({
  name: 'ExportProgress',
  props: {
    uuid: {
      type: String,
      required: true,
    },
    p: {
      type: Object as PropType<ProgressData>,
      required: true,
    },
  },
  setup(props) {
    const selected = computed(() => selectedIds.value.has(props.uuid))
    const selectable = computed(() => props.p.state !== 'Processing')
    const isProcessing = computed(() => props.p.state === 'Processing')
    const isError = computed(() => props.p.state === 'Error')
    const isEnd = computed(() => props.p.state === 'End')

    const pillClass = computed(() => {
      if (isEnd.value) return 'ui-pill--success'
      if (isError.value) return 'ui-pill--danger'
      return 'ui-pill--orange'
    })
    const pillText = computed(() => {
      if (isEnd.value) return '已完成'
      if (isError.value) return '失败'
      return '导出中'
    })
    const barClass = computed(() => {
      if (isEnd.value) return 'ui-bar--done'
      if (isError.value) return 'ui-bar--failed'
      return ''
    })
    const pctText = computed(() => {
      if (isError.value) return '—'
      if (isEnd.value) return '100%'
      const pct = Number.isFinite(props.p.percentage) ? Math.round(props.p.percentage) : 0
      return `${Math.min(100, Math.max(0, pct))}%`
    })
    const barWidth = computed(() => {
      if (isError.value) return `${Math.min(100, Math.max(0, props.p.percentage || 0))}%`
      if (isEnd.value) return '100%'
      const pct = Number.isFinite(props.p.percentage) ? props.p.percentage : 0
      return `${Math.min(100, Math.max(0, pct))}%`
    })

    function onContextMenu() {
      if (selectedIds.value.has(props.p.uuid)) {
        return
      }
      selectedIds.value.clear()
      selectedIds.value.add(props.p.uuid)
    }

    function removeEntry() {
      progresses.value.delete(props.uuid)
    }

    async function showChapterExportDirInFileManager() {
      if (props.p.chapterExportDir === undefined) {
        return
      }

      const result = await commands.showPathInFileManager(props.p.chapterExportDir)
      if (result.status === 'error') {
        console.error(result.error)
      }
    }

    return () => (
      <div
        data-key={props.uuid}
        class={[
          'task',
          isEnd.value ? 'task--done' : isError.value ? 'task--failed' : 'task--downloading',
          selectable.value && 'selectable',
          selected.value && 'is-selected',
        ]}
        onContextmenu={selectable.value ? onContextMenu : undefined}>
        {selected.value && (
          <span class="task__pick">
            <PhCheck size={10} weight="bold" />
          </span>
        )}
        <span class="exp-badge" data-type={props.p.exportType}>
          {props.p.exportType === 'pdf' ? 'PDF' : 'CBZ'}
        </span>
        <div class="task__main">
          <div class="task__row1">
            <span class="task__title" title={props.p.comicTitle}>
              {props.p.comicTitle}
            </span>
            <span class={['ui-pill', pillClass.value]}>
              {isProcessing.value && <PhCircleNotch size={10} />}
              {isEnd.value && <PhCheck size={10} weight="bold" />}
              {pillText.value}
            </span>
          </div>
          <div class="task__progress-row">
            <div class={['ui-bar', barClass.value]}>
              <div class="ui-bar__fill" style={{ width: barWidth.value }} />
            </div>
            <span class="ui-pct">{pctText.value}</span>
          </div>
          <div class="task__meta">
            <span>{props.p.indicator}</span>
          </div>
        </div>
        <div class="task__actions" onClick={(e: MouseEvent) => e.stopPropagation()}>
          {props.p.chapterExportDir !== undefined && (
            <button type="button" class="mini-ic mini-ic--brand" title="打开导出目录" onClick={showChapterExportDirInFileManager}>
              <PhFolderOpen size={13} />
            </button>
          )}
          {selectable.value && (
            <button type="button" class="mini-ic" title="移除记录" onClick={removeEntry}>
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
    <SelectionArea :options="selectionOptions" @move="updateSelectedIds" @start="unselectAll" />
    <div class="export-progresses-selection-container">
      <div v-if="progresses.size === 0" class="ui-empty">
        <span>没有导出任务</span>
        <span class="ui-hint">在章节详情或本地库存中发起 CBZ / PDF 导出</span>
      </div>
      <ExportProgress v-for="[uuid, p] in progresses" :key="uuid" :uuid="uuid" :p="p" />
    </div>
    <div v-if="selectedIds.size > 0" class="bulkbar">
      <div class="bulkbar__count">
        <span class="dotcheck"><PhCheck :size="10" weight="bold" /></span>
        已选 <span class="num">{{ selectedIds.size }}</span> 项
      </div>
      <div class="bulkbar__actions">
        <button type="button" class="ui-btn ui-btn--danger ui-btn--sm" @click="deleteSelected">
          <PhTrash :size="13" />删除
        </button>
      </div>
    </div>
    <div class="queue-hint">
      <span class="ui-hint">
        <span class="ui-kbd">拖动</span><span class="ui-kbd">右键</span>框选 · 右键菜单
      </span>
      <span class="ui-hint">{{ progresses.size }} 个导出任务</span>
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
