<script setup lang="ts">
import { computed, ref } from 'vue'
import { useRouter } from 'vue-router'
import { ChevronRight, Heart, History, Info, LogOut, Settings, SquareCheckBig } from '@lucide/vue'

import { ensureLoggedIn, loginVisible, signOut, user } from '../stores/session'
import { toastError } from '../stores/toast'
import PageShell from '../components/PageShell.vue'
import Sheet from '../components/Sheet.vue'

const router = useRouter()
const logoutOpen = ref(false)

function ratio(value: number, total: number): number {
  return total > 0 ? Math.min(value / total, 1) * 100 : 0
}

const expPercent = computed(() => ratio(user.value?.exp ?? 0, user.value?.nextLevelExp ?? 0))
const favoritePercent = computed(() => ratio(user.value?.albumFavorites ?? 0, user.value?.albumFavoritesMax ?? 0))

function open(path: string, needLogin = false): void {
  void (async () => {
    if (needLogin && !(await ensureLoggedIn())) return
    await router.push(path)
  })()
}

async function confirmSignOut(): Promise<void> {
  logoutOpen.value = false
  try {
    await signOut()
  } catch (error) {
    toastError(error)
  }
}
</script>

<template>
  <PageShell title="我的" :back="false" :overlay="false">
    <template #actions>
      <button class="icon-btn" aria-label="设置" @click="router.push('/settings')">
        <Settings :size="20" />
      </button>
    </template>

    <div class="flex-1 overflow-y-auto px-4 pb-6">
      <button class="flex w-full items-center gap-4 py-2 text-left" @click="!user && (loginVisible = true)">
        <span class="grid size-16 shrink-0 place-items-center rounded-full bg-surface-2 text-2xl text-muted">
          {{ user ? user.username.charAt(0) : '?' }}
        </span>
        <span class="min-w-0 flex-1">
          <span class="block truncate text-xl font-medium">{{ user?.username ?? '未登录' }}</span>
          <span v-if="user" class="mt-1 block text-sm text-primary">{{ user.levelName }}</span>
          <span v-if="user" class="block text-xs text-muted">UID {{ user.uid }}</span>
          <span v-else class="mt-1 block text-xs text-muted">点击登录后查看账户</span>
        </span>
        <ChevronRight v-if="!user" :size="18" class="text-muted" />
      </button>

      <div class="mt-4 rounded-2xl bg-surface p-4">
        <div class="flex">
          <div class="flex flex-1 flex-col items-center gap-1">
            <span class="text-xl">{{ user?.level ?? '-' }}</span>
            <span class="text-[11px] text-muted">等级</span>
          </div>
          <div class="flex flex-1 flex-col items-center gap-1">
            <span class="text-xl">{{ user?.coin ?? '-' }}</span>
            <span class="text-[11px] text-muted">金币</span>
          </div>
          <div class="flex flex-1 flex-col items-center gap-1">
            <span class="text-xl">{{ user?.albumFavorites ?? '-' }}</span>
            <span class="text-[11px] text-muted">收藏</span>
          </div>
        </div>

        <div class="mt-3 flex justify-between text-xs text-muted">
          <span>等级经验</span>
          <span>{{ user ? `${user.exp}/${user.nextLevelExp}` : '-' }}</span>
        </div>
        <div class="mt-1.5 h-1.5 overflow-hidden rounded-full bg-surface-2">
          <div class="h-full rounded-full bg-primary" :style="{ width: `${expPercent}%` }" />
        </div>

        <div class="mt-3 flex justify-between text-xs text-muted">
          <span>收藏容量</span>
          <span>{{ user ? `${user.albumFavorites}/${user.albumFavoritesMax}` : '-' }}</span>
        </div>
        <div class="mt-1.5 h-1.5 overflow-hidden rounded-full bg-surface-2">
          <div class="h-full rounded-full bg-primary" :style="{ width: `${favoritePercent}%` }" />
        </div>
      </div>

      <h2 class="mt-5 mb-2 text-sm font-medium text-muted">内容</h2>
      <div class="overflow-hidden rounded-2xl bg-surface">
        <button class="flex w-full items-center gap-3 px-4 py-3.5 text-sm" @click="open('/favorites', true)">
          <Heart :size="18" class="text-muted" />
          <span class="flex-1 text-left">漫画收藏</span>
          <ChevronRight :size="16" class="text-muted" />
        </button>
        <button
          class="flex w-full items-center gap-3 border-t border-line px-4 py-3.5 text-sm"
          @click="open('/history')"
        >
          <History :size="18" class="text-muted" />
          <span class="flex-1 text-left">观看历史</span>
          <ChevronRight :size="16" class="text-muted" />
        </button>
        <button
          class="flex w-full items-center gap-3 border-t border-line px-4 py-3.5 text-sm"
          @click="open('/daily', true)"
        >
          <SquareCheckBig :size="18" class="text-muted" />
          <span class="flex-1 text-left">每日签到</span>
          <ChevronRight :size="16" class="text-muted" />
        </button>
      </div>

      <h2 class="mt-5 mb-2 text-sm font-medium text-muted">其他</h2>
      <div class="overflow-hidden rounded-2xl bg-surface">
        <button class="flex w-full items-center gap-3 px-4 py-3.5 text-sm" @click="open('/about')">
          <Info :size="18" class="text-muted" />
          <span class="flex-1 text-left">关于</span>
          <ChevronRight :size="16" class="text-muted" />
        </button>
      </div>

      <button v-if="user" class="btn btn-tint mt-4 w-full" @click="logoutOpen = true">
        <LogOut :size="16" />
        退出登录
      </button>
    </div>

    <template #overlay>
      <Sheet v-model="logoutOpen" title="退出登录" description="将清除本地保存的账号密码。">
        <button class="btn btn-danger mt-4 w-full" @click="confirmSignOut">退出</button>
      </Sheet>
    </template>
  </PageShell>
</template>
