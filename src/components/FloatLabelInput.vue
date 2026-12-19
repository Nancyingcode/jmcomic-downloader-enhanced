<script setup lang="ts">
import { useTemplateRef } from 'vue'
import { InputProps, NInput } from 'naive-ui'

// 标签改为固定显示在输入框上方，不再随焦点浮动，避免小尺寸下与输入内容重叠
defineOptions({ inheritAttrs: false })

withDefaults(
  defineProps<{
    label: string
    size?: InputProps['size']
    type?: InputProps['type']
    clearable?: InputProps['clearable']
    placeholder?: string
    disabled?: InputProps['disabled']
  }>(),
  { size: 'medium', type: 'text', clearable: false, placeholder: '', disabled: false },
)

const value = defineModel<InputProps['value']>('value', { required: true })
const NInputRef = useTemplateRef('NInputRef')
defineExpose({ NInputRef })
</script>

<template>
  <label class="fld">
    <span class="fld__label">{{ label }}</span>
    <n-input
      ref="NInputRef"
      v-bind="$attrs"
      v-model:value="value"
      :size="size"
      :type="type"
      :clearable="clearable"
      :placeholder="placeholder"
      :disabled="disabled" />
  </label>
</template>

<style scoped>
.fld { display: flex; flex-direction: column; gap: 5px; min-width: 0; }
.fld__label {
  padding-left: 2px;
  font-size: 10.5px;
  font-weight: 600;
  line-height: 1.2;
  color: var(--ink-500);
}
</style>
