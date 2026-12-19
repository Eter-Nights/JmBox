<script setup lang="ts">
import { computed } from 'vue'
import { useRoute, useRouter } from 'vue-router'

import { commands } from '../bindings'
import { useInfinitePage } from '../composables/useInfinitePage'
import { choice, usePageState } from '../composables/usePageState'
import { whole } from '../utils/response'
import AlbumGrid from '../components/AlbumGrid.vue'
import FilterChip from '../components/FilterChip.vue'
import PageShell from '../components/PageShell.vue'

const DAYS = ['一', '二', '三', '四', '五', '六', '日'].map((label, index) => ({
  value: String(index + 1),
  label: `周${label}`,
}))

const KINDS: { value: string; label: string }[] = [
  { value: 'all', label: '全部' },
  { value: 'manga', label: '日漫' },
  { value: 'hanman', label: '韩漫' },
]

const route = useRoute()
const router = useRouter()

// 星期在路径里，换天要带走 query。
const date = computed<string>({
  get: () => String(route.params.date ?? '1'),
  set: (value) => void router.replace({ name: 'serialization', params: { date: value }, query: route.query }),
})

const kind = usePageState({
  kind: choice<string>(
    'all',
    KINDS.map((item) => item.value),
  ),
}).field('kind')

const list = useInfinitePage(
  () => ['serialization', date.value, kind.value],
  async (pageNumber) => whole(await commands.serializationGet(date.value, kind.value, pageNumber)),
)
</script>

<template>
  <PageShell title="每周连载更新">
    <template #filters>
      <div class="chip-bar">
        <FilterChip v-model="date" prefix="星期" :options="DAYS" />
        <FilterChip v-model="kind" prefix="类型" :options="KINDS" />
      </div>
    </template>

    <AlbumGrid :list="list" empty-text="当天没有连载更新" />
  </PageShell>
</template>
