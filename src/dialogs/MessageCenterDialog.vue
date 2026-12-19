<script setup lang="ts">
import { computed, ref } from 'vue'
import { NDialog, NModal } from 'naive-ui'
import { PhCheck, PhInfo, PhTrash, PhWarningCircle, PhXCircle } from '@phosphor-icons/vue'
import { type MessageCenterLevel, useMessageCenterStore } from '../stores/messageCenter.ts'

type FilterValue = 'all' | MessageCenterLevel

const messageCenter = useMessageCenterStore()

const showing = defineModel<boolean>('showing', { required: true })

const filter = ref<FilterValue>('all')

const filterOptions: Array<{ value: FilterValue; label: string }> = [
  { value: 'all', label: '全部' },
  { value: 'error', label: '错误' },
  { value: 'warning', label: '警告' },
  { value: 'info', label: '信息' },
]

const levelLabels: Record<MessageCenterLevel, string> = {
  info: '信息',
  success: '成功',
  warning: '警告',
  error: '错误',
}

const filteredMessages = computed(() => {
  if (filter.value === 'all') {
    return messageCenter.messages
  }
  return messageCenter.messages.filter((message) => message.level === filter.value)
})

function levelIcon(level: MessageCenterLevel) {
  if (level === 'error') {
    return PhXCircle
  }
  if (level === 'warning') {
    return PhWarningCircle
  }
  if (level === 'success') {
    return PhCheck
  }
  return PhInfo
}

function formatTime(timestamp: number): string {
  const date = new Date(timestamp)
  const pad = (value: number) => String(value).padStart(2, '0')
  return `${pad(date.getMonth() + 1)}-${pad(date.getDate())} ${pad(date.getHours())}:${pad(date.getMinutes())}:${pad(date.getSeconds())}`
}
</script>

<template>
  <n-modal v-model:show="showing">
    <n-dialog :show-icon="false" title="消息中心" style="width: 680px" @close="showing = false">
      <div class="msg-center">
        <div class="msg-center__toolbar">
          <div class="ui-seg ui-seg--inline">
            <button
              v-for="option in filterOptions"
              :key="option.value"
              type="button"
              class="ui-seg__item"
              :class="{ 'is-active': filter === option.value }"
              @click="filter = option.value">
              {{ option.label }}
            </button>
          </div>
          <div class="msg-center__actions">
            <button
              type="button"
              class="ui-btn ui-btn--ghost ui-btn--sm"
              :disabled="messageCenter.unreadCount === 0"
              @click="messageCenter.markAllRead()">
              全部已读
            </button>
            <button
              type="button"
              class="ui-btn ui-btn--ghost ui-btn--sm"
              :disabled="messageCenter.messages.length === 0"
              @click="messageCenter.clear()">
              清空
            </button>
          </div>
        </div>

        <div v-if="filteredMessages.length === 0" class="msg-center__empty">
          <span>暂无消息</span>
          <span class="ui-hint">错误、警告与任务结果会汇总到这里，不再反复弹窗遮挡界面</span>
        </div>
        <ul v-else class="msg-center__list">
          <li
            v-for="item in filteredMessages"
            :key="item.id"
            class="msg-center__item"
            :class="[`is-${item.level}`, { 'is-unread': !item.read }]">
            <span class="msg-center__level">
              <component :is="levelIcon(item.level)" :size="14" />
            </span>
            <div class="msg-center__body">
              <div class="msg-center__title">
                {{ item.title }}
                <span v-if="item.count > 1" class="msg-center__count">×{{ item.count }}</span>
              </div>
              <div v-if="item.content !== ''" class="msg-center__content">{{ item.content }}</div>
              <div class="msg-center__meta">{{ levelLabels[item.level] }} · {{ formatTime(item.createdAt) }}</div>
            </div>
            <div class="msg-center__item-actions">
              <button
                v-if="!item.read"
                type="button"
                class="ui-icon-btn"
                title="标记已读"
                @click="messageCenter.markRead(item.id)">
                <PhCheck :size="14" />
              </button>
              <button type="button" class="ui-icon-btn" title="删除" @click="messageCenter.remove(item.id)">
                <PhTrash :size="14" />
              </button>
            </div>
          </li>
        </ul>
      </div>
    </n-dialog>
  </n-modal>
</template>

<style scoped>
.msg-center { display: flex; flex-direction: column; gap: 10px; }
.msg-center__toolbar { display: flex; align-items: center; justify-content: space-between; gap: 8px; }
.msg-center__actions { display: flex; align-items: center; gap: 4px; }
.msg-center__empty {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 6px;
  padding: 32px 0;
  font-size: 12px;
  color: var(--ink-400);
}
.msg-center__list {
  margin: 0;
  padding: 0;
  list-style: none;
  display: flex;
  flex-direction: column;
  gap: 6px;
  max-height: 420px;
  overflow: auto;
}
.msg-center__item {
  display: flex;
  align-items: flex-start;
  gap: 8px;
  padding: 9px 10px;
  border-radius: 10px;
  border: 1px solid var(--line);
  background: #fff;
}
.msg-center__item.is-unread { border-color: #F2CFAD; background: #FFFBF6; }
.msg-center__level {
  flex: none;
  width: 24px;
  height: 24px;
  display: grid;
  place-items: center;
  border-radius: 7px;
  background: var(--paper-100);
  color: var(--ink-500);
}
.msg-center__item.is-error .msg-center__level { background: var(--danger-100); color: var(--danger-600); }
.msg-center__item.is-warning .msg-center__level { background: var(--warn-100); color: var(--warn-600); }
.msg-center__item.is-success .msg-center__level { background: var(--success-100); color: var(--success-600); }
.msg-center__item.is-info .msg-center__level { background: var(--info-100); color: var(--info-500); }
.msg-center__body { flex: 1; min-width: 0; }
.msg-center__title { font-size: 12.5px; font-weight: 600; color: var(--ink-900); word-break: break-word; }
.msg-center__count { margin-left: 4px; font: 600 10px/1 var(--font-num); color: var(--brand-700); }
.msg-center__content { margin-top: 3px; font-size: 11.5px; line-height: 1.5; color: var(--ink-600); word-break: break-word; }
.msg-center__meta { margin-top: 4px; font-size: 10px; color: var(--ink-400); }
.msg-center__item-actions { flex: none; display: flex; align-items: center; gap: 4px; }
</style>
