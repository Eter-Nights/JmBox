<script setup lang="ts">
import { computed, onMounted, ref, useTemplateRef, watch } from 'vue'
import { useQuery, useQueryClient } from '@tanstack/vue-query'
import { useRoute, useRouter } from 'vue-router'
import { Search, Trash2, X } from '@lucide/vue'

import { commands, type SearchSort } from '../bindings'
import { choice, usePageState } from '../composables/usePageState'
import { goBack } from '../router'
import { paged } from '../utils/response'
import { useInfinitePage } from '../composables/useInfinitePage'
import AlbumGrid from '../components/AlbumGrid.vue'
import FilterChip from '../components/FilterChip.vue'
import PageShell from '../components/PageShell.vue'

const route = useRoute()
const router = useRouter()
const queryClient = useQueryClient()

const keyword = computed(() => String(route.query.q ?? '').trim())
const draft = ref(keyword.value)
const field = useTemplateRef<HTMLInputElement>('field')

watch(keyword, (value) => {
  if (value) draft.value = value
})

onMounted(() => {
  if (!keyword.value) field.value?.focus()
})

const historyQuery = useQuery({
  queryKey: ['search-history'],
  queryFn: () => commands.searchHistoryList(),
})
// 模板只解包顶层 ref，取出来才能直接遍历。
const history = computed(() => historyQuery.data.value ?? [])

function refreshHistory(): Promise<void> {
  return queryClient.invalidateQueries({ queryKey: ['search-history'] })
}

async function submit(raw: string): Promise<void> {
  const next = raw.trim()
  if (!next) return
  field.value?.blur()
  void commands.searchHistoryAdd(next).then(refreshHistory, () => {})
  await router.push({ path: '/search', query: { q: next } })
}

function clearDraft(): void {
  draft.value = ''
  field.value?.focus()
}

async function removeKeyword(value: string): Promise<void> {
  await commands.searchHistoryRemove(value)
  await refreshHistory()
}

async function clearHistory(): Promise<void> {
  await commands.searchHistoryClear()
  await refreshHistory()
}

const sortOptions: { value: SearchSort; label: string }[] = [
  { value: 'latest', label: '最新' },
  { value: 'view', label: '最多点击' },
  { value: 'picture', label: '最多图片' },
  { value: 'like', label: '最多喜欢' },
]

// 排序进 URL，与关键词一起还原。
const sort = usePageState({
  sort: choice<SearchSort>(
    'latest',
    sortOptions.map((option) => option.value),
  ),
}).field('sort')

const list = useInfinitePage(
  () => ['search', keyword.value, sort.value],
  async (pageNumber) => paged(await commands.search(keyword.value, pageNumber, sort.value)),
)
</script>

<template>
  <PageShell>
    <template #header>
      <header class="flex shrink-0 items-center gap-1 px-2 pb-2" :style="{ paddingTop: 'var(--jm-safe-top)' }">
        <button class="icon-btn" @click="goBack()">
          <X :size="20" />
        </button>

        <div v-if="!keyword" class="flex h-10 min-w-0 flex-1 items-center gap-2 rounded-full bg-surface px-3">
          <Search :size="18" class="shrink-0 text-muted" />
          <input
            ref="field"
            v-model="draft"
            class="min-w-0 flex-1 bg-transparent text-sm outline-none"
            placeholder="搜索漫画 / 作者"
            enterkeyhint="search"
            @keydown.enter="!$event.isComposing && submit(draft)"
          />
          <button v-if="draft" class="shrink-0 text-muted" @click="clearDraft">
            <X :size="16" />
          </button>
        </div>
        <p v-else class="min-w-0 flex-1 truncate px-1 text-base">{{ keyword }}</p>

        <button v-if="!keyword" class="shrink-0 px-3 text-sm font-medium text-primary" @click="submit(draft)">
          搜索
        </button>
      </header>
    </template>

    <template v-if="!keyword">
      <div v-if="history.length === 0" class="grid flex-1 place-items-center text-sm text-muted">暂无搜索历史</div>

      <div v-else class="flex-1 overflow-y-auto px-4 pb-6">
        <div class="flex items-center justify-between py-2">
          <span class="section-title">搜索历史</span>
          <button
            class="grid size-9 place-items-center rounded-full text-muted hover:bg-surface-2"
            @click="clearHistory"
          >
            <Trash2 :size="18" />
          </button>
        </div>
        <div v-for="item in history" :key="item" class="flex items-center gap-1">
          <button class="min-w-0 flex-1 truncate py-3 text-left text-sm" @click="submit(item)">{{ item }}</button>
          <button class="grid size-9 shrink-0 place-items-center rounded-full text-muted" @click="removeKeyword(item)">
            <X :size="16" />
          </button>
        </div>
      </div>
    </template>

    <template v-else>
      <div class="shrink-0 px-4 pb-2">
        <FilterChip v-model="sort" prefix="排序" :options="sortOptions" />
      </div>
      <AlbumGrid :list="list" empty-text="没有找到相关结果" />
    </template>
  </PageShell>
</template>
