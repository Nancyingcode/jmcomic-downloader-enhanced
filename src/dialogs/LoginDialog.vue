<script setup lang="ts">
import { onBeforeUnmount, ref, watch } from 'vue'
import { commands } from '../bindings.ts'
import { NButton, NCheckbox, NDialog, NModal, NTooltip } from 'naive-ui'
import FloatLabelInput from '../components/FloatLabelInput.vue'
import { useAppMessage } from '../useAppMessage.ts'
import { useStore } from '../store.ts'

const store = useStore()

const message = useAppMessage()

const showing = defineModel<boolean>('showing', { required: true })

// 后端已有 15 秒超时，这里留出余量兜底，防止命令异常时界面永久停在登录中
const LOGIN_TIMEOUT_MS = 20_000

const username = ref<string>(store.config?.username ?? '')
const password = ref<string>(store.config?.password ?? '')
const remember = ref<boolean>(username.value !== '' && password.value !== '')

const loggingIn = ref<boolean>(false)
const loginProgress = ref<number>(0)
const loginStatus = ref<string>('')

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

// 登出会清空配置中保存的账号密码，打开登录框时从最新配置同步，避免显示已清空的旧输入
watch(showing, (isShowing) => {
  if (!isShowing) {
    cancelLogin()
    return
  }
  if (store.config === undefined) {
    return
  }
  username.value = store.config.username
  password.value = store.config.password
  remember.value = username.value !== '' && password.value !== ''
})

onBeforeUnmount(() => {
  stopLoginProgressTimer()
  clearLoginTimeoutTimer()
  if (activeLoginId !== undefined) {
    void requestCancelLogin(activeLoginId)
    activeLoginId = undefined
  }
})

async function onLogin() {
  if (loggingIn.value || store.config === undefined) {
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
      message.error(`${result.error.err_title}：${result.error.message}`)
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
    message.error('登录失败')
  }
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
</script>

<template>
  <n-modal v-model:show="showing">
    <n-dialog
      :showIcon="false"
      title="账号登录"
      :positive-text="loggingIn ? '登录中...' : '登录'"
      :negative-text="loggingIn ? '取消' : undefined"
      :loading="loggingIn"
      @positive-click="onLogin"
      @negative-click="cancelLogin"
      @close="closeLoginDialog"
      @keydown.enter="onLogin">
      <div class="flex flex-col gap-2">
        <FloatLabelInput label="用户名" v-model:value="username" :disabled="loggingIn" />
        <FloatLabelInput label="密码" v-model:value="password" type="password" :disabled="loggingIn" />
        <div v-if="loggingIn" class="login-progress">
          <div class="login-progress__meta">
            <span>{{ loginStatus }}</span>
            <span class="login-progress__percent">{{ loginProgress }}%</span>
          </div>
          <div class="login-progress__bar">
            <div class="login-progress__fill" :style="{ width: `${loginProgress}%` }" />
          </div>
        </div>
        <div class="flex justify-between">
          <n-tooltip>
            用户名和密码将以明文保存在配置文件中
            <template #trigger>
              <n-checkbox v-model:checked="remember" :disabled="loggingIn">记住我</n-checkbox>
            </template>
          </n-tooltip>
          <n-button type="primary" size="tiny" secondary :disabled="loggingIn" @click="clearUsernameAndPasswordInConfig">
            清除配置文件中的用户名和密码
          </n-button>
        </div>
      </div>
    </n-dialog>
  </n-modal>
</template>

<style scoped>
.login-progress {
  display: flex;
  flex-direction: column;
  gap: 5px;
  padding: 8px 10px;
  border-radius: 9px;
  border: 1px solid #F4DCC5;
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
  font: 600 11px/1 var(--font-num);
  color: var(--brand-700);
}
.login-progress__bar {
  height: 5px;
  border-radius: 999px;
  background: var(--brand-100);
  overflow: hidden;
}
.login-progress__fill {
  height: 100%;
  border-radius: inherit;
  background: linear-gradient(90deg, #FF9B3D, #FF7A00);
  transition: width .2s linear;
}
</style>
