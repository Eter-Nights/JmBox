<script setup lang="ts">
import { ChevronLeft } from '@lucide/vue'

import { goBack } from '../router'

const props = withDefaults(defineProps<{ title?: string; back?: boolean; overlay?: boolean }>(), {
  back: true,
  overlay: true,
})
</script>

<template>
  <div class="bg-bg text-fg" :class="props.overlay ? 'fixed inset-0 z-30' : 'h-full'">
    <div class="relative mx-auto flex h-full w-full max-w-5xl flex-col">
      <header
        class="flex min-h-12 shrink-0 items-center gap-1 pb-1"
        :class="props.back ? 'px-2' : 'px-4'"
        :style="{ paddingTop: 'var(--jm-safe-top)' }"
      >
        <button v-if="props.back" class="icon-btn text-fg" aria-label="返回" @click="goBack()">
          <ChevronLeft :size="22" />
        </button>
        <h1 class="min-w-0 flex-1 truncate text-lg font-medium" :class="props.back ? 'px-1' : ''">
          {{ props.title }}
        </h1>
        <slot name="actions" />
      </header>

      <slot name="filters" />

      <div class="flex min-h-0 flex-1 flex-col">
        <slot />
      </div>
    </div>

    <!-- 页面级弹层（内部走 Portal）：放在根节点内，保持组件只有一个根元素。 -->
    <slot name="overlay" />
  </div>
</template>
