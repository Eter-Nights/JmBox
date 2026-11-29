<script setup lang="ts">
import { onMounted, ref, useTemplateRef } from 'vue'
import { ChevronRight, Code, Copy, Download, RefreshCw, Scale } from '@lucide/vue'
import { getVersion } from '@tauri-apps/api/app'
import { openUrl } from '@tauri-apps/plugin-opener'

import appIcon from '../../src-tauri/icons/128x128@2x.png'
import { commands, type UpdateInfo } from '../bindings'
import { useScrollRestore } from '../composables/useScrollRestore'
import PageShell from '../components/PageShell.vue'
import Sheet from '../components/Sheet.vue'
import { toast } from '../stores/toast'

const repoUrl = 'https://github.com/Eter-Nights/JmBox'

const version = ref('')
const checking = ref(false)
const updateOpen = ref(false)
const info = ref<UpdateInfo | null>(null)

const scroller = useTemplateRef<HTMLElement>('scroller')
useScrollRestore({ base: '/about', scroller })

onMounted(async () => {
  try {
    version.value = await getVersion()
  } catch {
    // 浏览器里调试时没有 Tauri API
  }
})

async function check(): Promise<void> {
  if (checking.value) return
  checking.value = true
  try {
    const next = await commands.updateCheck()
    if (next) {
      info.value = next
      updateOpen.value = true
    } else {
      toast('已是最新版本', 'success')
    }
  } catch {
    toast('检查失败，请检查网络后重试', 'error')
  } finally {
    checking.value = false
  }
}

async function openDownload(): Promise<void> {
  const page = info.value?.page
  updateOpen.value = false
  if (!page) return
  try {
    await openUrl(page)
  } catch {
    toast('无法打开浏览器，请手动访问仓库下载', 'error')
  }
}

async function copyRepo(): Promise<void> {
  try {
    await navigator.clipboard.writeText(repoUrl)
    toast('仓库地址已复制', 'success')
  } catch {
    toast('复制失败，请手动复制', 'error')
  }
}
</script>

<template>
  <PageShell title="关于">
    <div ref="scroller" class="flex-1 overflow-y-auto px-4 pb-8">
      <div class="flex flex-col items-center pt-10">
        <img :src="appIcon" alt="JmBox" class="size-22 rounded-2xl object-cover" />
        <p class="mt-3 text-xl font-medium">JmBox</p>
        <p v-if="version" class="mt-1 text-xs text-muted">版本 {{ version }}</p>
      </div>

      <h2 class="mt-6 mb-2 text-sm font-medium text-muted">版本</h2>
      <div class="overflow-hidden rounded-2xl bg-surface">
        <button class="flex w-full items-center gap-3 px-4 py-3.5 text-sm" :disabled="checking" @click="check">
          <RefreshCw :size="18" class="text-muted" :class="checking ? 'animate-spin' : ''" />
          <span class="flex-1 text-left">检查更新</span>
          <span v-if="checking" class="text-xs text-muted">检查中…</span>
          <ChevronRight v-else :size="16" class="text-muted" />
        </button>
      </div>

      <h2 class="mt-5 mb-2 text-sm font-medium text-muted">项目</h2>
      <div class="overflow-hidden rounded-2xl bg-surface">
        <button class="flex w-full items-center gap-3 px-4 py-3.5 text-sm" @click="copyRepo">
          <Code :size="18" class="text-muted" />
          <span class="min-w-0 flex-1 text-left">
            <span class="block">项目地址</span>
            <span class="block truncate text-xs text-muted">{{ repoUrl }}</span>
          </span>
          <Copy :size="16" class="text-muted" />
        </button>
      </div>

      <h2 class="mt-5 mb-2 text-sm font-medium text-muted">许可</h2>
      <div class="overflow-hidden rounded-2xl bg-surface">
        <div class="flex items-center gap-3 px-4 py-3.5 text-sm">
          <Scale :size="18" class="text-muted" />
          <span class="flex-1 text-left">开源许可</span>
          <span class="text-xs text-muted">MIT</span>
        </div>
      </div>
    </div>

    <template #overlay>
      <Sheet
        v-model="updateOpen"
        :title="`发现新版本 ${info?.version ?? ''}`"
        :description="version ? `当前版本 ${version}` : undefined"
      >
        <p class="mt-3 max-h-64 overflow-y-auto text-sm whitespace-pre-line text-muted">{{ info?.notes }}</p>
        <button class="btn btn-primary mt-4 w-full" @click="openDownload">
          <Download :size="16" />
          前往 GitHub 下载
        </button>
      </Sheet>
    </template>
  </PageShell>
</template>
