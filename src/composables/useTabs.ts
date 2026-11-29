import { reactive, ref, type Component } from 'vue'
import { Bookmark, Compass, House, User } from '@lucide/vue'

import DiscoverView from '../views/DiscoverView.vue'
import HomeView from '../views/HomeView.vue'
import LibraryView from '../views/LibraryView.vue'
import ProfileView from '../views/ProfileView.vue'

export type TabName = 'home' | 'discover' | 'shelf' | 'me'

export interface Tab {
  name: TabName
  title: string
  icon: Component
  component: Component
  props?: Record<string, unknown>
}

/** 顺序即导航顺序。 */
export const tabs: Tab[] = [
  { name: 'home', title: '首页', icon: House, component: HomeView },
  { name: 'discover', title: '发现', icon: Compass, component: DiscoverView },
  { name: 'shelf', title: '书架', icon: Bookmark, component: LibraryView, props: { source: 'bookshelf' } },
  { name: 'me', title: '我的', icon: User, component: ProfileView },
]

export const activeTab = ref<TabName>('home')

/** 访问过的 Tab 常驻，未访问的首次点击才挂载。 */
const visited = reactive(new Set<TabName>(['home']))

export function selectTab(name: TabName): void {
  activeTab.value = name
  visited.add(name)
}

export function isVisited(name: TabName): boolean {
  return visited.has(name)
}
