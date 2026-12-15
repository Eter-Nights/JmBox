<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, reactive, ref, useTemplateRef, watch, type ComputedRef } from 'vue'
import { useQuery } from '@tanstack/vue-query'
import { useEventListener } from '@vueuse/core'
import { useRoute, useRouter } from 'vue-router'
import { ChevronLeft, ChevronRight, List } from '@lucide/vue'

import { commands, type Chapter } from '../bindings'
import { errorMessage } from '../utils/response'
import { imageUrl } from '../utils/platform'
import { goBack } from '../router'
import { useBackIntercept } from '../composables/useBackHandler'
import Sheet from '../components/Sheet.vue'

// ---- 页面几何 ----

const DEFAULT_ASPECT = 1.42
const MIN_ASPECT = 0.05
const MAX_ASPECT = 20

/** 未加载页按已测页均值估算高宽比（×1000 存储，按章节缓存）。 */
function usePageSizes(chapter: ComputedRef<Chapter | undefined>) {
  const measured = reactive(new Map<string, number>())
  const estimate = ref(0)

  function aspectOf(index: number): number {
    const id = chapter.value?.id ?? 0
    const value = measured.get(`${id}:${index}`) ?? estimate.value
    if (!value) return DEFAULT_ASPECT
    return Math.min(Math.max(value / 1000, MIN_ASPECT), MAX_ASPECT)
  }

  function measure(index: number, width: number, height: number): void {
    if (!width || !height) return
    const id = chapter.value?.id ?? 0
    const value = Math.round((height * 1000) / width)
    measured.set(`${id}:${index}`, value)
    estimate.value = estimate.value ? Math.round((estimate.value + value) / 2) : value
  }

  return { aspectOf, measure }
}

const route = useRoute()
const router = useRouter()

const albumId = computed(() => Number(route.params.albumId))
const chapterId = computed(() => Number(route.params.chapterId))

const chapterQuery = useQuery({
  queryKey: computed(() => ['chapter', chapterId.value]),
  queryFn: () => commands.chapterGet(chapterId.value),
  staleTime: 5 * 60_000,
})
const chapter = computed(() => chapterQuery.data.value)
const images = computed(() => chapter.value?.images ?? [])
const chapters = computed(() => chapter.value?.series ?? [])
const chapterIndex = computed(() => chapters.value.findIndex((item) => item.id === chapterId.value))
const pageCount = computed(() => images.value.length)

// 页码由详情页带在路由里，不再查进度。
let restorePage = Number(route.query.page)

/** 恢复中的目标页；为 null 表示不再跟随对齐。 */
const pendingPage = ref<number | null>(null)
let landOnLast = false

const { aspectOf, measure } = usePageSizes(chapter)

// ---- 页面绑定与当前页 ----

const scroller = useTemplateRef<HTMLElement>('scroller')
const pageEls = ref<HTMLElement[]>([])
const current = ref(0)
const controls = ref(true)

/** 每页图片状态；无记录即加载中。 */
interface ImageStatus {
  attempt: number
  status: 'loading' | 'ready' | 'failed'
}
const statuses = reactive(new Map<number, ImageStatus>())

let observer: IntersectionObserver | null = null

async function bindPages(): Promise<void> {
  cancelRestore()
  await nextTick()
  const root = scroller.value
  pageEls.value = Array.from(root?.querySelectorAll<HTMLElement>('[data-page]') ?? [])
  statuses.clear()
  root?.scrollTo({ top: 0 })
  current.value = 0

  observer?.disconnect()
  observer = null
  if (!root) return

  // 视口中线所在的页即当前页。
  observer = new IntersectionObserver(
    (entries) => {
      for (const entry of entries) {
        if (entry.isIntersecting) current.value = Number((entry.target as HTMLElement).dataset.page)
      }
    },
    { root, rootMargin: '-50% 0px -50% 0px', threshold: 0 },
  )
  for (const element of pageEls.value) observer.observe(element)

  // 页面就绪后跳到上次位置。
  if (landOnLast && pageCount.value) {
    const last = pageCount.value - 1
    pendingPage.value = last
    jumpTo(last)
    landOnLast = false
  } else if (restorePage && pageCount.value) {
    pendingPage.value = restorePage
    jumpTo(restorePage)
    restorePage = 0
  }
  saveProgress()
}

watch([chapterId, images], () => void bindPages(), { immediate: true })

// ---- 进度 ----

/** 用户自己滚动或跳页后不再跟随对齐。 */
function cancelRestore(): void {
  pendingPage.value = null
}

useEventListener(window, 'wheel', cancelRestore, { passive: true })
useEventListener(window, 'touchstart', cancelRestore, { passive: true })
useEventListener(scroller, 'pointerdown', cancelRestore)

/** 翻页即记，换话或首次进入也记一次。 */
function saveProgress(): void {
  const value = chapter.value
  if (!value) return
  void commands.progressSave(albumId.value, value.id, current.value).catch(() => {})
}

watch(current, saveProgress)

// ---- 图片 ----

const PREFETCH_AHEAD = 5
const PREFETCH_BEHIND = 2
const prefetched = new Set<string>()

watch([current, chapter], () => {
  const value = chapter.value
  if (!value) return

  const index = current.value
  const names = [
    ...value.images.slice(index + 1, index + 1 + PREFETCH_AHEAD),
    ...value.images.slice(Math.max(index - PREFETCH_BEHIND, 0), index),
  ]

  const fresh = names.filter((name) => !prefetched.has(`${value.id}:${name}`))
  if (fresh.length === 0) return
  for (const name of fresh) prefetched.add(`${value.id}:${name}`)

  void commands.photoPrefetch(value.scrambleId, value.id, fresh).catch(() => {
    for (const name of fresh) prefetched.delete(`${value.id}:${name}`)
  })
})

const attemptOf = (index: number): number => statuses.get(index)?.attempt ?? 0
const statusOf = (index: number): ImageStatus['status'] => statuses.get(index)?.status ?? 'loading'
const setStatus = (index: number, status: ImageStatus['status'], attempt = attemptOf(index)): void => {
  statuses.set(index, { attempt, status })
}

function srcOf(index: number, name: string): string {
  const path = `photo/${chapter.value?.scrambleId ?? 0}/${chapter.value?.id ?? 0}/${name}`
  return imageUrl(path, attemptOf(index))
}

function onImageError(index: number): void {
  const attempt = attemptOf(index)
  if (attempt >= 2) setStatus(index, 'failed')
  else setTimeout(() => setStatus(index, 'loading', attempt + 1), 500)
}

function onImageLoad(index: number, event: Event): void {
  const image = event.target as HTMLImageElement
  setStatus(index, 'ready')
  measure(index, image.naturalWidth, image.naturalHeight)
  // 真实高度会改变其它页的偏移，恢复期间持续重新对齐。
  if (pendingPage.value !== null) jumpTo(pendingPage.value)
}

// ---- 跳页与控制栏 ----

const draft = ref<number | null>(null)
const displayPage = computed(() =>
  pageCount.value === 0 ? 0 : Math.min(Math.round(draft.value ?? current.value), pageCount.value - 1),
)
const percent = computed(() =>
  pageCount.value === 0 ? 0 : Math.floor(((displayPage.value + 1) * 100) / pageCount.value),
)

function jumpTo(index: number): void {
  const target = pageEls.value[Math.min(Math.max(index, 0), Math.max(pageCount.value - 1, 0))]
  if (!target || !scroller.value) return
  scroller.value.scrollTo({ top: target.offsetTop })
  current.value = index
}

function onSeek(event: Event): void {
  const value = Number((event.target as HTMLInputElement).value)
  if (event.type === 'change') {
    draft.value = null
    if (Number.isFinite(value)) jumpTo(value)
  } else {
    cancelRestore()
    draft.value = Number.isFinite(value) ? value : null
  }
}

function onTap(event: MouseEvent): void {
  const root = scroller.value
  if (!root) return
  const rect = root.getBoundingClientRect()
  const inWidth = Math.abs(event.clientX - (rect.left + rect.width / 2)) <= rect.width * 0.25
  const inHeight = Math.abs(event.clientY - (rect.top + rect.height / 2)) <= rect.height * 0.25
  if (inWidth && inHeight) controls.value = !controls.value
}

// ---- 目录 ----

const catalog = ref(false)
const catalogList = useTemplateRef<HTMLElement>('catalogList')

useBackIntercept(catalog, () => {
  catalog.value = false
  return true
})

/** 打开目录时把当前话滚到列表中部。 */
watch(catalog, async (open) => {
  if (!open) return
  await nextTick()
  // 抽屉刚展开，等一帧再量高度。
  await new Promise<void>((resolve) => requestAnimationFrame(() => resolve()))
  const box = catalogList.value
  const active = box?.querySelector<HTMLElement>('[data-active="true"]')
  if (!box || !active) return
  const boxRect = box.getBoundingClientRect()
  const itemRect = active.getBoundingClientRect()
  // 只滚这一层，scrollIntoView 会连带滚动阅读区。
  box.scrollTop += itemRect.top - boxRect.top - (box.clientHeight - itemRect.height) / 2
})

function goChapter(index: number, last = false): void {
  const target = chapters.value[index]
  if (!target) return
  landOnLast = last
  catalog.value = false
  void router.replace(`/reader/${albumId.value}/${target.id}`)
}

useEventListener(window, 'keydown', (event) => {
  if (event.key === 'ArrowRight') {
    cancelRestore()
    jumpTo(current.value + 1)
    event.preventDefault()
  } else if (event.key === 'ArrowLeft') {
    cancelRestore()
    jumpTo(current.value - 1)
    event.preventDefault()
  } else if (event.key === 'Escape') {
    goBack()
  }
})

onBeforeUnmount(() => {
  observer?.disconnect()
  observer = null
})
</script>

<template>
  <div class="fixed inset-0 z-30 bg-neutral-950 text-white">
    <div ref="scroller" class="relative h-full overflow-y-auto overscroll-contain" @click="onTap">
      <div v-if="chapterQuery.isPending.value" class="grid h-full place-items-center">
        <div class="size-6 animate-spin rounded-full border-2 border-white/20 border-t-white" />
      </div>

      <div
        v-else-if="chapterQuery.error.value"
        class="grid h-full place-items-center px-8 text-center text-sm text-white/70"
      >
        <div class="flex flex-col items-center gap-3">
          <span>{{ errorMessage(chapterQuery.error.value) }}</span>
          <button class="rounded-full bg-white/15 px-4 py-2" @click="chapterQuery.refetch()">重试</button>
        </div>
      </div>

      <p v-else-if="pageCount === 0" class="grid h-full place-items-center text-sm text-white/70">
        本章没有可阅读的图片
      </p>

      <template v-else>
        <div class="mx-auto w-full max-w-3xl">
          <button
            v-if="chapterIndex > 0"
            class="flex w-full items-center justify-center gap-1 py-4 text-sm text-white/50"
            :style="{ paddingTop: 'calc(16px + var(--jm-safe-top))' }"
            @click.stop="goChapter(chapterIndex - 1, true)"
          >
            <ChevronLeft :size="16" />
            上一话
          </button>
          <div
            v-for="(name, index) in images"
            :key="name"
            :data-page="index"
            class="relative w-full bg-neutral-900"
            :style="{ aspectRatio: String(1 / aspectOf(index)) }"
          >
            <img
              v-if="statusOf(index) !== 'failed'"
              :src="srcOf(index, name)"
              :alt="`第 ${index + 1} 页`"
              loading="lazy"
              decoding="async"
              class="size-full object-contain"
              @load="onImageLoad(index, $event)"
              @error="onImageError(index)"
            />
            <div
              v-if="statusOf(index) === 'loading' && Math.abs(index - current) <= 2"
              class="pointer-events-none absolute inset-0 grid place-items-center"
            >
              <div class="fade-in-delayed">
                <div class="size-5 animate-spin rounded-full border-2 border-white/20 border-t-white/80" />
              </div>
            </div>
            <button
              v-else-if="statusOf(index) === 'failed'"
              class="absolute inset-0 grid place-items-center text-xs text-white/70"
              @click.stop="setStatus(index, 'loading', 0)"
            >
              第 {{ index + 1 }} 页加载失败，点击重试
            </button>
          </div>
          <button
            v-if="chapterIndex >= 0 && chapterIndex < chapters.length - 1"
            class="flex w-full items-center justify-center gap-1 py-4 text-sm text-white/50"
            :style="{ paddingBottom: 'calc(16px + var(--jm-safe-bottom))' }"
            @click.stop="goChapter(chapterIndex + 1)"
          >
            下一话
            <ChevronRight :size="16" />
          </button>
        </div>
      </template>
    </div>

    <div
      class="pointer-events-none absolute inset-0 transition-opacity duration-200"
      :class="controls ? 'opacity-100' : 'opacity-0'"
    >
      <header
        class="absolute inset-x-0 top-0 flex items-center gap-1 bg-black/70 px-2 pb-2"
        :class="controls ? 'pointer-events-auto' : 'pointer-events-none'"
        :style="{ paddingTop: 'var(--jm-safe-top)' }"
        @click.stop
      >
        <button class="grid size-10 shrink-0 place-items-center rounded-full" aria-label="返回" @click="goBack()">
          <ChevronLeft :size="22" />
        </button>
        <div class="min-w-0 flex-1">
          <p class="truncate text-sm">
            {{ chapters.length > 0 ? `第 ${chapterIndex + 1} / ${chapters.length} 话` : '加载中…' }}
          </p>
          <p class="truncate text-xs text-white/60">{{ chapters[chapterIndex]?.name }}</p>
        </div>
      </header>

      <footer
        class="absolute inset-x-0 bottom-0 bg-black/70 px-6 pt-2 pb-[calc(8px+var(--jm-safe-bottom))]"
        :class="controls ? 'pointer-events-auto' : 'pointer-events-none'"
        @click.stop
      >
        <div class="flex justify-between text-xs text-white/60">
          <span>{{ displayPage + 1 }} / {{ pageCount }}</span>
          <span>{{ percent }}%</span>
        </div>

        <input
          v-if="pageCount > 1"
          class="my-1 w-full accent-white"
          type="range"
          min="0"
          :max="pageCount - 1"
          :value="displayPage"
          @input="onSeek"
          @change="onSeek"
        />

        <div class="grid grid-cols-3 items-center">
          <button
            class="grid size-10 place-items-center justify-self-center rounded-full disabled:opacity-30"
            :disabled="chapterIndex <= 0"
            aria-label="上一话"
            @click="goChapter(chapterIndex - 1)"
          >
            <ChevronLeft :size="24" />
          </button>
          <button
            class="flex items-center justify-self-center gap-1 rounded-full px-3 py-2 text-xs"
            @click="catalog = true"
          >
            <List :size="18" />
            目录
          </button>
          <button
            class="grid size-10 place-items-center justify-self-center rounded-full disabled:opacity-30"
            :disabled="chapterIndex < 0 || chapterIndex >= chapters.length - 1"
            aria-label="下一话"
            @click="goChapter(chapterIndex + 1)"
          >
            <ChevronRight :size="24" />
          </button>
        </div>
      </footer>
    </div>

    <div
      v-if="!controls && pageCount > 0"
      class="pointer-events-none absolute right-3 rounded-md bg-black/60 px-2.5 py-1 text-xs tabular-nums text-white/90"
      :style="{ bottom: 'calc(12px + var(--jm-safe-bottom))' }"
    >
      {{ current + 1 }} / {{ pageCount }}
    </div>

    <Sheet v-model="catalog" title="选择章节">
      <div ref="catalogList" class="mt-2 flex max-h-[55vh] flex-col gap-0.5 overflow-y-auto">
        <button
          v-for="(item, index) in chapters"
          :key="item.id"
          :data-active="index === chapterIndex ? 'true' : undefined"
          class="shrink-0 truncate rounded-lg px-3 py-2.5 text-left text-sm"
          :class="index === chapterIndex ? 'bg-primary text-primary-fg' : 'text-fg'"
          @click="goChapter(index)"
        >
          {{ item.name || `第${index + 1}话` }}
        </button>
      </div>
    </Sheet>
  </div>
</template>
