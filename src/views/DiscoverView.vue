<script setup lang="ts">
import { computed } from 'vue'
import { useQuery } from '@tanstack/vue-query'
import { useRouter } from 'vue-router'
import { Calendar, RefreshCw } from '@lucide/vue'

import AsyncState from '../components/AsyncState.vue'
import PageShell from '../components/PageShell.vue'
import { commands } from '../bindings'

const router = useRouter()
const categories = useQuery({
  queryKey: ['categories'],
  queryFn: () => commands.categoriesGet(),
  staleTime: 10 * 60_000,
})
// 模板只解包顶层 ref，取出来才能直接 `info?.categories`。
const info = computed(() => categories.data.value)

/** 1~7 对应周一~周日。 */
const weekday = new Date().getDay() || 7
</script>

<template>
  <PageShell title="发现" :back="false" :overlay="false">
    <div class="flex-1 overflow-y-auto px-4 pb-6">
      <AsyncState :pending="categories.isPending.value" :error="categories.error.value" @retry="categories.refetch()">
        <div class="grid grid-cols-2 gap-3 pt-2">
          <button
            class="flex items-center gap-3 rounded-2xl bg-surface p-3 text-sm"
            @click="router.push(`/serialization/${weekday}`)"
          >
            <RefreshCw :size="18" class="shrink-0 text-primary" />
            <span class="truncate">每周连载更新</span>
          </button>
          <button class="flex items-center gap-3 rounded-2xl bg-surface p-3 text-sm" @click="router.push('/weekly')">
            <Calendar :size="18" class="shrink-0 text-primary" />
            <span class="truncate">每周必看</span>
          </button>
        </div>

        <div class="mt-4 grid grid-cols-[repeat(auto-fill,minmax(140px,1fr))] gap-3">
          <button
            v-for="category in info?.categories ?? []"
            :key="category.id"
            class="flex min-h-16 flex-col justify-center gap-1 rounded-2xl bg-surface px-4 text-left"
            @click="router.push(`/category/${category.slug}`)"
          >
            <span class="truncate text-sm font-medium">{{ category.name }}</span>
            <span v-if="category.subCategories.length > 0" class="text-xs text-muted">
              {{ category.subCategories.length }} 个子类
            </span>
          </button>
        </div>

        <template v-for="block in info?.blocks ?? []" :key="block.title">
          <h2 class="section-title mt-6 mb-2">{{ block.title }}</h2>
          <div class="flex flex-wrap gap-2">
            <button
              v-for="tag in block.content"
              :key="tag"
              class="chip text-fg"
              @click="router.push({ path: '/search', query: { q: tag } })"
            >
              {{ tag }}
            </button>
          </div>
        </template>
      </AsyncState>
    </div>
  </PageShell>
</template>
