<script setup lang="ts">
import { computed } from 'vue'
import { PhCaretLeft, PhCaretRight } from '@phosphor-icons/vue'

const props = withDefaults(defineProps<{ page: number; pageCount: number; info?: string }>(), { info: '' })
const emit = defineEmits<{ (e: 'update:page', page: number): void }>()

const items = computed<Array<number | 'dots'>>(() => {
  const total = props.pageCount
  const current = props.page
  if (total <= 7) {
    return Array.from({ length: total }, (_, index) => index + 1)
  }
  const result: Array<number | 'dots'> = [1]
  const start = Math.max(2, current - 1)
  const end = Math.min(total - 1, current + 1)
  if (start > 2) {
    result.push('dots')
  }
  for (let p = start; p <= end; p++) {
    result.push(p)
  }
  if (end < total - 1) {
    result.push('dots')
  }
  result.push(total)
  return result
})

function go(target: number) {
  if (target < 1 || target > props.pageCount || target === props.page) {
    return
  }
  emit('update:page', target)
}
</script>

<template>
  <div class="pane-foot">
    <span class="pane-foot__info">{{ info }}</span>
    <div class="pager">
      <button type="button" class="pager__btn is-ghost" :disabled="page <= 1" title="上一页" @click="go(page - 1)">
        <PhCaretLeft :size="13" />
      </button>
      <template v-for="(item, index) in items" :key="index">
        <span v-if="item === 'dots'" class="pager__dots">…</span>
        <button
          v-else
          type="button"
          class="pager__btn"
          :class="{ 'is-active': item === page }"
          @click="go(Number(item))">
          {{ item }}
        </button>
      </template>
      <button type="button" class="pager__btn is-ghost" :disabled="page >= pageCount" title="下一页" @click="go(page + 1)">
        <PhCaretRight :size="13" />
      </button>
    </div>
  </div>
</template>
