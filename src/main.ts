import { createApp } from 'vue'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'

import './assets/main.css'

import App from './App.vue'
import { boot } from './composables/useBoot'
import { router } from './router'
import { initTheme } from './stores/settings'

const queryClient = new QueryClient({
  defaultOptions: {
    queries: {
      staleTime: 60_000,
      gcTime: 5 * 60_000,
      retry: 1,
    },
  },
})

// 主题必须在挂载前定下，否则会闪。
initTheme()

createApp(App).use(router).use(VueQueryPlugin, { queryClient }).mount('#app')

// 启动序列不阻塞首帧，`App.vue` 先显示加载态。
void boot()
