<script setup lang="ts">
import { ProgressData } from '../../../types.ts'
import { computed } from 'vue'
import { PhCheck } from '@phosphor-icons/vue'
import { useStore } from '../../../store.ts'
import ComicCover from '../../../components/ComicCover.vue'

const store = useStore()

const completedProgresses = computed<[number, ProgressData][]>(() =>
  Array.from(store.progresses.entries())
    .filter(([, { state }]) => state === 'Completed')
    .sort((a, b) => {
      return b[1].totalImgCount - a[1].totalImgCount
    }),
)
</script>

<template>
  <div class="queue-pane">
    <div class="completed-list">
      <div v-if="completedProgresses.length === 0" class="ui-empty">
        <span>还没有已完成的任务</span>
        <span class="ui-hint">下载完成后会出现在这里</span>
      </div>
      <article v-for="[chapterId, p] in completedProgresses" :key="chapterId" class="task task--done">
        <ComicCover :comic-id="p.comic.id" :comic-title="p.comic.name" size="xs" />
        <div class="task__main">
          <div class="task__row1">
            <span class="task__title" :title="p.comic.name">{{ p.comic.name }}</span>
            <span class="task__chapter" :title="p.chapterInfo.chapterTitle">{{ p.chapterInfo.chapterTitle }}</span>
            <span class="ui-pill ui-pill--success">
              <PhCheck :size="10" weight="bold" />已完成
            </span>
          </div>
          <div class="task__meta">
            <span>
              <span class="num">{{ p.downloadedImgCount }}/{{ p.totalImgCount }}</span> 张
            </span>
          </div>
        </div>
      </article>
    </div>
    <div class="queue-hint">
      <span class="ui-hint">已完成 <span class="num">{{ completedProgresses.length }}</span> 个任务</span>
    </div>
  </div>
</template>
