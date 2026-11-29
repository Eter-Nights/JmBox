<script setup lang="ts">
import { computed, nextTick, ref, useTemplateRef, watch } from 'vue'
import { useQuery } from '@tanstack/vue-query'
import { useSwipe } from '@vueuse/core'
import { useRouter } from 'vue-router'
import { Search } from '@lucide/vue'

import { commands } from '../bindings'
import { useInfinitePage } from '../composables/useInfinitePage'
import AlbumGrid from '../components/AlbumGrid.vue'
import AsyncState from '../components/AsyncState.vue'
import PageShell from '../components/PageShell.vue'

const router = useRouter()

const promote = useQuery({ queryKey: ['promote'], queryFn: () => commands.promoteGet(), staleTime: 10 * 60_000 })
const sections = computed(() => (promote.data.value ?? []).filter((section) => section.sectionType === 'promote'))

const picked = ref<number | null>(null)
const activeId = computed(() => {
  const list = sections.value
  if (list.length === 0) return null
  return list.some((section) => section.id === picked.value) ? picked.value : list[0].id
})

const list = useInfinitePage(
  () => ['promote-list', activeId.value],
  async (page) => {
    const id = activeId.value
    if (id === null) return { items: [], total: 0 }
    return commands.promoteList(id, page)
  },
)

// ---- 左右滑动切换分区 ----

const swipeArea = useTemplateRef<HTMLElement>('swipeArea')
const { lengthX, lengthY } = useSwipe(swipeArea, {
  threshold: 48,
  onSwipeEnd: () => {
    const dx = lengthX.value
    // 位移不足，或明显是纵向滚动时不动。
    if (Math.abs(dx) < 48 || Math.abs(dx) < Math.abs(lengthY.value) * 1.5) return
    const index = sections.value.findIndex((section) => section.id === activeId.value)
    if (index < 0) return
    const next = sections.value[index + (dx > 0 ? 1 : -1)]
    if (next) picked.value = next.id
  },
})

// 选中的分区滚到中间。
const tabsEl = useTemplateRef<HTMLElement>('tabsEl')

watch(activeId, async (id) => {
  await nextTick()
  if (id === null) return
  tabsEl.value
    ?.querySelector<HTMLElement>(`[data-id="${id}"]`)
    ?.scrollIntoView({ inline: 'center', block: 'nearest', behavior: 'smooth' })
})
</script>

<template>
  <PageShell title="JmBox" :back="false" :overlay="false">
    <template #actions>
      <button class="icon-btn" aria-label="搜索" @click="router.push('/search')">
        <Search :size="20" />
      </button>
    </template>

    <template #filters>
      <div v-if="sections.length > 0" ref="tabsEl" class="chip-bar">
        <button
          v-for="section in sections"
          :key="section.id"
          :data-id="section.id"
          class="chip"
          :class="section.id === activeId ? 'border-transparent bg-primary text-primary-fg' : 'text-muted'"
          @click="picked = section.id"
        >
          {{ section.title }}
        </button>
      </div>
    </template>

    <div ref="swipeArea" class="flex min-h-0 flex-1 flex-col">
      <AsyncState :pending="promote.isPending.value" :error="promote.error.value" @retry="promote.refetch()">
        <p v-if="sections.length === 0" class="py-20 text-center text-sm text-muted">暂无推荐内容</p>
        <AlbumGrid v-else :list="list" />
      </AsyncState>
    </div>
  </PageShell>
</template>
