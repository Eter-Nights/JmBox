<script setup lang="ts">
import { CircleAlert } from '@lucide/vue'

import { errorMessage } from '../utils/response'

defineProps<{ pending?: boolean; error?: unknown }>()
defineEmits<{ retry: [] }>()
</script>

<template>
  <div v-if="pending" class="grid flex-1 place-items-center p-10">
    <div class="size-6 animate-spin rounded-full border-2 border-line border-t-primary" />
  </div>

  <div v-else-if="error" class="flex flex-1 flex-col items-center justify-center gap-3 p-10 text-center">
    <CircleAlert class="text-danger" :size="28" />
    <p class="text-sm text-muted">{{ errorMessage(error) }}</p>
    <button class="btn btn-tint" @click="$emit('retry')">重试</button>
  </div>

  <slot v-else />
</template>
