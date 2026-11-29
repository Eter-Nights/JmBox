<script setup lang="ts">
import { commands, type FavoriteSort } from '../bindings'
import { useInfinitePage } from '../composables/useInfinitePage'
import { choice, usePageState } from '../composables/usePageState'
import AlbumGrid from '../components/AlbumGrid.vue'
import FilterChip from '../components/FilterChip.vue'
import PageShell from '../components/PageShell.vue'

const SORTS: { value: FavoriteSort; label: string }[] = [
  { value: 'favoriteTime', label: '收藏时间' },
  { value: 'updateTime', label: '最近更新' },
]

const sort = usePageState({
  sort: choice<FavoriteSort>(
    'favoriteTime',
    SORTS.map((sort) => sort.value),
  ),
}).field('sort')

const list = useInfinitePage(
  () => ['favorites', sort.value],
  (pageNumber) => commands.favoriteList(0, pageNumber, sort.value),
)
</script>

<template>
  <PageShell title="漫画收藏">
    <template #filters>
      <div class="chip-bar">
        <FilterChip v-model="sort" prefix="排序" :options="SORTS" />
      </div>
    </template>

    <AlbumGrid :list="list" empty-text="还没有收藏" />
  </PageShell>
</template>
