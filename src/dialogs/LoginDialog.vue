<script setup lang="ts">
import { ref, watch } from 'vue'
import { commands } from '../bindings.ts'
import { NButton, NCheckbox, NDialog, NModal, NTooltip, useMessage } from 'naive-ui'
import FloatLabelInput from '../components/FloatLabelInput.vue'
import { useStore } from '../store.ts'

const store = useStore()

const message = useMessage()

const showing = defineModel<boolean>('showing', { required: true })

const username = ref<string>(store.config?.username ?? '')
const password = ref<string>(store.config?.password ?? '')
const remember = ref<boolean>(username.value !== '' && password.value !== '')

// 登出会清空配置中保存的账号密码，打开登录框时从最新配置同步，避免显示已清空的旧输入
watch(showing, (isShowing) => {
  if (!isShowing || store.config === undefined) {
    return
  }
  username.value = store.config.username
  password.value = store.config.password
  remember.value = username.value !== '' && password.value !== ''
})

async function onLogin() {
  if (store.config === undefined) {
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

  const result = await commands.login(username.value, password.value)
  if (result.status === 'error') {
    console.error(result.error)
    return
  }
  store.userProfile = result.data
  message.success('登录成功')
  if (remember.value) {
    store.config.username = username.value
    store.config.password = password.value
  }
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
      positive-text="登录"
      @positive-click="onLogin"
      @close="showing = false"
      @keydown.enter="onLogin">
      <div class="flex flex-col gap-2">
        <FloatLabelInput label="用户名" v-model:value="username" />
        <FloatLabelInput label="密码" v-model:value="password" type="password" />
        <div class="flex justify-between">
          <n-tooltip>
            用户名和密码将以明文保存在配置文件中
            <template #trigger>
              <n-checkbox v-model:checked="remember">记住我</n-checkbox>
            </template>
          </n-tooltip>
          <n-button type="primary" size="tiny" secondary @click="clearUsernameAndPasswordInConfig">
            清除配置文件中的用户名和密码
          </n-button>
        </div>
      </div>
    </n-dialog>
  </n-modal>
</template>
