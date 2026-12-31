<script setup lang="ts">
import { computed } from 'vue'
import { NButton, NCheckbox, NInputNumber, NRadio, NRadioGroup } from 'naive-ui'
import { PhArrowsClockwise } from '@phosphor-icons/vue'
import { useStore } from '../../../store.ts'
import { useUpdateStore } from '../../../stores/update.ts'

const store = useStore()
const updateStore = useUpdateStore()

const emit = defineEmits<{
  (event: 'open-update'): void
}>()

const currentVersion = computed<string>(() => updateStore.state.currentVersion)
const skippedVersion = computed<string>(() => updateStore.skippedVersion)
const isChecking = computed<boolean>(() => updateStore.state.phase === 'checking')
const channelLabel = computed<string>(() =>
  store.config?.updateChannel === 'beta' ? '尝鲜版 beta' : '稳定版 stable',
)

function openUpdateCenter() {
  emit('open-update')
}

function clearSkipped() {
  updateStore.clearSkipped()
}
</script>

<template>
  <div v-if="store.config !== undefined" class="upd-settings">
    <div class="upd-cur">
      <div class="upd-cur__main">
        <div class="upd-kicker">CURRENT VERSION · 当前版本</div>
        <div class="upd-cur__ver num">v{{ currentVersion }}</div>
        <div class="upd-cur__meta">发布通道 {{ channelLabel }} · enhanced 自用版本</div>
      </div>
      <n-button size="small" :loading="isChecking" @click="openUpdateCenter">
        <template #icon>
          <PhArrowsClockwise :size="14" />
        </template>
        检查更新
      </n-button>
    </div>

    <div class="upd-block">
      <div class="upd-label">发布通道</div>
      <n-radio-group v-model:value="store.config.updateChannel" size="small">
        <n-radio value="stable">稳定版 stable（推荐）</n-radio>
        <n-radio value="beta">尝鲜版 beta</n-radio>
      </n-radio-group>
      <div class="upd-hint">稳定版只接收 enhanced.N 正式版；尝鲜版额外接收 beta 预发布，切换后下次检查生效。</div>
    </div>

    <div class="upd-block">
      <div class="upd-label">检查与安装</div>
      <div class="upd-option">
        <div class="upd-option__text">
          <div class="upd-option__title">启动时自动检查更新</div>
          <div class="upd-option__desc">启动后静默检查一次；有新版本时点亮顶栏更新图标，不打扰当前任务。</div>
        </div>
        <n-checkbox v-model:checked="store.config.autoCheckUpdates" />
      </div>
      <div class="upd-option">
        <div class="upd-option__text">
          <div class="upd-option__title">自动下载并校验安装包</div>
          <div class="upd-option__desc">发现新版本后在后台下载并校验，就绪后才通过 Toast 与消息中心提醒安装。</div>
        </div>
        <n-checkbox v-model:checked="store.config.autoDownloadUpdates" />
      </div>
      <div class="upd-option">
        <div class="upd-option__text">
          <div class="upd-option__title">安装前暂停下载任务</div>
          <div class="upd-option__desc">点击「退出并安装」时暂停未完成任务，新版本启动后按原状态恢复；仅 Windows 安装版可用。</div>
        </div>
        <n-checkbox v-model:checked="store.config.pauseDownloadsBeforeInstall" />
      </div>
    </div>

    <div class="upd-row">
      <div class="upd-field">
        <span class="upd-field__label">稍后提醒间隔</span>
        <div class="upd-field__control">
          <n-input-number
            v-model:value="store.config.remindLaterHours"
            size="small"
            :min="1"
            :max="720"
            class="w-24" />
          <span class="upd-field__unit">小时</span>
        </div>
      </div>
      <div class="upd-field">
        <span class="upd-field__label">已跳过版本</span>
        <div class="upd-field__control">
          <span class="upd-field__value">{{ skippedVersion === '' ? '无' : 'v' + skippedVersion }}</span>
          <n-button v-if="skippedVersion !== ''" size="tiny" quaternary @click="clearSkipped">清除</n-button>
        </div>
      </div>
    </div>

    <div class="upd-block">
      <div class="upd-label">推送方式</div>
      <div class="upd-chips">
        <span class="upd-chip"><i />顶栏更新图标</span>
        <span class="upd-chip"><i />应用内 Toast</span>
        <span class="upd-chip"><i />消息中心记录</span>
      </div>
      <div class="upd-hint">发现新版本保持静默，只点亮顶栏图标并写入消息中心；安装包就绪后弹出一次 Toast。仅应用内触达，不请求系统通知权限。</div>
    </div>

    <div class="upd-source">
      <span>更新源 <b>GitHub Releases</b> · 仅请求公开清单，不上报设备信息</span>
    </div>
  </div>
</template>

<style scoped>
.upd-settings { display: flex; flex-direction: column; gap: 10px; }

.upd-cur {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  padding: 12px 14px;
  border-radius: 13px;
  border: 1px solid #F3D3B3;
  background:
    radial-gradient(260px 100px at 100% 0%, rgba(255, 146, 56, .18), transparent 70%),
    linear-gradient(135deg, #FFF8EF 0%, #FFF2E3 100%);
}
.upd-cur__main { min-width: 0; }
.upd-kicker { font-size: 9px; font-weight: 700; letter-spacing: .12em; color: #A07B58; }
.upd-cur__ver { margin-top: 4px; font-size: 20px; font-weight: 700; letter-spacing: -.01em; color: var(--ink-900); white-space: nowrap; }
.upd-cur__meta { margin-top: 5px; font-size: 10px; color: var(--ink-600); }

.upd-block { display: flex; flex-direction: column; gap: 6px; }
.upd-label { font-size: 13px; font-weight: 700; color: var(--ink-900); }
.upd-hint { font-size: 10px; line-height: 1.5; color: var(--ink-500); }

.upd-option {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  padding: 8px 12px;
  border-radius: 11px;
  border: 1px solid var(--line);
  background: rgba(255, 255, 255, .7);
}
.upd-option + .upd-option { margin-top: 6px; }
.upd-option__text { min-width: 0; }
.upd-option__title { font-size: 11.5px; font-weight: 700; line-height: 1.35; color: var(--ink-800); }
.upd-option__desc { margin-top: 2px; font-size: 10px; line-height: 1.5; color: var(--ink-500); }

.upd-row { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 10px; }
.upd-field {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  padding: 8px 11px;
  border-radius: 10px;
  border: 1px solid var(--line);
  background: rgba(255, 255, 255, .6);
}
.upd-field__label { font-size: 10px; color: var(--ink-500); white-space: nowrap; }
.upd-field__control { display: flex; align-items: center; gap: 5px; }
.upd-field__value { font-size: 10.5px; font-weight: 600; color: var(--ink-800); white-space: nowrap; }
.upd-field__unit { font-size: 10px; color: var(--ink-500); }

.upd-chips { display: flex; flex-wrap: wrap; gap: 7px; }
.upd-chip {
  height: 26px;
  display: inline-flex;
  align-items: center;
  gap: 6px;
  padding: 0 10px;
  border-radius: 8px;
  border: 1px solid #F4D6BA;
  background: var(--brand-50);
  font-size: 10px;
  font-weight: 600;
  color: var(--brand-700);
  white-space: nowrap;
}
.upd-chip i { width: 6px; height: 6px; border-radius: 50%; background: var(--success-500); box-shadow: 0 0 0 3px rgba(31, 158, 107, .12); }

.upd-source { padding-top: 8px; border-top: 1px dashed var(--line); font-size: 9.5px; color: var(--ink-400); }
.upd-source b { font-weight: 600; color: var(--ink-600); }
</style>
