import { computed, type ComputedRef } from 'vue'
import { useInfiniteQuery, type QueryKey } from '@tanstack/vue-query'

import type { Page } from '../utils/response'

/** 无限滚动列表的视图侧接口。 */
export interface InfinitePage<T> {
  /** 当前查询键；变化即代表换了一条列表。 */
  key: ComputedRef<QueryKey>
  items: ComputedRef<T[]>
  pending: ComputedRef<boolean>
  error: ComputedRef<unknown>
  loadingMore: ComputedRef<boolean>
  moreError: ComputedRef<boolean>
  hasMore: ComputedRef<boolean>
  loadMore: () => Promise<void>
  retry: () => void
}

export function useInfinitePage<T>(
  key: () => QueryKey,
  fetchPage: (page: number) => Promise<Page<T>>,
): InfinitePage<T> {
  const queryKey = computed(key)
  const query = useInfiniteQuery({
    queryKey,
    initialPageParam: 1,
    queryFn: ({ pageParam }) => fetchPage(pageParam),
    getNextPageParam: (last, pages) => {
      if (last.items.length === 0) return undefined
      // 有总数时以总数为准，避免上游重复返回同一页导致无限加载。
      if (last.total !== null) {
        const loaded = pages.reduce((sum, page) => sum + page.items.length, 0)
        if (loaded >= last.total) return undefined
      }
      return pages.length + 1
    },
  })

  const items = computed(() => query.data.value?.pages.flatMap((page) => page.items) ?? [])

  return {
    key: queryKey,
    items,
    pending: computed(() => query.isPending.value),
    // 已有数据时翻页失败不影响首屏。
    error: computed(() => (items.value.length > 0 ? null : query.error.value)),
    loadingMore: computed(() => query.isFetchingNextPage.value),
    moreError: computed(() => query.isFetchNextPageError.value),
    hasMore: computed(() => query.hasNextPage.value === true),
    loadMore: async () => {
      if (!query.hasNextPage.value || query.isFetchingNextPage.value) return
      await query.fetchNextPage()
    },
    retry: () => void query.refetch(),
  }
}
