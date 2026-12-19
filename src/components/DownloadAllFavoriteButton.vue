<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref } from 'vue'
import { useStore } from '../store.ts'
import { commands, events } from '../bindings.ts'
import { NButton, NPopconfirm, useMessage, type MessageReactive } from 'naive-ui'
import { useMessageCenterStore } from '../stores/messageCenter.ts'

const store = useStore()

const message = useMessage()
const messageCenter = useMessageCenterStore()

const popConfirmShowing = ref<boolean>(false)

const rejectCooldown = ref<number>(0)
const rejectButtonDisabled = computed(() => rejectCooldown.value > 0)

let countdownInterval: ReturnType<typeof setInterval> | undefined

// 批量任务只保留一条汇总进度提示，避免每本漫画各弹一条永久 loading 遮挡界面
const progressText = ref<string>('正在创建下载任务')
let progressMessage: MessageReactive | undefined
let unListenDownloadAllFavorites: (() => void) | undefined

function stopCountdown() {
  if (countdownInterval !== undefined) {
    clearInterval(countdownInterval)
    countdownInterval = undefined
  }
}

function finishProgressMessage(type: 'success' | 'error', content: string) {
  if (progressMessage === undefined) {
    return
  }
  const finishedMessage = progressMessage
  progressMessage = undefined
  finishedMessage.type = type
  finishedMessage.content = content
  setTimeout(() => finishedMessage.destroy(), type === 'success' ? 3000 : 5000)
}

function resetProgress() {
  progressMessage?.destroy()
  progressMessage = undefined
  progressText.value = '正在创建下载任务'
}

onMounted(async () => {
  unListenDownloadAllFavorites = await events.downloadAllFavoritesEvent.listen(({ payload }) => {
    if (payload.event === 'GetFavoritesStart') {
      resetProgress()
      progressText.value = '正在获取收藏夹'
      progressMessage = message.loading(() => progressText.value, { duration: 0 })
    } else if (payload.event === 'GetComicsProgress') {
      const { current, total } = payload.data
      progressText.value = `正在获取收藏夹中的漫画(${current}/${total})`
    } else if (payload.event === 'StartCreateDownloadTasks') {
      const { current, total } = payload.data
      progressText.value = `正在创建下载任务(${current}/${total})`
    } else if (payload.event === 'GetComicsEnd') {
      finishProgressMessage('success', '已为收藏夹中需要下载的漫画创建下载任务')
      messageCenter.push({
        level: 'success',
        title: '收藏夹下载任务已创建完成',
        content: '可在下载队列查看章节进度',
        source: 'favorite',
        dedupeKey: 'download-all-favorites',
      })
    }
  })
})

onUnmounted(() => {
  unListenDownloadAllFavorites?.()
  stopCountdown()
  progressMessage?.destroy()
  progressMessage = undefined
})

async function startDownloadAllFavorites(): Promise<boolean> {
  const result = await commands.downloadAllFavorites()
  if (result.status === 'error') {
    console.error(result.error)
    resetProgress()
    messageCenter.push({
      level: 'error',
      title: '下载整个收藏夹失败',
      content: `${result.error.err_title}：${result.error.message}`,
      source: 'favorite',
    })
    return false
  }
  return true
}

async function agree() {
  if (store.config === undefined) {
    return
  }

  // 1秒下载5张
  store.config.imgDownloadIntervalSec = Math.max(1, Math.floor(store.config.imgConcurrency / 5))
  store.config.chapterDownloadIntervalSec = Math.min(10, Math.floor(store.config.imgConcurrency * 3))

  popConfirmShowing.value = false

  await startDownloadAllFavorites()
}

async function reject() {
  popConfirmShowing.value = false
  await startDownloadAllFavorites()
}

function handleDownloadClick() {
  stopCountdown()
  rejectCooldown.value = 10

  countdownInterval = setInterval(() => {
    rejectCooldown.value -= 1
    if (rejectCooldown.value <= 0) {
      stopCountdown()
    }
  }, 1000)
}
</script>

<template>
  <n-popconfirm :positive-text="null" :negative-text="null" v-model:show="popConfirmShowing">
    <div class="flex flex-col">
      <div>下载整个收藏夹是个大任务</div>
      <div>为了减轻禁漫服务器压力</div>
      <div>将自动调整配置中的下载间隔</div>
      <div>
        <span>之后你随时可以在右上角的</span>
        <span class="bg-gray-2 px-1">配置</span>
        <span>调整</span>
      </div>
    </div>

    <template #action>
      <n-button size="small" :disabled="rejectButtonDisabled" @click="reject">
        <span v-if="rejectButtonDisabled">不调整直接下载 ({{ rejectCooldown }})</span>
        <span v-else>不调整直接下载</span>
      </n-button>
      <n-button size="small" type="primary" @click="agree">调整并下载</n-button>
    </template>

    <template #trigger>
      <n-button type="primary" size="small" @click="handleDownloadClick">下载整个收藏夹</n-button>
    </template>
  </n-popconfirm>
</template>
