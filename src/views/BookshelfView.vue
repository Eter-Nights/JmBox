<script setup lang="ts">
import { computed, useTemplateRef, watch } from 'vue'
import { useQuery, useQueryClient } from '@tanstack/vue-query'
import { ListChecks, Trash2, X } from '@lucide/vue'

import { commands } from '../bindings'
import { useAlbumSelection } from '../composables/useAlbumSelection'
import { useScrollRestore } from '../composables/useScrollRestore'
import { activeTab } from '../composables/useTabs'
import { toast, toastError } from '../stores/toast'
import AlbumCard from '../components/AlbumCard.vue'
import AsyncState from '../components/AsyncState.vue'
import PageShell from '../components/PageShell.vue'

const queryClient = useQueryClient()
const query = useQuery({
  queryKey: ['bookshelf'],
  queryFn: () => commands.bookshelfList(),
})
const items = computed(() => query.data.value ?? [])

// 切走 Tab 会重建，位置需自己还原。
const scroller = useTemplateRef<HTMLElement>('scroller')
useScrollRestore({ base: '/bookshelf', scroller, ready: () => !query.isPending.value })

const selection = useAlbumSelection()
const { selecting, selected, count } = selection

watch(activeTab, () => {
  if (selecting.value) selection.clear()
})

async function removeSelected(): Promise<void> {
  const ids = [...selected.value]
  if (ids.length === 0) return
  try {
    await commands.bookshelfRemove(ids)
    await queryClient.invalidateQueries({ queryKey: ['bookshelf'] })
    toast(`已移出 ${ids.length} 部作品`, 'success')
  } catch (error) {
    toastError(error)
  } finally {
    selection.clear()
  }
}
</script>

<template>
  <PageShell :title="selecting ? `已选 ${count} 项` : '书架'" :back="false" :overlay="false">
    <template #actions>
      <template v-if="selecting">
        <button class="icon-btn" aria-label="全选" @click="selection.selectAll(items.map((album) => album.id))">
          <ListChecks :size="20" />
        </button>
        <button class="icon-btn text-danger" aria-label="删除" @click="removeSelected">
          <Trash2 :size="20" />
        </button>
      </template>
    </template>

    <template v-if="selecting" #filters>
      <div class="px-4 pb-2">
        <button class="chip flex items-center gap-1 text-muted" @click="selection.clear"><X :size="14" />取消</button>
      </div>
    </template>

    <AsyncState :pending="query.isPending.value" :error="query.error.value" @retry="query.refetch()">
      <p v-if="items.length === 0" class="flex flex-1 items-center justify-center px-8 text-center text-sm text-muted">
        书架还是空的，去发现喜欢的作品吧
      </p>

      <div v-else ref="scroller" class="flex-1 overflow-y-auto overscroll-contain p-4">
        <div class="jm-grid">
          <div
            v-for="album in items"
            :key="album.id"
            class="relative"
            @pointerdown="selection.pressStart(album.id)"
            @pointerup="selection.pressEnd"
            @pointerleave="selection.pressEnd"
            @pointermove="selection.pressEnd"
            @contextmenu.prevent="selection.selectOnContext(album.id)"
          >
            <AlbumCard :album="album" :navigate="!selecting" @click="selection.onCardClick(album.id)" />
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
