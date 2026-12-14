import { computed, onBeforeUnmount, ref, type ComputedRef, type Ref } from 'vue'
import { useQuery, useQueryClient } from '@tanstack/vue-query'

import { toast, toastError } from '../stores/toast'
import { useBackIntercept } from './useBackHandler'

const LONG_PRESS_MS = 450

/** 封面多选：状态、手势、返回键拦截。 */
export interface AlbumSelection {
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

function useAlbumSelection(): AlbumSelection {
  const selecting = ref(false)
  const selected = ref<Set<number>>(new Set())
  const count = computed(() => selected.value.size)

  function toggle(id: number): void {
    const next = new Set(selected.value)
    if (!next.delete(id)) next.add(id)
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

  function selectOnly(id: number): void {
    selecting.value = true
    selected.value = new Set([id])
  }

  function pressStart(id: number): void {
    clearTimeout(timer)
    swallowed = false
    timer = setTimeout(() => {
      if (selecting.value) return
      swallowed = true
      selectOnly(id)
    }, LONG_PRESS_MS)
  }

  function pressEnd(): void {
    clearTimeout(timer)
  }

  function selectOnContext(id: number): void {
    if (selecting.value) toggle(id)
    else selectOnly(id)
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

/** 可多选删除的封面列表：查询、多选状态与批量删除合并处理。 */
export function useAlbumCollection<T extends { id: number }>(options: {
  key: string
  fetch: () => Promise<T[]>
  remove: (ids: number[]) => Promise<unknown>
  removed: (count: number) => string
}) {
  const queryClient = useQueryClient()
  const query = useQuery({ queryKey: [options.key], queryFn: options.fetch })
  const items = computed(() => query.data.value ?? [])
  const selection = useAlbumSelection()

  async function removeSelected(): Promise<void> {
    const ids = [...selection.selected.value]
    if (ids.length === 0) return
    try {
      await options.remove(ids)
      await queryClient.invalidateQueries({ queryKey: [options.key] })
      toast(options.removed(ids.length), 'success')
    } catch (error) {
      toastError(error)
    } finally {
      selection.clear()
    }
  }

  return {
    query,
    items,
    selection,
    selecting: selection.selecting,
    selected: selection.selected,
    count: selection.count,
    removeSelected,
  }
}
