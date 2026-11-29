<script setup lang="ts">
import { computed, onBeforeUnmount, ref } from 'vue'
import { useRouter } from 'vue-router'
import { ImageOff } from '@lucide/vue'

import type { AlbumBrief } from '../bindings'
import { imageUrl } from '../utils/platform'

const props = withDefaults(defineProps<{ album: AlbumBrief; navigate?: boolean }>(), { navigate: true })
const emit = defineEmits<{ click: [] }>()

const router = useRouter()
const attempt = ref(0)
const broken = ref(false)

const src = computed(() => imageUrl(`cover/${props.album.id}`, attempt.value))

let timer: ReturnType<typeof setTimeout> | undefined

function onError(): void {
  if (attempt.value >= 2) {
    broken.value = true
    return
  }
  timer = setTimeout(() => (attempt.value += 1), 600)
}

onBeforeUnmount(() => clearTimeout(timer))

function open(): void {
  emit('click')
  if (props.navigate) void router.push(`/album/${props.album.id}`)
}
</script>

<template>
  <!-- 纵向 flex：避免 button 被网格拉伸时内容垂直居中。 -->
  <button class="flex w-full flex-col text-left" type="button" @click="open">
    <span class="flex aspect-3/4 items-center justify-center overflow-hidden rounded-xl bg-surface-2 text-muted">
      <img
        v-if="!broken"
        :src="src"
        alt=""
        loading="lazy"
        decoding="async"
        class="size-full object-cover"
        @error="onError"
      />
      <ImageOff v-else :size="24" />
    </span>
    <span class="mt-1.5 block px-0.5">
      <span class="line-clamp-2 text-sm leading-5 text-fg">{{ album.name }}</span>
      <span v-if="album.author" class="mt-0.5 block truncate text-xs text-muted">{{ album.author }}</span>
    </span>
  </button>
</template>
