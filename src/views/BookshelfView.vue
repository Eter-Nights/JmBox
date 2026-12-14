<script setup lang="ts">
import { useTemplateRef, watch } from 'vue'
import { ListChecks, Trash2, X } from '@lucide/vue'

import { commands } from '../bindings'
import { useAlbumCollection } from '../composables/useAlbumCollection'
import { useScrollRestore } from '../composables/useScrollRestore'
import { activeTab } from '../composables/useTabs'
import AsyncState from '../components/AsyncState.vue'
import PageShell from '../components/PageShell.vue'
import SelectableAlbumGrid from '../components/SelectableAlbumGrid.vue'

const { query, items, selection, selecting, selected, count, removeSelected } = useAlbumCollection({
  key: 'bookshelf',
  fetch: () => commands.bookshelfList(),
  remove: (ids) => commands.bookshelfRemove(ids),
  removed: (count) => `已移出 ${count} 部作品`,
})

// 切走 Tab 会重建，位置需自己还原。
const scroller = useTemplateRef<HTMLElement>('scroller')
useScrollRestore({ base: '/bookshelf', scroller, ready: () => !query.isPending.value })

watch(activeTab, () => {
  if (selecting.value) selection.clear()
})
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
        <SelectableAlbumGrid :items="items" :selecting="selecting" :selected="selected" :selection="selection" />
      </div>
    </AsyncState>
  </PageShell>
</template>
