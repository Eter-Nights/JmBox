<script setup lang="ts">
import { computed, ref, useTemplateRef } from 'vue'
import { useQuery, useQueryClient } from '@tanstack/vue-query'
import { SwitchRoot, SwitchThumb } from 'reka-ui'
import { Check, Trash2 } from '@lucide/vue'

import { commands } from '../bindings'
import { useScrollRestore } from '../composables/useScrollRestore'
import PageShell from '../components/PageShell.vue'
import Sheet from '../components/Sheet.vue'
import {
  apiHost,
  autoCheckin,
  autoLogin,
  imageHost,
  savedPassword,
  savedUsername,
  themeMode,
  type ThemeMode,
} from '../stores/settings'
import { signIn } from '../stores/session'
import { toast, toastError } from '../stores/toast'
import { formatBytes } from '../utils/format'

const queryClient = useQueryClient()

const scroller = useTemplateRef<HTMLElement>('scroller')
useScrollRestore({ base: '/settings', scroller })

const themeOptions: { value: ThemeMode; label: string }[] = [
  { value: 'system', label: '跟随系统' },
  { value: 'light', label: '浅色' },
  { value: 'dark', label: '深色' },
]

// ---- 图片缓存 ----

const cacheQuery = useQuery({
  queryKey: ['image-cache-size'],
  queryFn: () => commands.imageCacheSize(),
})
const cacheText = computed(() => formatBytes(cacheQuery.data.value ?? 0))

const cacheOpen = ref(false)
const clearing = ref(false)

async function clearCache(): Promise<void> {
  clearing.value = true
  try {
    await commands.imageCacheClear()
    await queryClient.invalidateQueries({ queryKey: ['image-cache-size'] })
    toast('已清理图片缓存', 'success')
  } catch (error) {
    toastError(error)
  } finally {
    clearing.value = false
    cacheOpen.value = false
  }
}

// ---- 线路与图源 ----

type HostKind = 'api' | 'image'

const setHost: Record<HostKind, (host: string) => Promise<void>> = {
  api: commands.domainSetApi,
  image: commands.domainSetImage,
}

const hostsOpen = ref(false)
const loadingHosts = ref(false)
const hosts = ref<Record<HostKind, string[]>>({ api: [], image: [] })

const short = (host: string): string => host.replace(/^https?:\/\//, '')

async function openHosts(): Promise<void> {
  hostsOpen.value = true
  loadingHosts.value = true
  try {
    const [api, image] = await Promise.all([commands.domainsGetApi(), commands.domainsGetImage()])
    hosts.value = { api, image }
  } catch (error) {
    toastError(error)
  } finally {
    loadingHosts.value = false
  }
}

async function choose(kind: HostKind, host: string): Promise<void> {
  const stored = kind === 'api' ? apiHost : imageHost
  if (host === stored.value) return

  try {
    await setHost[kind](host)
    stored.value = host

    // 换线后旧会话失效，有凭据则重新登录。
    if (kind === 'api' && savedUsername.value && savedPassword.value) {
      try {
        await signIn(savedUsername.value, savedPassword.value, false)
      } catch {
        // 重登失败不影响换线
      }
    }
    toast(kind === 'api' ? `已切换到 ${short(host)}` : '图片源已更新', 'success')
  } catch (error) {
    toastError(error)
  }
}

const hostGroups = computed(() => [
  {
    kind: 'api' as const,
    title: 'API 线路',
    list: hosts.value.api,
    current: apiHost.value || hosts.value.api[0] || '',
  },
  {
    kind: 'image' as const,
    title: '图片源',
    list: hosts.value.image,
    current: imageHost.value || hosts.value.image[0] || '',
  },
])
</script>

<template>
  <PageShell title="设置">
    <div ref="scroller" class="flex-1 overflow-y-auto px-4 pb-8">
      <h2 class="section-title mt-2 mb-2">显示</h2>
      <div class="flex gap-1 rounded-2xl bg-surface p-1">
        <button
          v-for="option in themeOptions"
          :key="option.value"
          class="flex-1 rounded-xl py-2 text-sm"
          :class="themeMode === option.value ? 'bg-surface-2 font-medium' : 'text-muted'"
          @click="themeMode = option.value"
        >
          {{ option.label }}
        </button>
      </div>

      <h2 class="section-title mt-5 mb-2">账户</h2>
      <div class="overflow-hidden rounded-2xl bg-surface">
        <label class="menu-row">
          <span class="flex-1">
            <span class="block">自动登录</span>
            <span class="block text-xs text-muted">启动时用已保存的账号密码登录</span>
          </span>
          <SwitchRoot
            v-model="autoLogin"
            class="relative h-6 w-11 shrink-0 rounded-full transition-colors data-[state=checked]:bg-primary data-[state=unchecked]:bg-surface-2"
          >
            <SwitchThumb
              class="absolute top-0.5 left-0.5 size-5 rounded-full bg-white shadow transition-transform data-[state=checked]:translate-x-5"
            />
          </SwitchRoot>
        </label>
        <label class="menu-row border-t border-line">
          <span class="flex-1">
            <span class="block">自动签到</span>
            <span class="block text-xs text-muted">登录后启动应用时自动签到</span>
          </span>
          <SwitchRoot
            v-model="autoCheckin"
            class="relative h-6 w-11 shrink-0 rounded-full transition-colors data-[state=checked]:bg-primary data-[state=unchecked]:bg-surface-2"
          >
            <SwitchThumb
              class="absolute top-0.5 left-0.5 size-5 rounded-full bg-white shadow transition-transform data-[state=checked]:translate-x-5"
            />
          </SwitchRoot>
        </label>
        <button class="menu-row border-t border-line" @click="openHosts">
          <span class="flex-1 text-left">
            <span class="block">线路与图源</span>
            <span class="block truncate text-xs text-muted">选择 API 线路和图片源</span>
          </span>
        </button>
      </div>

      <h2 class="section-title mt-5 mb-2">存储</h2>
      <div class="overflow-hidden rounded-2xl bg-surface">
        <button class="menu-row" @click="cacheOpen = true">
          <Trash2 :size="18" class="text-muted" />
          <span class="flex-1 text-left">
            <span class="block">清理图片缓存</span>
            <span class="block text-xs text-muted">{{ cacheText }}</span>
          </span>
        </button>
      </div>
    </div>

    <template #overlay>
      <Sheet v-model="cacheOpen" title="清理图片缓存" description="将删除所有已缓存的封面与章节图片。">
        <button class="btn btn-danger mt-4 w-full" :disabled="clearing" @click="clearCache">
          {{ clearing ? '清理中…' : '清理' }}
        </button>
      </Sheet>

      <Sheet v-model="hostsOpen" title="线路与图源">
        <div v-if="loadingHosts" class="grid place-items-center py-8">
          <div class="size-5 animate-spin rounded-full border-2 border-line border-t-primary" />
        </div>
        <div v-else class="mt-2 flex max-h-[60vh] flex-col gap-0.5 overflow-y-auto">
          <template v-for="group in hostGroups" :key="group.title">
            <p class="px-1 pt-2 pb-1 text-xs font-medium text-primary">{{ group.title }}</p>
            <button
              v-for="host in group.list"
              :key="host"
              class="flex shrink-0 items-center gap-2 rounded-lg px-2 py-2.5 text-left text-sm"
              :class="host === group.current ? 'text-primary' : 'text-fg'"
              @click="choose(group.kind, host)"
            >
              <span class="min-w-0 flex-1 truncate">{{ short(host) }}</span>
              <Check v-if="host === group.current" :size="16" />
            </button>
          </template>
        </div>
      </Sheet>
    </template>
  </PageShell>
</template>
