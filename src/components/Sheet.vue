<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, watch, type ComponentPublicInstance } from 'vue'
import { useElementSize } from '@vueuse/core'
import { DialogContent, DialogDescription, DialogOverlay, DialogPortal, DialogRoot, DialogTitle } from 'reka-ui'

const open = defineModel<boolean>({ required: true })
/** 默认贴底抽屉；`centered` 为居中弹窗。 */
const props = withDefaults(defineProps<{ title: string; description?: string; centered?: boolean }>(), {
  centered: false,
})

const viewTop = ref(0)
const viewHeight = ref(window.visualViewport?.height ?? window.innerHeight)
/** 抽屉被键盘顶上来的距离。 */
const lift = ref(0)

/** 打开时的屏幕中心；键盘弹出后不重算。 */
const anchorCenter = ref(0)
watch(
  open,
  (visible) => {
    if (!visible) return
    const viewport = window.visualViewport
    anchorCenter.value = viewport ? viewport.offsetTop + viewport.height / 2 : window.innerHeight / 2
  },
  { immediate: true },
)

const card = ref<ComponentPublicInstance | null>(null)
const { height: cardHeight } = useElementSize(card)

/** 整体上移一点，别贴着键盘。 */
const RAISE = 32

/** 按锚点定位，放不下时才最小幅度上移。 */
const centerTop = computed(() => {
  const height = cardHeight.value
  const anchor = anchorCenter.value - RAISE
  if (!height) return anchor
  const minCenter = viewTop.value + height / 2
  const maxCenter = viewTop.value + viewHeight.value - height / 2
  return Math.max(minCenter, Math.min(anchor, maxCenter))
})

onMounted(() => {
  const update = () => {
    const viewport = window.visualViewport
    viewTop.value = viewport?.offsetTop ?? 0
    viewHeight.value = viewport?.height ?? window.innerHeight
    lift.value = Math.max(0, window.innerHeight - viewHeight.value - viewTop.value)
  }
  update()
  window.visualViewport?.addEventListener('resize', update)
  window.visualViewport?.addEventListener('scroll', update)
  window.addEventListener('resize', update)
  onBeforeUnmount(() => {
    window.visualViewport?.removeEventListener('resize', update)
    window.visualViewport?.removeEventListener('scroll', update)
    window.removeEventListener('resize', update)
  })
})
</script>

<template>
  <DialogRoot v-model:open="open">
    <DialogPortal>
      <DialogOverlay class="fixed inset-0 z-40 bg-black/50" />
      <DialogContent
        ref="card"
        class="fixed z-50 overflow-y-auto bg-surface"
        :class="
          props.centered
            ? 'inset-x-6 mx-auto max-w-[19rem] rounded-2xl border border-line p-4 shadow-2xl'
            : 'inset-x-0 bottom-0 rounded-t-2xl border-t border-line px-5 pt-4 pb-[calc(20px+env(safe-area-inset-bottom))]'
        "
        :style="
          props.centered
            ? { top: `${centerTop}px`, maxHeight: `${viewHeight - 24}px`, transform: 'translateY(-50%)' }
            : { bottom: `${lift}px`, maxHeight: `calc(100dvh - ${lift}px - 24px)` }
        "
      >
        <DialogTitle class="text-base font-medium text-fg">{{ props.title }}</DialogTitle>
        <DialogDescription v-if="props.description" class="mt-1 text-sm text-muted">
          {{ props.description }}
        </DialogDescription>
        <DialogDescription v-else class="sr-only">{{ props.title }}</DialogDescription>
        <slot />
      </DialogContent>
    </DialogPortal>
  </DialogRoot>
</template>
