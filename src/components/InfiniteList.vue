<script setup lang="ts" generic="T">
import { nextTick, useTemplateRef, watch } from 'vue'
import { useIntersectionObserver } from '@vueuse/core'

import type { InfinitePage } from '../composables/useInfinitePage'
import { useScrollRestore } from '../composables/useScrollRestore'
import AsyncState from './AsyncState.vue'

/** 滚动容器 + 加载更多 + 位置还原。 */
const props = defineProps<{
  list: InfinitePage<T>
  /** 预加载距离（px）。 */
  margin?: number
}>()

const scroller = useTemplateRef<HTMLElement>('scroller')
const sentinel = useTemplateRef<HTMLElement>('sentinel')
const margin = props.margin ?? 800

useIntersectionObserver(
  sentinel,
  ([entry]) => {
    if (entry?.isIntersecting) void props.list.loadMore()
  },
  { root: scroller, rootMargin: `0px 0px ${margin}px 0px` },
)

// 内容不足一屏时观察器不会再触发，补判一次。
watch(
  () => props.list.items.value.length,
  async () => {
    await nextTick()
    const root = scroller.value
    const tip = sentinel.value
    if (root && tip && tip.getBoundingClientRect().top < root.getBoundingClientRect().bottom + margin) {
      await props.list.loadMore()
    }
  },
)

useScrollRestore({ scroller, list: props.list })

watch(
  () => props.list.key.value,
  async () => {
    await nextTick()
    scroller.value?.scrollTo({ top: 0 })
  },
)
</script>

<template>
  <div ref="scroller" class="flex-1 overflow-y-auto overscroll-contain">
    <AsyncState :pending="list.pending.value" :error="list.error.value" @retry="list.retry()">
      <slot v-if="list.items.value.length === 0" name="empty" />
      <slot v-else />

      <div class="grid place-items-center py-4 text-xs text-muted">
        <span v-if="list.loadingMore.value">加载中…</span>
        <button v-else-if="list.moreError.value" class="text-primary" @click="list.loadMore()">
          加载失败，点击重试
        </button>
        <span v-else-if="!list.hasMore.value && list.items.value.length > 0">没有更多了</span>
      </div>
    </AsyncState>
    <div ref="sentinel" class="h-px" />
  </div>
</template>
