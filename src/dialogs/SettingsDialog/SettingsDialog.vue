<script setup lang="ts">
import { commands } from '../../bindings.ts'
import { ref } from 'vue'
import { path } from '@tauri-apps/api'
import { appDataDir } from '@tauri-apps/api/path'
import { useStore } from '../../store.ts'
import { useUpdateStore } from '../../stores/update.ts'
import { NButton, NDialog, NModal } from 'naive-ui'
import DownloadSettings from './components/DownloadSettings.vue'
import NetworkSettings from './components/NetworkSettings.vue'
import ExportSettings from './components/ExportSettings.vue'
import UpdateSettings from './components/UpdateSettings.vue'

const store = useStore()
const updateStore = useUpdateStore()

const showing = defineModel<boolean>('showing', { required: true })

const currentTabName = ref<string>('download_settings')

function handleOpenUpdate() {
  showing.value = false
  updateStore.openDialog(true)
}

async function showConfigInFileManager() {
  const configName = 'config.json'
  const configPath = await path.join(await appDataDir(), configName)
  const result = await commands.showPathInFileManager(configPath)
  if (result.status === 'error') {
    console.error(result.error)
  }
}
</script>

<template>
  <n-modal v-if="store.config !== undefined" v-model:show="showing">
    <n-dialog class="w-140!" :show-icon="false" title="设置" @close="showing = false">
      <div class="flex flex-col gap-row-2">
        <div class="ui-seg ui-seg--inline">
          <button
            type="button"
            class="ui-seg__item"
            :class="{ 'is-active': currentTabName === 'download_settings' }"
            @click="currentTabName = 'download_settings'">
            下载相关
          </button>
          <button
            type="button"
            class="ui-seg__item"
            :class="{ 'is-active': currentTabName === 'network_settings' }"
            @click="currentTabName = 'network_settings'">
            网络相关
          </button>
          <button
            type="button"
            class="ui-seg__item"
            :class="{ 'is-active': currentTabName === 'export_settings' }"
            @click="currentTabName = 'export_settings'">
            导出相关
          </button>
          <button
            type="button"
            class="ui-seg__item"
            :class="{ 'is-active': currentTabName === 'update_settings' }"
            @click="currentTabName = 'update_settings'">
            更新与推送
          </button>
        </div>

        <div v-show="currentTabName === 'download_settings'"><DownloadSettings /></div>
        <div v-show="currentTabName === 'network_settings'"><NetworkSettings /></div>
        <div v-show="currentTabName === 'export_settings'"><ExportSettings /></div>
        <div v-show="currentTabName === 'update_settings'"><UpdateSettings @open-update="handleOpenUpdate" /></div>

        <n-button class="ml-auto mt-2" size="small" @click="showConfigInFileManager">打开配置目录</n-button>
      </div>
    </n-dialog>
  </n-modal>
</template>
