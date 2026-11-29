<script setup lang="ts">
import { activeTab, isVisited, selectTab, tabs } from '../composables/useTabs'
</script>

<template>
  <div class="flex h-full bg-bg text-fg">
    <aside class="hidden w-52 shrink-0 flex-col border-r border-line md:flex">
      <div class="px-5 pt-6 pb-4 text-xl font-semibold text-primary">JmBox</div>
      <nav class="flex flex-col gap-1 px-3">
        <button
          v-for="tab in tabs"
          :key="tab.name"
          class="flex items-center gap-3 rounded-full px-4 py-2.5 text-sm transition-colors"
          :class="activeTab === tab.name ? 'bg-primary/10 text-primary' : 'text-muted hover:bg-surface-2 hover:text-fg'"
          @click="selectTab(tab.name)"
        >
          <component :is="tab.icon" :size="20" />
          <span>{{ tab.title }}</span>
        </button>
      </nav>
    </aside>

    <main class="relative min-w-0 flex-1 overflow-hidden pb-[calc(60px+var(--jm-safe-bottom))] md:pb-0">
      <div v-for="tab in tabs" v-show="activeTab === tab.name" :key="tab.name" class="absolute inset-0">
        <component :is="tab.component" v-if="isVisited(tab.name)" v-bind="tab.props" />
      </div>
    </main>

    <nav
      class="fixed inset-x-0 bottom-0 z-20 flex h-[calc(60px+var(--jm-safe-bottom))] items-stretch border-t border-line bg-surface pb-[var(--jm-safe-bottom)] md:hidden"
    >
      <button
        v-for="tab in tabs"
        :key="tab.name"
        class="flex flex-1 flex-col items-center justify-center gap-0.5 text-[11px]"
        :class="activeTab === tab.name ? 'text-primary' : 'text-muted'"
        @click="selectTab(tab.name)"
      >
        <component :is="tab.icon" :size="22" />
        <span>{{ tab.title }}</span>
      </button>
    </nav>
  </div>
</template>
