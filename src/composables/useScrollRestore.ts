import { nextTick, onBeforeUnmount, onMounted, toValue, type MaybeRefOrGetter, type ShallowRef } from 'vue'
import { until, useEventListener } from '@vueuse/core'

import { pageTransition } from '../router'
import type { InfinitePage } from './useInfinitePage'

/** 内层容器的滚动位置需自行记录（浏览器只还原窗口滚动）。 */
const offsets = new Map<string, number>()
/** 上限防止无限增长。 */
const LIMIT = 32

type ElRef = Readonly<ShallowRef<HTMLElement | null>>

function remember(key: string, top: number): void {
  offsets.delete(key)
  // 重新插入到末尾，最久未用的先淘汰。
  offsets.set(key, top)
  if (offsets.size > LIMIT) {
    const oldest = offsets.keys().next().value
    if (oldest !== undefined) offsets.delete(oldest)
  }
}

/**
 * 记住滚动位置并在回到页面时还原。
 *
 * 记账键 = 页面键 + 列表查询键，换筛选即换一条记录。
 * 位置在滚动时记录：卸载时路由已切换，读到的已是下一页的参数。
 */
export function useScrollRestore<T>(options: {
  /** 页面键；列表的查询键已能区分页面，可省略。 */
  base?: MaybeRefOrGetter<string | null | undefined>
  scroller: ElRef
  /** 分页列表，位置超出已加载内容时自动补页。 */
  list?: InfinitePage<T>
  /** 非分页列表：数据就绪后再还原。 */
  ready?: () => boolean
  /** `back` 只在新进入时从顶部开始；`always` 用于页内子视图。 */
  restoreOn?: 'back' | 'always'
}): void {
  const { base, scroller, list, ready, restoreOn = 'back' } = options

  function keyOf(): string | null {
    const page = toValue(base) || ''
    const query = list ? JSON.stringify(list.key.value) : ''
    if (!page && !query) return null
    return `${page}|${query}`
  }

  let live = true

  useEventListener(
    scroller,
    'scroll',
    () => {
      if (!live) return
      const key = keyOf()
      if (!key) return
      const top = scroller.value?.scrollTop ?? 0
      if (top > 0) remember(key, top)
      else offsets.delete(key)
    },
    { passive: true },
  )

  async function restore(target: number): Promise<void> {
    // 等首屏数据到位再量高度。
    const settled = list ? () => !list.pending.value : ready
    if (settled) await until(settled).toBe(true)
    // 数据被回收时只剩首页，边补页边等高度够。
    while (live) {
      await nextTick()
      const root = scroller.value
      if (!root) return
      if (!list || root.scrollHeight >= target + root.clientHeight) break
      if (!list.hasMore.value || list.moreError.value) break
      // 哨兵已触发加载，等它完成以免重复请求。
      if (list.loadingMore.value) {
        await until(() => !list.loadingMore.value).toBe(true)
        continue
      }
      await list.loadMore()
    }
    if (live) scroller.value?.scrollTo({ top: target })
  }

  onMounted(() => {
    const key = keyOf()
    if (!key) return
    if (restoreOn === 'back' && pageTransition.value !== 'page-back') {
      // 新进入时从头开始。
      offsets.delete(key)
      return
    }
    const target = offsets.get(key) ?? 0
    if (target > 0) void restore(target)
  })

  onBeforeUnmount(() => {
    live = false
  })
}
