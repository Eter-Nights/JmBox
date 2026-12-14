import { computed, watchEffect } from 'vue'
import { usePreferredDark, useStorage } from '@vueuse/core'

/** 当前 API 线路；空串表示用后端默认。 */
export const apiHost = useStorage('jm.apiHost', '')
/** 当前图片源；空串表示用后端默认。 */
export const imageHost = useStorage('jm.imageHost', '')
/** 登录成功后自动签到。 */
export const autoCheckin = useStorage('jm.autoCheckin', false)
/** 启动时用已保存的账号密码自动登录。 */
export const autoLogin = useStorage('jm.autoLogin', true)
export const savedUsername = useStorage('jm.username', '')
export const savedPassword = useStorage('jm.password', '')

export type ThemeMode = 'system' | 'light' | 'dark'

export const themeMode = useStorage<ThemeMode>('jm.theme', 'system')

const prefersDark = usePreferredDark()
const isDark = computed(() => themeMode.value === 'dark' || (themeMode.value === 'system' && prefersDark.value))

export function initTheme(): void {
  watchEffect(() => {
    document.documentElement.classList.toggle('dark', isDark.value)
    document.querySelector('meta[name="theme-color"]')?.setAttribute('content', isDark.value ? '#121117' : '#f6f4fa')
  })
}
