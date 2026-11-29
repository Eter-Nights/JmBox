import { exit, onBackButtonPress } from '@tauri-apps/api/app'

/** 图片协议地址；`attempt` 用于失败重试时绕过缓存。 */
export function imageUrl(path: string, attempt = 0): string {
  return `http://jmbox.localhost/img/${path}${attempt > 0 ? `?retry=${attempt}` : ''}`
}

export function isTauri(): boolean {
  return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window
}

/** Android 返回键：`goBack` 返回 false 时退出应用。 */
export function registerBackButton(goBack: () => boolean): void {
  if (!isTauri() || !navigator.userAgent.includes('Android')) return
  onBackButtonPress(() => {
    if (!goBack()) void exit(0)
  }).catch(() => {})
}
