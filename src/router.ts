//! 详情页路由；Tab 不是路由，根路由只用于让应用停在 `/`。

import { defineComponent, h, ref } from 'vue'
import { createRouter, createWebHashHistory } from 'vue-router'

import LibraryView from './views/LibraryView.vue'

// 根路由只用来让应用停在 `/`；渲染一个隐藏元素以便参与转场。
const Blank = defineComponent({ name: 'Blank', render: () => h('div', { class: 'hidden' }) })

export const router = createRouter({
  history: createWebHashHistory(),
  routes: [
    { path: '/', name: 'root', component: Blank },
    { path: '/search', name: 'search', component: () => import('./views/SearchView.vue') },
    { path: '/album/:id', name: 'album', component: () => import('./views/AlbumView.vue') },
    {
      path: '/reader/:albumId/:chapterId',
      name: 'reader',
      component: () => import('./views/ReaderView.vue'),
    },
    {
      path: '/category/:slug?',
      name: 'category',
      component: () => import('./views/ListView.vue'),
      props: { source: 'category' },
    },
    {
      path: '/serialization/:date',
      name: 'serialization',
      component: () => import('./views/ListView.vue'),
      props: { source: 'serialization' },
    },
    { path: '/weekly', name: 'weekly', component: () => import('./views/ListView.vue'), props: { source: 'weekly' } },
    {
      path: '/favorites',
      name: 'favorites',
      component: () => import('./views/ListView.vue'),
      props: { source: 'favorites' },
    },
    { path: '/history', name: 'history', component: LibraryView, props: { source: 'history' } },
    { path: '/daily', name: 'daily', component: () => import('./views/CheckinView.vue') },
    { path: '/settings', name: 'settings', component: () => import('./views/SettingsView.vue') },
    { path: '/about', name: 'about', component: () => import('./views/AboutView.vue') },
  ],
})

/** 页面转场：前进时新页推入，返回时只让旧页滑出。 */
export const pageTransition = ref<'page-forward' | 'page-back'>('page-forward')

// vue-router 会把历史位置写进 `history.state.position`，变小即代表返回。
const readPosition = (): number => (window.history.state as { position?: number } | null)?.position ?? 0

let lastPosition = readPosition()

router.afterEach(() => {
  const position = readPosition()
  pageTransition.value = position < lastPosition ? 'page-back' : 'page-forward'
  lastPosition = position
})

/** 深链或刷新进入时没有应用内上一页，回首页而不是退出应用。 */
export function goBack(): void {
  if (window.history.state?.back) router.back()
  else void router.replace('/')
}
