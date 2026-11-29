<script setup lang="ts">
import { computed, watch, type ComputedRef, type Ref } from 'vue'
import { useRoute, useRouter } from 'vue-router'

import { commands, type AlbumBrief, type CategorySort, type FavoriteSort } from '../bindings'
import { choice, text, usePageState } from '../composables/usePageState'
import { paged, whole } from '../utils/response'
import { useInfinitePage, type InfinitePage } from '../composables/useInfinitePage'
import { useCategories, useWeekInfo } from '../composables/useDiscovery'
import AlbumGrid from '../components/AlbumGrid.vue'
import AsyncState from '../components/AsyncState.vue'
import FilterChip from '../components/FilterChip.vue'
import PageShell from '../components/PageShell.vue'

// ---- 列表配置 ----

type ListSource = 'category' | 'serialization' | 'weekly' | 'favorites'

interface FilterConfig {
  prefix: string
  model: Ref<string | number>
  options: ComputedRef<{ value: string | number; label: string }[]>
  show?: ComputedRef<boolean>
}

interface ListConfig {
  title: ComputedRef<string>
  emptyText: string
  filters: FilterConfig[]
  list: InfinitePage<AlbumBrief>
  /** 前置查询，未就绪时整页等待。 */
  gate?: { pending: ComputedRef<boolean>; error: ComputedRef<unknown>; retry: () => void }
  blocked?: ComputedRef<boolean>
  blockedText?: string
}

type Option = { value: string | number; label: string }

const CATEGORY_SORTS: Option[] = [
  { value: 'latest', label: '最新' },
  { value: 'like', label: '最多喜欢' },
  { value: 'totalRanking', label: '总排名' },
  { value: 'monthRanking', label: '月排名' },
]

const SERIAL_DAYS: Option[] = ['一', '二', '三', '四', '五', '六', '日'].map((label, index) => ({
  value: String(index + 1),
  label: `周${label}`,
}))

const SERIAL_KINDS: Option[] = [
  { value: 'all', label: '全部' },
  { value: 'manga', label: '日漫' },
  { value: 'hanman', label: '韩漫' },
]

const FAVORITE_SORTS: Option[] = [
  { value: 'favoriteTime', label: '收藏时间' },
  { value: 'updateTime', label: '最近更新' },
]

const DEFAULT_WEEK_TYPE = 'manga'

function values(options: Option[]): string[] {
  return options.map((option) => String(option.value))
}

// 筛选条件放 URL，返回/刷新/分享同一条链接都能还原。
function useCategory(): ListConfig {
  const route = useRoute()
  const slug = computed(() => String(route.params.slug ?? ''))
  const categories = useCategories()
  const category = computed(() => categories.data.value?.categories.find((item) => item.slug === slug.value))

  const subOptions = computed<Option[]>(() => [
    { value: '', label: '全部' },
    ...(category.value?.subCategories ?? []).map((item) => ({ value: item.slug, label: item.name })),
  ])

  const page = usePageState({
    sub: text(''),
    sort: choice<CategorySort>('latest', values(CATEGORY_SORTS)),
  })

  // 子分类来自接口，非法值回落「全部」。
  const sub = computed<string | number>({
    get: () => {
      const value = page.state.value.sub
      return subOptions.value.some((option) => option.value === value) ? value : ''
    },
    set: (value) => page.patch({ sub: String(value) }),
  })

  // 顺手清掉 URL 里失效的子分类。
  watch(
    () => [page.state.value.sub, sub.value, categories.data.value] as const,
    ([raw, value, data]) => {
      if (data && raw !== '' && value === '') page.patch({ sub: '' })
    },
    { immediate: true },
  )

  const sort = computed<string | number>({
    get: () => page.state.value.sort,
    set: (value) => page.patch({ sort: String(value) }),
  })

  const list = useInfinitePage(
    () => ['category', slug.value, String(sub.value), String(sort.value)],
    async (pageNumber) => {
      // 子标签查询格式为「主标签_子标签」。
      const query = sub.value ? `${slug.value}_${sub.value}` : slug.value
      return paged(await commands.categoriesFilter(query, pageNumber, sort.value as CategorySort))
    },
  )

  return {
    title: computed(() => category.value?.name ?? '分类'),
    emptyText: '该分类暂无内容',
    filters: [
      { prefix: '分类', model: sub, options: subOptions, show: computed(() => subOptions.value.length > 1) },
      { prefix: '排序', model: sort, options: computed(() => CATEGORY_SORTS) },
    ],
    list,
  }
}

function useSerialization(): ListConfig {
  const route = useRoute()
  const router = useRouter()
  // 星期是路径的一部分，换一天的 query 要带走。
  const date = computed<string | number>({
    get: () => String(route.params.date ?? '1'),
    set: (value) => void router.replace({ name: 'serialization', params: { date: String(value) }, query: route.query }),
  })

  const page = usePageState({ kind: choice('all', values(SERIAL_KINDS)) })
  const kind = computed<string | number>({
    get: () => page.state.value.kind,
    set: (value) => page.patch({ kind: String(value) }),
  })

  const list = useInfinitePage(
    () => ['serialization', String(date.value), String(kind.value)],
    async (pageNumber) => whole(await commands.serializationGet(String(date.value), String(kind.value), pageNumber)),
  )

  return {
    title: computed(() => '每周连载更新'),
    emptyText: '当天没有连载更新',
    filters: [
      { prefix: '星期', model: date, options: computed(() => SERIAL_DAYS) },
      { prefix: '类型', model: kind, options: computed(() => SERIAL_KINDS) },
    ],
    list,
  }
}

function useWeekly(): ListConfig {
  const week = useWeekInfo()
  const periods = computed(() => week.data.value?.categories ?? [])
  const kinds = computed<Option[]>(() =>
    (week.data.value?.weekTypes ?? []).map((item) => ({ value: item.id, label: item.title })),
  )

  const page = usePageState({ period: text(''), kind: text(DEFAULT_WEEK_TYPE) })

  // 期数来自接口，未指定或失效时用最新一期。
  const activeId = computed<number | null>(() => {
    const picked = periods.value.find((item) => String(item.id) === page.state.value.period)
    return picked?.id ?? periods.value[0]?.id ?? null
  })
  const period = computed<string | number>({
    get: () => activeId.value ?? '',
    set: (value) => page.patch({ period: String(value) }),
  })
  const periodOptions = computed<Option[]>(() =>
    periods.value.map((item) => ({ value: item.id, label: /第\d+期/.exec(item.time)?.[0] ?? item.time })),
  )

  const kind = computed<string | number>({
    get: () => {
      const value = page.state.value.kind
      if (kinds.value.some((option) => String(option.value) === value)) return value
      return kinds.value.some((option) => String(option.value) === DEFAULT_WEEK_TYPE)
        ? DEFAULT_WEEK_TYPE
        : String(kinds.value[0]?.value ?? '')
    },
    set: (value) => page.patch({ kind: String(value) }),
  })

  const list = useInfinitePage(
    () => ['weekly', activeId.value, String(kind.value)],
    async (pageNumber) => {
      const id = activeId.value
      // 整期内容一次返回。
      if (id === null || pageNumber > 1) return { items: [], total: null }
      return whole(await commands.weekFilter(id, String(kind.value)))
    },
  )

  return {
    title: computed(() => '每周必看'),
    emptyText: '该期暂无内容',
    filters: [
      { prefix: '期数', model: period, options: periodOptions },
      { prefix: '类型', model: kind, options: kinds },
    ],
    list,
    gate: {
      pending: computed(() => week.isPending.value),
      error: computed(() => week.error.value),
      retry: () => void week.refetch(),
    },
    blocked: computed(() => periods.value.length === 0),
    blockedText: '暂无期数数据',
  }
}

function useFavorites(): ListConfig {
  const page = usePageState({
    sort: choice<FavoriteSort>('favoriteTime', values(FAVORITE_SORTS)),
  })
  const sort = computed<string | number>({
    get: () => page.state.value.sort,
    set: (value) => page.patch({ sort: String(value) }),
  })

  const list = useInfinitePage(
    () => ['favorites', String(sort.value)],
    (pageNumber) => commands.favoriteList(0, pageNumber, sort.value as FavoriteSort),
  )

  return {
    title: computed(() => '漫画收藏'),
    emptyText: '还没有收藏',
    filters: [{ prefix: '排序', model: sort, options: computed(() => FAVORITE_SORTS) }],
    list,
  }
}

const builders: Record<ListSource, () => ListConfig> = {
  category: useCategory,
  serialization: useSerialization,
  weekly: useWeekly,
  favorites: useFavorites,
}

const props = defineProps<{ source: ListSource }>()
const route = useRoute()
const config = builders[props.source]()

// 页面键只取路径；筛选由列表身份带入。
const scrollKey = computed(() => route.path)

const { title, list, emptyText } = config
const filters = computed(() => config.filters.filter((filter) => filter.show?.value ?? true))
const hasGate = config.gate !== undefined
const gatePending = computed(() => config.gate?.pending.value ?? false)
const gateError = computed(() => config.gate?.error.value ?? null)
const gateRetry = (): void => config.gate?.retry()
const blocked = computed(() => config.blocked?.value === true)
</script>

<template>
  <PageShell :title="title">
    <template v-if="filters.length > 0" #filters>
      <div class="flex shrink-0 gap-2 overflow-x-auto px-4 pb-2">
        <FilterChip
          v-for="filter in filters"
          :key="filter.prefix"
          v-model="filter.model.value"
          :prefix="filter.prefix"
          :options="filter.options.value"
        />
      </div>
    </template>

    <AsyncState v-if="hasGate" :pending="gatePending" :error="gateError" @retry="gateRetry">
      <p v-if="blocked" class="py-20 text-center text-sm text-muted">{{ config.blockedText }}</p>
      <AlbumGrid v-else :list="list" :empty-text="emptyText" :scroll-key="scrollKey" />
    </AsyncState>

    <AlbumGrid v-else :list="list" :empty-text="emptyText" :scroll-key="scrollKey" />
  </PageShell>
</template>
