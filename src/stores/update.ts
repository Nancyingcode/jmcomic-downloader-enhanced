import { defineStore } from 'pinia'
import { computed, ref } from 'vue'
import { commands, events, type UpdateState } from '../bindings.ts'

const REMIND_STORAGE_KEY = 'jm-enhanced-update-remind'
const SKIPPED_STORAGE_KEY = 'jm-enhanced-update-skipped'
const INSTALL_MARKER_KEY = 'jm-enhanced-update-install'

type RemindRecord = {
  version: string
  until: number
}

type InstallMarker = {
  version: string
  fromVersion: string
}

function createInitialState(): UpdateState {
  return {
    phase: 'idle',
    currentVersion: '',
    release: null,
    downloaded: 0,
    total: null,
    error: null,
    lastCheckedAt: null,
    readyPath: null,
    installSupported: false,
  }
}

function isTauriRuntime(): boolean {
  return '__TAURI_INTERNALS__' in window
}

function readRemindRecord(): RemindRecord | undefined {
  try {
    const raw = localStorage.getItem(REMIND_STORAGE_KEY)
    if (raw === null) {
      return undefined
    }
    const parsed = JSON.parse(raw) as Partial<RemindRecord>
    if (typeof parsed.version === 'string' && typeof parsed.until === 'number') {
      return { version: parsed.version, until: parsed.until }
    }
  } catch (error) {
    console.error(error)
  }
  return undefined
}

function readSkippedVersion(): string {
  try {
    return localStorage.getItem(SKIPPED_STORAGE_KEY) ?? ''
  } catch (error) {
    console.error(error)
    return ''
  }
}

export const useUpdateStore = defineStore('update', () => {
  const state = ref<UpdateState>(createInitialState())
  const dialogShowing = ref<boolean>(false)
  const remind = ref<RemindRecord | undefined>(readRemindRecord())
  const skippedVersion = ref<string>(readSkippedVersion())
  // 用于提醒到期后驱动外部重新评估（仅靠 Date.now 不具备响应性）
  const remindTick = ref<number>(0)
  let unlisten: (() => void) | undefined
  let initPromise: Promise<void> | undefined
  let remindTimer: ReturnType<typeof setTimeout> | undefined

  const releaseVersion = computed<string>(() => state.value.release?.version ?? '')

  const hasActiveUpdate = computed<boolean>(() => {
    const version = releaseVersion.value
    if (version !== '' && skippedVersion.value === version) {
      return false
    }
    return ['available', 'downloading', 'verifying', 'ready'].includes(state.value.phase)
  })

  const progressPercent = computed<number>(() => {
    const total = state.value.total
    if (total === null || total <= 0) {
      return 0
    }
    return Math.min(100, Math.round((state.value.downloaded / total) * 100))
  })

  function clearRemindTimer() {
    if (remindTimer !== undefined) {
      clearTimeout(remindTimer)
      remindTimer = undefined
    }
  }

  function expireRemind() {
    remind.value = undefined
    try {
      localStorage.removeItem(REMIND_STORAGE_KEY)
    } catch (error) {
      console.error(error)
    }
    remindTick.value += 1
  }

  function scheduleRemindExpiry() {
    clearRemindTimer()
    const record = remind.value
    if (record === undefined) {
      return
    }
    const delay = record.until - Date.now()
    if (delay <= 0) {
      expireRemind()
      return
    }
    remindTimer = setTimeout(() => {
      remindTimer = undefined
      expireRemind()
    }, delay)
  }

  async function init(): Promise<void> {
    if (initPromise !== undefined) {
      return initPromise
    }
    initPromise = (async () => {
      if (!isTauriRuntime()) {
        return
      }
      try {
        state.value = await commands.getUpdateState()
      } catch (error) {
        console.error(error)
      }
      try {
        unlisten = await events.updateEvent.listen(({ payload }) => {
          if (payload.event === 'State') {
            state.value = payload.data.state
          }
        })
      } catch (error) {
        console.error(error)
      }
    })()
    return initPromise
  }

  function dispose() {
    unlisten?.()
    unlisten = undefined
    initPromise = undefined
    clearRemindTimer()
  }

  async function check(): Promise<UpdateState> {
    if (!isTauriRuntime()) {
      return state.value
    }
    try {
      const next = await commands.checkForUpdate()
      state.value = next
      return next
    } catch (error) {
      const errorMessage = error instanceof Error ? error.message : String(error)
      state.value = { ...state.value, phase: 'error', release: null, error: errorMessage }
      return state.value
    }
  }

  async function download(): Promise<void> {
    if (!isTauriRuntime()) {
      return
    }
    const result = await commands.downloadUpdate()
    if (result.status === 'error') {
      state.value = { ...state.value, phase: 'error', error: result.error.message }
      return
    }
    state.value = result.data
  }

  async function cancelDownload(): Promise<void> {
    if (!isTauriRuntime()) {
      return
    }
    state.value = await commands.cancelUpdateDownload()
  }

  async function install(): Promise<void> {
    if (!isTauriRuntime()) {
      return
    }
    const targetVersion = releaseVersion.value
    if (targetVersion !== '') {
      const marker: InstallMarker = {
        version: targetVersion,
        fromVersion: state.value.currentVersion,
      }
      try {
        localStorage.setItem(INSTALL_MARKER_KEY, JSON.stringify(marker))
      } catch (error) {
        console.error(error)
      }
    }
    const result = await commands.installUpdate()
    if (result.status === 'error') {
      try {
        localStorage.removeItem(INSTALL_MARKER_KEY)
      } catch (error) {
        console.error(error)
      }
      throw new Error(result.error.message)
    }
  }

  function consumeInstallMarker(): InstallMarker | undefined {
    try {
      const raw = localStorage.getItem(INSTALL_MARKER_KEY)
      if (raw === null) {
        return undefined
      }
      localStorage.removeItem(INSTALL_MARKER_KEY)
      const parsed = JSON.parse(raw) as Partial<InstallMarker>
      if (typeof parsed.version === 'string' && typeof parsed.fromVersion === 'string') {
        return { version: parsed.version, fromVersion: parsed.fromVersion }
      }
    } catch (error) {
      console.error(error)
    }
    return undefined
  }

  async function revealReady(): Promise<void> {
    if (!isTauriRuntime()) {
      return
    }
    const result = await commands.openUpdatePath()
    if (result.status === 'error') {
      throw new Error(result.error.message)
    }
  }

  async function openUrl(url: string): Promise<void> {
    if (!isTauriRuntime()) {
      return
    }
    const result = await commands.openUpdateUrl(url)
    if (result.status === 'error') {
      throw new Error(result.error.message)
    }
  }

  function openDialog(autoCheck: boolean) {
    dialogShowing.value = true
    const settledForCheck = ![
      'checking',
      'downloading',
      'verifying',
      'available',
      'ready',
      'installing',
    ].includes(state.value.phase)
    if (autoCheck && isTauriRuntime() && settledForCheck) {
      void check()
    }
  }

  function remindLater(hours: number) {
    const version = releaseVersion.value
    const record: RemindRecord = {
      version,
      until: Date.now() + Math.max(1, hours) * 60 * 60 * 1000,
    }
    remind.value = record
    try {
      localStorage.setItem(REMIND_STORAGE_KEY, JSON.stringify(record))
    } catch (error) {
      console.error(error)
    }
    scheduleRemindExpiry()
    dialogShowing.value = false
  }

  function clearRemind() {
    remind.value = undefined
    clearRemindTimer()
    try {
      localStorage.removeItem(REMIND_STORAGE_KEY)
    } catch (error) {
      console.error(error)
    }
  }

  function isRemindedFor(version: string): boolean {
    const record = remind.value
    if (record === undefined) {
      return false
    }
    if (record.until <= Date.now()) {
      return false
    }
    return record.version === version
  }

  function isSkippedVersion(version: string): boolean {
    return version !== '' && skippedVersion.value === version
  }

  function skipVersion() {
    const version = releaseVersion.value
    if (version === '') {
      return
    }
    skippedVersion.value = version
    try {
      localStorage.setItem(SKIPPED_STORAGE_KEY, version)
    } catch (error) {
      console.error(error)
    }
    dialogShowing.value = false
  }

  function clearSkipped() {
    skippedVersion.value = ''
    try {
      localStorage.removeItem(SKIPPED_STORAGE_KEY)
    } catch (error) {
      console.error(error)
    }
  }

  scheduleRemindExpiry()

  return {
    state,
    dialogShowing,
    skippedVersion,
    remindTick,
    hasActiveUpdate,
    progressPercent,
    init,
    dispose,
    check,
    download,
    cancelDownload,
    install,
    consumeInstallMarker,
    revealReady,
    openUrl,
    openDialog,
    remindLater,
    clearRemind,
    isRemindedFor,
    isSkippedVersion,
    skipVersion,
    clearSkipped,
  }
})
