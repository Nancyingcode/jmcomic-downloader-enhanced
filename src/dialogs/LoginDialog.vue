<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { commands, type ApiDomainMode } from '../bindings.ts'
import {
  PhArrowRight,
  PhArrowsClockwise,
  PhCaretDown,
  PhCheck,
  PhInfo,
  PhKey,
  PhPath,
  PhWarning,
  PhX,
} from '@phosphor-icons/vue'
import { NTooltip } from 'naive-ui'
import FloatLabelInput from '../components/FloatLabelInput.vue'
import { useAppMessage } from '../useAppMessage.ts'
import { useStore } from '../store.ts'

const store = useStore()

const message = useAppMessage()

const showing = defineModel<boolean>('showing', { required: true })

const isTauriRuntime = '__TAURI_INTERNALS__' in window

// 后端已有 15 秒超时，这里留出余量兜底，防止命令异常时界面永久停在登录中
const LOGIN_TIMEOUT_MS = 20_000

// 固定线路域名需与 src-tauri/src/config.rs 中的 API_DOMAIN_3/API_DOMAIN_4 保持一致
const FIXED_LINES: ReadonlyArray<{ mode: ApiDomainMode; domain: string }> = [
  { mode: 'Domain3', domain: 'www.cdnhth.net' },
  { mode: 'Domain4', domain: 'www.cdnbea.net' },
]
const FETCHED_MODES: ApiDomainMode[] = ['Fetched1', 'Fetched2', 'Fetched3']

type ApiLine = {
  mode: ApiDomainMode
  label: string
  domain: string
  tag: string
  tagClass?: string
}

type LoginErrorInfo = {
  title: string
  description: string
  isAuthRejected: boolean
}

type LatencyTone = 'good' | 'medium' | 'bad' | 'unknown'
type RouteTone = 'good' | 'warn' | 'bad' | 'muted'
type LineLatencyMap = Record<string, number | null | undefined>

const username = ref<string>(store.config?.username ?? '')
const password = ref<string>(store.config?.password ?? '')
const remember = ref<boolean>(username.value !== '' && password.value !== '')

const loggingIn = ref<boolean>(false)
const loginProgress = ref<number>(0)
const loginStatus = ref<string>('')
const loginError = ref<LoginErrorInfo>()

const dropdownOpen = ref<boolean>(false)
const routeBlockRef = ref<HTMLElement>()
const probingLines = ref<boolean>(false)
const fetchingLines = ref<boolean>(false)
const switchingLine = ref<boolean>(false)
const lineLatencies = ref<LineLatencyMap>({})

// 登录是单个 Tauri 命令，后端没有进度事件；按请求阶段推进进度条，给用户持续的加载反馈
const LOGIN_STAGES = [
  { progress: 18, text: '正在连接服务器...' },
  { progress: 42, text: '正在验证账号密码...' },
  { progress: 68, text: '正在获取用户资料...' },
  { progress: 86, text: '正在同步账号信息...' },
] as const
let loginProgressTimer: ReturnType<typeof setInterval> | undefined
let loginTimeoutTimer: ReturnType<typeof setTimeout> | undefined
let loginSequence = 0
let activeLoginId: string | undefined
let probeSequence = 0

const apiLines = computed<ApiLine[]>(() => {
  const config = store.config
  if (config === undefined) {
    return []
  }

  const lines: ApiLine[] = FIXED_LINES.map((line, index) => ({
    ...line,
    label: `线路${index + 1}`,
    tag: '固定',
  }))

  const fetchedDomains = config.fetchedApiDomains.slice(0, 3)
  for (let index = 0; index < fetchedDomains.length; index += 1) {
    const domain = fetchedDomains[index].trim()
    if (domain === '') {
      continue
    }
    lines.push({
      mode: FETCHED_MODES[index],
      label: `线路${lines.length + 1}`,
      domain,
      tag: '已拉取',
      tagClass: 'line-tag--fetched',
    })
  }

  if (config.apiDomainMode === 'Custom') {
    const customDomain = config.customApiDomain.trim()
    lines.push({
      mode: 'Custom',
      label: '自定义',
      domain: customDomain === '' ? '未填写自定义域名' : customDomain,
      tag: '自定义',
      tagClass: 'line-tag--fetched',
    })
  }

  return lines
})

const currentLine = computed<ApiLine | undefined>(() => {
  const mode = store.config?.apiDomainMode
  if (mode === undefined) {
    return undefined
  }
  return apiLines.value.find((line) => line.mode === mode) ?? apiLines.value[0]
})

const routeStatus = computed<{ text: string; tone: RouteTone }>(() => {
  if (loggingIn.value) {
    return { text: '正在通过当前线路登录…', tone: 'warn' }
  }
  if (loginError.value !== undefined) {
    return {
      text: loginError.value.isAuthRejected ? '当前线路登录被拒绝' : '当前线路登录失败',
      tone: 'bad',
    }
  }
  if (probingLines.value) {
    return { text: '正在检测当前线路…', tone: 'warn' }
  }

  const line = currentLine.value
  if (line === undefined) {
    return { text: '尚未选择线路', tone: 'muted' }
  }
  const latency = getLineLatency(line.domain)
  if (latency === null) {
    return { text: '当前线路不可用', tone: 'bad' }
  }
  if (typeof latency === 'number') {
    return { text: `当前线路可用 · ${latency} ms`, tone: 'good' }
  }
  return { text: '尚未检测线路', tone: 'muted' }
})

const routeHint = computed<string>(() => {
  if (loggingIn.value) {
    return '登录过程中不可切换线路，取消后可重新选择'
  }
  return '切换线路后需重新登录，收藏夹会自动使用新线路重试'
})

const recommendedLine = computed<ApiLine | undefined>(() => {
  if (loginError.value === undefined) {
    return undefined
  }

  const currentMode = currentLine.value?.mode
  let bestLine: ApiLine | undefined
  let bestLatency = Number.POSITIVE_INFINITY
  for (const line of apiLines.value) {
    if (line.mode === currentMode) {
      continue
    }
    const latency = getLineLatency(line.domain)
    if (typeof latency === 'number' && latency < bestLatency) {
      bestLatency = latency
      bestLine = line
    }
  }
  return bestLine
})

const recommendedLatency = computed<number | undefined>(() => {
  const line = recommendedLine.value
  if (line === undefined) {
    return undefined
  }
  const latency = getLineLatency(line.domain)
  return typeof latency === 'number' ? latency : undefined
})

const currentLatencyText = computed<string>(() => {
  const line = currentLine.value
  if (line === undefined) {
    return '—'
  }
  return getLatencyText(line.domain)
})

const currentLatencyClass = computed<string>(() => {
  const line = currentLine.value
  if (line === undefined) {
    return 'is-unknown'
  }
  return getLatencyClass(line.domain)
})

function getLineLatency(domain: string): number | null | undefined {
  return lineLatencies.value[domain]
}

function getLatencyTone(latency: number | null | undefined): LatencyTone {
  if (latency === undefined) {
    return 'unknown'
  }
  if (latency === null) {
    return 'bad'
  }
  if (latency < 300) {
    return 'good'
  }
  if (latency < 800) {
    return 'medium'
  }
  return 'bad'
}

function getLatencyText(domain: string): string {
  if (probingLines.value) {
    return '检测中'
  }
  const latency = getLineLatency(domain)
  if (latency === undefined) {
    return '未检测'
  }
  if (latency === null) {
    return '超时'
  }
  return `${latency} ms`
}

function getLatencyClass(domain: string): string {
  return `is-${getLatencyTone(getLineLatency(domain))}`
}

function getSignalClass(domain: string): string {
  return `signal--${getLatencyTone(getLineLatency(domain))}`
}

function extractMainErrorLine(rawMessage: string): string {
  const line = rawMessage
    .split('\n')
    .map((item) => item.trim())
    .find((item) => item.startsWith('0: '))
  if (line !== undefined) {
    return line.slice(3).trim()
  }
  return rawMessage.trim()
}

function parseLoginError(rawMessage: string): LoginErrorInfo {
  const mainMessage = extractMainErrorLine(rawMessage)
  const isAuthRejected =
    mainMessage.includes('服务端拒绝登录') ||
    mainMessage.includes('状态码(401') ||
    mainMessage.includes('无效的用户名') ||
    mainMessage.includes('無效的用戶名')

  if (isAuthRejected) {
    const match = mainMessage.match(/服务端拒绝登录（([^）]+)）/)
    const serverReason = match?.[1]
    return {
      title: serverReason ? `登录失败：服务端拒绝登录（${serverReason}）` : '登录失败：服务端拒绝登录',
      description: '请先确认账号密码；若确认无误，可能是当前线路被临时限制，建议切换其他线路后重试。',
      isAuthRejected: true,
    }
  }
  if (mainMessage.includes('登录超时')) {
    return {
      title: '登录失败：连接超时',
      description: '当前线路响应超时，建议切换其他线路后重试。',
      isAuthRejected: false,
    }
  }
  return {
    title: '登录失败',
    description: mainMessage === '' ? '请稍后重试，或切换其他线路。' : mainMessage,
    isAuthRejected: false,
  }
}

function formatCommandError(error: { err_title: string; message: string }): string {
  const mainMessage = extractMainErrorLine(error.message)
  return mainMessage === '' ? error.err_title : `${error.err_title}：${mainMessage}`
}

function clearLoginTimeoutTimer() {
  if (loginTimeoutTimer !== undefined) {
    clearTimeout(loginTimeoutTimer)
    loginTimeoutTimer = undefined
  }
}

function stopLoginProgressTimer() {
  if (loginProgressTimer !== undefined) {
    clearInterval(loginProgressTimer)
    loginProgressTimer = undefined
  }
}

function resetLoginProgress() {
  stopLoginProgressTimer()
  clearLoginTimeoutTimer()
  loggingIn.value = false
  loginProgress.value = 0
  loginStatus.value = ''
}

function startLoginProgress() {
  stopLoginProgressTimer()
  loggingIn.value = true
  loginProgress.value = 6
  loginStatus.value = '正在连接服务器...'
  let stageIndex = 1
  loginProgressTimer = setInterval(() => {
    if (stageIndex < LOGIN_STAGES.length) {
      loginProgress.value = LOGIN_STAGES[stageIndex].progress
      loginStatus.value = LOGIN_STAGES[stageIndex].text
      stageIndex += 1
      return
    }
    loginProgress.value = Math.min(94, loginProgress.value + 2)
  }, 350)
}

function startLoginTimeout(attemptId: string) {
  clearLoginTimeoutTimer()
  loginTimeoutTimer = setTimeout(() => {
    loginTimeoutTimer = undefined
    if (activeLoginId !== attemptId) {
      return
    }

    activeLoginId = undefined
    resetLoginProgress()
    showing.value = false
    void requestCancelLogin(attemptId)
    message.error(`登录超时（${LOGIN_TIMEOUT_MS / 1000} 秒），请检查网络或切换线路后重试`)
  }, LOGIN_TIMEOUT_MS)
}

async function requestCancelLogin(requestId: string) {
  try {
    await commands.cancelLogin(requestId)
  } catch (error) {
    console.error(error)
  }
}

function cancelLogin() {
  if (!loggingIn.value) {
    return
  }

  const requestId = activeLoginId
  activeLoginId = undefined
  resetLoginProgress()
  showing.value = false
  if (requestId !== undefined) {
    void requestCancelLogin(requestId)
  }
  message.info('已取消登录')
}

async function persistConfigToBackend(): Promise<boolean> {
  if (store.config === undefined || !isTauriRuntime) {
    return true
  }

  const result = await commands.saveConfig(store.config)
  if (result.status === 'error') {
    console.error(result.error)
    message.error('保存线路配置失败', '', { source: 'login' })
    return false
  }
  store.lastSyncedAt = Date.now()
  return true
}

async function probeLineLatencies() {
  if (!isTauriRuntime || store.config === undefined) {
    return
  }

  const sequence = ++probeSequence
  probingLines.value = true
  lineLatencies.value = {}
  try {
    const probes = await commands.probeApiLines()
    if (sequence !== probeSequence) {
      return
    }
    const nextLatencies: LineLatencyMap = {}
    for (const probe of probes) {
      nextLatencies[probe.domain] = probe.latencyMs
    }
    lineLatencies.value = nextLatencies
  } catch (error) {
    console.error(error)
  } finally {
    if (sequence === probeSequence) {
      probingLines.value = false
    }
  }
}

function toggleDropdown() {
  if (loggingIn.value || fetchingLines.value || switchingLine.value) {
    return
  }
  dropdownOpen.value = !dropdownOpen.value
}

async function selectApiLine(line: ApiLine): Promise<boolean> {
  if (
    loggingIn.value ||
    fetchingLines.value ||
    switchingLine.value ||
    store.config === undefined
  ) {
    return false
  }
  if (line.mode === store.config.apiDomainMode) {
    dropdownOpen.value = false
    return false
  }

  switchingLine.value = true
  const previousMode = store.config.apiDomainMode
  store.config.apiDomainMode = line.mode
  try {
    const saved = await persistConfigToBackend()
    if (!saved) {
      store.config.apiDomainMode = previousMode
      return false
    }
    loginError.value = undefined
    dropdownOpen.value = false
    return true
  } finally {
    switchingLine.value = false
  }
}

async function switchRecommendedLineAndRetry() {
  const line = recommendedLine.value
  if (line === undefined) {
    return
  }
  const switched = await selectApiLine(line)
  if (switched) {
    await onLogin()
  }
}

async function fetchApiDomains() {
  if (
    store.config === undefined ||
    fetchingLines.value ||
    loggingIn.value ||
    switchingLine.value ||
    !isTauriRuntime
  ) {
    return
  }

  fetchingLines.value = true
  try {
    const result = await commands.fetchApiDomains()
    if (result.status === 'error') {
      console.error(result.error)
      message.error(formatCommandError(result.error), '', { source: 'login' })
      return
    }
    if (store.config === undefined) {
      return
    }

    store.config.fetchedApiDomains = result.data
    const selectedIndex = FETCHED_MODES.indexOf(store.config.apiDomainMode)
    // 拉取结果整体覆盖后列表可能变短，当前选中的拉取线路越界时同步回落固定线路3
    if (selectedIndex !== -1 && selectedIndex >= result.data.length) {
      store.config.apiDomainMode = 'Domain3'
    }
    loginError.value = undefined
    message.success(`已拉取 ${result.data.length} 条可用线路`, '', { source: 'login' })
    fetchingLines.value = false
    await probeLineLatencies()
  } finally {
    fetchingLines.value = false
  }
}

function handleDocumentPointerDown(event: PointerEvent) {
  if (!dropdownOpen.value) {
    return
  }
  const routeBlock = routeBlockRef.value
  if (routeBlock !== undefined && event.target instanceof Node && routeBlock.contains(event.target)) {
    return
  }
  dropdownOpen.value = false
}

function handleDocumentKeydown(event: KeyboardEvent) {
  if (event.key !== 'Escape' || !showing.value) {
    return
  }
  if (dropdownOpen.value) {
    dropdownOpen.value = false
    return
  }
  closeLoginDialog()
}

function closeLoginDialog() {
  showing.value = false
}

function clearUsernameAndPasswordInConfig() {
  if (store.config === undefined) {
    return
  }

  store.config.username = ''
  store.config.password = ''
}

// 登出会清空配置中保存的账号密码，打开登录框时从最新配置同步，避免显示已清空的旧输入
watch(showing, (isShowing) => {
  if (!isShowing) {
    dropdownOpen.value = false
    cancelLogin()
    return
  }

  resetLoginProgress()
  dropdownOpen.value = false
  loginError.value = undefined
  if (store.config === undefined) {
    return
  }
  username.value = store.config.username
  password.value = store.config.password
  remember.value = username.value !== '' && password.value !== ''
  void probeLineLatencies()
})

onMounted(() => {
  document.addEventListener('pointerdown', handleDocumentPointerDown)
  document.addEventListener('keydown', handleDocumentKeydown)
})

onBeforeUnmount(() => {
  document.removeEventListener('pointerdown', handleDocumentPointerDown)
  document.removeEventListener('keydown', handleDocumentKeydown)
  stopLoginProgressTimer()
  clearLoginTimeoutTimer()
  if (activeLoginId !== undefined) {
    void requestCancelLogin(activeLoginId)
    activeLoginId = undefined
  }
})

async function onLogin() {
  if (
    loggingIn.value ||
    fetchingLines.value ||
    switchingLine.value ||
    store.config === undefined
  ) {
    return
  }
  if (username.value === '') {
    message.error('请输入用户名')
    return
  }
  if (password.value === '') {
    message.error('请输入密码')
    return
  }

  dropdownOpen.value = false
  loginError.value = undefined
  const attemptId = `login-${Date.now()}-${++loginSequence}`
  activeLoginId = attemptId
  startLoginProgress()
  startLoginTimeout(attemptId)
  try {
    const result = await commands.login(username.value, password.value, attemptId)
    if (activeLoginId !== attemptId) {
      return
    }
    activeLoginId = undefined
    if (result.status === 'error') {
      resetLoginProgress()
      console.error(result.error)
      loginError.value = parseLoginError(result.error.message)
      return
    }
    stopLoginProgressTimer()
    clearLoginTimeoutTimer()
    loginProgress.value = 100
    loginStatus.value = '登录成功'
    loggingIn.value = false
    store.userProfile = result.data
    message.success('登录成功')
    if (remember.value) {
      store.config.username = username.value
      store.config.password = password.value
    }
    showing.value = false
  } catch (error) {
    if (activeLoginId !== attemptId) {
      return
    }
    activeLoginId = undefined
    resetLoginProgress()
    console.error(error)
    loginError.value = {
      title: '登录失败',
      description: '登录请求出现异常，请稍后重试或切换其他线路。',
      isAuthRejected: false,
    }
  }
}
</script>

<template>
  <Teleport to="body">
    <Transition name="auth-layer">
      <div
        v-if="showing"
        class="login-layer"
        :class="{ 'is-dropdown-open': dropdownOpen }"
        @mousedown.self="closeLoginDialog">
        <form
          class="auth-card"
          :class="{ 'is-loading': loggingIn, 'is-fetching': fetchingLines, 'has-login-error': loginError !== undefined }"
          novalidate
          @submit.prevent="onLogin">
          <button class="auth-close" type="button" aria-label="关闭登录窗口" @click="closeLoginDialog">
            <PhX :size="14" weight="bold" />
          </button>

          <header class="auth-head">
            <div class="auth-mark">
              <PhKey :size="20" weight="bold" />
            </div>
            <div>
              <h1 class="auth-title">账号登录</h1>
              <p class="auth-sub">登录后可查看收藏夹，并同步账号数据</p>
            </div>
          </header>

          <div class="auth-body">
            <FloatLabelInput label="用户名" v-model:value="username" size="large" :disabled="loggingIn" />
            <FloatLabelInput label="密码" v-model:value="password" type="password" size="large" :disabled="loggingIn" />

            <div ref="routeBlockRef" class="route-block">
              <div class="route-head">
                <span class="route-label">
                  <PhPath :size="12" weight="bold" />
                  API 线路
                </span>
                <span class="route-state" :class="`route-state--${routeStatus.tone}`">
                  <i></i>
                  {{ routeStatus.text }}
                </span>
              </div>

              <div class="route-control">
                <button
                  class="route-select"
                  type="button"
                  :disabled="loggingIn || fetchingLines || switchingLine"
                  aria-haspopup="listbox"
                  :aria-expanded="dropdownOpen"
                  @click="toggleDropdown">
                  <span class="route-ico">
                    <PhPath :size="15" weight="bold" />
                  </span>
                  <span class="route-current">
                    <strong>{{ currentLine?.label ?? '未选择线路' }}</strong>
                    <span>{{ currentLine?.domain ?? '' }}</span>
                  </span>
                  <span class="route-latency num" :class="currentLatencyClass">{{ currentLatencyText }}</span>
                  <PhCaretDown :size="14" weight="bold" class="caret" />
                </button>

                <button
                  class="route-pull"
                  type="button"
                  :disabled="loggingIn || fetchingLines || switchingLine"
                  title="一键拉取可用线路"
                  @click="fetchApiDomains">
                  <PhArrowsClockwise :size="13" weight="bold" :class="{ spinning: fetchingLines }" />
                  {{ fetchingLines ? '拉取中...' : '拉取线路' }}
                </button>

                <div v-if="dropdownOpen" class="route-pop" role="listbox" aria-label="选择 API 线路">
                  <div class="route-pop__head">
                    <span class="route-pop__title">选择 API 线路</span>
                    <button
                      class="route-pop__pull"
                      type="button"
                      :disabled="loggingIn || fetchingLines || switchingLine"
                      @click="fetchApiDomains">
                      <PhArrowsClockwise :size="12" weight="bold" :class="{ spinning: fetchingLines }" />
                      {{ fetchingLines ? '拉取中...' : '一键拉取线路' }}
                    </button>
                  </div>
                  <div class="route-list">
                    <button
                      v-for="line in apiLines"
                      :key="line.mode"
                      class="line-item"
                      :class="{ 'is-selected': line.mode === store.config?.apiDomainMode }"
                      type="button"
                      role="option"
                      :aria-selected="line.mode === store.config?.apiDomainMode"
                      :disabled="fetchingLines || switchingLine"
                      @click="selectApiLine(line)">
                      <span class="line-signal" :class="getSignalClass(line.domain)">
                        <span class="signal"><i></i><i></i><i></i></span>
                      </span>
                      <span class="line-info">
                        <span class="line-top">
                          <span class="line-name">{{ line.label }}</span>
                          <span class="line-tag" :class="line.tagClass">{{ line.tag }}</span>
                        </span>
                        <span class="line-domain">{{ line.domain }}</span>
                      </span>
                      <span class="line-right">
                        <span class="line-latency num" :class="getLatencyClass(line.domain)">
                          {{ getLatencyText(line.domain) }}
                        </span>
                        <span class="line-check">
                          <PhCheck :size="11" weight="bold" />
                        </span>
                      </span>
                    </button>
                  </div>
                  <div class="route-pop__foot">固定 2 条 + 拉取 3 条；重新拉取会覆盖已拉取线路</div>
                </div>
              </div>

              <div class="route-hint">
                <PhInfo :size="11" weight="bold" class="route-hint__icon" />
                <span>{{ routeHint }}</span>
              </div>
            </div>

            <div v-if="loginError !== undefined" class="auth-alert" role="alert">
              <span class="auth-alert__icon">
                <PhWarning :size="14" weight="bold" />
              </span>
              <div class="auth-alert__body">
                <div class="auth-alert__title">{{ loginError.title }}</div>
                <div class="auth-alert__desc">{{ loginError.description }}</div>
              </div>
            </div>

            <button
              v-if="loginError !== undefined && recommendedLine !== undefined"
              class="route-suggest"
              type="button"
              :disabled="loggingIn || fetchingLines || switchingLine"
              @click="switchRecommendedLineAndRetry">
              <span class="suggest-ico">
                <PhPath :size="14" weight="bold" />
              </span>
              <span class="suggest-text">
                <span class="suggest-label">推荐切换</span>
                <span class="suggest-value">
                  {{ recommendedLine.label }} · {{ recommendedLine.domain }}
                  <em v-if="recommendedLatency !== undefined" class="num">{{ recommendedLatency }} ms</em>
                </span>
              </span>
              <span class="suggest-action">
                切换并重试
                <PhArrowRight :size="12" weight="bold" />
              </span>
            </button>

            <div v-if="loggingIn" class="login-progress">
              <div class="login-progress__meta">
                <span>{{ loginStatus }}</span>
                <span class="login-progress__percent">{{ loginProgress }}%</span>
              </div>
              <div class="login-progress__bar">
                <div class="login-progress__fill" :style="{ width: `${loginProgress}%` }" />
              </div>
            </div>
          </div>

          <div class="auth-options">
            <n-tooltip>
              用户名和密码将以明文保存在配置文件中
              <template #trigger>
                <button
                  class="remember"
                  type="button"
                  role="checkbox"
                  :aria-checked="remember"
                  :disabled="loggingIn"
                  @click="remember = !remember">
                  <span class="checkbox" :class="{ 'checkbox--checked': remember }">
                    <PhCheck v-if="remember" :size="11" weight="bold" />
                  </span>
                  记住我
                </button>
              </template>
            </n-tooltip>
            <button
              class="clear-btn"
              type="button"
              :disabled="loggingIn"
              @click="clearUsernameAndPasswordInConfig">
              清除配置文件中的用户名和密码
            </button>
          </div>

          <footer class="auth-foot">
            <button v-if="loggingIn" class="btn-cancel" type="button" @click="cancelLogin">取消</button>
            <button
              class="btn-login"
              :class="{ 'is-loading': loggingIn }"
              type="submit"
              :disabled="loggingIn || fetchingLines || switchingLine">
              <span v-if="loggingIn" class="spinner"></span>
              {{ loggingIn ? '登录中...' : '登录' }}
            </button>
          </footer>
        </form>
      </div>
    </Transition>
  </Teleport>
</template>

<style scoped>
.login-layer {
  position: fixed;
  z-index: 15;
  top: 64px;
  right: 0;
  bottom: 0;
  left: 0;
  display: flex;
  align-items: center;
  justify-content: center;
  padding: 24px;
  overflow-y: auto;
  color: var(--ink-900);
  background:
    radial-gradient(760px 460px at 50% 52%, rgba(255, 146, 56, .12), rgba(255, 146, 56, 0) 72%),
    rgba(27, 21, 16, .57);
  backdrop-filter: blur(3px) saturate(.94);
}
.login-layer.is-dropdown-open {
  align-items: flex-start;
  padding-top: 96px;
}
.login-layer button {
  font: inherit;
  color: inherit;
  cursor: pointer;
}
.login-layer button:disabled {
  cursor: default;
}

.auth-layer-enter-active,
.auth-layer-leave-active {
  transition: opacity .15s ease;
}
.auth-layer-enter-from,
.auth-layer-leave-to {
  opacity: 0;
}

.auth-card {
  position: relative;
  width: min(476px, calc(100vw - 32px));
  flex: none;
  margin: 0;
  padding: 22px 24px 20px;
  border: 1px solid rgba(255, 255, 255, .9);
  border-radius: 18px;
  color: var(--ink-900);
  background:
    radial-gradient(300px 220px at 100% 0%, rgba(255, 143, 48, .13), transparent 70%),
    linear-gradient(180deg, #FFFDF9 0%, #FFF9F0 100%);
  box-shadow:
    0 36px 80px -28px rgba(18, 12, 6, .62),
    0 10px 28px -16px rgba(18, 12, 6, .36),
    inset 0 1px 0 #FFF;
}

.auth-close {
  position: absolute;
  z-index: 2;
  top: 18px;
  right: 18px;
  width: 28px;
  height: 28px;
  display: grid;
  place-items: center;
  border: 0;
  border-radius: 8px;
  background: transparent;
  color: var(--ink-400);
}
.auth-close:hover {
  background: var(--paper-100);
  color: var(--ink-700);
}

.auth-head {
  display: flex;
  align-items: center;
  gap: 12px;
  margin-bottom: 16px;
  padding-right: 34px;
}
.auth-mark {
  width: 40px;
  height: 40px;
  flex: none;
  display: grid;
  place-items: center;
  border-radius: 12px;
  color: #FFF;
  background: linear-gradient(150deg, #FF9A3D, #FF7A00 47%, #D85400);
  box-shadow: inset 0 1px 0 rgba(255, 255, 255, .4), 0 8px 16px -8px rgba(194, 74, 0, .65);
}
.auth-title {
  margin: 0;
  font-size: 18px;
  font-weight: 760;
  line-height: 1.25;
  letter-spacing: .01em;
}
.auth-sub {
  margin: 4px 0 0;
  font-size: 11.5px;
  line-height: 1.4;
  color: var(--ink-500);
}

.auth-body {
  display: flex;
  flex-direction: column;
  gap: 12px;
}

/* —— API 线路卡片 —— */
.route-block {
  position: relative;
  padding: 11px 12px 10px;
  border: 1px solid #F0E2D2;
  border-radius: 13px;
  background: linear-gradient(180deg, #FFFDF9, #FFF8EF);
  box-shadow: 0 1px 2px rgba(46, 32, 18, .03);
}
.route-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  min-height: 15px;
  margin-bottom: 7px;
  padding: 0 2px;
}
.route-label {
  display: inline-flex;
  align-items: center;
  gap: 5px;
  font-size: 10.5px;
  font-weight: 700;
  letter-spacing: .03em;
  white-space: nowrap;
  color: var(--ink-600);
}
.route-label svg {
  color: var(--brand-600);
}
.route-state {
  display: inline-flex;
  align-items: center;
  gap: 5px;
  font-size: 10px;
  font-weight: 600;
  line-height: 1.2;
  white-space: nowrap;
}
.route-state i {
  display: block;
  width: 6px;
  height: 6px;
  flex: none;
  border-radius: 50%;
  background: currentColor;
}
.route-state--good {
  color: #276B52;
}
.route-state--good i {
  background: var(--success-500);
  box-shadow: 0 0 0 3px rgba(31, 158, 107, .13);
}
.route-state--warn {
  color: var(--warn-600);
}
.route-state--warn i {
  background: var(--warn-500);
  box-shadow: 0 0 0 3px rgba(207, 143, 23, .16);
}
.route-state--bad {
  color: var(--danger-600);
}
.route-state--bad i {
  background: var(--danger-500);
  box-shadow: 0 0 0 3px rgba(216, 72, 72, .15);
}
.route-state--muted {
  color: var(--ink-500);
}
.route-state--muted i {
  background: var(--ink-300);
  box-shadow: 0 0 0 3px rgba(160, 148, 135, .12);
}

.route-control {
  position: relative;
  display: flex;
  gap: 8px;
}
.route-select {
  flex: 1;
  min-width: 0;
  height: 44px;
  display: flex;
  align-items: center;
  gap: 9px;
  padding: 0 10px;
  border: 1px solid var(--line-strong);
  border-radius: 11px;
  background: #FFF;
  text-align: left;
  box-shadow: 0 1px 2px rgba(46, 32, 18, .05);
  transition: border-color .15s, box-shadow .15s, background .15s;
}
.route-select:hover:not(:disabled) {
  border-color: #EFB680;
}
.auth-card.has-login-error .route-select {
  border-color: #EFB27C;
  box-shadow: 0 0 0 3px rgba(255, 151, 52, .1);
}
.login-layer.is-dropdown-open .route-select {
  border-color: #FFAD6A;
  box-shadow: 0 0 0 3px rgba(255, 122, 0, .13), 0 1px 2px rgba(46, 32, 18, .05);
}
.route-ico {
  width: 28px;
  height: 28px;
  flex: none;
  display: grid;
  place-items: center;
  border: 1px solid #F5D9BF;
  border-radius: 8px;
  background: var(--brand-50);
  color: var(--brand-700);
}
.route-current {
  flex: 1;
  min-width: 0;
  display: flex;
  flex-direction: column;
  gap: 2px;
  line-height: 1.15;
}
.route-current strong {
  font-size: 12.5px;
  font-weight: 700;
  letter-spacing: .01em;
  color: var(--ink-900);
}
.route-current span {
  overflow: hidden;
  font-size: 10.5px;
  color: var(--ink-500);
  text-overflow: ellipsis;
  white-space: nowrap;
}
.route-latency {
  flex: none;
  padding: 4px 6px;
  border: 1px solid #D4ECDF;
  border-radius: 6px;
  background: #EEF8F3;
  color: #276B52;
  font: 600 10px/1 var(--font-num);
  white-space: nowrap;
}
.route-latency.is-medium {
  border-color: var(--warn-line);
  background: var(--warn-100);
  color: var(--warn-600);
}
.route-latency.is-bad {
  border-color: var(--danger-line);
  background: var(--danger-100);
  color: var(--danger-600);
}
.route-latency.is-unknown {
  border-color: #E7DDD0;
  background: var(--paper-100);
  color: var(--ink-500);
}
.route-select .caret {
  flex: none;
  color: var(--ink-400);
  transition: transform .15s, color .15s;
}
.login-layer.is-dropdown-open .route-select .caret {
  transform: rotate(180deg);
  color: var(--brand-600);
}

.route-pull {
  flex: none;
  height: 44px;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 5px;
  padding: 0 11px;
  border: 1px solid #F2D3B5;
  border-radius: 11px;
  background: var(--brand-50);
  color: var(--brand-700);
  font-size: 11px;
  font-weight: 650;
  white-space: nowrap;
  box-shadow: inset 0 1px 0 rgba(255, 255, 255, .6);
  transition: background .15s, border-color .15s;
}
.route-pull:hover:not(:disabled) {
  border-color: #EFC294;
  background: var(--brand-100);
}

.route-hint {
  display: flex;
  align-items: flex-start;
  gap: 5px;
  margin-top: 7px;
  padding: 0 2px;
  font-size: 10px;
  line-height: 1.4;
  color: var(--ink-400);
}
.route-hint__icon {
  flex: none;
  margin-top: 1.5px;
  color: var(--ink-400);
}

/* —— 下拉线路面板 —— */
.route-pop {
  position: absolute;
  z-index: 60;
  top: calc(100% + 8px);
  right: 0;
  left: 0;
  padding: 8px;
  border: 1px solid #EADBC9;
  border-radius: 14px;
  background: #FFFDFA;
  box-shadow:
    0 28px 56px -18px rgba(28, 18, 8, .5),
    0 4px 12px rgba(28, 18, 8, .08),
    inset 0 1px 0 #FFF;
}
.route-pop__head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 4px 8px 7px;
}
.route-pop__title {
  font-size: 10.5px;
  font-weight: 700;
  letter-spacing: .05em;
  color: var(--ink-500);
}
.route-pop__pull {
  display: inline-flex;
  align-items: center;
  gap: 5px;
  padding: 3px 6px;
  border: 0;
  border-radius: 7px;
  background: transparent;
  color: var(--brand-700);
  font-size: 10.5px;
  font-weight: 650;
  white-space: nowrap;
}
.route-pop__pull:hover:not(:disabled) {
  background: var(--brand-50);
}
.route-pop__pull:disabled {
  opacity: .55;
}
.route-list {
  display: flex;
  flex-direction: column;
  gap: 4px;
  max-height: min(300px, 42vh);
  overflow-y: auto;
}
.line-item {
  width: 100%;
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 8px 9px;
  border: 1px solid transparent;
  border-radius: 10px;
  background: transparent;
  text-align: left;
  transition: background .15s, border-color .15s;
}
.line-item:hover:not(:disabled) {
  background: var(--paper-100);
}
.line-item.is-selected {
  border-color: #F4CFAC;
  background: linear-gradient(180deg, #FFF7EE, #FFF2E5);
  box-shadow: 0 1px 2px rgba(120, 68, 20, .05);
}
.line-item:disabled {
  opacity: .75;
}
.line-signal {
  width: 30px;
  height: 30px;
  flex: none;
  display: grid;
  place-items: center;
  border: 1px solid #ECE1D3;
  border-radius: 9px;
  background: #F6F0E8;
}
.line-item.is-selected .line-signal {
  border-color: #F5D5B8;
  background: var(--brand-50);
}
.line-signal.signal--good {
  color: var(--success-500);
}
.line-signal.signal--medium {
  color: var(--warn-500);
}
.line-signal.signal--bad {
  color: var(--danger-500);
}
.line-signal.signal--unknown {
  color: var(--ink-300);
}
.signal {
  display: flex;
  align-items: flex-end;
  gap: 2px;
  height: 14px;
}
.signal i {
  display: block;
  width: 3px;
  border-radius: 1px;
  background: currentColor;
}
.signal i:nth-child(1) { height: 6px; }
.signal i:nth-child(2) { height: 10px; }
.signal i:nth-child(3) { height: 14px; }
.signal--bad i:nth-child(1) { opacity: .9; }
.signal--bad i:nth-child(2) { opacity: .45; }
.signal--bad i:nth-child(3) { opacity: .2; }
.signal--unknown i { opacity: .35; }
.line-info {
  flex: 1;
  min-width: 0;
  display: flex;
  flex-direction: column;
  gap: 3px;
}
.line-top {
  display: flex;
  align-items: center;
  gap: 5px;
}
.line-name {
  font-size: 12px;
  font-weight: 700;
  line-height: 1.1;
  color: var(--ink-800);
}
.line-item.is-selected .line-name {
  color: #5A2A06;
}
.line-tag {
  height: 16px;
  display: inline-flex;
  align-items: center;
  padding: 0 5px;
  border: 1px solid #E9DFD2;
  border-radius: 5px;
  background: #F3EDE4;
  color: var(--ink-500);
  font-size: 9px;
  font-weight: 650;
  line-height: 1;
}
.line-tag--fetched {
  border-color: #F0DFCB;
  background: #FBF1E4;
  color: #8A5A2C;
}
.line-item.is-selected .line-tag {
  border-color: #F3D6B9;
  background: #FFF;
  color: #9A5A24;
}
.line-domain {
  overflow: hidden;
  font-size: 10.5px;
  line-height: 1.2;
  color: var(--ink-500);
  text-overflow: ellipsis;
  white-space: nowrap;
}
.line-right {
  flex: none;
  display: flex;
  align-items: center;
  gap: 8px;
}
.line-latency {
  min-width: 44px;
  text-align: right;
  font: 600 10.5px/1 var(--font-num);
  white-space: nowrap;
  color: var(--ink-500);
}
.line-latency.is-good { color: #1D7A58; }
.line-latency.is-medium { color: var(--warn-600); }
.line-latency.is-bad { color: var(--danger-600); }
.line-latency.is-unknown { color: var(--ink-400); }
.line-check {
  width: 17px;
  height: 17px;
  flex: none;
  display: grid;
  place-items: center;
  border: 1.5px solid #D4C6B5;
  border-radius: 50%;
  background: #FFF;
  color: transparent;
}
.line-item.is-selected .line-check {
  border-color: #E46200;
  background: linear-gradient(#FF8A24, #EF6900);
  color: #FFF;
  box-shadow: 0 3px 7px -3px rgba(220, 90, 0, .55);
}
.route-pop__foot {
  margin-top: 6px;
  padding: 8px 8px 2px;
  border-top: 1px solid #F1E7DB;
  font-size: 10px;
  line-height: 1.4;
  color: var(--ink-400);
}

/* —— 登录失败提示 + 推荐切换 —— */
.auth-alert {
  display: flex;
  align-items: flex-start;
  gap: 9px;
  padding: 9px 10px;
  border: 1px solid var(--danger-line);
  border-radius: 11px;
  background: linear-gradient(180deg, #FFF4F3, #FDECEB);
}
.auth-alert__icon {
  width: 24px;
  height: 24px;
  flex: none;
  display: grid;
  place-items: center;
  margin-top: 1px;
  border-radius: 7px;
  background: #FBDCDC;
  color: var(--danger-600);
}
.auth-alert__body {
  flex: 1;
  min-width: 0;
}
.auth-alert__title {
  font-size: 11.5px;
  font-weight: 700;
  line-height: 1.4;
  color: #8F2828;
  word-break: break-word;
}
.auth-alert__desc {
  margin-top: 3px;
  font-size: 10.5px;
  line-height: 1.55;
  color: #8C5353;
  word-break: break-word;
}
.route-suggest {
  width: 100%;
  display: flex;
  align-items: center;
  gap: 9px;
  padding: 8px 10px;
  border: 1px solid #F2D5B8;
  border-radius: 11px;
  background: linear-gradient(180deg, #FFFAF3, #FFF4E6);
  text-align: left;
  transition: border-color .15s, background .15s;
}
.route-suggest:hover:not(:disabled) {
  border-color: #ECB982;
  background: #FFF3E2;
}
.route-suggest:disabled {
  opacity: .65;
}
.suggest-ico {
  width: 26px;
  height: 26px;
  flex: none;
  display: grid;
  place-items: center;
  border: 1px solid #F4D9BF;
  border-radius: 8px;
  background: #FFF;
  color: var(--brand-700);
}
.suggest-text {
  flex: 1;
  min-width: 0;
  display: flex;
  flex-direction: column;
  gap: 2px;
}
.suggest-label {
  font-size: 9px;
  font-weight: 700;
  line-height: 1.2;
  letter-spacing: .08em;
  color: #A17E5E;
}
.suggest-value {
  overflow: hidden;
  font-size: 11.5px;
  font-weight: 650;
  line-height: 1.4;
  color: var(--ink-800);
  text-overflow: ellipsis;
  white-space: nowrap;
}
.suggest-value em {
  margin-left: 3px;
  color: #1D7A58;
  font: 600 10.5px/1 var(--font-num);
  font-style: normal;
}
.suggest-action {
  flex: none;
  display: inline-flex;
  align-items: center;
  gap: 4px;
  font-size: 11px;
  font-weight: 700;
  color: var(--brand-700);
  white-space: nowrap;
}

/* —— 登录进度 —— */
.login-progress {
  display: flex;
  flex-direction: column;
  gap: 5px;
  padding: 8px 10px;
  border: 1px solid #F4DCC5;
  border-radius: 9px;
  background: linear-gradient(180deg, #FFF9F3, #FFF4E8);
}
.login-progress__meta {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  font-size: 11px;
  font-weight: 600;
  color: var(--ink-600);
}
.login-progress__percent {
  flex: none;
  color: var(--brand-700);
  font: 600 11px/1 var(--font-num);
}
.login-progress__bar {
  height: 5px;
  overflow: hidden;
  border-radius: 999px;
  background: var(--brand-100);
}
.login-progress__fill {
  height: 100%;
  border-radius: inherit;
  background: linear-gradient(90deg, #FF9B3D, #FF7A00);
  transition: width .2s linear;
}

/* —— 选项与操作 —— */
.auth-options {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
  margin-top: 14px;
}
.remember {
  display: inline-flex;
  align-items: center;
  gap: 7px;
  padding: 0;
  border: 0;
  background: transparent;
  color: var(--ink-600);
  font-size: 11.5px;
  user-select: none;
}
.remember:disabled {
  cursor: default;
}
.checkbox {
  width: 16px;
  height: 16px;
  flex: none;
  display: grid;
  place-items: center;
  border: 1.5px solid #D4C6B5;
  border-radius: 5px;
  background: #FFF;
  color: transparent;
}
.checkbox--checked {
  border-color: #E96900;
  background: linear-gradient(180deg, #FF8F2E, #FF7600);
  color: #FFF;
  box-shadow: inset 0 1px 0 rgba(255, 255, 255, .3);
}
.clear-btn {
  height: 24px;
  padding: 0 8px;
  border: 1px solid #F0D2B6;
  border-radius: 7px;
  background: var(--brand-50);
  color: var(--brand-700);
  font-size: 10.5px;
  font-weight: 600;
  white-space: nowrap;
}
.clear-btn:hover:not(:disabled) {
  background: var(--brand-100);
}
.auth-foot {
  display: flex;
  align-items: center;
  justify-content: flex-end;
  gap: 8px;
  margin-top: 16px;
}
.btn-login {
  height: 36px;
  min-width: 112px;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 7px;
  padding: 0 22px;
  border: 1px solid #C94D00;
  border-radius: 10px;
  background: linear-gradient(180deg, #F98525, #DE5A02);
  color: #FFF;
  font-size: 12.5px;
  font-weight: 650;
  letter-spacing: .02em;
  box-shadow: inset 0 1px 0 rgba(255, 255, 255, .3), 0 10px 18px -10px rgba(208, 87, 4, .7);
}
.btn-login:hover:not(:disabled) {
  background: linear-gradient(180deg, #FF8E2E, #E56008);
}
.btn-cancel {
  height: 36px;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  padding: 0 16px;
  border: 1px solid var(--line-strong);
  border-radius: 10px;
  background: #FFF;
  color: var(--ink-700);
  font-size: 12px;
  font-weight: 600;
  box-shadow: 0 1px 2px rgba(46, 32, 18, .04);
}
.spinner {
  width: 12px;
  height: 12px;
  flex: none;
  border: 2px solid rgba(255, 255, 255, .42);
  border-top-color: #FFF;
  border-radius: 50%;
  animation: spin .8s linear infinite;
}
.spinning {
  animation: spin .8s linear infinite;
}
@keyframes spin {
  to { transform: rotate(360deg); }
}

/* —— 登录中状态 —— */
.auth-card.is-loading .route-select {
  border-color: #E8DFD3;
  background: #FBF7F2;
  box-shadow: none;
  opacity: 1;
}
.auth-card.is-loading .route-ico {
  border-color: #E8DED1;
  background: #F5EFE7;
  color: var(--ink-500);
}
.auth-card.is-loading .route-select .caret {
  opacity: .3;
}
.auth-card.is-loading .route-latency {
  opacity: .55;
}
.auth-card.is-loading .route-pull {
  border-color: #E8DFD3;
  background: #FBF7F2;
  color: var(--ink-400);
  box-shadow: none;
  opacity: .45;
}
.auth-card.is-loading .auth-options {
  opacity: .5;
  pointer-events: none;
}
.auth-card.is-loading .btn-login {
  border-color: #E67B28;
  background: linear-gradient(180deg, #FF9C46, #F0842F);
  box-shadow: inset 0 1px 0 rgba(255, 255, 255, .25);
}
.auth-card.is-fetching .route-select,
.auth-card.is-fetching .route-pull {
  opacity: .7;
}
.auth-card.is-fetching .btn-login {
  opacity: .6;
}

@media (max-height: 720px) {
  .login-layer {
    align-items: flex-start;
    padding-top: 16px;
  }
  .login-layer.is-dropdown-open {
    padding-top: 12px;
  }
  .auth-card {
    margin-bottom: 16px;
  }
}
</style>
