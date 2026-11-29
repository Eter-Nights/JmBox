<script setup lang="ts">
import { computed, onBeforeUnmount, ref, useTemplateRef, watch } from 'vue'
import { useQuery, useQueryClient } from '@tanstack/vue-query'
import { ListChecks, Trash2, X } from '@lucide/vue'

import { activeTab } from '../composables/useTabs'
import { commands } from '../bindings'
import { useBackIntercept } from '../composables/useBackHandler'
import { useScrollRestore } from '../composables/useScrollRestore'
import { toast, toastError } from '../stores/toast'
import AlbumCard from '../components/AlbumCard.vue'
import AsyncState from '../components/AsyncState.vue'
import PageShell from '../components/PageShell.vue'

const props = defineProps<{ source: 'bookshelf' | 'history' }>()

const meta = computed(() =>
  props.source === 'bookshelf'
    ? { title: '书架', empty: '书架还是空的，去发现喜欢的作品吧', key: ['bookshelf'], done: '已移出', unit: '部作品' }
    : { title: '观看历史', empty: '暂无观看记录', key: ['history'], done: '已删除', unit: '条记录' },
)

const queryClient = useQueryClient()
const query = useQuery({
  queryKey: computed(() => meta.value.key),
  queryFn: () => (props.source === 'bookshelf' ? commands.bookshelfList() : commands.historyList()),
})
const items = computed(() => query.data.value ?? [])

// 本页会重新挂载，滚动位置需自行还原；书架与历史各记一份。
const scroller = useTemplateRef<HTMLElement>('scroller')
useScrollRestore({
  base: () => (props.source === 'bookshelf' ? '/bookshelf' : '/history'),
  scroller,
  ready: () => !query.isPending.value,
})

// ---- 长按多选 ----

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

function clearSelection(): void {
  selecting.value = false
  selected.value = new Set()
}

function selectAll(): void {
  selected.value = new Set(items.value.map((album) => album.id))
}

const backHandler = (): boolean => {
  if (!selecting.value) return false
  clearSelection()
  return true
}

useBackIntercept(selecting, backHandler)
// 切走 Tab 时退出多选。
watch(activeTab, () => {
  if (selecting.value) clearSelection()
})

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
  }, 450)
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

async function removeSelected(): Promise<void> {
  const ids = [...selected.value]
  if (ids.length === 0) return
  try {
    if (props.source === 'bookshelf') await commands.bookshelfRemove(ids)
    else await commands.historyRemove(ids)
    await queryClient.invalidateQueries({ queryKey: meta.value.key })
    toast(`${meta.value.done} ${ids.length} ${meta.value.unit}`, 'success')
  } catch (error) {
    toastError(error)
  } finally {
    clearSelection()
  }
}
</script>

<template>
  <PageShell
    :title="selecting ? `已选 ${count} 项` : meta.title"
    :back="props.source === 'history' && !selecting"
    :overlay="props.source === 'history'"
  >
    <template #actions>
      <template v-if="selecting">
        <button class="icon-btn" aria-label="全选" @click="selectAll">
          <ListChecks :size="20" />
        </button>
        <button class="icon-btn text-danger" aria-label="删除" @click="removeSelected">
          <Trash2 :size="20" />
        </button>
      </template>
    </template>

    <template v-if="selecting" #filters>
      <div class="px-4 pb-2">
        <button class="chip flex items-center gap-1 text-muted" @click="clearSelection"><X :size="14" />取消</button>
      </div>
    </template>

    <AsyncState :pending="query.isPending.value" :error="query.error.value" @retry="query.refetch()">
      <p v-if="items.length === 0" class="flex flex-1 items-center justify-center px-8 text-center text-sm text-muted">
        {{ meta.empty }}
      </p>

      <div v-else ref="scroller" class="flex-1 overflow-y-auto overscroll-contain p-4">
        <div class="jm-grid">
          <div
            v-for="album in items"
            :key="album.id"
            class="relative"
            @pointerdown="pressStart(album.id)"
            @pointerup="pressEnd"
            @pointerleave="pressEnd"
            @pointermove="pressEnd"
            @contextmenu.prevent="selectOnContext(album.id)"
          >
            <AlbumCard :album="album" :navigate="!selecting" @click="onCardClick(album.id)" />
            <span
              v-if="selecting"
              class="absolute top-1.5 right-1.5 size-5 rounded-full border-2"
              :class="selected.has(album.id) ? 'border-primary bg-primary' : 'border-white bg-black/30'"
            />
          </div>
        </div>
      </div>
    </AsyncState>
  </PageShell>
</template>
