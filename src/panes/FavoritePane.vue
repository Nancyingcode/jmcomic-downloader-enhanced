<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { commands, FavoriteSort } from '../bindings.ts'
import { DropdownOption, NDropdown, NSelect, SelectProps } from 'naive-ui'
import { useAppMessage } from '../useAppMessage.ts'
import { PhArrowsClockwise, PhDotsThree } from '@phosphor-icons/vue'
import ComicCard from '../components/ComicCard.vue'
import PanePager from '../components/PanePager.vue'
import { useStore } from '../store.ts'
import DownloadAllFavoriteButton from '../components/DownloadAllFavoriteButton.vue'

const store = useStore()

const message = useAppMessage()

const sortOptions: SelectProps['options'] = [
  { label: '收藏时间', value: 'FavoriteTime' },
  { label: '更新时间', value: 'UpdateTime' },
]

const sortSelected = ref<FavoriteSort>('FavoriteTime')
const pageSelected = ref<number>(1)
const folderIdSelected = ref<number>(0)

const favoritePageCount = computed(() => {
  const PAGE_SIZE = 20
  if (store.getFavoriteResult === undefined) {
    return 0
  }
  const total = store.getFavoriteResult.total
  return Math.ceil(total / PAGE_SIZE)
})

const favoriteTotal = computed(() => store.getFavoriteResult?.total ?? 0)
const favoriteFolderCount = computed(() => store.getFavoriteResult?.folderList.length ?? 0)

const folderOptions = computed<SelectProps['options']>(() => [
  { label: '全部', value: 0 },
  ...(store.getFavoriteResult?.folderList || []).map((folder) => ({
    label: folder.name,
    value: parseInt(folder.FID),
  })),
])

// 原“更新漫画”按钮已弃用，保留说明入口，避免误点
const moreOptions: DropdownOption[] = [
  { label: '更新漫画（已弃用）', key: 'deprecated-update', disabled: true },
  { label: '请改用「本地库存 → 更新库存」', key: 'deprecated-hint', disabled: true },
]

watch(
  () => store.userProfile,
  async () => {
    if (store.userProfile === undefined) {
      store.getFavoriteResult = undefined
      return
    }
    await getFavourite(0, 1, 'FavoriteTime')
  },
  { immediate: true },
)

async function getFavourite(folderId: number, page: number, sort: FavoriteSort) {
  folderIdSelected.value = folderId
  sortSelected.value = sort
  pageSelected.value = page
  const result = await commands.getFavoriteFolder(folderId, page, sort)
  if (result.status === 'error') {
    console.error(result.error)
    return
  }
  store.getFavoriteResult = result.data
}

async function syncFavoriteFolder() {
  const result = await commands.syncFavoriteFolder()
  if (result.status === 'error') {
    console.error(result.error)
    return
  }
  await getFavourite(0, 1, 'FavoriteTime')
  message.success('收藏夹已同步', '', { source: 'favorite' })
}
</script>

<template>
  <div class="pane-col">
    <header class="ui-pane-head">
      <div class="ui-pane-head__top">
        <div>
          <div class="ui-eyebrow">FAVORITES · 收藏</div>
          <h2 class="ui-pane-title">收藏夹</h2>
        </div>
        <div v-if="store.getFavoriteResult !== undefined" class="ui-pane-meta">
          共 <strong>{{ favoriteTotal }}</strong> 本 · <strong>{{ favoriteFolderCount }}</strong> 个收藏夹
        </div>
      </div>
      <div v-if="store.getFavoriteResult !== undefined" class="fav-toolbar">
        <n-select
          class="fav-select"
          size="medium"
          v-model:value="folderIdSelected"
          :options="folderOptions"
          :show-checkmark="false"
          @update:value="getFavourite($event, 1, sortSelected)" />
        <n-select
          class="fav-select fav-select--sort"
          size="medium"
          v-model:value="sortSelected"
          :options="sortOptions"
          :show-checkmark="false"
          @update:value="getFavourite(folderIdSelected, 1, $event)" />
        <button type="button" class="ui-btn ui-btn--soft ui-btn--sm" @click="syncFavoriteFolder">
          <PhArrowsClockwise :size="14" />同步收藏夹
        </button>
        <download-all-favorite-button />
        <n-dropdown trigger="click" placement="bottom-end" :options="moreOptions">
          <button type="button" class="ui-icon-btn fav-toolbar__more" title="更多">
            <PhDotsThree :size="16" />
          </button>
        </n-dropdown>
      </div>
    </header>

    <div v-if="store.getFavoriteResult !== undefined" class="comic-grid">
      <ComicCard
        v-for="comicInFavorite in store.getFavoriteResult.list"
        :key="comicInFavorite.id"
        :comic-id="comicInFavorite.id"
        :comic-title="comicInFavorite.name"
        :comic-author="comicInFavorite.author"
        :comic-category="comicInFavorite.category"
        :comic-category-sub="comicInFavorite.categorySub"
        :comic-downloaded="comicInFavorite.isDownloaded"
        :comic-download-dir="comicInFavorite.comicDownloadDir"
        :comic-favorite="true" />
    </div>
    <div v-else class="ui-empty">
      <span>登录后查看收藏夹</span>
      <span class="ui-hint">在顶栏右上角登录账号</span>
    </div>

    <PanePager
      v-if="favoritePageCount > 0"
      :page="pageSelected"
      :page-count="favoritePageCount"
      :info="`第 ${pageSelected} / ${favoritePageCount} 页 · 每页 20 条`"
      @update:page="getFavourite(folderIdSelected, $event, sortSelected)" />
  </div>
</template>
