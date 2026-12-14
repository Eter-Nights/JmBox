<script setup lang="ts">
import type { AlbumBrief } from '../bindings'
import type { AlbumSelection } from '../composables/useAlbumCollection'
import AlbumCard from './AlbumCard.vue'

defineProps<{
  items: AlbumBrief[]
  selecting: boolean
  selected: Set<number>
  selection: AlbumSelection
}>()
</script>

<template>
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
</template>
