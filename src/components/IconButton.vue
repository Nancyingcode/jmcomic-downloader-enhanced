<script setup lang="ts">
withDefaults(
  defineProps<{
    title?: string
    onClick?: (e: MouseEvent) => void
    variant?: 'plain' | 'brand'
  }>(),
  { variant: 'plain' },
)
</script>

<template>
  <button
    type="button"
    class="ui-icon-btn"
    :class="{ 'ui-icon-btn--brand': variant === 'brand' }"
    :title="title"
    @click="onClick">
    <slot />
  </button>
</template>
