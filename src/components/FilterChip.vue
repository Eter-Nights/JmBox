<script setup lang="ts" generic="T extends string | number">
import { computed, ref } from 'vue'
import {
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuPortal,
  DropdownMenuRoot,
  DropdownMenuTrigger,
} from 'reka-ui'
import { Check, ChevronDown } from '@lucide/vue'

const props = defineProps<{
  modelValue: T
  options: { value: T; label: string }[]
  prefix?: string
}>()

const emit = defineEmits<{ 'update:modelValue': [T] }>()

const open = ref(false)
const current = computed(() => props.options.find((option) => option.value === props.modelValue)?.label ?? '')

function pick(value: T): void {
  open.value = false
  if (value !== props.modelValue) emit('update:modelValue', value)
}
</script>

<template>
  <DropdownMenuRoot v-model:open="open">
    <DropdownMenuTrigger class="chip flex items-center gap-1">
      <span v-if="prefix" class="text-muted">{{ prefix }}</span>
      <span>{{ current }}</span>
      <ChevronDown :size="15" class="text-muted" />
    </DropdownMenuTrigger>

    <DropdownMenuPortal>
      <DropdownMenuContent
        class="z-40 max-h-64 min-w-36 overflow-y-auto rounded-xl border border-line bg-surface p-1 shadow-lg"
        :side-offset="4"
        align="start"
      >
        <DropdownMenuItem
          v-for="option in options"
          :key="String(option.value)"
          class="flex cursor-pointer items-center gap-2 rounded-lg px-3 py-2 text-sm outline-none select-none data-[highlighted]:bg-surface-2"
          @select="pick(option.value)"
        >
          <span class="flex-1">{{ option.label }}</span>
          <Check v-if="option.value === modelValue" :size="15" class="text-primary" />
        </DropdownMenuItem>
      </DropdownMenuContent>
    </DropdownMenuPortal>
  </DropdownMenuRoot>
</template>
