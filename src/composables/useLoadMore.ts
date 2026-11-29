import { nextTick, watch, type ShallowRef } from 'vue'
import { useIntersectionObserver } from '@vueuse/core'

import type { InfinitePage } from './useInfinitePage'

type ElRef = Readonly<ShallowRef<HTMLElement | null>>

/**
 * 滚动容器 + 底部哨兵：接近底部时自动加载下一页。
 * @param margin 距底部多少像素开始预加载。
 */
export function useLoadMore<T>(
  list: InfinitePage<T>,
  targets: { scroller: ElRef; sentinel: ElRef },
  margin = 600,
): void {
  const { scroller, sentinel } = targets

  useIntersectionObserver(
    sentinel,
    ([entry]) => {
      if (entry?.isIntersecting) void list.loadMore()
    },
    { root: scroller, rootMargin: `0px 0px ${margin}px 0px` },
  )

  // 内容不足一屏时观察器不再触发，追加后补判一次。
  watch(
    () => list.items.value.length,
    async () => {
      await nextTick()
      const root = scroller.value
      const tip = sentinel.value
      if (root && tip && tip.getBoundingClientRect().top < root.getBoundingClientRect().bottom + margin) {
        await list.loadMore()
      }
    },
  )
}
