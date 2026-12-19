import { useMessage } from 'naive-ui'
import { type MessageCenterLevel, type MessageCenterSource, useMessageCenterStore } from './stores/messageCenter.ts'

type NotifyOptions = {
  source?: MessageCenterSource
  dedupeKey?: string
  toast?: boolean
}

export function useAppMessage() {
  const message = useMessage()
  const messageCenter = useMessageCenterStore()

  function notify(level: MessageCenterLevel, title: string, content = '', options: NotifyOptions = {}) {
    messageCenter.push({ level, title, content, source: options.source, dedupeKey: options.dedupeKey })
    if (options.toast === false) {
      return
    }

    const duration = level === 'warning' || level === 'error' ? 4000 : 2500
    if (level === 'success') {
      message.success(title, { duration })
    } else if (level === 'info') {
      message.info(title, { duration })
    } else if (level === 'warning') {
      message.warning(title, { duration })
    } else {
      message.error(title, { duration })
    }
  }

  return {
    success: (title: string, content = '', options: NotifyOptions = {}) => notify('success', title, content, options),
    info: (title: string, content = '', options: NotifyOptions = {}) => notify('info', title, content, options),
    warning: (title: string, content = '', options: NotifyOptions = {}) => notify('warning', title, content, options),
    error: (title: string, content = '', options: NotifyOptions = {}) => notify('error', title, content, options),
  }
}
