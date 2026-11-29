<script setup lang="ts">
import { computed } from 'vue'
import { useQuery } from '@tanstack/vue-query'
import { useRoute } from 'vue-router'

import { commands, type CategorySort } from '../bindings'
import { useInfinitePage } from '../composables/useInfinitePage'
import { choice, text, usePageState } from '../composables/usePageState'
import { paged } from '../utils/response'
import AlbumGrid from '../components/AlbumGrid.vue'
import FilterChip from '../components/FilterChip.vue'
import PageShell from '../components/PageShell.vue'

const SORTS: { value: CategorySort; label: string }[] = [
  { value: 'latest', label: '最新' },
  { value: 'like', label: '最多喜欢' },
  { value: 'totalRanking', label: '总排名' },
  { value: 'monthRanking', label: '月排名' },
]

const route = useRoute()
const slug = computed(() => String(route.params.slug ?? ''))
const categories = useQuery({
  queryKey: ['categories'],
  queryFn: () => commands.categoriesGet(),
  staleTime: 10 * 60_000,
})
const category = computed(() => categories.data.value?.categories.find((item) => item.slug === slug.value))

const subOptions = computed(() => [
  { value: '', label: '全部' },
  ...(category.value?.subCategories ?? []).map((item) => ({ value: item.slug, label: item.name })),
])

// 筛选进 URL，返回/刷新都能还原。
const page = usePageState({
  sub: text(''),
  sort: choice<CategorySort>(
    'latest',
    SORTS.map((sort) => sort.value),
  ),
})
const sort = page.field('sort')

// 非法子分类回落「全部」。
const sub = computed<string>({
  get: () => (subOptions.value.some((option) => option.value === page.state.value.sub) ? page.state.value.sub : ''),
  set: (value) => page.patch({ sub: value }),
})

const list = useInfinitePage(
  () => ['category', slug.value, sub.value, sort.value],
  async (pageNumber) => {
    // 子标签查询用「主标签_子标签」。
    const query = sub.value ? `${slug.value}_${sub.value}` : slug.value
    return paged(await commands.categoriesFilter(query, pageNumber, sort.value))
  },
)
</script>

<template>
  <PageShell :title="category?.name ?? '分类'">
    <template #filters>
      <div class="chip-bar">
        <FilterChip v-if="subOptions.length > 1" v-model="sub" prefix="分类" :options="subOptions" />
        <FilterChip v-model="sort" prefix="排序" :options="SORTS" />
      </div>
    </template>

    <AlbumGrid :list="list" empty-text="该分类暂无内容" />
  </PageShell>
</template>
