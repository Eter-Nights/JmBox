<script setup lang="ts">
import { nextTick, useTemplateRef, watch } from 'vue'

import type { AlbumBrief } from '../bindings'
import type { InfinitePage } from '../composables/useInfinitePage'
import { useLoadMore } from '../composables/useLoadMore'
import { useScrollRestore } from '../composables/useScrollRestore'
import AlbumCard from './AlbumCard.vue'
import AsyncState from './AsyncState.vue'
import LoadMoreTip from './LoadMoreTip.vue'

const props = withDefaults(
  defineProps<{
    list: InfinitePage<AlbumBrief>
    emptyText?: string
    /** 滚动还原用的页面键。 */
    scrollKey?: string
  }>(),
  { emptyText: '暂无内容' },
)

const list = props.list
const scroller = useTemplateRef<HTMLElement>('scroller')
const sentinel = useTemplateRef<HTMLElement>('sentinel')
useLoadMore(list, { scroller, sentinel }, 800)
useScrollRestore({ base: () => props.scrollKey, scroller, list })

// 换列表时回到顶部。
watch(
  () => list.key.value,
  async () => {
    await nextTick()
    scroller.value?.scrollTo({ top: 0 })
  },
)
</script>

<template>
  <div ref="scroller" class="flex-1 overflow-y-auto overscroll-contain">
    <AsyncState :pending="list.pending.value" :error="list.error.value" @retry="list.retry()">
      <p
        v-if="list.items.value.length === 0"
        class="grid min-h-[45vh] place-items-center px-8 text-center text-sm text-muted"
      >
        {{ emptyText }}
      </p>

      <div v-else class="jm-grid p-4">
        <AlbumCard v-for="album in list.items.value" :key="album.id" :album="album" />
      </div>

      <LoadMoreTip :list="list" />
    </AsyncState>
    <div ref="sentinel" class="h-px" />
  </div>
</template>
