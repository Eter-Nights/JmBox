import { computed, onBeforeUnmount, ref, type ComputedRef, type Ref } from 'vue'

import { useBackIntercept } from './useBackHandler'

const LONG_PRESS_MS = 450

/** 封面多选：状态、手势、返回键拦截。 */
interface AlbumSelection {
  selecting: Ref<boolean>
  selected: Ref<Set<number>>
  count: ComputedRef<number>
  toggle: (id: number) => void
  clear: () => void
  selectAll: (ids: number[]) => void
  pressStart: (id: number) => void
  pressEnd: () => void
  selectOnContext: (id: number) => void
  /** 多选中切换选择，否则交给卡片导航。 */
  onCardClick: (id: number) => void
}

export function useAlbumSelection(): AlbumSelection {
  const selecting = ref(false)
  const selected = ref<Set<number>>(new Set())
  const count = computed(() => selected.value.size)

  function toggle(id: number): void {
    const next = new Set(selected.value)
    if (next.has(id)) next.delete(id)
    else next.add(id)
    selected.value = next
    if (next.size === 0) selecting.value = false
  }

  function clear(): void {
    selecting.value = false
    selected.value = new Set()
  }

  function selectAll(ids: number[]): void {
    selected.value = new Set(ids)
  }

  let timer: ReturnType<typeof setTimeout> | undefined
  let swallowed = false

  function pressStart(id: number): void {
    clearTimeout(timer)
    swallowed = false
    timer = setTimeout(() => {
      if (selecting.value) return
      swallowed = true
      selecting.value = true
      selected.value = new Set([id])
    }, LONG_PRESS_MS)
  }

  function pressEnd(): void {
    clearTimeout(timer)
  }

  function selectOnContext(id: number): void {
    if (selecting.value) {
      toggle(id)
      return
    }
    selecting.value = true
    selected.value = new Set([id])
  }

  function onCardClick(id: number): void {
    // 长按后浏览器会补发 click，这里吞掉。
    if (swallowed) {
      swallowed = false
      return
    }
    if (selecting.value) toggle(id)
  }

  onBeforeUnmount(() => clearTimeout(timer))

  useBackIntercept(selecting, () => {
    if (!selecting.value) return false
    clear()
    return true
  })

  return {
    selecting,
    selected,
    count,
    toggle,
    clear,
    selectAll,
    pressStart,
    pressEnd,
    selectOnContext,
    onCardClick,
  }
}
