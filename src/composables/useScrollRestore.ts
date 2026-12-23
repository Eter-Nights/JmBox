import { nextTick, onBeforeUnmount, onMounted, toValue, watch, type MaybeRefOrGetter, type ShallowRef } from 'vue'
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
 * 记住滚动位置并在回到页面或切回旧列表时还原。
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
  /** 切换途中内容还在变，此时的滚动位置不可信，也不记账。 */
  let switching = false

  useEventListener(
    scroller,
    'scroll',
    () => {
      if (!live || switching) return
      const key = keyOf()
      if (!key) return
      const top = scroller.value?.scrollTop ?? 0
      if (top > 0) remember(key, top)
      else offsets.delete(key)
    },
    { passive: true },
  )

  /** 还原指定列表的位置；期间换了列表就放弃。 */
  async function restore(key: string, target: number): Promise<void> {
    // 等首屏数据到位再量高度。
    const settled = list ? () => !list.pending.value : ready
    if (settled) await until(settled).toBe(true)
    // 数据被回收时只剩首页，边补页边等高度够。
    while (live && key === keyOf()) {
      await nextTick()
      if (!live || key !== keyOf()) return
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
    if (!live || key !== keyOf()) return
    scroller.value?.scrollTo({ top: target })
    switching = false
  }

  /** 切到某个列表：有记录就还原，没有就回顶部。 */
  function switchTo(key: string | null): void {
    const target = key ? (offsets.get(key) ?? 0) : 0
    switching = target > 0
    if (key && target > 0) return void restore(key, target)
    void nextTick().then(() => {
      if (live && key === keyOf()) scroller.value?.scrollTo({ top: 0 })
    })
  }

  onMounted(() => {
    const key = keyOf()
    if (!key) return
    if (restoreOn === 'back' && pageTransition.value !== 'page-back') {
      // 新进入时从头开始。
      offsets.delete(key)
      return
    }
    switchTo(key)
  })

  // 同一页面内换列表（分区、筛选）：先记下旧列表的位置，再还原新列表自己的位置。
  watch(keyOf, (key, previous) => {
    if (previous && !switching) {
      const top = scroller.value?.scrollTop ?? 0
      if (top > 0) remember(previous, top)
      else offsets.delete(previous)
    }
    switchTo(key)
  })

  onBeforeUnmount(() => {
    live = false
  })
}
