<script setup lang="ts">
import { computed } from 'vue'
import { RouterView, useRoute } from 'vue-router'

import AsyncState from './components/AsyncState.vue'
import AppShell from './components/AppShell.vue'
import LoginDialog from './components/LoginDialog.vue'
import { runBackHandlers } from './composables/useBackHandler'
import { boot, bootError, bootState } from './composables/useBoot'
import { activeTab, selectTab } from './composables/useTabs'
import { goBack, pageTransition } from './router'
import { loginVisible } from './stores/session'
import { toasts } from './stores/toast'
import { registerBackButton } from './utils/platform'

const route = useRoute()

/** `/` 是 Tab 壳自身，其余都是详情页。 */
const isDetail = computed(() => route.name !== 'root')

registerBackButton(() => {
  if (loginVisible.value) {
    loginVisible.value = false
    return true
  }
  // 页面局部拦截：目录面板、多选状态等。
  if (runBackHandlers()) return true
  if (isDetail.value) {
    goBack()
    return true
  }
  if (activeTab.value !== 'home') {
    selectTab('home')
    return true
  }
  return false
})
</script>

<template>
  <div class="h-full">
    <!-- 启动完成后再挂载，避免请求打到默认线路。 -->
    <AppShell v-if="bootState === 'ready'" v-show="!isDetail" />

    <RouterView v-if="bootState === 'ready'" v-slot="{ Component }">
      <Transition :name="pageTransition">
        <component :is="Component" :key="String(route.name ?? route.path)" />
      </Transition>
    </RouterView>
  </div>

  <LoginDialog />

  <div
    class="pointer-events-none fixed inset-x-0 top-[calc(12px+var(--jm-safe-top))] z-[60] flex flex-col items-center gap-2 px-4"
    role="status"
    aria-live="polite"
  >
    <TransitionGroup name="toast">
      <div
        v-for="item in toasts"
        :key="item.id"
        class="pointer-events-auto max-w-[92%] rounded-full px-4 py-2 text-sm shadow-lg"
        :class="item.kind === 'error' ? 'bg-danger text-white' : 'bg-fg text-bg'"
      >
        {{ item.text }}
      </div>
    </TransitionGroup>
  </div>

  <div v-if="bootState !== 'ready'" class="fixed inset-0 z-50 flex flex-col bg-bg">
    <AsyncState :pending="bootState === 'pending'" :error="bootError" @retry="boot()" />
  </div>
</template>

<style scoped>
.toast-enter-active,
.toast-leave-active {
  transition:
    opacity 0.18s ease,
    transform 0.18s ease;
}

.toast-enter-from,
.toast-leave-to {
  opacity: 0;
  transform: translateY(-6px);
}
</style>
