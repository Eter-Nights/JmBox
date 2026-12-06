import { ref } from 'vue'

import { commands } from '../bindings'
import { apiHost, autoCheckin, autoLogin, imageHost, savedPassword, savedUsername } from '../stores/settings'
import { signIn, user } from '../stores/session'
import { isTauri } from '../utils/platform'

export const bootState = ref<'pending' | 'ready' | 'failed'>('pending')
export const bootError = ref<unknown>(null)

/** 启动：下发线路 → 静默登录 → 后台签到。 */
export async function boot(): Promise<void> {
  bootState.value = 'pending'
  bootError.value = null

  if (!isTauri()) {
    bootState.value = 'ready'
    return
  }

  try {
    if (apiHost.value) await commands.domainSetApi(apiHost.value)
    if (imageHost.value) await commands.domainSetImage(imageHost.value)
    if (autoLogin.value && savedUsername.value && savedPassword.value) {
      try {
        await signIn(savedUsername.value, savedPassword.value, false)
      } catch {
        // 静默登录失败不阻塞启动
      }
    }
  } catch (error) {
    bootError.value = error
    bootState.value = 'failed'
    return
  }

  bootState.value = 'ready'

  const current = user.value
  if (!current || !autoCheckin.value) return
  try {
    const userId = String(current.uid)
    const daily = await commands.dailyGet(userId)
    await commands.dailyCheck(userId, daily.dailyId)
  } catch {
    // 签到失败忽略
  }
}
