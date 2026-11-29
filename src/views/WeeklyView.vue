<script setup lang="ts">
import { computed } from 'vue'
import { useQuery } from '@tanstack/vue-query'

import { commands } from '../bindings'
import { useInfinitePage } from '../composables/useInfinitePage'
import { text, usePageState } from '../composables/usePageState'
import { whole } from '../utils/response'
import AlbumGrid from '../components/AlbumGrid.vue'
import AsyncState from '../components/AsyncState.vue'
import FilterChip from '../components/FilterChip.vue'
import PageShell from '../components/PageShell.vue'

const DEFAULT_KIND = 'manga'

const week = useQuery({ queryKey: ['weekInfo'], queryFn: () => commands.weekInfoGet(), staleTime: 10 * 60_000 })
const periods = computed(() => week.data.value?.categories ?? [])
const periodOptions = computed(() =>
  periods.value.map((item) => ({ value: String(item.id), label: /第\d+期/.exec(item.time)?.[0] ?? item.time })),
)
const kinds = computed(() => (week.data.value?.weekTypes ?? []).map((item) => ({ value: item.id, label: item.title })))

const page = usePageState({ period: text(''), kind: text(DEFAULT_KIND) })

// 非法或缺失时用最新一期。
const period = computed<string>({
  get: () => {
    const picked = periods.value.find((item) => String(item.id) === page.state.value.period)
    return String((picked ?? periods.value[0])?.id ?? '')
  },
  set: (value) => page.patch({ period: value }),
})

// 同理，非法类型回落默认值。
const kind = computed<string>({
  get: () => {
    const value = page.state.value.kind
    if (kinds.value.some((option) => option.value === value)) return value
    return kinds.value.find((option) => option.value === DEFAULT_KIND)?.value ?? kinds.value[0]?.value ?? ''
  },
  set: (value) => page.patch({ kind: value }),
})

const list = useInfinitePage(
  () => ['weekly', period.value, kind.value],
  async (pageNumber) => {
    // 整期一次返回。
    if (!period.value || pageNumber > 1) return { items: [], total: null }
    return whole(await commands.weekFilter(Number(period.value), kind.value))
  },
)
</script>

<template>
  <PageShell title="每周必看">
    <template #filters>
      <div class="chip-bar">
        <FilterChip v-model="period" prefix="期数" :options="periodOptions" />
        <FilterChip v-model="kind" prefix="类型" :options="kinds" />
      </div>
    </template>

    <AsyncState :pending="week.isPending.value" :error="week.error.value" @retry="week.refetch()">
      <p v-if="periods.length === 0" class="py-20 text-center text-sm text-muted">暂无期数数据</p>
      <AlbumGrid v-else :list="list" empty-text="该期暂无内容" />
    </AsyncState>
  </PageShell>
</template>
