<script setup lang="ts">
import { computed, ref } from 'vue'
import { PhCheck } from '@phosphor-icons/vue'

const props = withDefaults(
  defineProps<{
    comicId: number
    comicTitle?: string
    size?: 'md' | 'sm' | 'xs' | 'hero'
    downloaded?: boolean
  }>(),
  { comicTitle: '', size: 'md', downloaded: false },
)

const failed = ref(false)

const src = computed(() => `https://cdn-msp3.18comic.vip/media/albums/${props.comicId}_3x4.jpg`)

// 封面加载失败时的兜底底色，按 id 稳定取色，避免出现破图占位
const palettes = [
  ['#0D1730', '#1B3D59', '#3D8B92'],
  ['#1B1614', '#3A2A23', '#A65A2A'],
  ['#F7D08A', '#F49B7A', '#D4656A'],
  ['#18231E', '#2D5044', '#6E7A45'],
  ['#13162F', '#2B2A63', '#6D4A85'],
  ['#0E2D3F', '#12556A', '#2B9A97'],
]

const palette = computed(() => palettes[Math.abs(props.comicId) % palettes.length])
const fallbackStyle = computed(() => ({
  background: `linear-gradient(160deg, ${palette.value[0]} 0%, ${palette.value[1]} 55%, ${palette.value[2]} 100%)`,
}))
const initial = computed(() => props.comicTitle.trim().charAt(0) || 'J')
</script>

<template>
  <div class="cov" :class="`cov--${size}`">
    <img
      v-if="!failed"
      class="cov__img"
      :src="src"
      alt=""
      draggable="false"
      referrerpolicy="no-referrer"
      @error="failed = true" />
    <div v-else class="cov__fallback" :style="fallbackStyle">
      <span class="cov__initial">{{ initial }}</span>
    </div>
    <span v-if="downloaded" class="cov__badge" title="已下载">
      <PhCheck :size="10" weight="bold" />
    </span>
  </div>
</template>

<style scoped>
.cov {
  position: relative;
  flex: none;
  overflow: hidden;
  border-radius: 9px;
  background: var(--paper-200);
  box-shadow: 0 0 0 1px rgba(50, 30, 10, .08), 0 10px 18px -12px rgba(32, 20, 8, .5);
}
.cov--md { width: 90px; height: 120px; }
.cov--sm { width: 56px; height: 74px; border-radius: 7px; }
.cov--xs { width: 44px; height: 58px; border-radius: 8px; }
.cov--hero { width: 108px; height: 144px; border-radius: 10px; }

.cov__img { display: block; width: 100%; height: 100%; object-fit: cover; }

.cov__fallback {
  width: 100%;
  height: 100%;
  display: grid;
  place-items: center;
}
.cov__initial {
  font-weight: 700;
  color: rgba(255, 255, 255, .94);
  text-shadow: 0 1px 4px rgba(0, 0, 0, .35);
  letter-spacing: .04em;
}
.cov--md .cov__initial, .cov--hero .cov__initial { font-size: 26px; }
.cov--sm .cov__initial { font-size: 16px; }
.cov--xs .cov__initial { font-size: 14px; }

.cov__badge {
  position: absolute;
  top: 5px;
  right: 5px;
  display: grid;
  place-items: center;
  height: 18px;
  min-width: 18px;
  padding: 0 5px;
  border-radius: 5px;
  background: rgba(255, 255, 255, .94);
  color: var(--success-600);
  box-shadow: 0 1px 4px rgba(0, 0, 0, .14);
}
.cov--xs .cov__badge { height: 15px; min-width: 15px; padding: 0 3px; top: 4px; right: 4px; }
</style>
