<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
import { GetWeeklyInfoRespData, commands } from '../bindings.ts'
import { NSelect, SelectProps } from 'naive-ui'
import ComicCard from '../components/ComicCard.vue'
import { useStore } from '../store.ts'

const store = useStore()

const weeklyInfo = ref<GetWeeklyInfoRespData>()

const selectedCategoryId = ref<string>('')
const currentWeeklyTypeId = ref<string>('')

const categoryOptions = computed<SelectProps['options']>(() =>
  weeklyInfo.value?.categories.map((category) => ({
    label: category.time,
    value: category.id,
  })),
)

onMounted(async () => {
  const result = await commands.getWeeklyInfo()
  if (result.status === 'error') {
    console.error(result.error)
    return
  }

  weeklyInfo.value = result.data

  selectedCategoryId.value = result.data.categories[0].id
  currentWeeklyTypeId.value = result.data.type[result.data.type.length - 1].id
})

watch(
  () => [selectedCategoryId.value, currentWeeklyTypeId.value],
  () => {
    store.getWeeklyResult = undefined
    getWeekly()
  },
)

async function getWeekly() {
  const result = await commands.getWeekly(selectedCategoryId.value, currentWeeklyTypeId.value)
  if (result.status === 'error') {
    console.error(result.error)
    return
  }

  store.getWeeklyResult = result.data
}
</script>

<template>
  <div class="pane-col">
    <header class="ui-pane-head">
      <div class="ui-pane-head__top">
        <div>
          <div class="ui-eyebrow">WEEKLY · 每周必看</div>
          <h2 class="ui-pane-title">每周必看</h2>
        </div>
        <n-select
          v-if="categoryOptions !== undefined"
          class="weekly-select"
          size="medium"
          v-model:value="selectedCategoryId"
          :options="categoryOptions"
          :show-checkmark="false" />
      </div>
      <div v-if="weeklyInfo !== undefined" class="ui-seg ui-seg--inline weekly-seg">
        <button
          v-for="weeklyType in weeklyInfo.type"
          :key="weeklyType.id"
          type="button"
          class="ui-seg__item"
          :class="{ 'is-active': currentWeeklyTypeId === weeklyType.id }"
          @click="currentWeeklyTypeId = weeklyType.id">
          {{ weeklyType.title }}
        </button>
      </div>
    </header>

    <div v-if="store.getWeeklyResult !== undefined" class="comic-grid">
      <ComicCard
        v-for="comicInWeekly in store.getWeeklyResult.list"
        :key="comicInWeekly.id"
        :comic-id="comicInWeekly.id"
        :comic-title="comicInWeekly.name"
        :comic-author="comicInWeekly.author"
        :comic-category="comicInWeekly.category"
        :comic-category-sub="comicInWeekly.category_sub"
        :comic-downloaded="comicInWeekly.is_downloaded"
        :comic-download-dir="comicInWeekly.comic_download_dir"
        :comic-update-at="comicInWeekly.update_at"
        :comic-liked="comicInWeekly.liked"
        :comic-favorite="comicInWeekly.is_favorite" />
    </div>
    <div v-else class="ui-empty">
      <span>正在加载每周必看…</span>
    </div>
  </div>
</template>
