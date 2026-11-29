<script setup lang="ts">
import { ChevronLeft } from '@lucide/vue'

import { goBack } from '../router'

const {
  title,
  back = true,
  overlay = true,
} = defineProps<{
  title?: string
  back?: boolean
  overlay?: boolean
}>()
</script>

<template>
  <div class="bg-bg text-fg" :class="overlay ? 'fixed inset-0 z-30' : 'h-full'">
    <div class="relative mx-auto flex h-full w-full max-w-5xl flex-col">
      <!-- 自定义页头用 #header 替换。 -->
      <slot name="header">
        <header
          class="flex min-h-12 shrink-0 items-center gap-1 pb-1"
          :class="back ? 'px-2' : 'px-4'"
          :style="{ paddingTop: 'var(--jm-safe-top)' }"
        >
          <button v-if="back" class="icon-btn text-fg" aria-label="返回" @click="goBack()">
            <ChevronLeft :size="22" />
          </button>
          <h1 class="min-w-0 flex-1 truncate text-lg font-medium" :class="back ? 'px-1' : ''">
            {{ title }}
          </h1>
          <slot name="actions" />
        </header>
      </slot>

      <slot name="filters" />

      <div class="flex min-h-0 flex-1 flex-col">
        <slot />
      </div>
    </div>

    <!-- 页面级弹层（内部走 Portal）：放在根节点内，保持组件只有一个根元素。 -->
    <slot name="overlay" />
  </div>
</template>
