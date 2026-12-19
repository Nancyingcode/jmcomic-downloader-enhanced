<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { useStore } from '../../../store.ts'
import { commands } from '../../../bindings.ts'
import { NButton, NInput, NInputGroup, NInputGroupLabel, NInputNumber, NRadioButton, NRadioGroup } from 'naive-ui'
import { useAppMessage } from '../../../useAppMessage.ts'

const store = useStore()

const message = useAppMessage()

const proxyHost = ref<string>(store.config?.proxyHost ?? '')
const customApiDomain = ref<string>(store.config?.customApiDomain ?? '')
const fetchingApiDomains = ref<boolean>(false)

type ApiLine = { mode: string; label: string; domain?: string }

// 内置固定线路保留线路3、线路4（配置枚举仍为 Domain3/Domain4）
const FIXED_LINE_MODES = ['Domain3', 'Domain4']

// 按钮序号按当前实际线路数量从 1 开始连续编号：固定线路 + 拉取线路合计不超过 5 条
// 只显示「线路N」简写，完整域名放到下方小字，避免长域名撑破设置弹窗宽度
const apiLines = computed<ApiLine[]>(() => {
  const fetched = (store.config?.fetchedApiDomains ?? []).slice(0, 3).map((domain, index) => ({
    mode: `Fetched${index + 1}`,
    domain,
  }))
  const lines: Omit<ApiLine, 'label'>[] = [...FIXED_LINE_MODES.map((mode) => ({ mode })), ...fetched]
  return lines.map((line, index) => ({ ...line, label: `线路${index + 1}` }))
})

const fetchedLines = computed(() => apiLines.value.filter((line) => line.domain !== undefined))

watch([() => store.config?.apiDomainMode, () => store.config?.customApiDomain], () => {
  message.warning('切换线路后可能需要重新登录', '', { source: 'config', dedupeKey: 'switch-api-route' })
})

async function fetchApiDomains() {
  if (store.config === undefined || fetchingApiDomains.value) {
    return
  }
  fetchingApiDomains.value = true
  try {
    const result = await commands.fetchApiDomains()
    if (result.status === 'error') {
      console.error(result.error)
      message.error(`${result.error.err_title}：${result.error.message}`, '', { source: 'config' })
      return
    }
    store.config.fetchedApiDomains = result.data
    const selectedIndex = ['Fetched1', 'Fetched2', 'Fetched3'].indexOf(store.config.apiDomainMode)
    // 拉取结果整体覆盖后列表可能变短，当前选中的拉取线路越界时同步回落固定线路3
    if (selectedIndex !== -1 && selectedIndex >= result.data.length) {
      store.config.apiDomainMode = 'Domain3'
    }
    message.success(`已拉取 ${result.data.length} 条可用线路并写入配置，切换线路后可能需要重新登录`, '', { source: 'config' })
  } finally {
    fetchingApiDomains.value = false
  }
}
</script>

<template>
  <div v-if="store.config !== undefined" class="flex flex-col">
    <span class="font-bold">下载速度</span>
    <div class="flex flex-col gap-1">
      <div class="flex gap-1">
        <n-input-group class="w-35%">
          <n-input-group-label size="small">章节并发数</n-input-group-label>
          <n-input-number
            class="w-full"
            v-model:value="store.config.chapterConcurrency"
            size="small"
            @update:value="message.warning('对章节并发数的修改需要重启才能生效')"
            :min="1"
            :parse="(x: string) => Number(x)" />
        </n-input-group>
        <n-input-group class="w-65%">
          <n-input-group-label size="small">每个章节下载完成后休息</n-input-group-label>
          <n-input-number
            class="w-full"
            v-model:value="store.config.chapterDownloadIntervalSec"
            size="small"
            :min="0"
            :parse="(x: string) => Number(x)" />
          <n-input-group-label size="small">秒</n-input-group-label>
        </n-input-group>
      </div>
      <div class="flex gap-1">
        <n-input-group class="w-35%">
          <n-input-group-label size="small">图片并发数</n-input-group-label>
          <n-input-number
            class="w-full"
            v-model:value="store.config.imgConcurrency"
            size="small"
            @update-value="message.warning('对图片并发数的修改需要重启才能生效')"
            :min="1"
            :parse="(x: string) => Number(x)" />
        </n-input-group>
        <n-input-group class="w-65%">
          <n-input-group-label size="small">每张图片下载完成后休息</n-input-group-label>
          <n-input-number
            class="w-full"
            v-model:value="store.config.imgDownloadIntervalSec"
            size="small"
            :min="0"
            :parse="(x: string) => Number(x)" />
          <n-input-group-label size="small">秒</n-input-group-label>
        </n-input-group>
      </div>
      <n-input-group>
        <n-input-group-label size="small">下载整个收藏夹时，每处理完一个收藏夹中的漫画后休息</n-input-group-label>
        <n-input-number
          class="w-full"
          v-model:value="store.config.downloadAllFavoritesIntervalSec"
          size="small"
          :min="0"
          :parse="(x: string) => Number(x)" />
        <n-input-group-label size="small">秒</n-input-group-label>
      </n-input-group>
      <n-input-group>
        <n-input-group-label size="small">更新库存时，每处理完一个已下载的漫画后休息</n-input-group-label>
        <n-input-number
          class="w-full"
          v-model:value="store.config.updateDownloadedComicsIntervalSec"
          size="small"
          :min="0"
          :parse="(x: string) => Number(x)" />
        <n-input-group-label size="small">秒</n-input-group-label>
      </n-input-group>
    </div>

    <span class="font-bold mt-2">API域名</span>
    <n-radio-group v-model:value="store.config.apiDomainMode" size="small" class="w-full flex flex-wrap gap-y-1">
      <n-radio-button v-for="line in apiLines" :key="line.mode" :value="line.mode">{{ line.label }}</n-radio-button>
      <n-radio-button value="Custom">自定义</n-radio-button>
    </n-radio-group>
    <div class="mt-1 flex flex-wrap items-center gap-1">
      <n-button size="small" :loading="fetchingApiDomains" @click="fetchApiDomains">一键拉取线路</n-button>
      <span class="text-xs leading-snug opacity-70">固定 2 条 + 拉取最多 3 条，写入配置直到下次重新拉取</span>
    </div>
    <div v-if="fetchedLines.length > 0" class="mt-1 flex flex-col text-xs leading-snug opacity-70">
      <span v-for="line in fetchedLines" :key="line.mode" class="min-w-0 truncate" :title="line.domain">{{ line.label }}：{{ line.domain }}</span>
    </div>
    <n-input-group v-if="store.config.apiDomainMode === 'Custom'" class="mt-1">
      <n-input-group-label size="small">自定义API域名</n-input-group-label>
      <n-input
        v-model:value="customApiDomain"
        size="small"
        placeholder=""
        @blur="store.config.customApiDomain = customApiDomain"
        @keydown.enter="store.config.customApiDomain = customApiDomain" />
    </n-input-group>

    <span class="font-bold mt-2">代理类型</span>
    <n-radio-group v-model:value="store.config.proxyMode" size="small">
      <n-radio-button value="System">系统代理</n-radio-button>
      <n-radio-button value="NoProxy">直连</n-radio-button>
      <n-radio-button value="Custom">自定义</n-radio-button>
    </n-radio-group>
    <n-input-group v-if="store.config.proxyMode === 'Custom'" class="mt-1">
      <n-input-group-label size="small">http://</n-input-group-label>
      <n-input
        v-model:value="proxyHost"
        size="small"
        placeholder=""
        @blur="store.config.proxyHost = proxyHost"
        @keydown.enter="store.config.proxyHost = proxyHost" />
      <n-input-group-label size="small">:</n-input-group-label>
      <n-input-number
        v-model:value="store.config.proxyPort"
        size="small"
        placeholder=""
        :parse="(x: string) => parseInt(x)" />
    </n-input-group>
  </div>
</template>