<script setup lang="ts">
import { useTemplateRef } from 'vue'

import { useScrollRestore } from '../composables/useScrollRestore'

/** 页内子视图的滚动容器，切换视图后位置仍在。 */
const props = defineProps<{ storageKey: string }>()

const scroller = useTemplateRef<HTMLElement>('scroller')
useScrollRestore({ base: () => props.storageKey, scroller, restoreOn: 'always' })
</script>

<template>
  <div ref="scroller" class="flex-1 overflow-y-auto overscroll-contain">
    <slot />
  </div>
</template>
