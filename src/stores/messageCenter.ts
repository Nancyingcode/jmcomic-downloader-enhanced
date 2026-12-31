import { defineStore } from 'pinia'
import { computed, ref } from 'vue'

export type MessageCenterLevel = 'info' | 'success' | 'warning' | 'error'
export type MessageCenterSource =
  | 'system'
  | 'config'
  | 'login'
  | 'search'
  | 'favorite'
  | 'downloaded'
  | 'chapter'
  | 'export'
  | 'log'
  | 'update'

export type MessageCenterMessage = {
  id: number
  level: MessageCenterLevel
  title: string
  content: string
  source: MessageCenterSource
  createdAt: number
  read: boolean
  count: number
  dedupeKey?: string
}

export type PushMessageInput = {
  level: MessageCenterLevel
  title: string
  content?: string
  source?: MessageCenterSource
  dedupeKey?: string
}

const MAX_MESSAGE_COUNT = 200

let nextMessageId = 1

export const useMessageCenterStore = defineStore('messageCenter', () => {
  // 新消息放最前，渲染时无需再排序
  const messages = ref<MessageCenterMessage[]>([])

  const unreadCount = computed(() => messages.value.filter((message) => !message.read).length)
  const unreadErrorCount = computed(
    () => messages.value.filter((message) => !message.read && message.level === 'error').length,
  )

  function push(input: PushMessageInput): number {
    const dedupeKey = input.dedupeKey
    if (dedupeKey !== undefined) {
      const existingMessage = messages.value.find((message) => message.dedupeKey === dedupeKey)
      if (existingMessage !== undefined) {
        existingMessage.count += 1
        existingMessage.read = false
        existingMessage.createdAt = Date.now()
        messages.value = [
          existingMessage,
          ...messages.value.filter((message) => message.id !== existingMessage.id),
        ]
        return existingMessage.id
      }
    }

    const message: MessageCenterMessage = {
      id: nextMessageId,
      level: input.level,
      title: input.title,
      content: input.content ?? '',
      source: input.source ?? 'system',
      createdAt: Date.now(),
      read: false,
      count: 1,
      dedupeKey,
    }
    nextMessageId += 1
    messages.value = [message, ...messages.value].slice(0, MAX_MESSAGE_COUNT)
    return message.id
  }

  function markRead(id: number) {
    const message = messages.value.find((item) => item.id === id)
    if (message !== undefined) {
      message.read = true
    }
  }

  function markAllRead() {
    messages.value.forEach((message) => {
      message.read = true
    })
  }

  function remove(id: number) {
    messages.value = messages.value.filter((message) => message.id !== id)
  }

  function clear() {
    messages.value = []
  }

  return {
    messages,
    unreadCount,
    unreadErrorCount,
    push,
    markRead,
    markAllRead,
    remove,
    clear,
  }
})
