import { computed, watchEffect } from 'vue'
import { usePreferredDark, useStorage } from '@vueuse/core'

export type ThemeMode = 'system' | 'light' | 'dark'

export const themeMode = useStorage<ThemeMode>('jm.theme', 'system')

const prefersDark = usePreferredDark()

export const isDark = computed(() => themeMode.value === 'dark' || (themeMode.value === 'system' && prefersDark.value))

export function initTheme(): void {
  watchEffect(() => {
    document.documentElement.classList.toggle('dark', isDark.value)
    document.querySelector('meta[name="theme-color"]')?.setAttribute('content', isDark.value ? '#121117' : '#f6f4fa')
  })
}
