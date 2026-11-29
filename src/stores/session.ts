import { computed, ref, watch } from 'vue'

import { commands, type UserInfo } from '../bindings'
import { savedPassword, savedUsername } from './settings'

export const user = ref<UserInfo | null>(null)
export const isLoggedIn = computed(() => user.value !== null)
/** 全局登录面板显隐。 */
export const loginVisible = ref(false)

/** 登录；`persist` 为 false 时不覆盖已保存凭据。 */
export async function signIn(username: string, password: string, persist = true): Promise<UserInfo> {
  const info = await commands.sessionLogin(username, password)
  user.value = info
  if (persist) {
    savedUsername.value = username
    savedPassword.value = password
  }
  return info
}

export async function signOut(): Promise<void> {
  try {
    await commands.sessionLogout()
  } catch {
    // 登出失败忽略
  }
  user.value = null
  savedPassword.value = ''
}

let pending: Promise<boolean> | null = null

/** 已登录直接放行，否则弹面板，返回是否登上。 */
export function ensureLoggedIn(): Promise<boolean> {
  if (isLoggedIn.value) return Promise.resolve(true)
  if (pending) return pending

  loginVisible.value = true
  pending = new Promise<boolean>((resolve) => {
    const stop = watch(
      loginVisible,
      (visible) => {
        if (visible) return
        stop()
        pending = null
        resolve(isLoggedIn.value)
      },
      { flush: 'sync' },
    )
  })
  return pending
}
