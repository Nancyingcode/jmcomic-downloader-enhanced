<script setup lang='ts'>
import { computed } from 'vue'
import { PhCheck, PhX } from '@phosphor-icons/vue'
import { useUpdateStore } from '../stores/update.ts'

defineProps<{ show: boolean }>()
const emit = defineEmits<{
  (event: 'install'): void
  (event: 'close'): void
}>()

const updateStore = useUpdateStore()
const version = computed(() => updateStore.state.release?.version ?? '')
</script>

<template>
  <transition name='toast'>
    <div v-if='show' class='ready-toast' role='status'>
      <span class='ready-toast__ok'><PhCheck :size='12' weight='bold' /></span>
      <div class='ready-toast__body'>
        <div class='ready-toast__title'>v{{ version }} 已就绪</div>
        <div class='ready-toast__sub'>后台下载并校验通过 · 重启后生效</div>
      </div>
      <button type='button' class='ready-toast__action' @click='emit("install")'>立即安装</button>
      <button type='button' class='ready-toast__close' aria-label='关闭' @click='emit("close")'>
        <PhX :size='13' />
      </button>
    </div>
  </transition>
</template>

<style scoped>
.ready-toast {
  position: fixed;
  right: 18px;
  bottom: 18px;
  z-index: 70;
  width: min(332px, calc(100vw - 36px));
  display: flex;
  align-items: flex-start;
  gap: 9px;
  padding: 11px 12px;
  border-radius: 13px;
  background: #231c15;
  color: #f7efe3;
  border: 1px solid rgba(255, 255, 255, .06);
  box-shadow: 0 18px 36px -16px rgba(20, 12, 4, .7), inset 0 1px 0 rgba(255, 255, 255, .08);
}
.ready-toast__ok {
  flex: none;
  width: 22px;
  height: 22px;
  margin-top: 1px;
  border-radius: 50%;
  display: grid;
  place-items: center;
  background: var(--success-500);
  color: #fff;
}
.ready-toast__body { flex: 1; min-width: 0; }
.ready-toast__title { font-size: 11.5px; font-weight: 700; line-height: 1.3; white-space: nowrap; }
.ready-toast__sub { margin-top: 2px; font-size: 9.5px; line-height: 1.4; color: rgba(247, 239, 227, .62); white-space: nowrap; }
.ready-toast__action {
  flex: none;
  align-self: center;
  border: 0;
  padding: 0;
  background: transparent;
  color: #ff9a3d;
  font-family: var(--font-ui);
  font-size: 11px;
  font-weight: 700;
  white-space: nowrap;
  cursor: pointer;
}
.ready-toast__close {
  flex: none;
  width: 20px;
  height: 20px;
  padding: 0;
  border: 0;
  border-radius: 6px;
  display: grid;
  place-items: center;
  background: transparent;
  color: rgba(247, 239, 227, .48);
  cursor: pointer;
}
.ready-toast__close:hover { background: rgba(255, 255, 255, .08); color: #fff; }
.toast-enter-active, .toast-leave-active { transition: opacity .18s ease, transform .18s ease; }
.toast-enter-from, .toast-leave-to { opacity: 0; transform: translateY(8px); }
</style>
