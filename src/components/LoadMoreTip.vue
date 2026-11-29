<script setup lang="ts">
import type { InfinitePage } from '../composables/useInfinitePage'

defineProps<{ list: InfinitePage<unknown> }>()
</script>

<template>
  <div class="grid place-items-center py-4 text-xs text-muted">
    <span v-if="list.loadingMore.value">加载中…</span>
    <button v-else-if="list.moreError.value" class="text-primary" @click="list.loadMore()">加载失败，点击重试</button>
    <span v-else-if="!list.hasMore.value && list.items.value.length > 0">没有更多了</span>
  </div>
</template>
