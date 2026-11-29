<script setup lang="ts">
import { ref, useTemplateRef } from 'vue'
import { ChevronDown } from '@lucide/vue'

import { commands, type CommentInfo } from '../bindings'
import { useInfinitePage } from '../composables/useInfinitePage'
import { useLoadMore } from '../composables/useLoadMore'
import { isLoggedIn, loginVisible } from '../stores/session'
import AsyncState from './AsyncState.vue'
import LoadMoreTip from './LoadMoreTip.vue'

const props = defineProps<{ albumId: number }>()
const emit = defineEmits<{ reply: [comment: CommentInfo] }>()

const list = useInfinitePage(
  () => ['comments', props.albumId],
  (page) => commands.commentsGet(props.albumId, page),
)
const scroller = useTemplateRef<HTMLElement>('scroller')
const sentinel = useTemplateRef<HTMLElement>('sentinel')
useLoadMore(list, { scroller, sentinel })

const expanded = ref<Set<number>>(new Set())

function toggle(cid: number): void {
  const next = new Set(expanded.value)
  if (next.has(cid)) next.delete(cid)
  else next.add(cid)
  expanded.value = next
}

function reply(comment: CommentInfo): void {
  if (!isLoggedIn.value) {
    loginVisible.value = true
    return
  }
  emit('reply', comment)
}
</script>

<template>
  <div ref="scroller" class="flex-1 overflow-y-auto overscroll-contain px-4 pb-24">
    <AsyncState :pending="list.pending.value" :error="list.error.value" @retry="list.retry()">
      <p v-if="list.items.value.length === 0" class="py-16 text-center text-sm text-muted">暂无评论，抢个沙发？</p>

      <article v-for="comment in list.items.value" :key="comment.cid" class="mt-3 rounded-2xl bg-surface p-3.5">
        <header class="mb-1.5 flex items-baseline gap-2">
          <span class="min-w-0 flex-1 truncate text-sm font-medium">{{ comment.username }}</span>
          <span class="shrink-0 text-xs text-muted">{{ comment.addtime }}</span>
        </header>
        <button class="w-full text-left text-sm leading-relaxed whitespace-pre-wrap" @click="reply(comment)">
          {{ comment.content }}
        </button>

        <template v-if="comment.replys.length > 0">
          <button class="mt-2 flex items-center gap-1 text-xs font-medium text-primary" @click="toggle(comment.cid)">
            {{ comment.replys.length }} 条回复
            <ChevronDown :size="14" :class="expanded.has(comment.cid) ? 'rotate-180' : ''" />
          </button>

          <div v-if="expanded.has(comment.cid)" class="mt-2 flex flex-col gap-2 border-l-2 border-line pl-3">
            <div v-for="item in comment.replys" :key="item.cid">
              <div class="flex items-baseline gap-2">
                <span class="min-w-0 flex-1 truncate text-xs font-medium text-primary">{{ item.username }}</span>
                <span class="shrink-0 text-[11px] text-muted">{{ item.addtime }}</span>
              </div>
              <button class="w-full text-left text-xs leading-relaxed whitespace-pre-wrap" @click="reply(item)">
                {{ item.content }}
              </button>
            </div>
          </div>
        </template>
      </article>

      <LoadMoreTip :list="list" />
    </AsyncState>
    <div ref="sentinel" class="h-px" />
  </div>
</template>
