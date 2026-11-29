<script setup lang="ts">
import type { AlbumBrief } from '../bindings'
import type { InfinitePage } from '../composables/useInfinitePage'
import AlbumCard from './AlbumCard.vue'
import InfiniteList from './InfiniteList.vue'

defineProps<{
  list: InfinitePage<AlbumBrief>
  emptyText?: string
}>()
</script>

<template>
  <InfiniteList :list="list">
    <template #empty>
      <p class="grid min-h-[45vh] place-items-center px-8 text-center text-sm text-muted">
        {{ emptyText ?? '暂无内容' }}
      </p>
    </template>

    <div class="jm-grid p-4">
      <AlbumCard v-for="album in list.items.value" :key="album.id" :album="album" />
    </div>
  </InfiniteList>
</template>
