<script setup lang="ts">
import { NButton, NPopconfirm, useMessage, type MessageReactive } from 'naive-ui'
import { computed, onMounted, onUnmounted, ref } from 'vue'
import { commands, events } from '../../../bindings.ts'
import { useStore } from '../../../store.ts'
import { PhArrowClockwise } from '@phosphor-icons/vue'
import { useMessageCenterStore } from '../../../stores/messageCenter.ts'

const message = useMessage()
const messageCenter = useMessageCenterStore()
const store = useStore()

const popConfirmShowing = ref<boolean>(false)

const rejectCooldown = ref<number>(0)
const rejectButtonDisabled = computed(() => rejectCooldown.value > 0)

let countdownInterval: ReturnType<typeof setInterval> | undefined

const updating = ref(false)
const updateCurrent = ref(0)
const updateTotal = ref(0)

const updateButtonText = computed(() => {
  if (!updating.value) {
    return '更新库存'
  }
  if (updateTotal.value === 0) {
    return '正在更新...'
  }
  return `更新中 ${updateCurrent.value}/${updateTotal.value}`
})

// 批量更新只保留一条汇总进度提示，明细交给消息中心，避免大量消息弹窗堆叠遮挡界面
const progressStage = ref<string>('正在获取已下载漫画的最新数据')
let progressMessage: MessageReactive | undefined
const updatingComicTitles = new Map<number, string>()
let unListenUpdateEvent: (() => void) | undefined

function progressContent() {
  if (updateTotal.value === 0) {
    return progressStage.value
  }
  return `${progressStage.value}(${updateCurrent.value}/${updateTotal.value})`
}

function ensureProgressMessage(stage: string) {
  progressStage.value = stage
  if (progressMessage === undefined) {
    progressMessage = message.loading(() => progressContent(), { duration: 0 })
  }
}

function clearProgressMessage() {
  progressMessage?.destroy()
  progressMessage = undefined
  progressStage.value = '正在获取已下载漫画的最新数据'
  updatingComicTitles.clear()
}

function finishProgressMessage(type: 'success' | 'error', content: string) {
  if (progressMessage === undefined) {
    return
  }
  const finishedMessage = progressMessage
  progressMessage = undefined
  finishedMessage.type = type
  finishedMessage.content = content
  setTimeout(() => finishedMessage.destroy(), type === 'success' ? 5000 : 8000)
}

onMounted(async () => {
  unListenUpdateEvent = await events.updateDownloadedComicsEvent.listen(({ payload: updateEvent }) => {
    if (updateEvent.event === 'GetComicStart') {
      updating.value = true
      updateCurrent.value = 0
      updateTotal.value = updateEvent.data.total
      ensureProgressMessage('正在获取已下载漫画的最新数据')
    } else if (updateEvent.event === 'GetComicProgress') {
      updateCurrent.value = updateEvent.data.current
      updateTotal.value = updateEvent.data.total
    } else if (updateEvent.event === 'CreateDownloadTasksStart') {
      const { comicId, comicTitle, current, total } = updateEvent.data
      updatingComicTitles.set(comicId, comicTitle)
      ensureProgressMessage('正在为需要更新的章节创建下载任务')
      updateCurrent.value = current
      updateTotal.value = total
    } else if (updateEvent.event === 'CreateDownloadTaskProgress') {
      updateCurrent.value = updateEvent.data.current
    } else if (updateEvent.event === 'CreateDownloadTasksEnd') {
      const { comicId } = updateEvent.data
      const comicTitle = updatingComicTitles.get(comicId) ?? `JM ${comicId}`
      updatingComicTitles.delete(comicId)
      messageCenter.push({
        level: 'success',
        title: `《${comicTitle}》更新任务已创建`,
        source: 'downloaded',
        dedupeKey: `update-comic:${comicId}`,
      })
    } else if (updateEvent.event === 'GetComicEnd') {
      updating.value = false
      finishProgressMessage('success', '已获取所有已下载漫画的最新数据并为需要更新的章节创建下载任务')
      messageCenter.push({
        level: 'success',
        title: '更新库存完成',
        content: '已为需要更新的章节创建下载任务，可在下载队列查看进度',
        source: 'downloaded',
        dedupeKey: 'update-downloaded-comics',
      })
    }
  })
})

onUnmounted(() => {
  unListenUpdateEvent?.()
  if (countdownInterval !== undefined) {
    clearInterval(countdownInterval)
  }
  clearProgressMessage()
})

async function runUpdate() {
  updating.value = true
  updateCurrent.value = 0
  updateTotal.value = 0

  const result = await commands.updateDownloadedComics()
  if (result.status === 'error') {
    console.error(result.error)
    updating.value = false
    clearProgressMessage()
    messageCenter.push({
      level: 'error',
      title: '更新库存失败',
      content: `${result.error.err_title}：${result.error.message}`,
      source: 'downloaded',
    })
    return
  }

  updating.value = false
}

async function agree() {
  if (store.config === undefined || updating.value) {
    return
  }

  // 1秒下载5张
  store.config.imgDownloadIntervalSec = Math.max(1, Math.floor(store.config.imgConcurrency / 5))
  store.config.chapterDownloadIntervalSec = Math.min(10, Math.floor(store.config.imgConcurrency * 3))

  popConfirmShowing.value = false

  await runUpdate()
}

async function reject() {
  if (updating.value) {
    return
  }

  popConfirmShowing.value = false

  await runUpdate()
}

function handleButtonClick() {
  if (updating.value) {
    popConfirmShowing.value = false
    return
  }
  if (countdownInterval !== undefined) {
    clearInterval(countdownInterval)
  }
  rejectCooldown.value = 10

  countdownInterval = setInterval(() => {
    rejectCooldown.value -= 1
    if (rejectCooldown.value <= 0) {
      clearInterval(countdownInterval)
      countdownInterval = undefined
    }
  }, 1000)
}
</script>

<template>
  <n-popconfirm :positive-text="null" :negative-text="null" v-model:show="popConfirmShowing">
    <div class="flex flex-col">
      <div>更新库存是个大任务</div>
      <div>为了减轻禁漫服务器压力</div>
      <div>将自动调整配置中的下载间隔</div>
      <div>
        <span>之后你随时可以在右上角的</span>
        <span class="bg-gray-2 px-1">配置</span>
        <span>调整</span>
      </div>
    </div>

    <template #action>
      <n-button size="small" :disabled="rejectButtonDisabled || updating" @click="reject">
        <span v-if="rejectButtonDisabled">不调整直接下载 ({{ rejectCooldown }})</span>
        <span v-else>不调整直接下载</span>
      </n-button>
      <n-button size="small" type="primary" :disabled="updating" @click="agree">调整并下载</n-button>
    </template>

    <template #trigger>
      <button type="button" class="ui-btn ui-btn--secondary ui-btn--sm" :disabled="updating" @click="handleButtonClick">
        <PhArrowClockwise :size="14" :class="{ 'animate-spin': updating }" />
        {{ updateButtonText }}
      </button>
    </template>
  </n-popconfirm>
</template>
